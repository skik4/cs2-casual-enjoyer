//! `gsi.json` in the data folder: the GSI token and port (05 §4.1).
//!
//! CS2 keeps using the cfg it read at its own start, so token and port must stay the same
//! across runs and updates, or a running CS2 stops posting until it restarts. The file has
//! 0.9's layout; 1.0 reads only its own (07 P13, 2026-12-15).

use std::io;
use std::path::{Path, PathBuf};

use casual_core::gsi::GsiToken;
use serde_json::{Map, Value, json};

use crate::json_file::{JsonFile, JsonLoad, Layout, SaveError};

/// The file's name in the data folder.
pub const FILE_NAME: &str = "gsi.json";

/// What the file holds. A value that is not valid reads as absent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GsiStored {
    /// 32 lowercase hex digits.
    pub token: Option<GsiToken>,
    /// A port the endpoint can listen on: 1 to 65535. 0.9.7 took any integer, so a stored
    /// 0, a negative or a too large port failed every start (05 S3).
    pub port: Option<u16>,
}

/// What a load found.
#[derive(Debug, PartialEq, Eq)]
pub enum GsiLoaded {
    /// The token and port, as far as they are valid; both absent when there is no file.
    Read(GsiStored),
    /// The file held no object. It now sits at `kept_as`.
    Broken {
        /// Where the file was moved.
        kept_as: PathBuf,
    },
}

/// The GSI store file.
#[derive(Debug)]
pub struct GsiStoreFile {
    file: JsonFile,
}

impl GsiStoreFile {
    /// The store in `data_dir`, written as 0.9 wrote it: two-space indents, no final newline.
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            file: JsonFile::new(data_dir.join(FILE_NAME), Layout::PrettyNoFinalNewline, None),
        }
    }

    /// Reads the token and port.
    ///
    /// # Errors
    ///
    /// The file is there but could not be read; writes then wait for a load that works.
    pub fn load(&mut self) -> io::Result<GsiLoaded> {
        Ok(match self.file.load()? {
            JsonLoad::Missing => GsiLoaded::Read(GsiStored::default()),
            JsonLoad::Object(object) => GsiLoaded::Read(GsiStored {
                token: object
                    .get("token")
                    .and_then(Value::as_str)
                    .and_then(GsiToken::parse),
                port: object
                    .get("port")
                    .and_then(Value::as_u64)
                    .and_then(|port| u16::try_from(port).ok())
                    .filter(|&port| port != 0),
            }),
            JsonLoad::Broken { kept_as } => GsiLoaded::Broken { kept_as },
        })
    }

    /// Writes the token and port in use.
    ///
    /// # Errors
    ///
    /// Before a load has worked, or when the write fails.
    pub fn save(&self, token: &GsiToken, port: u16) -> Result<(), SaveError> {
        let mut object = Map::new();
        object.insert("token".into(), json!(token.expose()));
        object.insert("port".into(), json!(port));
        self.file.save(object)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::test_dir::TestDir;

    const TOKEN: &str = "0123456789abcdef0123456789abcdef";

    fn read(dir: &TestDir) -> GsiStored {
        match GsiStoreFile::new(dir.path()).load().unwrap() {
            GsiLoaded::Read(stored) => stored,
            other @ GsiLoaded::Broken { .. } => panic!("read, not {other:?}"),
        }
    }

    // spec: 05 §4.1
    #[test]
    fn keeps_the_token_and_port_across_runs() {
        let dir = TestDir::new();
        let mut file = GsiStoreFile::new(dir.path());
        file.load().unwrap();
        file.save(&GsiToken::parse(TOKEN).unwrap(), 47731).unwrap();

        assert_eq!(
            read(&dir),
            GsiStored {
                token: GsiToken::parse(TOKEN),
                port: Some(47731),
            }
        );
        let text = fs::read_to_string(dir.path().join(FILE_NAME)).unwrap();
        assert!(
            text.starts_with("{\n  \"") && !text.ends_with('\n'),
            "{text:?}"
        );
    }

    // spec: 05 §4.1
    #[test]
    fn reads_the_file_0_9_wrote() {
        let dir = TestDir::new();
        fs::write(
            dir.path().join(FILE_NAME),
            format!("{{\n  \"token\": \"{TOKEN}\",\n  \"port\": 47731\n}}"),
        )
        .unwrap();
        assert_eq!(read(&dir).port, Some(47731));
        assert_eq!(read(&dir).token, GsiToken::parse(TOKEN));
    }

    // spec: 05 §4.1, 05 S3
    #[test]
    fn a_value_that_is_not_valid_reads_as_absent() {
        for (token, port) in [
            (json!(TOKEN.to_uppercase()), json!(0)),
            (json!("short"), json!(-1)),
            (json!(42), json!(70_000)),
            (json!(null), json!("47731")),
            (json!(TOKEN), json!(47731.5)),
        ] {
            let dir = TestDir::new();
            fs::write(
                dir.path().join(FILE_NAME),
                json!({ "token": token, "port": port }).to_string(),
            )
            .unwrap();
            let stored = read(&dir);
            assert_eq!(stored.port, None, "{port}");
            if token != json!(TOKEN) {
                assert_eq!(stored.token, None, "{token}");
            }
        }
    }

    // spec: 05 §4.1
    #[test]
    fn no_file_reads_as_neither_token_nor_port() {
        let dir = TestDir::new();
        assert_eq!(read(&dir), GsiStored::default());
    }
}
