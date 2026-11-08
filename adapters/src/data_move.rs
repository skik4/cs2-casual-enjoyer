//! Bringing 0.9's folder, `%APPDATA%\cs2-casual-enjoyer`, over to 1.0's data folder
//! (owner's decision of 2026-11-08; 07 P13; docs/migration.md). It runs at the start of
//! every normal run, before anything opens a file in the data folder:
//!
//! - the files 1.0 uses move over: `gsi.json`, the pool, the journal and the app's log. A
//!   file 1.0 already has in its own folder stays as it is;
//! - the GSI token and port move with `gsi.json`, so the cfg in CS2's folder keeps its text
//!   and a running CS2 keeps posting;
//! - when 1.0 has no settings yet, 0.9's are brought over, credentials opened
//!   ([`crate::legacy_settings`]);
//! - then the old folder goes, with what 0.9 alone used: its own settings and Electron's
//!   files. Going back to 0.9 then starts from nothing, as the owner accepted.
//!
//! The old folder goes only when every file moved, and 0.9's settings, when 1.0 needed them,
//! came over with every credential. Otherwise it stays, the next start tries again, and
//! 1.0 works from what did move.

use std::io;
use std::path::Path;

use crate::legacy_settings;
use crate::settings_store::{self, Problem, SettingsStore};
use crate::{app_log, gsi_store, journal_file, map_store_file};

/// The files 1.0 uses, as 0.9's folder may hold them. Not the settings: 0.9's
/// `settings.json` has the name of 1.0's but another format, so it is brought over below,
/// never moved.
const FILES: [&str; 6] = [
    gsi_store::FILE_NAME,
    map_store_file::FILE_NAME,
    journal_file::FILE_NAME,
    "join-journal.log.old",
    app_log::FILE_NAME,
    app_log::OLD_FILE_NAME,
];

/// What a start found and did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No old folder.
    Nothing,
    /// The old folder came over and is gone.
    Done {
        /// The files moved.
        moved: Vec<&'static str>,
        /// Whether 0.9's settings came over into 1.0's file.
        settings: bool,
    },
    /// The old folder stays, for the next start.
    Kept {
        /// The files moved before it stopped.
        moved: Vec<&'static str>,
        /// Why it stays.
        reason: Kept,
    },
}

/// Why the old folder stays.
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    /// A file could not be moved.
    NotMoved(&'static str, io::ErrorKind),
    /// 0.9's settings could not be read.
    SettingsUnread(io::ErrorKind),
    /// 1.0's settings file could not be written.
    SettingsUnwritten,
    /// A credential could not be opened or sealed, so only the old folder still has it.
    CredentialsLeft(Vec<Problem>),
    /// The folder could not be removed.
    NotRemoved(io::ErrorKind),
}

/// Brings `legacy` over into `app`, the data folder, and removes it.
#[must_use]
pub fn bring_over(legacy: &Path, app: &Path) -> Outcome {
    if !legacy.is_dir() {
        return Outcome::Nothing;
    }
    let mut moved = Vec::new();
    for name in FILES {
        let (from, to) = (legacy.join(name), app.join(name));
        if !from.is_file() || to.exists() {
            continue;
        }
        if let Err(error) = move_file(&from, &to) {
            return Outcome::Kept {
                moved,
                reason: Kept::NotMoved(name, error.kind()),
            };
        }
        moved.push(name);
    }

    let mut settings = false;
    if !app.join(settings_store::FILE_NAME).exists() {
        match legacy_settings::import(legacy) {
            Ok(None) => {}
            Ok(Some(imported)) => {
                // The store writes only after a load, which here finds no file
                let mut store = SettingsStore::new(app);
                let saved = match store.load() {
                    Ok(_) => store.save(&imported.settings),
                    Err(_) => {
                        return Outcome::Kept {
                            moved,
                            reason: Kept::SettingsUnwritten,
                        };
                    }
                };
                let mut problems = imported.problems;
                match saved {
                    Ok(unsealed) => problems.extend(unsealed),
                    Err(_) => {
                        return Outcome::Kept {
                            moved,
                            reason: Kept::SettingsUnwritten,
                        };
                    }
                }
                settings = true;
                if !problems.is_empty() {
                    return Outcome::Kept {
                        moved,
                        reason: Kept::CredentialsLeft(problems),
                    };
                }
            }
            Err(error) => {
                return Outcome::Kept {
                    moved,
                    reason: Kept::SettingsUnread(error.kind()),
                };
            }
        }
    }

    match std::fs::remove_dir_all(legacy) {
        Ok(()) => Outcome::Done { moved, settings },
        Err(error) => Outcome::Kept {
            moved,
            reason: Kept::NotRemoved(error.kind()),
        },
    }
}

/// Moves a file; across volumes, by a copy and a removal.
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    std::fs::remove_file(from)
}

/// Writes what happened to the app's log: names and error kinds only.
pub fn log(outcome: &Outcome) {
    match outcome {
        Outcome::Nothing => {}
        Outcome::Done { moved, settings } => {
            log::info!(
                "0.9's folder came over and is gone: moved {moved:?}, 0.9's settings brought over: {settings}"
            );
        }
        Outcome::Kept { moved, reason } => {
            log::warn!("0.9's folder stays for the next start: moved {moved:?}, then {reason:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD as BASE64;
    use casual_core::credential::Secret;
    use casual_core::settings::{Language, Settings};
    use serde_json::json;

    use super::*;
    use crate::dpapi;
    use crate::settings_store::Loaded;
    use crate::test_dir::TestDir;

    const API_KEY: &str = "ABCDEF0123456789ABCDEF0123456789";
    const FAKE: &str = "76561198000000004";
    const VIRTUAL: &str = "76561198000000005";

    /// A data folder as 0.9 leaves it, with the app's log 1.0 added when it ran there: 0.9's
    /// settings, a key in the clear and both lists of ids followed by hand among them; the
    /// GSI store, the pool and the journal; and Electron's own files.
    fn old_folder() -> TestDir {
        let dir = TestDir::new();
        let path = dir.path();
        std::fs::write(
            path.join(legacy_settings::FILE_NAME),
            json!({
                "fof_api_key": API_KEY,
                "language": "ru",
                "fake_friend_ids": [FAKE],
                "virtual_friend_ids": [VIRTUAL],
            })
            .to_string(),
        )
        .unwrap();
        let mut wrapped = b"DPAPI".to_vec();
        wrapped.extend(dpapi::seal_without_entropy(&[7; 32]).unwrap());
        std::fs::write(
            path.join(legacy_settings::LOCAL_STATE),
            json!({ "os_crypt": { "encrypted_key": BASE64.encode(wrapped) } }).to_string(),
        )
        .unwrap();
        for (name, text) in [
            (gsi_store::FILE_NAME, r#"{"token":"t","port":3000}"#),
            (map_store_file::FILE_NAME, r#"{"version":1}"#),
            (journal_file::FILE_NAME, "{}\n"),
            (app_log::FILE_NAME, "a line\n"),
        ] {
            std::fs::write(path.join(name), text).unwrap();
        }
        std::fs::create_dir_all(path.join("Cache")).unwrap();
        std::fs::write(path.join("Cache").join("data_0"), "cache").unwrap();
        dir
    }

    // spec: 07 P13
    #[test]
    fn the_files_1_0_uses_move_over_and_the_old_folder_goes() {
        let old = old_folder();
        let new = TestDir::new();
        let outcome = bring_over(old.path(), new.path());
        assert_eq!(
            outcome,
            Outcome::Done {
                moved: vec![
                    gsi_store::FILE_NAME,
                    map_store_file::FILE_NAME,
                    journal_file::FILE_NAME,
                    app_log::FILE_NAME,
                ],
                settings: true,
            }
        );
        assert!(!old.path().exists());
        assert_eq!(
            std::fs::read_to_string(new.path().join(gsi_store::FILE_NAME)).unwrap(),
            r#"{"token":"t","port":3000}"#,
            "the GSI token and port as they were"
        );
        assert!(!new.path().join(legacy_settings::LOCAL_STATE).exists());
        assert!(!new.path().join("Cache").exists());
    }

    // spec: 07 P13, 07 S11, 02 §15
    #[test]
    fn with_no_settings_of_1_0_yet_0_9s_come_over_in_1_0s_format_before_the_old_folder_goes() {
        let old = old_folder();
        let new = TestDir::new();
        let outcome = bring_over(old.path(), new.path());
        assert!(
            matches!(outcome, Outcome::Done { settings: true, .. }),
            "{outcome:?}"
        );
        let Loaded::Read { settings, .. } = SettingsStore::new(new.path()).load().unwrap() else {
            panic!("1.0's settings were written");
        };
        assert_eq!(
            settings.fof_api_key.as_ref().map(Secret::expose),
            Some(API_KEY)
        );
        assert!(settings.tutorial_done, "brought over, not moved as it was");
        let text = std::fs::read_to_string(new.path().join(settings_store::FILE_NAME)).unwrap();
        for absent in [
            API_KEY,
            "fake_friend_ids",
            "virtual_friend_ids",
            FAKE,
            VIRTUAL,
        ] {
            assert!(!text.contains(absent), "{absent} is in 1.0's file: {text}");
        }
        assert!(!old.path().exists());
    }

    // spec: 07 P13
    #[test]
    fn settings_1_0_already_has_stay_and_0_9s_go_with_the_folder_unread() {
        let old = old_folder();
        let new = TestDir::new();
        let own = Settings {
            language: Some(Language::En),
            ..Settings::default()
        };
        let mut store = SettingsStore::new(new.path());
        store.load().unwrap();
        store.save(&own).unwrap();
        let outcome = bring_over(old.path(), new.path());
        assert!(
            matches!(
                outcome,
                Outcome::Done {
                    settings: false,
                    ..
                }
            ),
            "{outcome:?}"
        );
        let Loaded::Read { settings, .. } = SettingsStore::new(new.path()).load().unwrap() else {
            panic!("1.0's settings are still there");
        };
        assert_eq!(settings, own);
        assert!(!old.path().exists());
    }

    // spec: 07 P13
    #[test]
    fn a_file_1_0_already_has_stays_and_the_old_one_goes_with_the_folder() {
        let old = old_folder();
        let new = TestDir::new();
        std::fs::write(new.path().join(gsi_store::FILE_NAME), "newer").unwrap();
        let outcome = bring_over(old.path(), new.path());
        assert!(matches!(outcome, Outcome::Done { .. }), "{outcome:?}");
        assert_eq!(
            std::fs::read_to_string(new.path().join(gsi_store::FILE_NAME)).unwrap(),
            "newer"
        );
    }

    // spec: 07 P13, 07 S7
    #[test]
    fn a_credential_that_cannot_be_opened_keeps_the_old_folder_for_the_next_start() {
        let old = old_folder();
        std::fs::write(
            old.path().join(legacy_settings::FILE_NAME),
            json!({ "auth": { "encrypted": "bm90IHNlYWxlZA==" } }).to_string(),
        )
        .unwrap();
        let new = TestDir::new();
        let outcome = bring_over(old.path(), new.path());
        assert!(
            matches!(
                &outcome,
                Outcome::Kept { reason: Kept::CredentialsLeft(problems), .. }
                    if problems == &vec![Problem::NotOpened("auth")]
            ),
            "{outcome:?}"
        );
        assert!(old.path().join(legacy_settings::FILE_NAME).exists());
        assert!(
            new.path().join(settings_store::FILE_NAME).exists(),
            "the rest came over"
        );
    }

    // spec: 07 P13
    #[test]
    fn without_an_old_folder_nothing_happens() {
        let new = TestDir::new();
        let missing = new.path().join("no such folder");
        assert_eq!(bring_over(&missing, new.path()), Outcome::Nothing);
    }
}
