//! The Steam Web API: the transport, and the one client every feature asks Steam through
//! (06).

pub mod client;
#[cfg(feature = "e2e")]
pub mod scripted;
pub mod transport;

use transport::{HttpAnswer, HttpTransport, NoAnswer, Transport};

/// The transport the app runs on: HTTPS to Steam, or, in a build for the end-to-end tests,
/// Steam played from a file (test plan, 5).
#[derive(Debug, Clone)]
pub enum AppTransport {
    /// The Web API over HTTPS.
    Http(HttpTransport),
    /// Steam from a scenario file, with no network.
    #[cfg(feature = "e2e")]
    Scripted(scripted::ScriptedTransport),
}

impl Transport for AppTransport {
    async fn get(&self, url: &str) -> Result<HttpAnswer, NoAnswer> {
        match self {
            Self::Http(http) => http.get(url).await,
            #[cfg(feature = "e2e")]
            Self::Scripted(scripted) => scripted.get(url).await,
        }
    }
}
