//! Files written whole or not at all.
//!
//! A write that breaks off, from a crash or a full disk, must leave the previous file
//! readable (04 §13.4; 07 §12 lost settings when it did not).

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Writes `bytes` beside `path` first, flushes them to the disk, then renames the copy over
/// `path`. Windows replaces the old file in that one rename.
///
/// # Errors
///
/// The write's or the rename's error. The previous file, if any, is then unchanged.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = temp_path(path);
    let written = File::create(&temp).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    if let Err(error) = written.and_then(|()| fs::rename(&temp, path)) {
        // Whatever the copy holds is worth nothing now; failing to remove it changes nothing.
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    Ok(())
}

/// Reads a file, telling a missing one apart from one that could not be read.
///
/// # Errors
///
/// Any error but "not found": a file locked by another program, say.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Where the copy of `path` is written: `<name>.tmp` beside it.
#[must_use]
pub fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    // spec: 04 §13.4
    #[test]
    fn writes_the_whole_file_and_leaves_no_copy_behind() {
        let dir = TestDir::new();
        let path = dir.path().join("store.json");
        write(&path, b"first").unwrap();
        write(&path, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert!(!temp_path(&path).exists());
    }

    // spec: 04 §13.4
    #[test]
    fn a_copy_left_by_a_write_that_broke_off_does_not_touch_the_file() {
        let dir = TestDir::new();
        let path = dir.path().join("store.json");
        write(&path, b"whole").unwrap();
        fs::write(temp_path(&path), b"half").unwrap();
        assert_eq!(read(&path).unwrap().as_deref(), Some(&b"whole"[..]));
        write(&path, b"next").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"next");
    }

    #[test]
    fn a_missing_file_reads_as_none() {
        let dir = TestDir::new();
        assert_eq!(read(&dir.path().join("none.json")).unwrap(), None);
    }
}
