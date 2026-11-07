//! A JSON file the app owns: read whole, written whole, never lost to a bad read.
//!
//! - A file that is no JSON object is moved aside under a name of its own and never
//!   written over.
//! - A file that cannot be read at all, locked by another program say, blocks every write
//!   until a load works: writing then could replace data that was only out of reach.
//! - Every write is atomic.
//!
//! 0.9.7 read both cases as "nothing stored" and wrote over the file (07 §12, 04 smell 8).

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use crate::atomic_file;

/// What a load found.
#[derive(Debug, PartialEq, Eq)]
pub enum JsonLoad {
    /// No file yet.
    Missing,
    /// The file's object.
    Object(Map<String, Value>),
    /// The file held no JSON object. It now sits at `kept_as`, untouched.
    Broken {
        /// Where the file was moved.
        kept_as: PathBuf,
    },
}

/// How a file is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Indented by two spaces, ending in a line break: for files people may read.
    Pretty,
    /// Indented by two spaces, with no final line break, as 0.9 wrote `gsi.json`.
    PrettyNoFinalNewline,
    /// One line, for large stores.
    Compact,
}

/// Why nothing was written.
#[derive(Debug)]
pub enum SaveError {
    /// No load has worked yet.
    NotLoaded,
    /// The JSON would pass the file's size limit.
    TooBig {
        /// The JSON's size, in bytes.
        bytes: usize,
    },
    /// The write failed; the file is as it was.
    Io(io::Error),
}

/// One JSON file.
#[derive(Debug)]
pub struct JsonFile {
    path: PathBuf,
    layout: Layout,
    max_bytes: Option<usize>,
    loaded: bool,
}

impl JsonFile {
    /// The file at `path`, written in `layout`, refused past `max_bytes` when given.
    #[must_use]
    pub fn new(path: PathBuf, layout: Layout, max_bytes: Option<usize>) -> Self {
        Self {
            path,
            layout,
            max_bytes,
            loaded: false,
        }
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the file.
    ///
    /// # Errors
    ///
    /// The file is there but could not be read, or a broken file could not be moved aside.
    /// Writes then stay blocked until a later load works.
    pub fn load(&mut self) -> io::Result<JsonLoad> {
        let Some(bytes) = atomic_file::read(&self.path)? else {
            self.loaded = true;
            return Ok(JsonLoad::Missing);
        };
        if let Ok(Value::Object(object)) = serde_json::from_slice(&bytes) {
            self.loaded = true;
            return Ok(JsonLoad::Object(object));
        }
        let kept_as = self.move_aside()?;
        self.loaded = true;
        Ok(JsonLoad::Broken { kept_as })
    }

    /// Writes `object` whole, in place of the file.
    ///
    /// # Errors
    ///
    /// [`SaveError::NotLoaded`] before a load has worked, [`SaveError::TooBig`] past the size
    /// limit, and [`SaveError::Io`] when the write fails.
    pub fn save(&self, object: Map<String, Value>) -> Result<(), SaveError> {
        if !self.loaded {
            return Err(SaveError::NotLoaded);
        }
        let value = Value::Object(object);
        let mut bytes = match self.layout {
            Layout::Compact => serde_json::to_vec(&value),
            Layout::Pretty | Layout::PrettyNoFinalNewline => serde_json::to_vec_pretty(&value),
        }
        .map_err(|error| SaveError::Io(io::Error::other(error)))?;
        if self.layout == Layout::Pretty {
            bytes.push(b'\n');
        }
        if let Some(max) = self.max_bytes
            && bytes.len() > max
        {
            return Err(SaveError::TooBig { bytes: bytes.len() });
        }
        atomic_file::write(&self.path, &bytes).map_err(SaveError::Io)
    }

    fn move_aside(&self) -> io::Result<PathBuf> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".broken-{stamp}"));
        let kept_as = self.path.with_file_name(name);
        std::fs::rename(&self.path, &kept_as)?;
        Ok(kept_as)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;

    use serde_json::json;

    use super::*;
    use crate::test_dir::TestDir;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(object) = value else {
            panic!("an object")
        };
        object
    }

    // spec: 07 S3
    #[test]
    fn a_missing_file_loads_as_missing_and_is_not_created() {
        let dir = TestDir::new();
        let path = dir.path().join("a.json");
        let mut file = JsonFile::new(path.clone(), Layout::Pretty, None);
        assert_eq!(file.load().unwrap(), JsonLoad::Missing);
        assert!(!path.exists());
    }

    // spec: 07 §12, 04 §14
    #[test]
    fn a_file_that_holds_no_object_is_moved_aside_never_written_over() {
        for broken in [&b"{ not json"[..], b"[1, 2]", b"\"text\"", b""] {
            let dir = TestDir::new();
            let path = dir.path().join("a.json");
            fs::write(&path, broken).unwrap();

            let mut file = JsonFile::new(path.clone(), Layout::Pretty, None);
            let JsonLoad::Broken { kept_as } = file.load().unwrap() else {
                panic!("broken: {broken:?}");
            };
            assert_eq!(fs::read(&kept_as).unwrap(), broken);
            assert!(!path.exists());
            file.save(object(json!({ "a": 1 }))).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), "{\n  \"a\": 1\n}\n");
        }
    }

    // spec: 07 §12
    #[test]
    fn a_file_that_cannot_be_read_blocks_every_write_until_a_load_works() {
        let dir = TestDir::new();
        let path = dir.path().join("a.json");
        fs::write(&path, r#"{"kept": true}"#).unwrap();

        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let mut file = JsonFile::new(path.clone(), Layout::Pretty, None);
        assert!(file.load().is_err());
        assert!(matches!(
            file.save(object(json!({}))),
            Err(SaveError::NotLoaded)
        ));
        drop(lock);

        assert_eq!(fs::read_to_string(&path).unwrap(), r#"{"kept": true}"#);
        assert_eq!(
            file.load().unwrap(),
            JsonLoad::Object(object(json!({ "kept": true })))
        );
    }

    // spec: 04 §13.4
    #[test]
    fn json_past_the_limit_is_refused_and_nothing_is_written() {
        let dir = TestDir::new();
        let path = dir.path().join("a.json");
        let mut file = JsonFile::new(path.clone(), Layout::Compact, Some(16));
        file.load().unwrap();
        assert!(matches!(
            file.save(object(json!({ "blob": "x".repeat(16) }))),
            Err(SaveError::TooBig { .. })
        ));
        assert!(!path.exists());
        file.save(object(json!({ "a": 1 }))).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), r#"{"a":1}"#);
    }

    #[test]
    fn writes_in_its_layout() {
        let dir = TestDir::new();
        let path = dir.path().join("a.json");
        let mut file = JsonFile::new(path.clone(), Layout::PrettyNoFinalNewline, None);
        file.load().unwrap();
        file.save(object(json!({ "a": 1 }))).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\n  \"a\": 1\n}");
    }
}
