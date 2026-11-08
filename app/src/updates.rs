//! Updates through Tauri's updater (07 §10): the shell's half. The core decides when to
//! look, download and install; this does it, and brings the answers back as inputs.
//!
//! It runs only in an installed build whose config carries the updater's public key: until
//! the owner has made the signing key, the app reports updates off, as a development run does
//! (07 U1).

use std::sync::{Arc, Mutex, PoisonError};

use casual_core::app::Input;
use casual_core::update::UpdateCommand;
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};
use tokio::sync::mpsc;

use crate::runtime::Event;

/// Whether this build may update itself: a release build whose config names the updater's
/// public key (07 U1).
#[must_use]
pub fn configured(config: &tauri::Config) -> bool {
    !cfg!(debug_assertions)
        && config
            .plugins
            .0
            .get("updater")
            .and_then(|updater| updater.get("pubkey"))
            .and_then(serde_json::Value::as_str)
            .is_some_and(|key| !key.is_empty())
}

/// The update found, and its bytes once downloaded.
#[derive(Clone)]
pub struct Updates {
    handle: AppHandle,
    found: Arc<Mutex<Option<Update>>>,
    bytes: Arc<Mutex<Option<Vec<u8>>>>,
}

impl Updates {
    #[must_use]
    pub fn new(handle: AppHandle) -> Self {
        Self {
            handle,
            found: Arc::default(),
            bytes: Arc::default(),
        }
    }

    /// Carries a command out; its answer comes back to `events`.
    pub fn carry_out(&self, command: UpdateCommand, events: &mpsc::UnboundedSender<Event>) {
        let this = self.clone();
        let events = events.clone();
        match command {
            UpdateCommand::Check => {
                tauri::async_runtime::spawn(async move {
                    let answer = match this.handle.updater() {
                        Ok(updater) => match updater.check().await {
                            Ok(found) => {
                                let version = found.as_ref().map(|update| update.version.clone());
                                *lock(&this.found) = found;
                                Ok(version)
                            }
                            Err(error) => {
                                log::warn!("the update check failed: {error}");
                                Err(())
                            }
                        },
                        Err(error) => {
                            log::warn!("the updater did not start: {error}");
                            Err(())
                        }
                    };
                    send(&events, Input::UpdateChecked(answer));
                });
            }
            UpdateCommand::Download => {
                tauri::async_runtime::spawn(async move {
                    let Some(update) = lock(&this.found).clone() else {
                        send(&events, Input::UpdateDownloadFailed);
                        return;
                    };
                    let mut transferred = 0_u64;
                    let progress = events.clone();
                    let result = update
                        .download(
                            move |chunk, total| {
                                transferred += chunk as u64;
                                send(&progress, Input::UpdateProgress { transferred, total });
                            },
                            || {},
                        )
                        .await;
                    match result {
                        Ok(bytes) => {
                            *lock(&this.bytes) = Some(bytes);
                            send(&events, Input::UpdateDownloaded);
                        }
                        Err(error) => {
                            // Logged once, though the library may report it twice (07 U13).
                            log::warn!("the update download broke off: {error}");
                            send(&events, Input::UpdateDownloadFailed);
                        }
                    }
                });
            }
            UpdateCommand::Install { restart } => {
                let update = lock(&this.found).clone();
                let bytes = lock(&this.bytes).take();
                let (Some(update), Some(bytes)) = (update, bytes) else {
                    send(&events, Input::UpdateInstallFailed);
                    return;
                };
                // On Windows the installer runs and this process ends. Tauri's updater
                // passes the installer `/R`, which starts the app again, unless told not
                // to: after the user's Yes it does (07 U8), after an install at a quit it
                // must not (U9).
                log::info!("installing the update, restart: {restart}");
                if let Err(error) = update.restart_after_install(restart).install(bytes) {
                    log::error!("the update did not install: {error}");
                    send(&events, Input::UpdateInstallFailed);
                } else if restart {
                    this.handle.restart();
                }
            }
        }
    }
}

fn send(events: &mpsc::UnboundedSender<Event>, input: Input) {
    let _ = events.send(Event::Input(Box::new(input)));
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD as BASE64;
    use serde_json::Value;

    const CONFIG: &str = include_str!("../tauri.conf.json");

    // spec: 07 U2, 07 U8
    #[test]
    fn the_config_carries_the_updaters_public_key_and_where_releases_are() {
        let config: Value = serde_json::from_str(CONFIG).unwrap();
        let updater = &config["plugins"]["updater"];
        // The key itself, as `tauri signer generate` writes it: base64 of minisign's text,
        // never a path (Tauri's updater documentation).
        let key = BASE64
            .decode(updater["pubkey"].as_str().unwrap())
            .expect("the public key, in base64");
        let text = String::from_utf8(key).unwrap();
        assert!(
            text.starts_with("untrusted comment: minisign public key: "),
            "a minisign public key"
        );
        assert_eq!(
            updater["endpoints"],
            serde_json::json!([
                "https://github.com/skik4/cs2-casual-enjoyer/releases/latest/download/latest.json"
            ])
        );
        assert_eq!(updater["windows"]["installMode"], "quiet");
        // The version a release is signed for must be the one it is offered as, so an
        // older signed setup cannot come back under a newer number (U2, 1.0)
        assert_eq!(updater["requireSignedVersion"], true);
        assert_eq!(config["bundle"]["createUpdaterArtifacts"], true);
    }
}
