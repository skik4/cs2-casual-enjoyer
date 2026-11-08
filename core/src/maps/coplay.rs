//! Steam's "recently played with" file, `<Steam>\config\coplay_<SteamID64>.vdf` (08): the
//! players of the user's own casual matches, as seeds for the pool.
//!
//! An entry carries a player, a game and a time, and nothing of the mode, map or server.
//! Steam writes the file during play, every minute or two, stamping the players still there
//! anew (measured 2026-11-08). So the entries that change while CS2 shows the user in a
//! casual match are that match's players, and they become seeds, each checked once (owner's
//! decision of 2026-11-08); no entry is tied to a match by its time.

use crate::join::Record;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// CS2's game id in the file.
const CS2: u64 = 730;

/// One entry of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The player.
    pub player: SteamId64,
    /// The game: 730 for CS2.
    pub game_id: u64,
    /// When the user last played with them, to the second.
    pub played_at: UnixMs,
}

/// A value of binary `KeyValues`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Section(Vec<(String, Node)>),
    Uint64(u64),
    Int32(i32),
    Text(String),
}

/// Reads the file's entries (08, "Format"): `coplay` → `"0"`…`"99"` → `SteamID` (uint64),
/// `gameid` (uint64), `Playtime` (int32, Unix seconds). None for bytes that are not binary
/// `KeyValues`; entries without a valid id or time are left out.
#[must_use]
pub fn parse(bytes: &[u8]) -> Option<Vec<Entry>> {
    let mut at = 0;
    let root = section(bytes, &mut at, 0)?;
    let Node::Section(root) = root else {
        return None;
    };
    let coplay = root
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("coplay"))?;
    let Node::Section(players) = &coplay.1 else {
        return None;
    };
    Some(
        players
            .iter()
            .filter_map(|(_, player)| {
                let Node::Section(fields) = player else {
                    return None;
                };
                let field = |name: &str| {
                    fields
                        .iter()
                        .find(|(key, _)| key.eq_ignore_ascii_case(name))
                        .map(|(_, value)| value)
                };
                let Some(Node::Uint64(id)) = field("SteamID") else {
                    return None;
                };
                let Some(Node::Int32(played)) = field("Playtime") else {
                    return None;
                };
                let game_id = match field("gameid") {
                    Some(Node::Uint64(game)) => *game,
                    _ => 0,
                };
                Some(Entry {
                    player: SteamId64::parse(&id.to_string())?,
                    game_id,
                    played_at: UnixMs::from_secs(i64::from(*played)),
                })
            })
            .collect(),
    )
}

/// Nesting deeper than this is no coplay file.
const MAX_DEPTH: usize = 8;

/// The pairs up to the section's end (`0x08`) or the input's end at the top.
fn section(bytes: &[u8], at: &mut usize, depth: usize) -> Option<Node> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut pairs = Vec::new();
    loop {
        let Some(&kind) = bytes.get(*at) else {
            return (depth == 0).then_some(Node::Section(pairs));
        };
        *at += 1;
        if kind == 0x08 {
            return Some(Node::Section(pairs));
        }
        let key = text(bytes, at)?;
        let value = match kind {
            0x00 => section(bytes, at, depth + 1)?,
            0x01 => Node::Text(text(bytes, at)?),
            0x02 => Node::Int32(i32::from_le_bytes(take(bytes, at)?)),
            0x07 => Node::Uint64(u64::from_le_bytes(take(bytes, at)?)),
            _ => return None,
        };
        pairs.push((key, value));
    }
}

/// A NUL-terminated string.
fn text(bytes: &[u8], at: &mut usize) -> Option<String> {
    let end = bytes[*at..].iter().position(|byte| *byte == 0)?;
    let text = String::from_utf8_lossy(&bytes[*at..*at + end]).into_owned();
    *at += end + 1;
    Some(text)
}

/// `N` bytes.
fn take<const N: usize>(bytes: &[u8], at: &mut usize) -> Option<[u8; N]> {
    let value = bytes.get(*at..*at + N)?.try_into().ok()?;
    *at += N;
    Some(value)
}

/// The entries the last read, `known`, did not have: a player new to the file, or one Steam
/// stamped anew (08, B2). A run's first read has nothing to go by, so nothing in it is new:
/// it is only the baseline.
#[must_use]
pub fn changed(entries: &[Entry], known: Option<&[Entry]>) -> Vec<Entry> {
    let Some(known) = known else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|entry| !known.contains(entry))
        .copied()
        .collect()
}

/// The players of `changed` to take as seeds (08, B2): CS2's entries, neither the user nor
/// a friend or fake friend, whom the rounds ask about anyway; each once.
#[must_use]
pub fn players(
    changed: &[Entry],
    user: Option<SteamId64>,
    friends: &[SteamId64],
) -> Vec<SteamId64> {
    let mut players = Vec::new();
    for entry in changed {
        if entry.game_id == CS2
            && Some(entry.player) != user
            && !friends.contains(&entry.player)
            && !players.contains(&entry.player)
        {
            players.push(entry.player);
        }
    }
    players
}

/// The journal's record of a read (08, B4): how many entries, how many of CS2, how many
/// changed since the last read, and how many players became seeds; the `seeds` records of
/// their checks tell how many joined the pool.
#[must_use]
pub fn record(now: UnixMs, entries: &[Entry], changed: usize, seeds: usize) -> Record {
    Record::new(now, "coplay")
        .with("entries", entries.len())
        .with(
            "cs2",
            entries.iter().filter(|entry| entry.game_id == CS2).count(),
        )
        .with("new", changed)
        .with("seeds", seeds)
}

#[cfg(test)]
mod tests;
