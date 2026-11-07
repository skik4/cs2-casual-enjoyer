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
                // On Windows the installer runs and this process ends; whether the app
                // starts again after an install at a quit is checked on the spare user
                // (docs/plan.md, step 9).
                log::info!("installing the update, restart: {restart}");
                if let Err(error) = update.install(bytes) {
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
