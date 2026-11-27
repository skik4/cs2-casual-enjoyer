//! Casual's maps and their names, from CS2's own files (05 §2.1).

use crate::keyvalues::{self, Block, Value};

use super::labels::MapNames;

/// Casual's maps on the official servers, in the template's order: `gameTypes` → `classic` →
/// `gameModes` → `casual` → `mapgroupsMP` → `template#include`, that template's map groups
/// under `templates#include`, and each group's `maps` under `mapgroups`. `None` when the
/// file gives no map.
#[must_use]
pub fn rotation(gamemodes: &str) -> Option<Vec<String>> {
    let parsed = keyvalues::parse(gamemodes.strip_prefix('\u{feff}').unwrap_or(gamemodes));
    // The file's one root block, "GameModes.txt" in CS2 1.42.0.1.
    let root = parsed.entries().find_map(|(_, value)| match value {
        Value::Block(block) => Some(block),
        Value::Text(_) => None,
    })?;
    let template = path(
        root,
        &["gameTypes", "classic", "gameModes", "casual", "mapgroupsMP"],
    )?
    .text("template#include")?;
    let groups = path(root, &["templates#include", template])?;
    let mapgroups = root.block("mapgroups")?;
    let mut maps: Vec<String> = Vec::new();
    for (group, _) in groups.entries() {
        let Some(listed) = mapgroups.block(group).and_then(|group| group.block("maps")) else {
            continue;
        };
        for (map, _) in listed.entries() {
            if !map.is_empty() && !maps.iter().any(|seen| seen.eq_ignore_ascii_case(map)) {
                maps.push(map.to_owned());
            }
        }
    }
    (!maps.is_empty()).then_some(maps)
}

fn path<'a>(mut block: &'a Block, keys: &[&str]) -> Option<&'a Block> {
    for key in keys {
        block = block.block(key)?;
    }
    Some(block)
}

/// Casual's maps and the maps' names, once CS2's files are read. Each file counts on its
/// own (05 §2.1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CasualMaps {
    rotation: Option<Vec<String>>,
    names: MapNames,
}

impl CasualMaps {
    /// From the texts of `gamemodes.txt` and `resource/csgo_english.txt`, either missing.
    #[must_use]
    pub fn read(gamemodes: Option<&str>, names: Option<&str>) -> Self {
        Self {
            rotation: gamemodes.and_then(rotation),
            names: names.map(MapNames::read).unwrap_or_default(),
        }
    }

    /// The maps' names.
    #[must_use]
    pub const fn names(&self) -> &MapNames {
        &self.names
    }

    /// CS2's rotation, when `gamemodes.txt` gave one.
    #[must_use]
    pub fn rotation(&self) -> Option<&[String]> {
        self.rotation.as_deref()
    }

    /// Whether casual's maps came from `gamemodes.txt`.
    #[must_use]
    pub const fn from_cs2(&self) -> bool {
        self.rotation.is_some()
    }

    /// Casual's maps: CS2's rotation, else the maps of the servers shown, in their names'
    /// order.
    #[must_use]
    pub fn maps<'a>(&self, shown: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        if let Some(rotation) = &self.rotation {
            return rotation.clone();
        }
        let mut maps: Vec<String> = Vec::new();
        for map in shown {
            if !maps.iter().any(|seen| seen == map) {
                maps.push(map.to_owned());
            }
        }
        maps.sort_by_cached_key(|map| (self.names.label(map), map.clone()));
        maps
    }
}

#[cfg(test)]
mod tests;
