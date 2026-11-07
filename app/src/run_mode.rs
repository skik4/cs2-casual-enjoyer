//! How the app was started: for the user, or hidden, for a check.
//!
//! A check never shows the window, since it would pop over the owner's CS2
//! (`CLAUDE.md`, "Safety").

use std::ffi::OsString;

/// The environment variable that keeps the window hidden for a check run.
pub const HIDDEN_VAR: &str = "CASUAL_ENJOYER_HIDDEN";

/// Whether the window stays hidden: only when [`HIDDEN_VAR`] is exactly `1`.
#[must_use]
pub fn hidden(value: Option<OsString>) -> bool {
    value.is_some_and(|value| value == "1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_run_keeps_the_window_hidden() {
        assert!(hidden(Some("1".into())));
    }

    #[test]
    fn a_normal_start_shows_the_window() {
        assert!(!hidden(None));
    }

    #[test]
    fn any_other_value_shows_the_window() {
        for value in ["", "0", "true", "yes", " 1"] {
            assert!(!hidden(Some(value.into())), "{value:?}");
        }
    }
}
