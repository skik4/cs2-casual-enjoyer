//! 1.0's settings file, `settings-v1.json` in the data folder (07 §7).
//!
//! 1.0 keeps a file of its own and reads 0.9's `settings.json` only to bring it over, so
//! going back to 0.9 keeps working (`docs/migration.md`, decided 2026-11-07).
//!
//! - Credentials are sealed with DPAPI, `{"dpapi": "<base64>"}`; one that cannot be sealed
//!   is left out rather than written in the clear (07 S4, S6).
//! - Every write is atomic, and fields this version does not know are kept as they were.
//! - A file that is no settings is moved aside, never written over. A file that cannot be
//!   read at all, locked by another program say, blocks every write until a load works:
//!   0.9.7 lost every setting on either (07 §12).

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use casual_core::credential::Secret;
use casual_core::settings::{Language, Settings};
use casual_core::steam_id::SteamId64;
use serde_json::{Map, Value, json};

use crate::{atomic_file, dpapi};

/// The file's name in the data folder.
pub const FILE_NAME: &str = "settings-v1.json";

/// The file's format.
const VERSION: u64 = 1;

/// What a load found.
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded {
    /// No settings file yet.
    Missing,
    /// The settings; whatever could not be read is left out and named in `problems`.
    Read {
        /// The settings read.
        settings: Settings,
        /// What was left out.
        problems: Vec<Problem>,
    },
    /// The file held no settings. It now sits at `kept_as`, untouched, and the settings
    /// start empty.
    Broken {
        /// Where the file was moved.
        kept_as: PathBuf,
    },
}

/// A credential left out, named by its field alone: its value never shows (07 S7, S8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// It could not be opened: most likely a file from another Windows user or PC. The app
    /// asks for it again (07 S7).
    NotOpened(&'static str),
    /// It could not be sealed, so it was left out of the file rather than written in the
    /// clear.
    NotSealed(&'static str),
}

/// Why nothing was written.
#[derive(Debug)]
pub enum SaveError {
    /// No load has worked yet. A write now could replace settings that were only out of
    /// reach for a moment (07 §12).
    NotLoaded,
    /// The write failed; the file is as it was.
    Io(io::Error),
}

/// The settings file.
#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
    loaded: bool,
    /// Fields this version does not know, kept as they were.
    other: Map<String, Value>,
}

impl SettingsStore {
    /// The store in `data_dir`. Nothing is read until [`SettingsStore::load`].
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            path: data_dir.join(FILE_NAME),
            loaded: false,
            other: Map::new(),
        }
    }

    /// Reads the settings.
    ///
    /// # Errors
    ///
    /// The file is there but could not be read, or a broken file could not be moved aside.
    /// The store then writes nothing until a later load works.
    pub fn load(&mut self) -> io::Result<Loaded> {
        let Some(bytes) = atomic_file::read(&self.path)? else {
            self.other.clear();
            self.loaded = true;
            return Ok(Loaded::Missing);
        };
        if let Ok(Value::Object(fields)) = serde_json::from_slice(&bytes) {
            let (settings, problems) = self.read_fields(fields);
            self.loaded = true;
            return Ok(Loaded::Read { settings, problems });
        }
        let kept_as = self.move_aside()?;
        self.other.clear();
        self.loaded = true;
        Ok(Loaded::Broken { kept_as })
    }

    /// Writes `settings` whole, in place of the file.
    ///
    /// # Errors
    ///
    /// [`SaveError::NotLoaded`] before a load has worked, and [`SaveError::Io`] when the
    /// write fails.
    pub fn save(&mut self, settings: &Settings) -> Result<Vec<Problem>, SaveError> {
        if !self.loaded {
            return Err(SaveError::NotLoaded);
        }
        let mut problems = Vec::new();
        let mut fields = self.other.clone();
        fields.insert("version".into(), json!(VERSION));
        if let Some(id) = settings.steam_id {
            fields.insert("steam_id".into(), json!(id.to_string()));
        }
        insert_sealed(&mut fields, "auth", settings.auth.as_ref(), &mut problems);
        fields.insert("friends_ids".into(), ids_to_json(&settings.friends_ids));
        fields.insert(
            "fake_friend_ids".into(),
            ids_to_json(&settings.fake_friend_ids),
        );
        insert_sealed(
            &mut fields,
            "fof_api_key",
            settings.fof_api_key.as_ref(),
            &mut problems,
        );
        if settings.maps_prime_only {
            fields.insert("maps_prime_only".into(), json!(true));
        }
        if let Some(language) = settings.language {
            fields.insert("language".into(), json!(language.code()));
        }
        let mut text = serde_json::to_vec_pretty(&Value::Object(fields))
            .map_err(|error| SaveError::Io(io::Error::other(error)))?;
        text.push(b'\n');
        atomic_file::write(&self.path, &text).map_err(SaveError::Io)?;
        Ok(problems)
    }

    /// The settings in `fields`, and what was left out. Unknown fields are kept.
    fn read_fields(&mut self, mut fields: Map<String, Value>) -> (Settings, Vec<Problem>) {
        let mut problems = Vec::new();
        let settings = Settings {
            steam_id: fields
                .remove("steam_id")
                .as_ref()
                .and_then(Value::as_str)
                .and_then(SteamId64::parse),
            auth: open_sealed(fields.remove("auth"), "auth", &mut problems),
            friends_ids: ids_from_json(fields.remove("friends_ids").as_ref()),
            fake_friend_ids: ids_from_json(fields.remove("fake_friend_ids").as_ref()),
            fof_api_key: open_sealed(fields.remove("fof_api_key"), "fof_api_key", &mut problems),
            maps_prime_only: fields.remove("maps_prime_only") == Some(Value::Bool(true)),
            language: fields
                .remove("language")
                .as_ref()
                .and_then(Value::as_str)
                .and_then(Language::parse),
        };
        fields.remove("version");
        self.other = fields;
        (settings, problems)
    }

    /// Moves a file that holds no settings aside, under a name of its own.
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

/// The valid account ids of a stored list, each once, in order. Anything else is dropped
/// (02 FF-3).
fn ids_from_json(value: Option<&Value>) -> Vec<SteamId64> {
    let mut ids: Vec<SteamId64> = Vec::new();
    for id in value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(SteamId64::parse)
    {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

fn ids_to_json(ids: &[SteamId64]) -> Value {
    Value::Array(ids.iter().map(|id| json!(id.to_string())).collect())
}

/// A stored credential, opened. A plain string, written by hand, is taken as it is and
/// sealed by the next save.
fn open_sealed(
    value: Option<Value>,
    field: &'static str,
    problems: &mut Vec<Problem>,
) -> Option<Secret> {
    match value? {
        Value::String(plain) => Some(Secret::new(plain)),
        Value::Object(sealed) => {
            let opened = sealed
                .get("dpapi")
                .and_then(Value::as_str)
                .and_then(|text| BASE64.decode(text).ok())
                .and_then(|bytes| dpapi::open(&bytes).ok())
                .and_then(|bytes| String::from_utf8(bytes).ok());
            if opened.is_none() {
                problems.push(Problem::NotOpened(field));
            }
            opened.map(Secret::new)
        }
        _ => {
            problems.push(Problem::NotOpened(field));
            None
        }
    }
}

fn insert_sealed(
    fields: &mut Map<String, Value>,
    field: &'static str,
    secret: Option<&Secret>,
    problems: &mut Vec<Problem>,
) {
    let Some(secret) = secret else { return };
    match dpapi::seal(secret.expose().as_bytes()) {
        Ok(sealed) => {
            fields.insert(field.into(), json!({ "dpapi": BASE64.encode(sealed) }));
        }
        Err(_) => problems.push(Problem::NotSealed(field)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;
    use crate::test_dir::TestDir;

    const KEY: &str = "ABCDEF0123456789ABCDEF0123456789";

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&format!("765611980000{n:05}")).unwrap()
    }

    fn full() -> Settings {
        Settings {
            steam_id: Some(id(1)),
            auth: Some(Secret::new("header.payload.signature")),
            friends_ids: vec![id(2), id(3)],
            fake_friend_ids: vec![id(4)],
            fof_api_key: Some(Secret::new(KEY)),
            maps_prime_only: true,
            language: Some(Language::Ru),
        }
    }

    fn loaded(dir: &TestDir) -> SettingsStore {
        let mut store = SettingsStore::new(dir.path());
        store.load().unwrap();
        store
    }

    // spec: 07 S1, 07 S4, 07 S11
    #[test]
    fn come_back_as_they_went_in_and_no_credential_is_on_disk_in_the_clear() {
        let dir = TestDir::new();
        let settings = full();
        assert_eq!(loaded(&dir).save(&settings).unwrap(), vec![]);

        let text = fs::read_to_string(dir.path().join(FILE_NAME)).unwrap();
        assert!(
            !text.contains(KEY) && !text.contains("header.payload"),
            "{text}"
        );
        assert!(text.contains(r#""version": 1"#), "{text}");

        let Loaded::Read {
            settings: read,
            problems,
        } = loaded_again(&dir)
        else {
            panic!("settings");
        };
        assert_eq!(read, settings);
        assert_eq!(problems, vec![]);
    }

    fn loaded_again(dir: &TestDir) -> Loaded {
        SettingsStore::new(dir.path()).load().unwrap()
    }

    // spec: 07 S3
    #[test]
    fn no_file_yet_reads_as_missing_and_creates_none() {
        let dir = TestDir::new();
        assert_eq!(
            SettingsStore::new(dir.path()).load().unwrap(),
            Loaded::Missing
        );
        assert!(!dir.path().join(FILE_NAME).exists());
    }

    // spec: 07 S3, 07 §12
    #[test]
    fn a_file_that_holds_no_settings_is_moved_aside_never_written_over() {
        for broken in [&b"{ not json"[..], b"[1, 2]", b"\"text\"", b""] {
            let dir = TestDir::new();
            let path = dir.path().join(FILE_NAME);
            fs::write(&path, broken).unwrap();

            let mut store = SettingsStore::new(dir.path());
            let Loaded::Broken { kept_as } = store.load().unwrap() else {
                panic!("broken: {broken:?}");
            };
            assert_eq!(fs::read(&kept_as).unwrap(), broken);
            assert!(!path.exists());

            store.save(&full()).unwrap();
            assert!(matches!(loaded_again(&dir), Loaded::Read { .. }));
        }
    }

    // spec: 07 §12
    #[test]
    fn a_file_that_cannot_be_read_blocks_every_write_until_a_load_works() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        loaded(&dir).save(&full()).unwrap();
        let before = fs::read(&path).unwrap();

        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let mut store = SettingsStore::new(dir.path());
        assert!(store.load().is_err());
        assert!(matches!(
            store.save(&Settings::default()),
            Err(SaveError::NotLoaded)
        ));
        drop(lock);

        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(matches!(store.load().unwrap(), Loaded::Read { .. }));
    }

    // spec: 07 S7
    #[test]
    fn a_credential_that_cannot_be_opened_reads_as_absent_and_goes_at_the_next_save() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        fs::write(
            &path,
            json!({
                "version": 1,
                "steam_id": id(1).to_string(),
                "auth": { "dpapi": BASE64.encode(b"sealed for another user") },
                "fof_api_key": { "dpapi": "not base64 at all" },
            })
            .to_string(),
        )
        .unwrap();

        let mut store = SettingsStore::new(dir.path());
        let Loaded::Read { settings, problems } = store.load().unwrap() else {
            panic!("settings");
        };
        assert_eq!(settings.steam_id, Some(id(1)));
        assert_eq!((settings.auth, settings.fof_api_key), (None, None));
        assert_eq!(
            problems,
            vec![
                Problem::NotOpened("auth"),
                Problem::NotOpened("fof_api_key")
            ]
        );
        assert!(format!("{problems:?}").contains("auth"));

        store.save(&Settings::default()).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("dpapi"), "{text}");
    }

    // spec: 07 S4
    #[test]
    fn a_plain_credential_written_by_hand_reads_and_is_sealed_by_the_next_save() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        fs::write(
            &path,
            json!({ "version": 1, "fof_api_key": KEY }).to_string(),
        )
        .unwrap();

        let mut store = SettingsStore::new(dir.path());
        let Loaded::Read { settings, .. } = store.load().unwrap() else {
            panic!("settings");
        };
        assert_eq!(settings.fof_api_key, Some(Secret::new(KEY)));
        store.save(&settings).unwrap();
        assert!(!fs::read_to_string(&path).unwrap().contains(KEY));
    }

    // spec: 02 FF-3
    #[test]
    fn ids_that_are_not_steamid64s_are_dropped_and_each_is_kept_once() {
        let dir = TestDir::new();
        fs::write(
            dir.path().join(FILE_NAME),
            json!({
                "version": 1,
                "steam_id": "not an id",
                "friends_ids": [id(2).to_string(), "123", 76_561_198_000_000_003_u64, id(2).to_string()],
                "fake_friend_ids": "not a list",
            })
            .to_string(),
        )
        .unwrap();

        let Loaded::Read { settings, .. } = loaded_again(&dir) else {
            panic!("settings");
        };
        assert_eq!(settings.steam_id, None);
        assert_eq!(settings.friends_ids, vec![id(2)]);
        assert_eq!(settings.fake_friend_ids, vec![]);
    }

    #[test]
    fn fields_this_version_does_not_know_are_kept() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        fs::write(
            &path,
            json!({ "version": 1, "added_later": { "a": [1, 2] }, "language": "ru" }).to_string(),
        )
        .unwrap();

        let mut store = SettingsStore::new(dir.path());
        let Loaded::Read { mut settings, .. } = store.load().unwrap() else {
            panic!("settings");
        };
        settings.language = Some(Language::En);
        store.save(&settings).unwrap();

        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["added_later"], json!({ "a": [1, 2] }));
        assert_eq!(saved["language"], json!("en"));
    }

    // spec: 04 §8.4, 07 S11
    #[test]
    fn prime_only_is_stored_only_when_on() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        let mut store = loaded(&dir);
        store.save(&Settings::default()).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(saved.get("maps_prime_only").is_none());
        assert!(saved.get("steam_id").is_none());
    }
}
