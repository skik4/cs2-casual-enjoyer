//! 0.9's settings, read once on 1.0's first start to bring them over to 1.0's own file
//! (docs/migration.md; plan, step 8). 0.9's file is only read, so going back to 0.9 keeps
//! working.
//!
//! 0.9 sealed its credentials with Electron's safeStorage: on Windows a value is `v10`, a
//! 12-byte nonce, then AES-256-GCM ciphertext and tag, under a key that `Local State` keeps
//! sealed by DPAPI behind the prefix `DPAPI`. Checked on the owner's file on 2026-11-08,
//! read-only: the token has that layout, and `Local State` that prefix.

use std::cell::OnceCell;
use std::io;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use casual_core::credential::Secret;
use casual_core::settings::{Language, Settings};
use casual_core::steam_id::SteamId64;
use serde_json::{Map, Value};

use crate::dpapi;
use crate::settings_store::{Loaded, Problem, SettingsStore};
use crate::win::aes_gcm::{self, NONCE_LEN};

/// 0.9's settings file, in the same data folder.
pub const FILE_NAME: &str = "settings.json";

/// Electron's file that holds safeStorage's key.
pub const LOCAL_STATE: &str = "Local State";

/// What came over, and which credentials could not be opened.
#[derive(Debug, PartialEq, Eq)]
pub struct Imported {
    /// The settings, in 1.0's model.
    pub settings: Settings,
    /// The credentials left out, by field.
    pub problems: Vec<Problem>,
}

/// Reads 0.9's settings; none when there are none, or the file holds no settings.
///
/// - `steam_id`, `friends_ids`, `maps_prime_only` and `language` come over as they are,
///   junk entries left out.
/// - `auth` and `fof_api_key` are opened the way 0.9 sealed them; a plain string is an older,
///   unsealed value. One that cannot be opened is left out, named in the problems.
/// - `fake_friend_ids` and the older `virtual_friend_ids` stay behind: 1.0 has no fake
///   friends (owner's decisions of 2026-11-08, docs/migration.md).
/// - The tutorial counts as done: 0.9 showed it on its own first start (07 T2).
///
/// # Errors
///
/// When the file is there but cannot be read.
pub fn import(data_dir: &Path) -> io::Result<Option<Imported>> {
    let text = match std::fs::read_to_string(data_dir.join(FILE_NAME)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(&text) else {
        return Ok(None);
    };
    let key = OnceCell::new();
    let mut problems = Vec::new();
    let mut credential = |name: &'static str| {
        let value = fields.get(name)?;
        let opened = match value {
            Value::String(plain) => Some(plain.clone()),
            Value::Object(sealed) => sealed
                .get("encrypted")
                .and_then(Value::as_str)
                .and_then(|sealed| open_value(sealed, data_dir, &key)),
            _ => None,
        };
        if opened.is_none() {
            problems.push(Problem::NotOpened(name));
        }
        opened.filter(|text| !text.is_empty()).map(Secret::new)
    };
    let auth = credential("auth");
    let fof_api_key = credential("fof_api_key");
    let settings = Settings {
        steam_id: fields
            .get("steam_id")
            .and_then(Value::as_str)
            .and_then(SteamId64::parse),
        auth,
        friends_ids: ids(&fields, "friends_ids"),
        fof_api_key,
        maps_prime_only: fields.get("maps_prime_only") == Some(&Value::Bool(true)),
        language: fields
            .get("language")
            .and_then(Value::as_str)
            .and_then(Language::parse),
        tutorial_done: true,
    };
    Ok(Some(Imported { settings, problems }))
}

/// The settings at 1.0's start (docs/migration.md, "What 1.0 must do", step 2): 1.0's own
/// file; on the first start, when there is none, 0.9's settings brought over once and
/// written in 1.0's file; else none. What could not be read or opened goes to the log, by
/// name only.
#[must_use]
pub fn load_or_bring_over(data_dir: &Path) -> (Settings, SettingsStore) {
    let mut store = SettingsStore::new(data_dir);
    let settings = match store.load() {
        Ok(Loaded::Read { settings, problems }) => {
            for problem in problems {
                log::warn!("settings: {problem:?}");
            }
            settings
        }
        Ok(Loaded::Missing) => match import(data_dir) {
            Ok(Some(imported)) => {
                for problem in &imported.problems {
                    log::warn!("0.9's settings: {problem:?}");
                }
                match store.save(&imported.settings) {
                    Ok(_) => log::info!("0.9's settings came over"),
                    Err(error) => log::error!("0.9's settings could not be written: {error:?}"),
                }
                imported.settings
            }
            Ok(None) => Settings::default(),
            Err(error) => {
                log::warn!("0.9's settings could not be read: {}", error.kind());
                Settings::default()
            }
        },
        Ok(Loaded::Broken { .. }) => {
            log::warn!("settings: the file held no settings and was kept aside");
            Settings::default()
        }
        Err(error) => {
            log::warn!("settings could not be read: {}", error.kind());
            Settings::default()
        }
    };
    (settings, store)
}

/// The valid account ids of a list, each once, in order.
fn ids(fields: &Map<String, Value>, name: &str) -> Vec<SteamId64> {
    let mut ids: Vec<SteamId64> = Vec::new();
    for id in fields
        .get(name)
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

/// Opens one sealed value, reading safeStorage's key the first time it is needed.
fn open_value(sealed: &str, data_dir: &Path, key: &OnceCell<Option<[u8; 32]>>) -> Option<String> {
    let key = (*key.get_or_init(|| storage_key(data_dir)))?;
    let bytes = BASE64.decode(sealed).ok()?;
    let rest = bytes.strip_prefix(b"v10")?;
    let (nonce, sealed) = rest.split_at_checked(NONCE_LEN)?;
    let nonce: [u8; NONCE_LEN] = nonce.try_into().ok()?;
    let plain = aes_gcm::decrypt(&key, &nonce, sealed).ok()?;
    String::from_utf8(plain).ok()
}

/// safeStorage's key: `os_crypt.encrypted_key` of `Local State`, sealed by DPAPI with no
/// entropy after the prefix `DPAPI`.
fn storage_key(data_dir: &Path) -> Option<[u8; 32]> {
    let text = std::fs::read_to_string(data_dir.join(LOCAL_STATE)).ok()?;
    let state: Value = serde_json::from_str(&text).ok()?;
    let sealed = BASE64
        .decode(state.get("os_crypt")?.get("encrypted_key")?.as_str()?)
        .ok()?;
    let opened = dpapi::open_without_entropy(sealed.strip_prefix(b"DPAPI")?).ok()?;
    opened.try_into().ok()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_dir::TestDir;

    const KEY: [u8; 32] = [42; 32];
    const API_KEY: &str = "ABCDEF0123456789ABCDEF0123456789";

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    /// A value as 0.9's safeStorage writes it under `key`.
    fn sealed(key: &[u8; 32], plain: &str) -> Value {
        let nonce = [9; NONCE_LEN];
        let mut bytes = b"v10".to_vec();
        bytes.extend(nonce);
        bytes.extend(aes_gcm::encrypt(key, &nonce, plain.as_bytes()).unwrap());
        json!({ "encrypted": BASE64.encode(bytes) })
    }

    /// A data folder as 0.9 leaves it, its key sealed for this Windows user.
    fn folder(settings: &Value) -> TestDir {
        let dir = TestDir::new();
        let mut wrapped = b"DPAPI".to_vec();
        wrapped.extend(dpapi::seal_without_entropy(&KEY).unwrap());
        std::fs::write(
            dir.path().join(LOCAL_STATE),
            json!({ "os_crypt": { "audit_enabled": true, "encrypted_key": BASE64.encode(wrapped) } })
                .to_string(),
        )
        .unwrap();
        std::fs::write(dir.path().join(FILE_NAME), settings.to_string()).unwrap();
        dir
    }

    // spec: 07 S4, 07 S11, 02 §7
    #[test]
    fn brings_over_what_0_9_kept_with_its_credentials_opened() {
        let dir = folder(&json!({
            "steam_id": id(1).to_string(),
            "auth": sealed(&KEY, "header.payload.signature"),
            "fof_api_key": API_KEY,
            "friends_ids": [id(2).to_string(), "junk", id(3).to_string(), id(2).to_string()],
            "fake_friend_ids": [id(4).to_string()],
            "virtual_friend_ids": [id(5).to_string()],
            "maps_prime_only": true,
            "language": "ru",
        }));
        let imported = import(dir.path()).unwrap().unwrap();
        assert_eq!(imported.problems, vec![]);
        let settings = imported.settings;
        assert_eq!(settings.steam_id, Some(id(1)));
        assert_eq!(
            settings.auth.as_ref().map(Secret::expose),
            Some("header.payload.signature")
        );
        assert_eq!(
            settings.fof_api_key.as_ref().map(Secret::expose),
            Some(API_KEY),
            "an older, unsealed value"
        );
        assert_eq!(settings.friends_ids, vec![id(2), id(3)]);
        assert!(settings.maps_prime_only && settings.tutorial_done);
        assert_eq!(settings.language, Some(Language::Ru));
        assert!(
            dir.path().join(FILE_NAME).exists(),
            "0.9's file is only read"
        );
    }

    // spec: 07 S7
    #[test]
    fn a_credential_that_cannot_be_opened_is_left_out_and_named() {
        let dir = folder(&json!({
            "steam_id": id(1).to_string(),
            "auth": sealed(&[1; 32], "sealed under another key"),
            "fof_api_key": { "encrypted": "not base64 at all" },
        }));
        let imported = import(dir.path()).unwrap().unwrap();
        assert_eq!(imported.settings.auth, None);
        assert_eq!(imported.settings.fof_api_key, None);
        assert_eq!(imported.settings.steam_id, Some(id(1)));
        assert_eq!(
            imported.problems,
            vec![
                Problem::NotOpened("auth"),
                Problem::NotOpened("fof_api_key")
            ]
        );
    }

    // spec: 07 S1, 02 §7, 02 §15
    #[test]
    fn the_first_start_brings_0_9s_settings_over_once_and_later_starts_read_1_0s_file() {
        let dir = folder(&json!({
            "steam_id": id(1).to_string(),
            "auth": sealed(&KEY, "header.payload.signature"),
            "friends_ids": [id(2).to_string()],
            "fake_friend_ids": [id(4).to_string()],
            "virtual_friend_ids": [id(5).to_string()],
        }));
        let (first, _) = load_or_bring_over(dir.path());
        assert_eq!(first.steam_id, Some(id(1)));
        let written =
            std::fs::read_to_string(dir.path().join(crate::settings_store::FILE_NAME)).unwrap();
        let (fake, virtual_) = (id(4).to_string(), id(5).to_string());
        for absent in ["fake_friend_ids", "virtual_friend_ids", &fake, &virtual_] {
            assert!(!written.contains(absent), "{absent} came over: {written}");
        }
        std::fs::write(
            dir.path().join(FILE_NAME),
            json!({ "steam_id": id(9).to_string() }).to_string(),
        )
        .unwrap();
        let (second, _) = load_or_bring_over(dir.path());
        assert_eq!(second.steam_id, Some(id(1)), "0.9's file is not read again");
        assert_eq!(
            second.auth.as_ref().map(Secret::expose),
            Some("header.payload.signature")
        );
    }

    #[test]
    fn no_file_or_no_settings_in_it_brings_nothing() {
        let dir = TestDir::new();
        assert_eq!(import(dir.path()).unwrap(), None);
        std::fs::write(dir.path().join(FILE_NAME), "[1, 2]").unwrap();
        assert_eq!(import(dir.path()).unwrap(), None);
    }
}
