//! Steam's coplay file, `<Steam>\config\coplay_<SteamID64>.vdf` (08): read whenever it
//! changes. Windows reports nothing for files Steam keeps open, so it is looked at as the
//! game log is: one look at its size, time and identity (08, step 1; 05 §7.4).

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use casual_core::maps::coplay::{Entry, parse};
use casual_core::steam_id::SteamId64;

use crate::win::file_id;

/// The coplay file of one account, and what the last look saw of it.
#[derive(Debug)]
pub struct CoplayFile {
    path: PathBuf,
    last_look: Option<(u64, Option<SystemTime>, u128)>,
}

impl CoplayFile {
    /// The file of `user` in Steam's folder.
    #[must_use]
    pub fn new(steam_dir: &Path, user: SteamId64) -> Self {
        Self {
            path: steam_dir.join("config").join(format!("coplay_{user}.vdf")),
            last_look: None,
        }
    }

    /// One look: the file's entries when it changed since the last look, else none. A file
    /// that is not there, or not binary `KeyValues`, gives none too.
    ///
    /// # Errors
    ///
    /// When the file is there but cannot be read now; the next look tries again.
    pub fn look(&mut self) -> io::Result<Option<Vec<Entry>>> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let metadata = file.metadata()?;
        let seen = (metadata.len(), metadata.modified().ok(), file_id(&file)?);
        if self.last_look == Some(seen) {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        self.last_look = Some(seen);
        Ok(parse(&bytes))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::test_dir::TestDir;

    fn user() -> SteamId64 {
        SteamId64::parse("76561198000000001").unwrap()
    }

    /// A coplay file with one CS2 player.
    fn bytes(seconds: i32) -> Vec<u8> {
        let mut bytes = vec![0x00];
        bytes.extend(b"coplay\0\x000\0\x07SteamID\0");
        bytes.extend(76_561_198_000_000_101_u64.to_le_bytes());
        bytes.extend(b"\x07gameid\0");
        bytes.extend(730_u64.to_le_bytes());
        bytes.extend(b"\x02Playtime\0");
        bytes.extend(seconds.to_le_bytes());
        bytes.extend([0x08, 0x08, 0x08]);
        bytes
    }

    // spec: 08 B1
    #[test]
    fn a_look_reads_the_file_only_when_it_changed() {
        let dir = TestDir::new();
        let mut coplay = CoplayFile::new(dir.path(), user());
        assert_eq!(coplay.look().unwrap(), None, "no file yet");
        fs::create_dir_all(dir.path().join("config")).unwrap();
        let path = dir
            .path()
            .join("config")
            .join(format!("coplay_{}.vdf", user()));
        fs::write(&path, bytes(1_762_500_000)).unwrap();
        let entries = coplay.look().unwrap().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].game_id, 730);
        assert_eq!(coplay.look().unwrap(), None, "unchanged");
        let mut longer = bytes(1_762_500_100);
        longer.extend([0x08]);
        fs::write(&path, longer).unwrap();
        assert!(coplay.look().unwrap().is_some());
    }
}
