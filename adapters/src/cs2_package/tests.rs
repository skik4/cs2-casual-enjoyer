use super::*;
use crate::test_dir::TestDir;

/// Where a test file's bytes go.
#[derive(Clone, Copy)]
enum Place {
    /// In the dir file, after the tree.
    Dir,
    /// In `pak01_NNN.vpk`, after `skip` bytes of other data.
    Archive(u16),
}

struct TestFile<'a> {
    folder: &'a str,
    name: &'a str,
    extension: &'a str,
    bytes: &'a [u8],
    /// How many of the bytes the tree keeps itself.
    preload: usize,
    place: Place,
}

/// A test package's folders of one extension, each with its entries' bytes.
type Folders<'a> = Vec<(&'a str, Vec<u8>)>;

/// Writes a package of `version` with `files` into `csgo`, as CS2 lays one out.
fn write_package(csgo: &Path, version: u32, files: &[TestFile]) {
    // Each file's entry, kept under its extension and folder, as CS2 groups them.
    let mut grouped: Vec<(&str, Folders)> = Vec::new();
    let mut dir_data = Vec::new();
    let mut archives: Vec<(u16, Vec<u8>)> = Vec::new();
    for file in files {
        let (preload, rest) = file.bytes.split_at(file.preload);
        let (archive, offset) = match file.place {
            Place::Dir => {
                let offset = dir_data.len();
                dir_data.extend_from_slice(rest);
                (IN_DIR_FILE, offset)
            }
            Place::Archive(number) => {
                let index = archives
                    .iter()
                    .position(|(n, _)| *n == number)
                    .unwrap_or_else(|| {
                        // Other data first, so the offset is not zero.
                        archives.push((number, b"other data".to_vec()));
                        archives.len() - 1
                    });
                let data = &mut archives[index].1;
                let offset = data.len();
                data.extend_from_slice(rest);
                (number, offset)
            }
        };
        let mut entry = Vec::new();
        entry.extend_from_slice(file.name.as_bytes());
        entry.push(0);
        entry.extend_from_slice(&0u32.to_le_bytes());
        entry.extend_from_slice(&u16::try_from(preload.len()).unwrap().to_le_bytes());
        entry.extend_from_slice(&archive.to_le_bytes());
        entry.extend_from_slice(&u32::try_from(offset).unwrap().to_le_bytes());
        entry.extend_from_slice(&u32::try_from(rest.len()).unwrap().to_le_bytes());
        entry.extend_from_slice(&0xffffu16.to_le_bytes());
        entry.extend_from_slice(preload);
        if !grouped.iter().any(|(ext, _)| *ext == file.extension) {
            grouped.push((file.extension, Vec::new()));
        }
        let folders = &mut grouped
            .iter_mut()
            .find(|(ext, _)| *ext == file.extension)
            .unwrap()
            .1;
        match folders
            .iter()
            .position(|(folder, _)| *folder == file.folder)
        {
            Some(index) => folders[index].1.extend_from_slice(&entry),
            None => folders.push((file.folder, entry)),
        }
    }
    let mut tree = Vec::new();
    for (extension, folders) in grouped {
        tree.extend_from_slice(extension.as_bytes());
        tree.push(0);
        for (folder, entries) in folders {
            tree.extend_from_slice(folder.as_bytes());
            tree.push(0);
            tree.extend_from_slice(&entries);
            tree.push(0);
        }
        tree.push(0);
    }
    tree.push(0);
    let mut dir = Vec::new();
    dir.extend_from_slice(&SIGNATURE.to_le_bytes());
    dir.extend_from_slice(&version.to_le_bytes());
    dir.extend_from_slice(&u32::try_from(tree.len()).unwrap().to_le_bytes());
    if version == 2 {
        dir.extend_from_slice(&u32::try_from(dir_data.len()).unwrap().to_le_bytes());
        dir.extend_from_slice(&[0; 12]);
    }
    dir.extend_from_slice(&tree);
    dir.extend_from_slice(&dir_data);
    std::fs::create_dir_all(csgo).unwrap();
    std::fs::write(csgo.join("pak01_dir.vpk"), dir).unwrap();
    for (number, data) in archives {
        std::fs::write(csgo.join(format!("pak01_{number:03}.vpk")), data).unwrap();
    }
}

const GAMEMODES_TEXT: &[u8] = b"\"GameModes.txt\" { }";
const NAMES_TEXT: &[u8] = b"\xef\xbb\xbf\"lang\" { }";

fn casual_package(version: u32, csgo: &Path) {
    write_package(
        csgo,
        version,
        &[
            TestFile {
                folder: " ",
                name: "gamemodes",
                extension: "txt",
                bytes: GAMEMODES_TEXT,
                preload: 0,
                place: Place::Dir,
            },
            TestFile {
                folder: "resource",
                name: "csgo_english",
                extension: "txt",
                bytes: NAMES_TEXT,
                preload: 4,
                place: Place::Archive(543),
            },
        ],
    );
}

// spec: 05 §2.1
#[test]
fn reads_a_file_in_the_dir_file_and_one_in_an_archive_with_bytes_kept_in_the_tree() {
    let dir = TestDir::new();
    let csgo = dir.path().join("game").join("csgo");
    casual_package(2, &csgo);
    let files = read_casual_files(dir.path());
    assert_eq!(
        files.gamemodes.as_deref().map(str::as_bytes),
        Some(GAMEMODES_TEXT)
    );
    assert_eq!(
        files.names.as_deref(),
        Some("\u{feff}\"lang\" { }"),
        "the tree's four bytes, then the archive's"
    );
}

// spec: 05 §2.1
#[test]
fn reads_a_package_of_version_one_and_names_ignoring_case() {
    let dir = TestDir::new();
    let csgo = dir.path().join("game").join("csgo");
    casual_package(1, &csgo);
    let found = read_files(&csgo, &["GameModes.TXT"]).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, "GameModes.TXT");
    assert_eq!(found[0].1.as_deref().unwrap(), GAMEMODES_TEXT);
}

// spec: 05 §2.1
#[test]
fn finds_files_among_others_sharing_their_extension_and_folder() {
    let dir = TestDir::new();
    let csgo = dir.path().join("game").join("csgo");
    let file = |folder, name, extension, bytes, place| TestFile {
        folder,
        name,
        extension,
        bytes,
        preload: 0,
        place,
    };
    write_package(
        &csgo,
        2,
        &[
            file(
                "resource",
                "csgo_brazilian",
                "txt",
                b"pt",
                Place::Archive(1),
            ),
            file("scripts", "items", "vdata_c", b"items", Place::Archive(2)),
            file(" ", "gameinfo", "gi", b"gi", Place::Dir),
            file(
                "resource",
                "csgo_english",
                "txt",
                NAMES_TEXT,
                Place::Archive(2),
            ),
            file(" ", "gamemodes", "txt", GAMEMODES_TEXT, Place::Archive(1)),
            file("resource", "csgo_russian", "txt", b"ru", Place::Dir),
            file(" ", "readme", " ", b"no extension", Place::Dir),
        ],
    );
    let files = read_casual_files(dir.path());
    assert_eq!(
        files.gamemodes.as_deref().map(str::as_bytes),
        Some(GAMEMODES_TEXT)
    );
    assert_eq!(files.names.as_deref().map(str::as_bytes), Some(NAMES_TEXT));
    let found = read_files(&csgo, &["readme", "resource/csgo_russian.txt"]).unwrap();
    let bytes: Vec<&[u8]> = found
        .iter()
        .map(|(_, bytes)| bytes.as_deref().unwrap())
        .collect();
    assert_eq!(bytes, [b"ru".as_slice(), b"no extension".as_slice()]);
}

// spec: 05 §2.1
#[test]
fn a_file_missing_from_the_package_or_its_archive_is_left_out_alone() {
    let dir = TestDir::new();
    let csgo = dir.path().join("game").join("csgo");
    write_package(
        &csgo,
        2,
        &[TestFile {
            folder: "resource",
            name: "csgo_english",
            extension: "txt",
            bytes: NAMES_TEXT,
            preload: 0,
            place: Place::Archive(7),
        }],
    );
    std::fs::remove_file(csgo.join("pak01_007.vpk")).unwrap();
    assert_eq!(read_casual_files(dir.path()), CasualFiles::default());

    casual_package(2, &csgo);
    std::fs::remove_file(csgo.join("pak01_543.vpk")).unwrap();
    let files = read_casual_files(dir.path());
    assert!(files.gamemodes.is_some(), "the other file still counts");
    assert_eq!(files.names, None);
}

// spec: 05 §2.1
#[test]
fn a_length_past_the_archive_end_and_a_package_that_is_not_one_fail_the_read() {
    let dir = TestDir::new();
    let csgo = dir.path().join("game").join("csgo");
    casual_package(2, &csgo);
    let archive = csgo.join("pak01_543.vpk");
    let bytes = std::fs::read(&archive).unwrap();
    std::fs::write(&archive, &bytes[..bytes.len() - 1]).unwrap();
    let found = read_files(&csgo, &[NAMES]).unwrap();
    assert_eq!(
        found[0].1.as_ref().unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );

    std::fs::write(csgo.join("pak01_dir.vpk"), b"not a package at all").unwrap();
    assert_eq!(read_casual_files(dir.path()), CasualFiles::default());
    assert_eq!(
        read_casual_files(&dir.path().join("none")),
        CasualFiles::default()
    );
}

/// The owner's own CS2, read only: `CASUAL_ENJOYER_CS2_DIR=<CS2's folder> cargo test -p
/// casual-adapters -- --ignored owners_cs2`.
#[test]
#[ignore = "reads CS2's folder named by CASUAL_ENJOYER_CS2_DIR"]
fn owners_cs2_package_gives_both_files() {
    let cs2 = std::env::var_os("CASUAL_ENJOYER_CS2_DIR").expect("CASUAL_ENJOYER_CS2_DIR");
    let files = read_casual_files(Path::new(&cs2));
    let gamemodes = files.gamemodes.expect("gamemodes.txt");
    let names = files.names.expect("csgo_english.txt");
    let rotation = casual_core::maps::casual::rotation(&gamemodes).expect("casual's maps");
    let names = casual_core::maps::labels::MapNames::read(&names);
    let labels: Vec<String> = rotation.iter().map(|map| names.label(map)).collect();
    println!("{} maps: {}", labels.len(), labels.join(", "));
}
