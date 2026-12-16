//! 1.0's settings file, `settings.json` in the data folder (07 §7).
//!
//! 0.9's file has the same name, in 0.9's own folder, and another format: 1.0 never reads
//! it, and brings nothing over from 0.9 (owner's decision of 2026-12-15; 07 P13). The name
//! was `settings-v1.json` until the owner dropped the suffix on 2026-11-08.
//!
//! - Credentials are sealed with DPAPI, `{"dpapi": "<base64>"}`; one that cannot be sealed
//!   is left out rather than written in the clear (07 S4, S6).
//! - Fields this version does not know are kept as they were, but for the ones 1.0 has
//!   given up (`RETIRED`): those are dropped as they are read, so the next save leaves
//!   them out.
//! - Reading and writing go through [`JsonFile`]: atomic writes, a broken file moved aside,
//!   and no write after a failed read (07 §12).
//! - The saved account, its account id and its friends list, sits in a file of its own,
//!   `friends.json` (owner's decision of 2026-12-15; 07 S11): settings can be reset or lost
//!   without losing the list, which a key cannot read again while it is private. The
//!   account and its lists, Steam's and the custom friends (02 CF-5), are written together,
//!   so they never belong to two accounts.

use std::io;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use casual_core::credential::Secret;
use casual_core::settings::{Language, Settings};
use casual_core::steam_id::SteamId64;
use serde_json::{Map, Value, json};

use crate::dpapi;
use crate::json_file::{JsonFile, JsonLoad, Layout, SaveError};

/// The file's name in the data folder.
pub const FILE_NAME: &str = "settings.json";

/// The friends file's name in the data folder (07 S11).
pub const FRIENDS_FILE_NAME: &str = "friends.json";

/// The files' format.
const VERSION: u64 = 1;

/// Fields earlier builds of 1.0 wrote that this one has given up: `fake_friend_ids`, the
/// fake friends, removed by the owner on 2026-11-08 (02 §15); `steam_id` and `friends_ids`,
/// which moved to [`FRIENDS_FILE_NAME`] on 2026-12-15.
const RETIRED: [&str; 3] = ["fake_friend_ids", "steam_id", "friends_ids"];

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

/// The settings file, and the friends file beside it.
#[derive(Debug)]
pub struct SettingsStore {
    file: JsonFile,
    /// Fields this version does not know, kept as they were.
    other: Map<String, Value>,
    friends: JsonFile,
    /// The saved account and its list, as the friends file held them at the load.
    account: Option<SavedAccount>,
    /// The friends file could not be read, and the log has said so this run.
    friends_unreadable_told: bool,
}

impl SettingsStore {
    /// The store in `data_dir`. Nothing is read until [`SettingsStore::load`].
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            file: JsonFile::new(data_dir.join(FILE_NAME), Layout::Pretty, None),
            other: Map::new(),
            friends: JsonFile::new(data_dir.join(FRIENDS_FILE_NAME), Layout::Pretty, None),
            account: None,
            friends_unreadable_told: false,
        }
    }

    /// Reads the settings.
    ///
    /// # Errors
    ///
    /// The file is there but could not be read, or a broken file could not be moved aside.
    /// The store then writes nothing until a later load works.
    pub fn load(&mut self) -> io::Result<Loaded> {
        self.account = self.load_friends();
        Ok(match self.file.load()? {
            JsonLoad::Missing => {
                self.other.clear();
                Loaded::Missing
            }
            JsonLoad::Object(fields) => {
                let (mut settings, problems) = self.read_fields(fields);
                self.put_account(&mut settings);
                Loaded::Read { settings, problems }
            }
            JsonLoad::Broken { kept_as } => {
                self.other.clear();
                Loaded::Broken { kept_as }
            }
        })
    }

    /// Puts the saved account and its list, as the friends file held them, into `settings`.
    /// They come from that file alone (07 S11), also when the settings file is missing or
    /// broken.
    pub fn put_account(&self, settings: &mut Settings) {
        if let Some(saved) = &self.account {
            settings.steam_id = Some(saved.owner);
            settings.friends_ids.clone_from(&saved.friends);
            settings.custom_friends_ids.clone_from(&saved.custom);
        }
    }

    /// The friends file's account and list, when it names an account. A file that cannot be
    /// read gives none and is not written over, as [`JsonFile`] keeps it; a broken one is
    /// kept aside.
    fn load_friends(&mut self) -> Option<SavedAccount> {
        match self.friends.load() {
            Ok(JsonLoad::Object(fields)) => {
                let owner = fields
                    .get("steam_id")
                    .and_then(Value::as_str)
                    .and_then(SteamId64::parse)?;
                Some(SavedAccount {
                    owner,
                    friends: ids_from_json(fields.get("friends_ids")),
                    custom: ids_from_json(fields.get("custom_friends_ids")),
                })
            }
            Ok(JsonLoad::Missing) => None,
            Ok(JsonLoad::Broken { .. }) => {
                log::warn!("friends: the file held no list and was kept aside");
                None
            }
            Err(error) => {
                log::warn!("friends could not be read: {}", error.kind());
                None
            }
        }
    }

    /// Writes `settings` whole, in place of the file, and names what was left out. The
    /// account and its friends list go to their own file.
    ///
    /// # Errors
    ///
    /// [`SaveError::NotLoaded`] before a load has worked, and [`SaveError::Io`] when the
    /// settings' write fails. The friends file's own failure goes to the log.
    pub fn save(&mut self, settings: &Settings) -> Result<Vec<Problem>, SaveError> {
        let mut problems = Vec::new();
        let mut fields = self.other.clone();
        fields.insert("version".into(), json!(VERSION));
        insert_sealed(&mut fields, "auth", settings.auth.as_ref(), &mut problems);
        insert_sealed(
            &mut fields,
            "fof_api_key",
            settings.fof_api_key.as_ref(),
            &mut problems,
        );
        if settings.maps_prime_only_off {
            fields.insert("maps_prime_only".into(), json!(false));
        }
        if !settings.lobby_maps.is_empty() {
            fields.insert("lobby_maps".into(), json!(settings.lobby_maps));
        }
        if settings.lobby_wait_elsewhere_off {
            fields.insert("lobby_wait_elsewhere".into(), json!(false));
        }
        if settings.lobby_pause_in_menu_off {
            fields.insert("lobby_pause_in_menu".into(), json!(false));
        }
        if let Some(language) = settings.language {
            fields.insert("language".into(), json!(language.code()));
        }
        if settings.tutorial_done {
            fields.insert("tutorial_done".into(), json!(true));
        }
        self.file.save(fields)?;
        self.save_friends(settings);
        Ok(problems)
    }

    /// The friends file: the version, the account and its list (07 S11). With no saved
    /// account nothing is written, so a list on disk is never lost to a save that knows none.
    /// A file that could not be read at the start is read again first, and is never written
    /// over unread; the log says so once a run.
    fn save_friends(&mut self, settings: &Settings) {
        let Some(owner) = settings.steam_id else {
            return;
        };
        let mut fields = Map::new();
        fields.insert("version".into(), json!(VERSION));
        fields.insert("steam_id".into(), json!(owner.to_string()));
        fields.insert("friends_ids".into(), ids_to_json(&settings.friends_ids));
        fields.insert(
            "custom_friends_ids".into(),
            ids_to_json(&settings.custom_friends_ids),
        );
        match self.friends.save(fields.clone()) {
            Err(SaveError::NotLoaded) => {
                if self.friends.load().is_ok() {
                    if let Err(error) = self.friends.save(fields) {
                        log::error!("friends.json could not be written: {error:?}");
                    }
                } else if !self.friends_unreadable_told {
                    self.friends_unreadable_told = true;
                    log::warn!("friends.json could not be read, so it is not written over");
                }
            }
            Err(error) => log::error!("friends.json could not be written: {error:?}"),
            Ok(()) => {}
        }
    }

    /// The settings in `fields`, and what was left out. Unknown fields are kept; retired
    /// ones go.
    fn read_fields(&mut self, mut fields: Map<String, Value>) -> (Settings, Vec<Problem>) {
        let mut problems = Vec::new();
        let settings = Settings {
            // The account and its list are the friends file's alone (07 S11): see `load`.
            steam_id: None,
            auth: open_sealed(fields.remove("auth"), "auth", &mut problems),
            friends_ids: Vec::new(),
            custom_friends_ids: Vec::new(),
            fof_api_key: open_sealed(fields.remove("fof_api_key"), "fof_api_key", &mut problems),
            // On unless turned off (owner, 2026-12-16): a `true` of before reads as on too.
            maps_prime_only_off: fields.remove("maps_prime_only") == Some(Value::Bool(false)),
            lobby_maps: fields
                .remove("lobby_maps")
                .as_ref()
                .and_then(Value::as_array)
                .map(|maps| {
                    maps.iter()
                        .filter_map(Value::as_str)
                        .filter(|map| !map.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            lobby_wait_elsewhere_off: fields.remove("lobby_wait_elsewhere")
                == Some(Value::Bool(false)),
            lobby_pause_in_menu_off: fields.remove("lobby_pause_in_menu")
                == Some(Value::Bool(false)),
            language: fields
                .remove("language")
                .as_ref()
                .and_then(Value::as_str)
                .and_then(Language::parse),
            tutorial_done: fields.remove("tutorial_done") == Some(Value::Bool(true)),
        };
        fields.remove("version");
        for retired in RETIRED {
            fields.remove(retired);
        }
        self.other = fields;
        (settings, problems)
    }
}

/// The settings at the start: 1.0's file, else none (07 S3). What could not be read or
/// opened goes to the log, by name only.
#[must_use]
pub fn load_at_start(data_dir: &Path) -> (Settings, SettingsStore) {
    let mut store = SettingsStore::new(data_dir);
    let mut settings = match store.load() {
        Ok(Loaded::Read { settings, problems }) => {
            for problem in problems {
                log::warn!("settings: {problem:?}");
            }
            settings
        }
        Ok(Loaded::Missing) => Settings::default(),
        Ok(Loaded::Broken { .. }) => {
            log::warn!("settings: the file held no settings and was kept aside");
            Settings::default()
        }
        Err(error) => {
            log::warn!("settings could not be read: {}", error.kind());
            Settings::default()
        }
    };
    // The saved account and its list come back with no settings file too (07 S11).
    store.put_account(&mut settings);
    (settings, store)
}

/// The friends file's account and its two lists (07 S11; 02 CF-5).
#[derive(Debug, Clone)]
struct SavedAccount {
    owner: SteamId64,
    friends: Vec<SteamId64>,
    custom: Vec<SteamId64>,
}

/// The valid account ids of a stored list, each once, in order. Anything else is dropped
/// (07 S11).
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
            custom_friends_ids: vec![id(4)],
            fof_api_key: Some(Secret::new(KEY)),
            maps_prime_only_off: true,
            lobby_maps: vec!["de_dust2".to_owned(), "de_mirage".to_owned()],
            lobby_wait_elsewhere_off: true,
            lobby_pause_in_menu_off: true,
            language: Some(Language::Ru),
            tutorial_done: true,
        }
    }

    fn loaded(dir: &TestDir) -> SettingsStore {
        let mut store = SettingsStore::new(dir.path());
        store.load().unwrap();
        store
    }

    fn read(dir: &TestDir) -> (Settings, Vec<Problem>) {
        match SettingsStore::new(dir.path()).load().unwrap() {
            Loaded::Read { settings, problems } => (settings, problems),
            other => panic!("settings, not {other:?}"),
        }
    }

    // spec: 07 S1, 07 S4, 07 S11, 09 LB-1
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
        assert_eq!(read(&dir), (settings, vec![]));
    }

    // spec: 07 S3, 07 §12
    #[test]
    fn a_start_reads_the_file_or_starts_empty_and_can_save_either_way() {
        let dir = TestDir::new();
        let (settings, mut store) = load_at_start(dir.path());
        assert_eq!(settings, Settings::default(), "no file yet");
        store.save(&full()).unwrap();
        assert!(dir.path().join("settings.json").exists());
        assert_eq!(load_at_start(dir.path()).0, full());
        fs::write(dir.path().join(FILE_NAME), "{ broken").unwrap();
        let (settings, mut store) = load_at_start(dir.path());
        assert_eq!(
            settings,
            Settings {
                steam_id: full().steam_id,
                friends_ids: full().friends_ids,
                custom_friends_ids: full().custom_friends_ids,
                ..Settings::default()
            },
            "a broken file: the account and its friends have their own file (S11)"
        );
        store.save(&full()).unwrap();
        assert_eq!(load_at_start(dir.path()).0, full());
    }

    // spec: 07 S3
    #[test]
    fn no_file_yet_reads_as_missing() {
        let dir = TestDir::new();
        assert_eq!(
            SettingsStore::new(dir.path()).load().unwrap(),
            Loaded::Missing
        );
    }

    // spec: 07 §12
    #[test]
    fn a_broken_file_is_reported_and_kept_aside() {
        let dir = TestDir::new();
        fs::write(dir.path().join(FILE_NAME), "{ broken").unwrap();
        let Loaded::Broken { kept_as } = SettingsStore::new(dir.path()).load().unwrap() else {
            panic!("broken");
        };
        assert_eq!(fs::read_to_string(kept_as).unwrap(), "{ broken");
    }

    // spec: 07 §12
    #[test]
    fn nothing_is_written_before_a_load() {
        let dir = TestDir::new();
        assert!(matches!(
            SettingsStore::new(dir.path()).save(&full()),
            Err(SaveError::NotLoaded)
        ));
        assert!(!dir.path().join(FILE_NAME).exists());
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
        assert_eq!((settings.auth, settings.fof_api_key), (None, None));
        assert_eq!(
            problems,
            vec![
                Problem::NotOpened("auth"),
                Problem::NotOpened("fof_api_key")
            ]
        );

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

        let (settings, _) = read(&dir);
        assert_eq!(settings.fof_api_key, Some(Secret::new(KEY)));
        loaded(&dir).save(&settings).unwrap();
        assert!(!fs::read_to_string(&path).unwrap().contains(KEY));
    }

    fn write_json(dir: &TestDir, name: &str, value: &Value) {
        fs::write(dir.path().join(name), value.to_string()).unwrap();
    }

    fn read_json(dir: &TestDir, name: &str) -> Value {
        serde_json::from_slice(&fs::read(dir.path().join(name)).unwrap()).unwrap()
    }

    // spec: 07 S11, 02 CF-5
    #[test]
    fn ids_that_are_not_steamid64s_are_dropped_and_each_is_kept_once() {
        let dir = TestDir::new();
        write_json(
            &dir,
            FRIENDS_FILE_NAME,
            &json!({
                "version": 1,
                "steam_id": id(1).to_string(),
                "friends_ids": [id(2).to_string(), "123", 76_561_198_000_000_003_u64, id(2).to_string()],
                "custom_friends_ids": [id(4).to_string(), "x", id(4).to_string(), id(5).to_string()],
            }),
        );
        let settings = load_at_start(dir.path()).0;
        assert_eq!(settings.steam_id, Some(id(1)));
        assert_eq!(settings.friends_ids, vec![id(2)]);
        assert_eq!(settings.custom_friends_ids, vec![id(4), id(5)]);
        write_json(
            &dir,
            FRIENDS_FILE_NAME,
            &json!({ "version": 1, "steam_id": "not an id", "friends_ids": [id(2).to_string()] }),
        );
        let settings = load_at_start(dir.path()).0;
        assert_eq!((settings.steam_id, settings.friends_ids), (None, vec![]));
    }

    // spec: 07 S11, 02 CF-5
    #[test]
    fn the_account_and_its_friends_have_a_file_of_their_own_that_outlives_the_settings() {
        let dir = TestDir::new();
        let (_, mut store) = load_at_start(dir.path());
        store.save(&full()).unwrap();
        let settings = read_json(&dir, FILE_NAME);
        assert!(settings.get("steam_id").is_none(), "{settings}");
        assert!(settings.get("friends_ids").is_none(), "{settings}");
        let friends = read_json(&dir, FRIENDS_FILE_NAME);
        assert_eq!(friends["steam_id"], json!(id(1).to_string()));
        assert_eq!(friends["friends_ids"], ids_to_json(&full().friends_ids));
        assert_eq!(
            friends["custom_friends_ids"],
            ids_to_json(&full().custom_friends_ids)
        );
        assert!(settings.get("custom_friends_ids").is_none(), "{settings}");
        assert_eq!(load_at_start(dir.path()).0, full());
        // The settings deleted: the account and its list come back without them.
        fs::remove_file(dir.path().join(FILE_NAME)).unwrap();
        let settings = load_at_start(dir.path()).0;
        assert_eq!(settings.steam_id, Some(id(1)));
        assert_eq!(settings.friends_ids, vec![id(2), id(3)]);
        assert_eq!(settings.auth, None, "the key went with the settings");
        // The settings broken: the same.
        fs::write(dir.path().join(FILE_NAME), "{ broken").unwrap();
        assert_eq!(load_at_start(dir.path()).0.friends_ids, vec![id(2), id(3)]);
    }

    // spec: 07 S11
    #[test]
    fn a_save_that_knows_no_account_leaves_the_friends_file_alone() {
        let dir = TestDir::new();
        let (_, mut store) = load_at_start(dir.path());
        store.save(&Settings::default()).unwrap();
        assert!(
            !dir.path().join(FRIENDS_FILE_NAME).exists(),
            "nothing to keep"
        );
        store.save(&full()).unwrap();
        let before = fs::read(dir.path().join(FRIENDS_FILE_NAME)).unwrap();
        // A run that read no account, its settings gone, saves its language: the list stays.
        fs::remove_file(dir.path().join(FRIENDS_FILE_NAME)).unwrap();
        let (_, mut store) = load_at_start(dir.path());
        fs::write(dir.path().join(FRIENDS_FILE_NAME), &before).unwrap();
        store
            .save(&Settings {
                language: Some(Language::En),
                ..Settings::default()
            })
            .unwrap();
        assert_eq!(
            fs::read(dir.path().join(FRIENDS_FILE_NAME)).unwrap(),
            before
        );
    }

    // spec: 07 S11, 07 §12
    #[test]
    fn a_friends_file_that_cannot_be_read_is_not_written_over_and_the_settings_still_are() {
        let dir = TestDir::new();
        // A folder where the file should be: it cannot be read, nor written over.
        fs::create_dir(dir.path().join(FRIENDS_FILE_NAME)).unwrap();
        let (settings, mut store) = load_at_start(dir.path());
        assert_eq!(settings.steam_id, None);
        store.save(&full()).unwrap();
        assert!(dir.path().join(FRIENDS_FILE_NAME).is_dir());
        assert_eq!(read_json(&dir, FILE_NAME)["language"], json!("ru"));
        // Readable again within the run: the next save writes it.
        fs::remove_dir(dir.path().join(FRIENDS_FILE_NAME)).unwrap();
        store.save(&full()).unwrap();
        assert_eq!(load_at_start(dir.path()).0, full());
    }

    // spec: 02 §15, 07 S11
    #[test]
    fn the_fake_friends_and_the_friends_an_earlier_build_wrote_are_left_out_of_the_next_save() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        fs::write(
            &path,
            json!({
                "version": 1,
                "friends_ids": [id(2).to_string()],
                "fake_friend_ids": [id(4).to_string()],
            })
            .to_string(),
        )
        .unwrap();

        let mut store = SettingsStore::new(dir.path());
        let Loaded::Read { settings, .. } = store.load().unwrap() else {
            panic!("settings");
        };
        assert!(
            settings.friends_ids.is_empty(),
            "a list in the settings file is not read: the friends file holds it"
        );
        store.save(&settings).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(saved.get("fake_friend_ids").is_none(), "{saved}");
        assert!(saved.get("friends_ids").is_none(), "{saved}");
    }

    // spec: 02 AP-8, 04 §8.4, 09 LB-1
    #[test]
    fn prime_only_and_pause_in_the_menu_read_as_on_unless_saved_off() {
        let read = |file: Value| {
            let dir = TestDir::new();
            fs::write(dir.path().join(FILE_NAME), file.to_string()).unwrap();
            let Loaded::Read { settings, .. } = SettingsStore::new(dir.path()).load().unwrap()
            else {
                panic!("settings");
            };
            (
                settings.maps_prime_only_off,
                settings.lobby_pause_in_menu_off,
            )
        };
        // A file of before: nothing for an off box, `true` for an on one; both read as on.
        assert_eq!(read(json!({ "version": 1 })), (false, false));
        assert_eq!(
            read(json!({ "version": 1, "maps_prime_only": true, "lobby_pause_in_menu": true })),
            (false, false)
        );
        assert_eq!(
            read(json!({ "version": 1, "maps_prime_only": false, "lobby_pause_in_menu": false })),
            (true, true)
        );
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
    fn prime_only_and_pause_in_the_menu_on_and_an_unknown_account_are_left_out_of_the_file() {
        let dir = TestDir::new();
        let path = dir.path().join(FILE_NAME);
        loaded(&dir).save(&Settings::default()).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(saved.get("maps_prime_only").is_none());
        assert!(saved.get("lobby_pause_in_menu").is_none());
        assert!(saved.get("steam_id").is_none());
    }
}
