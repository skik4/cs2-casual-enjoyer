//! The join journal on disk, `join-journal.log` in the data folder (03 §13).
//!
//! One JSON object per line, appended in the order the batches come. A file grown past
//! [`MAX_BYTES`] is moved to `<name>.old`, replacing the previous one, so the journal takes
//! at most about twice that.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The file's name in the data folder.
pub const FILE_NAME: &str = "join-journal.log";

/// A file at or past this size is moved aside before the next append (03 `MAX_BYTES`).
pub const MAX_BYTES: u64 = 5 * 1024 * 1024;

/// The most lines one append takes (03 `MAX_LINES_PER_APPEND`).
pub const MAX_LINES_PER_APPEND: usize = 500;

/// The longest line, in bytes (03 `MAX_LINE_LENGTH`).
pub const MAX_LINE_BYTES: usize = 8 * 1024;

/// Why an append wrote nothing.
#[derive(Debug)]
pub enum AppendError {
    /// The batch had no lines.
    Empty,
    /// The batch had more than [`MAX_LINES_PER_APPEND`] lines.
    TooManyLines,
    /// The write failed. Only this append is lost; the next one tries again.
    Io(io::Error),
}

/// The journal file.
#[derive(Debug)]
pub struct JournalFile {
    path: PathBuf,
}

impl JournalFile {
    /// The journal in `data_dir`.
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            path: data_dir.join(FILE_NAME),
        }
    }

    /// Appends `lines`, one per line, and says how many were left out for being longer
    /// than [`MAX_LINE_BYTES`].
    ///
    /// A line break inside a line becomes a space, so a value cannot forge a record of its
    /// own. 0.9.7 refused the whole batch for one long line, and lost up to 500 lines with
    /// it (03 §16); here only that line goes.
    ///
    /// # Errors
    ///
    /// An empty or oversized batch is refused, and a failed write loses this batch only.
    pub fn append(&mut self, lines: &[String]) -> Result<usize, AppendError> {
        if lines.is_empty() {
            return Err(AppendError::Empty);
        }
        if lines.len() > MAX_LINES_PER_APPEND {
            return Err(AppendError::TooManyLines);
        }
        let mut text = String::new();
        let mut dropped = 0;
        for line in lines {
            if line.len() > MAX_LINE_BYTES {
                dropped += 1;
                continue;
            }
            text.push_str(&one_line(line));
            text.push('\n');
        }
        if !text.is_empty() {
            self.write(text.as_bytes()).map_err(AppendError::Io)?;
        }
        Ok(dropped)
    }

    fn write(&self, bytes: &[u8]) -> io::Result<()> {
        if fs::metadata(&self.path).is_ok_and(|meta| meta.len() >= MAX_BYTES) {
            let mut old = self.path.file_name().unwrap_or_default().to_os_string();
            old.push(".old");
            fs::rename(&self.path, self.path.with_file_name(old))?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?
            .write_all(bytes)
    }
}

/// `line` with every run of CR and LF turned into one space.
fn one_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_break = false;
    for c in line.chars() {
        if c == '\r' || c == '\n' {
            if !in_break {
                out.push(' ');
            }
            in_break = true;
        } else {
            out.push(c);
            in_break = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    fn lines(path: &Path) -> Vec<String> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn batch(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|&line| line.to_owned()).collect()
    }

    // spec: 03 §13
    #[test]
    fn appends_each_batch_as_lines_in_the_order_the_batches_came() {
        let dir = TestDir::new();
        let mut journal = JournalFile::new(dir.path());
        journal
            .append(&batch(&[r#"{"event":"a"}"#, r#"{"event":"b"}"#]))
            .unwrap();
        journal.append(&batch(&[r#"{"event":"c"}"#])).unwrap();
        assert_eq!(
            lines(&dir.path().join(FILE_NAME)),
            batch(&[r#"{"event":"a"}"#, r#"{"event":"b"}"#, r#"{"event":"c"}"#])
        );
    }

    // spec: 03 §13
    #[test]
    fn a_line_break_inside_a_line_cannot_start_a_line_of_its_own() {
        let dir = TestDir::new();
        JournalFile::new(dir.path())
            .append(&batch(&["{\"a\":1}\r\n{\"forged\":true}"]))
            .unwrap();
        assert_eq!(
            lines(&dir.path().join(FILE_NAME)),
            batch(&[r#"{"a":1} {"forged":true}"#])
        );
    }

    // spec: 03 §13
    #[test]
    fn a_file_grown_past_the_limit_is_moved_aside_and_a_new_one_started() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        let old = dir.path().join(format!("{FILE_NAME}.old"));
        fs::write(&path, "x".repeat(usize::try_from(MAX_BYTES).unwrap())).unwrap();
        fs::write(&old, "older").unwrap();

        JournalFile::new(dir.path())
            .append(&batch(&[r#"{"event":"new"}"#]))
            .unwrap();
        assert_eq!(lines(&path), batch(&[r#"{"event":"new"}"#]));
        assert_eq!(fs::metadata(&old).unwrap().len(), MAX_BYTES);
    }

    // spec: 03 §13
    #[test]
    fn refuses_an_empty_batch_and_one_of_too_many_lines() {
        let dir = TestDir::new();
        let mut journal = JournalFile::new(dir.path());
        assert!(matches!(journal.append(&[]), Err(AppendError::Empty)));
        let too_many = vec!["{}".to_owned(); MAX_LINES_PER_APPEND + 1];
        assert!(matches!(
            journal.append(&too_many),
            Err(AppendError::TooManyLines)
        ));
        assert!(!dir.path().join(FILE_NAME).exists());
    }

    // spec: 03 §16
    #[test]
    fn a_line_too_long_is_left_out_and_the_rest_of_its_batch_is_kept() {
        let dir = TestDir::new();
        let long = "x".repeat(MAX_LINE_BYTES + 1);
        let dropped = JournalFile::new(dir.path())
            .append(&[r#"{"a":1}"#.to_owned(), long, r#"{"b":2}"#.to_owned()])
            .unwrap();
        assert_eq!(dropped, 1);
        assert_eq!(
            lines(&dir.path().join(FILE_NAME)),
            batch(&[r#"{"a":1}"#, r#"{"b":2}"#])
        );
    }

    // spec: 03 §13
    #[test]
    fn a_folder_that_cannot_be_written_to_fails_the_append_not_the_next_one() {
        let dir = TestDir::new();
        let mut missing = JournalFile::new(&dir.path().join("missing"));
        assert!(matches!(
            missing.append(&batch(&["{}"])),
            Err(AppendError::Io(_))
        ));
        JournalFile::new(dir.path())
            .append(&batch(&["{}"]))
            .unwrap();
    }
}
