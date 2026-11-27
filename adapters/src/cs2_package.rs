//! Files out of CS2's package `game\csgo\pak01_dir.vpk`, read only: the two that give
//! casual's maps and their names (05 §2.1).

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// The package's first four bytes.
const SIGNATURE: u32 = 0x55aa_1234;

/// The archive index of data kept in the dir file itself, after the tree.
const IN_DIR_FILE: u16 = 0x7fff;

/// The most a file of the package may claim, so a broken entry cannot ask for gigabytes.
/// The language file, the largest read, is about 5 MB in CS2 1.42.0.1.
const MOST_BYTES: u32 = 64 * 1024 * 1024;

/// The most the tree may claim; it is about 6.6 MB in CS2 1.42.0.1.
const MOST_TREE_BYTES: u32 = 256 * 1024 * 1024;

/// The file of casual's rotation.
pub const GAMEMODES: &str = "gamemodes.txt";

/// The file of the maps' English names.
pub const NAMES: &str = "resource/csgo_english.txt";

/// What the package gave for casual's maps: each file's text, or `None` when it could not be
/// read. Each counts on its own (05 §2.1).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CasualFiles {
    /// `gamemodes.txt`.
    pub gamemodes: Option<String>,
    /// `resource/csgo_english.txt`.
    pub names: Option<String>,
}

/// Reads casual's two files out of `<cs2_dir>\game\csgo`. A failure is logged and leaves
/// that file out.
#[must_use]
pub fn read_casual_files(cs2_dir: &Path) -> CasualFiles {
    let csgo = cs2_dir.join("game").join("csgo");
    let mut found = match read_files(&csgo, &[GAMEMODES, NAMES]) {
        Ok(found) => found,
        Err(error) => {
            log::warn!("CS2's package could not be read: {error}");
            return CasualFiles::default();
        }
    };
    let mut text = |name: &str| match found.iter_mut().find(|(path, _)| path == name) {
        Some((_, Ok(bytes))) => Some(String::from_utf8_lossy(bytes).into_owned()),
        Some((_, Err(error))) => {
            log::warn!("{name} could not be read from CS2's package: {error}");
            None
        }
        None => {
            log::warn!("{name} is not in CS2's package");
            None
        }
    };
    CasualFiles {
        gamemodes: text(GAMEMODES),
        names: text(NAMES),
    }
}

/// The files of `wanted` found in the package in `csgo`, each with its bytes or why they
/// could not be read. A file not in the package is left out. Names are compared ignoring
/// case, `/` between folders.
///
/// # Errors
///
/// When the dir file cannot be opened, or its header or tree is broken.
pub fn read_files(csgo: &Path, wanted: &[&str]) -> io::Result<Vec<(String, io::Result<Vec<u8>>)>> {
    let dir_path = csgo.join("pak01_dir.vpk");
    let mut dir = File::open(&dir_path)?;
    let (header, tree_size) = read_header(&mut dir)?;
    let mut tree = vec![0; tree_size as usize];
    dir.read_exact(&mut tree)?;
    let data_start = u64::from(header) + u64::from(tree_size);
    let mut found = Vec::new();
    for entry in entries(&tree)? {
        let Some(name) = wanted
            .iter()
            .find(|name| name.eq_ignore_ascii_case(&entry.path))
        else {
            continue;
        };
        let bytes = if entry.archive == IN_DIR_FILE {
            read_at(&mut dir, data_start + u64::from(entry.offset), entry.length)
        } else {
            archive_path(csgo, entry.archive)
                .and_then(File::open)
                .and_then(|mut file| read_at(&mut file, u64::from(entry.offset), entry.length))
        }
        .map(|data| [entry.preload, data].concat());
        found.push(((*name).to_owned(), bytes));
    }
    Ok(found)
}

/// The header's size and the tree's, for versions 1 and 2.
fn read_header(dir: &mut File) -> io::Result<(u32, u32)> {
    let mut start = [0; 12];
    dir.read_exact(&mut start)?;
    let word =
        |at: usize| u32::from_le_bytes([start[at], start[at + 1], start[at + 2], start[at + 3]]);
    if word(0) != SIGNATURE {
        return Err(broken("not a VPK"));
    }
    let header = match word(4) {
        1 => 12,
        2 => 28,
        _ => return Err(broken("a VPK version other than 1 or 2")),
    };
    let tree_size = word(8);
    if tree_size > MOST_TREE_BYTES {
        return Err(broken("a tree too large"));
    }
    dir.seek(SeekFrom::Start(u64::from(header)))?;
    Ok((header, tree_size))
}

/// One file of the tree.
#[derive(Debug, PartialEq, Eq)]
struct Entry {
    /// `folder/name.extension`, without a folder for the root.
    path: String,
    archive: u16,
    offset: u32,
    length: u32,
    /// The bytes kept in the tree, before the archive's.
    preload: Vec<u8>,
}

/// The tree's files: extensions, each with folders, each with names, every list ended by an
/// empty string; a single space stands for none.
fn entries(tree: &[u8]) -> io::Result<Vec<Entry>> {
    let mut at = 0;
    let mut entries = Vec::new();
    loop {
        let extension = string(tree, &mut at)?;
        if extension.is_empty() {
            return Ok(entries);
        }
        loop {
            let folder = string(tree, &mut at)?;
            if folder.is_empty() {
                break;
            }
            loop {
                let name = string(tree, &mut at)?;
                if name.is_empty() {
                    break;
                }
                let fixed = take(tree, &mut at, 18)?;
                let half = |at: usize| u16::from_le_bytes([fixed[at], fixed[at + 1]]);
                let word = |at: usize| {
                    u32::from_le_bytes([fixed[at], fixed[at + 1], fixed[at + 2], fixed[at + 3]])
                };
                let preload = take(tree, &mut at, usize::from(half(4)))?.to_vec();
                let mut path = String::new();
                if folder != " " {
                    path.push_str(&folder);
                    path.push('/');
                }
                path.push_str(&name);
                if extension != " " {
                    path.push('.');
                    path.push_str(&extension);
                }
                entries.push(Entry {
                    path,
                    archive: half(6),
                    offset: word(8),
                    length: word(12),
                    preload,
                });
            }
        }
    }
}

/// A string ended by a zero byte.
fn string(tree: &[u8], at: &mut usize) -> io::Result<String> {
    let rest = tree.get(*at..).ok_or_else(|| broken("a tree cut short"))?;
    let end = rest
        .iter()
        .position(|byte| *byte == 0)
        .ok_or_else(|| broken("a tree cut short"))?;
    *at += end + 1;
    Ok(String::from_utf8_lossy(&rest[..end]).into_owned())
}

fn take<'a>(tree: &'a [u8], at: &mut usize, count: usize) -> io::Result<&'a [u8]> {
    let bytes = tree
        .get(*at..*at + count)
        .ok_or_else(|| broken("a tree cut short"))?;
    *at += count;
    Ok(bytes)
}

fn archive_path(csgo: &Path, archive: u16) -> io::Result<PathBuf> {
    if archive > 999 {
        return Err(broken("an archive number past 999"));
    }
    Ok(csgo.join(format!("pak01_{archive:03}.vpk")))
}

/// `length` bytes at `offset`; past the file's end is a failed read.
fn read_at(file: &mut File, offset: u64, length: u32) -> io::Result<Vec<u8>> {
    if length > MOST_BYTES {
        return Err(broken("a file too large"));
    }
    if offset + u64::from(length) > file.metadata()?.len() {
        return Err(broken("a file past its archive's end"));
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = vec![0; length as usize];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn broken(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

#[cfg(test)]
mod tests;
