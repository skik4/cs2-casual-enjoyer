//! Reading Steam's game log, `<Steam>\logs\gameprocess_log.txt`: the end of it at the app's
//! start, then the lines Steam adds (05 §7.2, §7.4). What the lines mean is the core's
//! (`casual_core::steam_log`).

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

use casual_core::steam_log::{LogLine, parse_line};

use crate::win::{file_id, local_to_unix};

/// The log's place in Steam's folder.
pub const RELATIVE_PATH: [&str; 2] = ["logs", "gameprocess_log.txt"];

/// How much of what Steam logged before the app's start is read back, for the CS2
/// processes running then. A CS2 session adds a few dozen lines, and the owner's log held
/// 662 KB for nine months (05 §7.2).
pub const TAIL_BYTES: u64 = 1024 * 1024;

/// How often the file is looked at. Windows reports nothing for a file Steam keeps open
/// (no event in four minutes of Steam writing, 2026-11-07), and Steam's stamps carry whole
/// seconds, so looking more often gains nothing (05 §7.4).
pub const LOOK_INTERVAL: Duration = Duration::from_secs(1);

/// The log file, read so far.
#[derive(Debug)]
pub struct GameLogFile {
    path: PathBuf,
    /// Where the next read starts: after the last whole line read.
    offset: u64,
    file_id: u128,
    /// The start of a line Steam has not finished writing.
    rest: Vec<u8>,
    /// The size and the file seen at the last look.
    last_look: Option<(u64, u128)>,
}

impl GameLogFile {
    /// Opens the log in Steam's folder and reads back the end of what Steam logged before
    /// the app's start: whole lines only, the first dropped when the read began inside it.
    ///
    /// # Errors
    ///
    /// When the file cannot be read: the log is then unusable for the run (05 §7.7).
    pub fn open(steam_dir: &Path) -> io::Result<(Self, Vec<LogLine>)> {
        let path: PathBuf = RELATIVE_PATH
            .iter()
            .fold(steam_dir.to_path_buf(), |path, part| path.join(part));
        let mut file = File::open(&path)?;
        let size = file.metadata()?.len();
        let id = file_id(&file)?;
        let from = size.saturating_sub(TAIL_BYTES);
        file.seek(SeekFrom::Start(from))?;
        let mut bytes = Vec::new();
        file.take(size - from).read_to_end(&mut bytes)?;
        let end = whole_lines_end(&bytes);
        let mut lines = split_lines(&bytes[..end]);
        if from > 0 && !lines.is_empty() {
            lines.remove(0);
        }
        let log = Self {
            path,
            offset: from + end as u64,
            file_id: id,
            rest: Vec::new(),
            last_look: None,
        };
        Ok((log, read_lines(lines)))
    }

    /// The lines Steam added since the last read. A line still being written waits for the
    /// next read; a shorter file, or another file under the name, is read from its start
    /// (05 §7.2).
    ///
    /// # Errors
    ///
    /// When the file cannot be read now; the next read tries again (05 §7.7).
    pub fn read_new(&mut self) -> io::Result<Vec<LogLine>> {
        let mut file = File::open(&self.path)?;
        let size = file.metadata()?.len();
        let id = file_id(&file)?;
        if size < self.offset || id != self.file_id {
            self.offset = 0;
            self.rest.clear();
            self.file_id = id;
        }
        if size == self.offset {
            return Ok(Vec::new());
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut bytes = std::mem::take(&mut self.rest);
        let read = file.take(size - self.offset).read_to_end(&mut bytes)?;
        self.offset += read as u64;
        let end = whole_lines_end(&bytes);
        self.rest = bytes.split_off(end);
        Ok(read_lines(split_lines(&bytes)))
    }

    /// One look: the new lines when the file's size or identity changed since the last
    /// look, else none. The first look always reads (05 §7.4).
    ///
    /// # Errors
    ///
    /// When the file cannot be read now: the look is skipped, and the next one tries again.
    pub fn look(&mut self) -> io::Result<Option<Vec<LogLine>>> {
        let seen = {
            let file = File::open(&self.path)?;
            (file.metadata()?.len(), file_id(&file)?)
        };
        if self.last_look == Some(seen) {
            return Ok(None);
        }
        let lines = self.read_new()?;
        self.last_look = Some(seen);
        Ok(Some(lines))
    }
}

/// Where the whole lines of `bytes` end: after its last line break.
fn whole_lines_end(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |last| last + 1)
}

/// The lines of `bytes`, which end with a line break, split at LF or CR LF.
fn split_lines(bytes: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = bytes
        .split(|byte| *byte == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .collect();
    // The part after the last line break is empty.
    lines.pop();
    lines
}

/// The lines that matter, with their stamps as moments. Bytes are taken one character per
/// byte: all that is parsed is ASCII, and a command line in any language is never parsed
/// (05 §7.2).
fn read_lines(lines: Vec<&[u8]>) -> Vec<LogLine> {
    lines
        .into_iter()
        .filter_map(|bytes| {
            let text: String = bytes.iter().copied().map(char::from).collect();
            let (stamp, kind) = parse_line(&text)?;
            Some(LogLine {
                at: local_to_unix(stamp)?,
                kind,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
