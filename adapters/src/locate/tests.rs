use super::*;
use crate::test_dir::TestDir;

// spec: 05 §3
#[test]
fn the_registry_is_asked_in_order_and_a_folder_that_is_gone_is_passed_over() {
    let read = |hive: Hive, key: &str, _: &str| match (hive, key) {
        (Hive::CurrentUser, _) => Some("c:/gone/steam".to_owned()),
        (Hive::LocalMachine, r"SOFTWARE\WOW6432Node\Valve\Steam") => Some(r"D:\Steam".to_owned()),
        _ => Some(r"E:\Steam".to_owned()),
    };
    let exists =
        |folder: &Path| folder == Path::new(r"D:\Steam") || folder == Path::new(r"E:\Steam");
    assert_eq!(
        find_steam_dir_with(read, exists),
        Some(PathBuf::from(r"D:\Steam"))
    );
}

// spec: 05 §3
#[test]
fn a_registry_value_gets_windows_separators_and_the_usual_folders_come_last() {
    let from_hkcu = |hive: Hive, _: &str, _: &str| {
        (hive == Hive::CurrentUser).then(|| "c:/program files (x86)/steam".to_owned())
    };
    assert_eq!(
        find_steam_dir_with(from_hkcu, |_| true),
        Some(PathBuf::from(r"c:\program files (x86)\steam"))
    );
    let nothing = |_: Hive, _: &str, _: &str| None;
    assert_eq!(
        find_steam_dir_with(nothing, |folder| folder
            == Path::new(r"C:\Program Files\Steam")),
        Some(PathBuf::from(r"C:\Program Files\Steam"))
    );
    assert_eq!(find_steam_dir_with(nothing, |_| false), None);
}

/// A library with CS2's manifest naming `folder`, and `game\csgo` in it when `whole`.
fn library_with_cs2(library: &Path, folder: &str, whole: bool) {
    let steamapps = library.join("steamapps");
    fs::create_dir_all(steamapps.join("common").join(folder)).unwrap();
    fs::write(
        steamapps.join("appmanifest_730.acf"),
        format!("\"AppState\"\n{{\n\t\"appid\"\t\"730\"\n\t\"installdir\"\t\"{folder}\"\n}}\n"),
    )
    .unwrap();
    if whole {
        let game = steamapps.join("common").join(folder).join("game");
        fs::create_dir_all(game.join("csgo")).unwrap();
    }
}

/// `libraryfolders.vdf` in `steam`, naming each library, and app 730 where marked.
fn library_folders(steam: &Path, libraries: &[(&Path, bool)]) {
    let entries = libraries
        .iter()
        .enumerate()
        .map(|(index, (path, lists_cs2))| {
            let apps = if *lists_cs2 { "\"730\" \"1\"" } else { "" };
            let path = path.to_string_lossy().replace('\\', "\\\\");
            format!("\"{index}\" {{ \"path\" \"{path}\" \"apps\" {{ {apps} }} }}\n")
        })
        .collect::<Vec<_>>()
        .concat();
    fs::create_dir_all(steam.join("steamapps")).unwrap();
    fs::write(
        steam.join("steamapps").join("libraryfolders.vdf"),
        format!("\"libraryfolders\"\n{{\n{entries}}}\n"),
    )
    .unwrap();
}

// spec: 05 §3
#[test]
fn finds_cs2_in_the_library_that_lists_app_730() {
    let dir = TestDir::new();
    let steam = dir.path().join("Steam");
    let other = dir.path().join("Other Library");
    library_with_cs2(&steam, "Counter-Strike Global Offensive", true);
    library_with_cs2(&other, "CS2 Elsewhere", true);
    library_folders(&steam, &[(&steam, false), (&other, true)]);
    assert_eq!(
        find_cs2_dir(&steam),
        Some(other.join("steamapps").join("common").join("CS2 Elsewhere"))
    );
}

// spec: 05 §3
#[test]
fn finds_cs2_in_the_steam_folder_itself_without_libraryfolders() {
    let dir = TestDir::new();
    library_with_cs2(dir.path(), "Counter-Strike Global Offensive", true);
    let expected = dir
        .path()
        .join("steamapps")
        .join("common")
        .join("Counter-Strike Global Offensive");
    assert_eq!(find_cs2_dir(dir.path()), Some(expected));
}

// spec: 05 §3
#[test]
fn a_manifest_whose_game_folder_is_gone_is_passed_over_and_no_cs2_is_none() {
    let dir = TestDir::new();
    let steam = dir.path().join("Steam");
    let other = dir.path().join("Other");
    library_with_cs2(&steam, "Gone", false);
    library_folders(&steam, &[(&steam, true), (&other, false)]);
    assert_eq!(find_cs2_dir(&steam), None);
    library_with_cs2(&other, "Here", true);
    assert_eq!(
        find_cs2_dir(&steam),
        Some(other.join("steamapps").join("common").join("Here"))
    );
}
