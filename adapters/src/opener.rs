//! Opens the URLs the app hands out: joins, the launch, Steam's pages and the releases
//! page, each checked against the one allow-list first (07 C6, C7).

use std::io;

use casual_core::links::allowed;

use crate::win::shell_open;

/// Why a URL did not open.
#[derive(Debug)]
pub enum OpenError {
    /// The allow-list refused it; it never reached Windows.
    Refused,
    /// Windows could not open it.
    Failed(io::Error),
}

/// Opens `url` if the allow-list lets it out.
///
/// # Errors
///
/// [`OpenError::Refused`] for a URL the app must not open, else Windows' failure.
pub fn open(url: &str) -> Result<(), OpenError> {
    if !allowed(url) {
        return Err(OpenError::Refused);
    }
    shell_open(url).map_err(OpenError::Failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 07 C6
    #[test]
    fn a_url_the_allow_list_refuses_never_reaches_windows() {
        for url in [
            "file:///C:/Windows/notepad.exe",
            "steam://run/570",
            "http://x",
        ] {
            assert!(matches!(open(url), Err(OpenError::Refused)), "{url}");
        }
    }
}
