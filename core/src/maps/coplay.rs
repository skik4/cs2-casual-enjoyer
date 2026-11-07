//! Steam's "recently played with" file, `<Steam>\config\coplay_<SteamID64>.vdf` (08): the
//! players of the user's own casual matches, as candidates for the pool.
//!
//! An entry carries a player, a game and a time, and nothing of the mode, map or server, so
//! it is tied to a casual match of the user's by its time, against CS2's own states of the
//! run. How close a time must be is set from measurements, not guessed (08; plan, step 5):
//! until then [`TIE_TOLERANCE_MS`] is none, no entry is tied, and each read only goes to the
//! journal with how far its entries lie from the user's match ends.

use crate::gsi_state::UserState;
use crate::join::Record;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// How far an entry's time may lie from the end of a casual match of the user's to count
/// as one of its players: none until measured in the owner's play (08, "Open checks").
pub const TIE_TOLERANCE_MS: Option<i64> = None;

/// How long a candidate is polled before it is dropped unseen (08, step 3).
pub const CANDIDATE_DAY_MS: i64 = 24 * 60 * 60 * 1000;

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

/// The user's casual matches of the run, as CS2 reported them (08, step 2).
#[derive(Debug, Clone, Default)]
pub struct Matches {
    ended: Vec<UnixMs>,
    current: Option<String>,
}

impl Matches {
    /// CS2's state at `now`: a casual match that ends, by a menu, another map, another mode
    /// or CS2 falling silent, is noted with its end.
    pub fn on_state(&mut self, now: UnixMs, state: Option<&UserState>) {
        let casual_map = state
            .filter(|state| state.mode() == Some("casual"))
            .and_then(|state| state.map.as_ref())
            .map(|map| map.name.clone());
        if self.current.is_some() && self.current != casual_map {
            self.ended.push(now);
        }
        self.current = casual_map;
    }

    /// The ends of the casual matches the user left this run.
    #[must_use]
    pub fn ends(&self) -> &[UnixMs] {
        &self.ended
    }
}

/// How far each of `entries` lies from the nearest end of a casual match, in ms; none for
/// an entry with no match end known.
#[must_use]
pub fn distances(entries: &[Entry], matches: &Matches) -> Vec<Option<i64>> {
    entries
        .iter()
        .map(|entry| {
            matches
                .ends()
                .iter()
                .map(|end| entry.played_at.0 - end.0)
                .min_by_key(|distance| distance.abs())
        })
        .collect()
}

/// The entries tied to a casual match of the user's within `tolerance`: CS2's, from this
/// run, neither the user nor a friend (08, step 2).
#[must_use]
pub fn tie(
    entries: &[Entry],
    matches: &Matches,
    tolerance: i64,
    user: Option<SteamId64>,
    friends: &[SteamId64],
) -> Vec<SteamId64> {
    entries
        .iter()
        .zip(distances(entries, matches))
        .filter(|(entry, distance)| {
            entry.game_id == 730
                && Some(entry.player) != user
                && !friends.contains(&entry.player)
                && distance.is_some_and(|distance| distance.abs() <= tolerance)
        })
        .map(|(entry, _)| entry.player)
        .collect()
}

/// The journal's record of a read (08, step 5): how many entries, how many of CS2, how many
/// new since the last read, and how far the new ones lie from the user's match ends, in
/// seconds, which settles the tolerance and when Steam writes the file.
#[must_use]
pub fn record(now: UnixMs, entries: &[Entry], new: &[Entry], matches: &Matches) -> Record {
    let seconds: Vec<serde_json::Value> = distances(new, matches)
        .into_iter()
        .map(|distance| {
            distance.map_or(serde_json::Value::Null, |ms| {
                serde_json::Value::from(ms / 1000)
            })
        })
        .collect();
    Record::new(now, "coplay")
        .with("entries", entries.len())
        .with(
            "cs2",
            entries.iter().filter(|entry| entry.game_id == 730).count(),
        )
        .with("new", new.len())
        .with("matchEnds", matches.ends().len())
        .with("fromMatchEnd", seconds)
}

#[cfg(test)]
mod tests;
