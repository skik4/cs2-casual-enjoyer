//! Where the app keeps its files.
//!
//! 1.0 keeps 0.9's folder, `%APPDATA%\cs2-casual-enjoyer`, so the GSI token and port, the
//! pool and the join journal stay where they are, and a running CS2 keeps posting
//! (`docs/migration.md`, "What 1.0 must do on its first start", step 1). Tauri would name
//! the folder after the app identifier, so it is set here on purpose.
//!
//! A check runs the app on a folder of its own instead, never on the owner's data
//! (`CLAUDE.md`, "Safety"). [`OVERRIDE_VAR`] names that folder, and the webview then
//! keeps its own data inside it as well.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

/// The folder 0.9 used under the roaming application data folder.
pub const FOLDER_NAME: &str = "cs2-casual-enjoyer";

/// The environment variable that points a check run at a folder of its own.
pub const OVERRIDE_VAR: &str = "CASUAL_ENJOYER_DATA_DIR";

/// The folders a run uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirs {
    /// The app's own files: settings, stores, the join journal.
    pub app: PathBuf,
    /// The webview's data, or `None` to leave it where Tauri puts it.
    pub webview: Option<PathBuf>,
}

/// Why no folder could be settled on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataDirError {
    /// The override names a relative path, which would depend on the working folder.
    OverrideNotAbsolute(PathBuf),
    /// Windows gave no roaming application data folder.
    NoRoamingDir,
}

impl fmt::Display for DataDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverrideNotAbsolute(path) => write!(
                f,
                "{OVERRIDE_VAR} must name an absolute path, not {}",
                path.display()
            ),
            Self::NoRoamingDir => f.write_str("Windows gave no roaming application data folder"),
        }
    }
}

impl std::error::Error for DataDirError {}

/// Settles the folders: the override when one is set, otherwise 0.9's folder in `roaming`.
///
/// `override_dir` is the value of [`OVERRIDE_VAR`]; an empty value counts as unset.
/// `roaming` is the roaming application data folder, `%APPDATA%`.
///
/// # Errors
///
/// [`DataDirError::OverrideNotAbsolute`] for a relative override, and
/// [`DataDirError::NoRoamingDir`] when there is neither an override nor a roaming folder.
pub fn resolve(
    override_dir: Option<OsString>,
    roaming: Option<PathBuf>,
) -> Result<DataDirs, DataDirError> {
    if let Some(dir) = override_dir.filter(|dir| !dir.is_empty()) {
        let dir = PathBuf::from(dir);
        if !dir.is_absolute() {
            return Err(DataDirError::OverrideNotAbsolute(dir));
        }
        return Ok(DataDirs {
            webview: Some(dir.join("webview")),
            app: dir,
        });
    }
    let roaming = roaming.ok_or(DataDirError::NoRoamingDir)?;
    Ok(DataDirs {
        app: roaming.join(FOLDER_NAME),
        webview: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An absolute path on whatever machine runs the tests.
    fn absolute(name: &str) -> PathBuf {
        std::env::temp_dir().join(name)
    }

    #[test]
    fn keeps_the_folder_of_0_9_under_roaming_app_data() {
        let roaming = absolute("Roaming");
        let dirs = resolve(None, Some(roaming.clone())).unwrap();
        assert_eq!(dirs.app, roaming.join("cs2-casual-enjoyer"));
        assert_eq!(dirs.webview, None);
    }

    #[test]
    fn a_check_run_gets_a_folder_of_its_own_with_the_webview_inside() {
        let check = absolute("check-run");
        let dirs = resolve(Some(check.clone().into()), Some(absolute("Roaming"))).unwrap();
        assert_eq!(dirs.app, check);
        assert_eq!(dirs.webview, Some(check.join("webview")));
    }

    #[test]
    fn an_empty_override_counts_as_unset() {
        let roaming = absolute("Roaming");
        let dirs = resolve(Some(OsString::new()), Some(roaming.clone())).unwrap();
        assert_eq!(dirs.app, roaming.join("cs2-casual-enjoyer"));
    }

    #[test]
    fn a_relative_override_is_refused_rather_than_resolved_against_the_working_folder() {
        let result = resolve(Some("check-run".into()), Some(absolute("Roaming")));
        assert_eq!(
            result,
            Err(DataDirError::OverrideNotAbsolute(PathBuf::from(
                "check-run"
            )))
        );
    }

    #[test]
    fn without_an_override_or_roaming_app_data_there_is_no_folder() {
        assert_eq!(resolve(None, None), Err(DataDirError::NoRoamingDir));
    }
}
