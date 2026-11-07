//! Servers, built from the players on them (04 §7).

use std::cmp::Ordering;

use crate::steam::presence::{GameServerId, Presence, is_match_over, rounds_played};
use crate::steam::rich_presence::Connect;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// A player on a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerPlayer {
    /// The player's account.
    pub steamid: SteamId64,
    /// Their name.
    pub persona_name: String,
    /// Their checked connect, when they offer one.
    pub connect: Option<Connect>,
    /// Whether they count as Prime: a sign now, or remembered (04 §8.2).
    pub prime: bool,
}

/// An official casual server, as its players show it (04 §7.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    /// The server's account.
    pub server_id: GameServerId,
    /// The speaker's map.
    pub map: String,
    /// The score as Steam shows it; none when no rounds are known.
    pub score: Option<String>,
    /// Rounds played.
    pub rounds: Option<u32>,
    /// A side has won: the server is about to load another map.
    pub over: bool,
    /// A current player shows a connect (04 §3.5).
    pub free_slot: bool,
    /// How many current players count as Prime.
    pub prime_players: usize,
    /// The current players: those on the speaker's map.
    pub players: Vec<ServerPlayer>,
}

/// Best to join first (04 §7.6): a running match before a finished one, a free slot first,
/// then fewer rounds played, so the freshest match comes first.
#[must_use]
pub fn compare_servers(a: &Server, b: &Server) -> Ordering {
    a.over
        .cmp(&b.over)
        .then(b.free_slot.cmp(&a.free_slot))
        .then(a.rounds.unwrap_or(0).cmp(&b.rounds.unwrap_or(0)))
}

struct Entry<'a> {
    id: SteamId64,
    player: &'a Presence,
    since: UnixMs,
    over: bool,
    rounds: Option<u32>,
}

/// Groups the official players that have a server and a map by server (04 §7.1, §7.2).
///
/// A server keeps its id when its match ends and it loads the next map, so its players can
/// disagree for a while. The player whose status changed last speaks for it; on a tie a
/// running match beats a finished one, then more rounds. The server's map is the speaker's,
/// and players still showing another map are left out. Among those left, the one with the
/// most rounds gives the score and whether the match is over.
pub fn build_servers<'a>(
    presences: impl IntoIterator<Item = (SteamId64, &'a Presence)>,
    status_since: impl Fn(SteamId64) -> Option<UnixMs>,
    is_prime: impl Fn(SteamId64, &Presence) -> bool,
) -> Vec<Server> {
    let mut by_server: Vec<(GameServerId, Vec<Entry<'a>>)> = Vec::new();
    for (id, player) in presences {
        let (true, Some(server), Some(_)) = (player.official, player.server_id, &player.map) else {
            continue;
        };
        let entry = Entry {
            id,
            player,
            since: status_since(id).unwrap_or_default(),
            over: player.score.as_deref().is_some_and(is_match_over),
            rounds: player.score.as_deref().and_then(rounds_played),
        };
        match by_server.iter_mut().find(|(known, _)| *known == server) {
            Some((_, entries)) => entries.push(entry),
            None => by_server.push((server, vec![entry])),
        }
    }
    by_server
        .into_iter()
        .filter_map(|(server_id, entries)| {
            let speaker = entries.iter().min_by(|a, b| {
                b.since
                    .cmp(&a.since)
                    .then(a.over.cmp(&b.over))
                    .then(rank(b.rounds).cmp(&rank(a.rounds)))
            })?;
            let map = speaker.player.map.clone().unwrap_or_default();
            let current: Vec<&Entry<'_>> = entries
                .iter()
                .filter(|entry| entry.player.map.as_deref() == Some(map.as_str()))
                .collect();
            let furthest = current
                .iter()
                .copied()
                .fold(None::<&Entry<'_>>, |best, entry| match best {
                    Some(best) if rank(entry.rounds) <= rank(best.rounds) => Some(best),
                    _ => Some(entry),
                })?;
            let players: Vec<ServerPlayer> = current
                .iter()
                .map(|entry| ServerPlayer {
                    steamid: entry.id,
                    persona_name: entry.player.persona_name.clone(),
                    connect: entry.player.connect.clone(),
                    prime: is_prime(entry.id, entry.player),
                })
                .collect();
            Some(Server {
                server_id,
                map,
                score: furthest.rounds.and(furthest.player.score.clone()),
                rounds: furthest.rounds,
                over: furthest.over,
                free_slot: current.iter().any(|entry| entry.player.connect.is_some()),
                prime_players: players.iter().filter(|player| player.prime).count(),
                players,
            })
        })
        .collect()
}

/// Rounds for comparing: unknown below none played.
fn rank(rounds: Option<u32>) -> i64 {
    rounds.map_or(-1, i64::from)
}

/// A map in the list, with its counts (04 §7.6, §8.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapEntry {
    /// The map's code.
    pub map: String,
    /// Shown servers.
    pub servers: usize,
    /// Joinable servers with a free slot.
    pub free_servers: usize,
    /// Servers with a player who counts as Prime.
    pub prime_servers: usize,
}

/// The maps of the shown servers (04 §7.6): more joinable servers with a free slot first,
/// then more servers, then by name.
pub fn maps<'a>(
    shown: impl IntoIterator<Item = &'a Server>,
    joinable: impl Fn(&Server) -> bool,
    label: impl Fn(&str) -> String,
) -> Vec<MapEntry> {
    let mut maps: Vec<MapEntry> = Vec::new();
    for server in shown {
        let index = maps
            .iter()
            .position(|entry| entry.map == server.map)
            .unwrap_or_else(|| {
                maps.push(MapEntry {
                    map: server.map.clone(),
                    servers: 0,
                    free_servers: 0,
                    prime_servers: 0,
                });
                maps.len() - 1
            });
        let entry = &mut maps[index];
        entry.servers += 1;
        if joinable(server) && server.free_slot {
            entry.free_servers += 1;
        }
        if server.prime_players > 0 {
            entry.prime_servers += 1;
        }
    }
    maps.sort_by(|a, b| {
        b.free_servers
            .cmp(&a.free_servers)
            .then(b.servers.cmp(&a.servers))
            .then_with(|| label(&a.map).cmp(&label(&b.map)))
    });
    maps
}

#[cfg(test)]
mod tests;
