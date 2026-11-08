//! Where the app keeps its files: one folder, the one the installer puts the program in,
//! `%LOCALAPPDATA%\Casual Enjoyer` (owner's decision of 2026-11-08; 07 §11, P13):
//!
//! - `data\`: the settings, the stores, the GSI token and port, the journal and the app's
//!   log;
//! - `webview\`: the `WebView2` data of the window's page, a cache.
//!
//! The data used to sit in 0.9's folder, `%APPDATA%\cs2-casual-enjoyer`. 1.0 brings it over
//! on its first start, then removes that folder ([`crate::data_move`]).
//!
//! A check runs the app on a folder of its own instead, never on the owner's data
//! (`CLAUDE.md`, "Safety"). [`OVERRIDE_VAR`] names that folder; the webview keeps its data
//! inside it as well, and nothing is brought over.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

/// The app's folder under the local application data folder: Tauri's default install
/// folder, named after the product.
pub const APP_FOLDER_NAME: &str = "Casual Enjoyer";

/// The data's folder inside the app's.
pub const DATA_FOLDER_NAME: &str = "data";

/// The webview's folder inside the app's.
pub const WEBVIEW_FOLDER_NAME: &str = "webview";

/// 0.9's folder under the roaming application data folder.
pub const LEGACY_FOLDER_NAME: &str = "cs2-casual-enjoyer";

/// The environment variable that points a check run at a folder of its own.
pub const OVERRIDE_VAR: &str = "CASUAL_ENJOYER_DATA_DIR";

/// The folders a run uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDirs {
    /// The app's own files: settings, stores, the join journal.
    pub app: PathBuf,
    /// The webview's data.
    pub webview: PathBuf,
    /// 0.9's folder, to bring over; none in a check run.
    pub legacy: Option<PathBuf>,
}

/// Why no folder could be settled on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataDirError {
    /// The override names a relative path, which would depend on the working folder.
    OverrideNotAbsolute(PathBuf),
    /// Windows gave no local application data folder.
    NoLocalDir,
}

impl fmt::Display for DataDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverrideNotAbsolute(path) => write!(
                f,
                "{OVERRIDE_VAR} must name an absolute path, not {}",
                path.display()
            ),
            Self::NoLocalDir => f.write_str("Windows gave no local application data folder"),
        }
    }
}

impl std::error::Error for DataDirError {}

/// Settles the folders: the override when one is set, otherwise the app's folder in
/// `local`, with 0.9's folder in `roaming` to bring over.
///
/// `override_dir` is the value of [`OVERRIDE_VAR`]; an empty value counts as unset.
/// `local` is `%LOCALAPPDATA%`, and `roaming` is `%APPDATA%`.
///
/// # Errors
///
/// [`DataDirError::OverrideNotAbsolute`] for a relative override, and
/// [`DataDirError::NoLocalDir`] when there is neither an override nor a local folder.
pub fn resolve(
    override_dir: Option<OsString>,
    local: Option<PathBuf>,
    roaming: Option<PathBuf>,
) -> Result<DataDirs, DataDirError> {
    if let Some(dir) = override_dir.filter(|dir| !dir.is_empty()) {
        let dir = PathBuf::from(dir);
        if !dir.is_absolute() {
            return Err(DataDirError::OverrideNotAbsolute(dir));
        }
        return Ok(DataDirs {
            webview: dir.join(WEBVIEW_FOLDER_NAME),
            app: dir,
            legacy: None,
        });
    }
    let folder = local.ok_or(DataDirError::NoLocalDir)?.join(APP_FOLDER_NAME);
    Ok(DataDirs {
        app: folder.join(DATA_FOLDER_NAME),
        webview: folder.join(WEBVIEW_FOLDER_NAME),
        legacy: roaming.map(|roaming| roaming.join(LEGACY_FOLDER_NAME)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An absolute path on whatever machine runs the tests.
    fn absolute(name: &str) -> PathBuf {
        std::env::temp_dir().join(name)
    }

    // spec: 07 P13
    #[test]
    fn data_and_webview_sit_in_the_apps_one_folder_and_0_9s_comes_over() {
        let (local, roaming) = (absolute("Local"), absolute("Roaming"));
        let dirs = resolve(None, Some(local.clone()), Some(roaming.clone())).unwrap();
        assert_eq!(dirs.app, local.join("Casual Enjoyer").join("data"));
        assert_eq!(dirs.webview, local.join("Casual Enjoyer").join("webview"));
        assert_eq!(dirs.legacy, Some(roaming.join("cs2-casual-enjoyer")));
        let dirs = resolve(None, Some(local), None).unwrap();
        assert_eq!(
            dirs.legacy, None,
            "no roaming folder, nothing to bring over"
        );
    }

    #[test]
    fn a_check_run_gets_a_folder_of_its_own_with_the_webview_inside_and_brings_nothing_over() {
        let check = absolute("check-run");
        let dirs = resolve(
            Some(check.clone().into()),
            Some(absolute("Local")),
            Some(absolute("Roaming")),
        )
        .unwrap();
        assert_eq!(dirs.app, check);
        assert_eq!(dirs.webview, check.join("webview"));
        assert_eq!(dirs.legacy, None);
    }

    #[test]
    fn an_empty_override_counts_as_unset() {
        let local = absolute("Local");
        let dirs = resolve(Some(OsString::new()), Some(local.clone()), None).unwrap();
        assert_eq!(dirs.app, local.join("Casual Enjoyer").join("data"));
    }

    #[test]
    fn a_relative_override_is_refused_rather_than_resolved_against_the_working_folder() {
        let result = resolve(Some("check-run".into()), Some(absolute("Local")), None);
        assert_eq!(
            result,
            Err(DataDirError::OverrideNotAbsolute(PathBuf::from(
                "check-run"
            )))
        );
    }

    #[test]
    fn without_an_override_or_local_app_data_there_is_no_folder() {
        assert_eq!(
            resolve(None, None, Some(absolute("Roaming"))),
            Err(DataDirError::NoLocalDir)
        );
    }
}
