//! The GSI setup, once per run, in 0.9.7's order (05 §4.4): the token and port from
//! `gsi.json`, the endpoint, `gsi.json` saved when either changed, CS2 found, the cfg
//! written when its text changed. Nothing waits for it: GSI is optional, and every reader
//! falls back to Steam's Web API without it.

use std::io;
use std::path::Path;

use casual_core::gsi::{GsiToken, cfg_text};
use casual_core::gsi_state::Setup;
use tokio::sync::mpsc;

use crate::gsi_cfg::install_cfg;
use crate::gsi_endpoint::{DEFAULT_PORT, GsiEndpoint, Post};
use crate::gsi_store::{GsiLoaded, GsiStoreFile, GsiStored};
use crate::locate::find_cs2_dir;
use crate::win::random_bytes;

/// What the setup left: the endpoint, while it listens, and the outcome for the footer.
#[derive(Debug)]
pub struct GsiRunning {
    /// The endpoint; none when it could not listen.
    pub endpoint: Option<GsiEndpoint>,
    /// How the setup ended.
    pub setup: Setup,
}

/// Runs the setup. Accepted posts go to `posts` for as long as the endpoint lives.
pub async fn set_up(
    data_dir: &Path,
    steam_dir: Option<&Path>,
    posts: mpsc::UnboundedSender<Post>,
) -> GsiRunning {
    let mut store = GsiStoreFile::new(data_dir);
    let stored = match store.load() {
        Ok(GsiLoaded::Read(stored)) => stored,
        Ok(GsiLoaded::Broken { .. }) => GsiStored::default(),
        Err(error) => {
            log::warn!("gsi.json could not be read: {}", error.kind());
            GsiStored::default()
        }
    };
    let token = match stored.token.clone().map_or_else(new_token, Ok) {
        Ok(token) => token,
        Err(error) => return failed("no random token", &error),
    };
    let endpoint =
        match GsiEndpoint::start(stored.port.unwrap_or(DEFAULT_PORT), token.clone(), posts).await {
            Ok(endpoint) => endpoint,
            Err(error) => return failed("the endpoint could not listen", &error),
        };
    let port = endpoint.port();
    if stored.token.as_ref() != Some(&token) || stored.port != Some(port) {
        // Not fatal: GSI works this run, and the next one starts with a new token and
        // rewrites the cfg (05 §4.1, S4).
        if let Err(error) = store.save(&token, port) {
            log::warn!("gsi.json could not be saved: {error:?}");
        }
    }
    let Some(cs2_dir) = steam_dir.and_then(find_cs2_dir) else {
        return GsiRunning {
            endpoint: Some(endpoint),
            setup: Setup::Cs2NotFound,
        };
    };
    let setup = match install_cfg(&cs2_dir, &cfg_text(port, &token)) {
        Ok(installed) => Setup::Ready {
            changed: installed.changed,
        },
        Err(error) => {
            log::warn!("the GSI cfg could not be written: {}", error.kind());
            Setup::Error
        }
    };
    GsiRunning {
        endpoint: Some(endpoint),
        setup,
    }
}

/// A token from 16 bytes of Windows' cryptographic source (05 §4.1).
fn new_token() -> io::Result<GsiToken> {
    random_bytes::<16>().map(GsiToken::from_random)
}

fn failed(what: &str, error: &io::Error) -> GsiRunning {
    log::warn!("GSI setup failed: {what}: {}", error.kind());
    GsiRunning {
        endpoint: None,
        setup: Setup::Error,
    }
}

#[cfg(test)]
mod tests;
