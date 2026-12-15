//! Where Steam and CS2 are installed (05 §3). Steam's folder is found once per run and
//! handed to everything that needs it: the game log, the GSI setup, the coplay file
//! (05 S1) and the account Steam last signed in with (02 SI-7).

use std::fs;
use std::path::{Path, PathBuf};

use casual_core::keyvalues;
use casual_core::steam_id::SteamId64;

use crate::win::registry::{self, Hive};

/// Where the registry names Steam's folder, in order (05 §3).
const REGISTRY: [(Hive, &str, &str); 3] = [
    (Hive::CurrentUser, r"Software\Valve\Steam", "SteamPath"),
    (
        Hive::LocalMachine,
        r"SOFTWARE\WOW6432Node\Valve\Steam",
        "InstallPath",
    ),
    (Hive::LocalMachine, r"SOFTWARE\Valve\Steam", "InstallPath"),
];

/// Steam's usual folders, tried after the registry (05 §3).
const USUAL_FOLDERS: [&str; 2] = [r"C:\Program Files (x86)\Steam", r"C:\Program Files\Steam"];

/// Steam's folder: the first the registry names that exists, else the first usual folder
/// that exists (05 §3).
#[must_use]
pub fn find_steam_dir() -> Option<PathBuf> {
    find_steam_dir_with(registry::read_string, Path::is_dir)
}

fn find_steam_dir_with(
    read: impl Fn(Hive, &str, &str) -> Option<String>,
    is_dir: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    REGISTRY
        .iter()
        .filter_map(|(hive, key, name)| read(*hive, key, name))
        .map(|value| PathBuf::from(value.replace('/', "\\")))
        .chain(USUAL_FOLDERS.iter().map(PathBuf::from))
        .find(|folder| is_dir(folder))
}

/// CS2's folder: in the first library, in the order of [`keyvalues::libraries`], whose app
/// manifest names a folder that holds `game\csgo` (05 §3).
#[must_use]
pub fn find_cs2_dir(steam_dir: &Path) -> Option<PathBuf> {
    let read = |path: PathBuf| {
        fs::read(path)
            .ok()
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    };
    let library_list = read(steam_dir.join("steamapps").join("libraryfolders.vdf"));
    keyvalues::libraries(&steam_dir.to_string_lossy(), library_list.as_deref())
        .into_iter()
        .find_map(|library| {
            let steamapps = Path::new(&library).join("steamapps");
            let manifest = read(steamapps.join("appmanifest_730.acf"))?;
            let folder = steamapps
                .join("common")
                .join(keyvalues::install_dir(&manifest));
            folder.join("game").join("csgo").is_dir().then_some(folder)
        })
}

/// The account Steam last signed in with on this computer, from `config/loginusers.vdf` in
/// Steam's folder (02 SI-7). Read when asked, so an account switched since the start counts;
/// a file that is not there or cannot be read gives none.
#[must_use]
pub fn last_steam_account(steam_dir: &Path) -> Option<SteamId64> {
    let bytes = fs::read(steam_dir.join("config").join("loginusers.vdf")).ok()?;
    keyvalues::last_account(&String::from_utf8_lossy(&bytes))
}

#[cfg(test)]
mod tests;
