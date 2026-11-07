//! The GSI cfg in CS2's folder (05 §4.3): written only when its text changes, and never
//! into a folder the app would have to create.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use casual_core::gsi::CFG_FILE_NAME;

/// Where the cfg went, and whether it was written this time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CfgInstalled {
    /// The cfg's path.
    pub path: PathBuf,
    /// Whether the file was written now: a CS2 open already keeps the cfg it read at its
    /// own start (05 §4.3, §6).
    pub changed: bool,
}

/// Puts `text` into CS2's `game\csgo\cfg` folder, leaving a file that matches it exactly
/// alone. The file is written in place, since the app writes nothing else into the game's
/// folders (05 §2).
///
/// # Errors
///
/// A missing `cfg` folder is an error rather than a folder the app makes: it means this is
/// not a usable CS2 install (05 §4.3). So is a write Windows refuses.
pub fn install_cfg(cs2_dir: &Path, text: &str) -> io::Result<CfgInstalled> {
    let folder = cs2_dir.join("game").join("csgo").join("cfg");
    if !folder.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "CS2 has no game\\csgo\\cfg folder",
        ));
    }
    let path = folder.join(CFG_FILE_NAME);
    if fs::read(&path).is_ok_and(|current| current == text.as_bytes()) {
        return Ok(CfgInstalled {
            path,
            changed: false,
        });
    }
    fs::write(&path, text)?;
    Ok(CfgInstalled {
        path,
        changed: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    fn cs2_with_cfg_folder() -> TestDir {
        let dir = TestDir::new();
        fs::create_dir_all(dir.path().join("game").join("csgo").join("cfg")).unwrap();
        dir
    }

    // spec: 05 §4.3
    #[test]
    fn writes_the_cfg_once_and_rewrites_it_only_when_it_changes() {
        let cs2 = cs2_with_cfg_folder();
        let first = install_cfg(cs2.path(), "one\r\n").unwrap();
        assert!(first.changed);
        assert_eq!(fs::read_to_string(&first.path).unwrap(), "one\r\n");
        assert!(
            first
                .path
                .ends_with(r"game\csgo\cfg\gamestate_integration_casualenjoyer.cfg")
        );
        assert!(!install_cfg(cs2.path(), "one\r\n").unwrap().changed);
        assert!(
            install_cfg(cs2.path(), "one\n").unwrap().changed,
            "compared exactly"
        );
        assert_eq!(fs::read_to_string(&first.path).unwrap(), "one\n");
    }

    // spec: 05 §2, 05 §4.3
    #[test]
    fn never_creates_the_cfg_folder() {
        let cs2 = TestDir::new();
        fs::create_dir_all(cs2.path().join("game").join("csgo")).unwrap();
        let error = install_cfg(cs2.path(), "text").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!cs2.path().join("game").join("csgo").join("cfg").exists());
    }
}
