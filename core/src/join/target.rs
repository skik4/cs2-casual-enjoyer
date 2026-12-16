//! What one snapshot says of the user and of the target (03 §4.1, §4.4, §7).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde_json::{Value, json};

use super::{JoinId, MapSource};
use crate::gsi_state::UserState;
use crate::steam::presence::{Account, GameServerId, Presence, is_match_over};
use crate::steam::rich_presence::Connect;
use crate::steam_id::SteamId64;

/// What Steam said about each id asked; absent is unanswered (06 §5.1).
pub type Answer = BTreeMap<SteamId64, Option<Account>>;

/// The facts of an id: none when Steam could not be asked about it. An account Steam has
/// no record of reads as not in CS2, not as unknown (03 §4.1).
pub(super) fn presence_of(answer: &Answer, id: SteamId64) -> Option<Presence> {
    let account = answer.get(&id)?;
    Some(Presence::of(
        account.as_ref().unwrap_or(&Account::default()),
    ))
}

/// The target as one snapshot shows it.
#[derive(Debug, Clone)]
pub(super) struct TargetView {
    /// The friend's Steam name, or the label of a map, server or lobby attempt.
    pub name: Option<String>,
    /// Something to join: a friend in a running casual match, or a joinable player left.
    pub supported: bool,
    /// The connect to send, checked (06 §10.4).
    pub connect: Option<Connect>,
    /// The player the connect belongs to.
    pub join_as: Option<SteamId64>,
    /// The status key, for the journal.
    pub status_key: Option<String>,
    /// The Prime facts, for the journal of map, server and lobby attempts.
    pub prime: Option<Value>,
    /// How to tell the user has joined.
    pub joined: JoinedWhen,
}

/// The "is joined" rule of the target (03 §4.4).
#[derive(Debug, Clone)]
pub(super) enum JoinedWhen {
    /// On the friend's server; neither side reporting one does not count.
    Friend(Option<GameServerId>),
    /// On one of those servers (09 LB-2: the lobby server and its ties).
    Servers(Vec<GameServerId>),
    /// In a casual match on one of the maps.
    Maps {
        maps: Vec<String>,
        /// The servers of the running players.
        servers: HashSet<GameServerId>,
        /// Excluded servers: on one of them, as Steam shows it, the user has not joined
        /// (04 §7.7; owner, 2026-12-16). Steam shows a join about 2 s after the connect
        /// (03 §6.1, measured 2026-10-25); a longer lag on a same-map move is unverified (03 §4.4).
        away: BTreeSet<GameServerId>,
    },
}

impl TargetView {
    /// Whether the user is where the attempt wanted (03 §4.4). CS2 knows its map and mode at
    /// once, while Steam keeps the old ones for a while after the match ends.
    pub fn is_joined(&self, user: &Presence, state: Option<&UserState>) -> bool {
        match &self.joined {
            JoinedWhen::Friend(server) => user.server_id.is_some() && user.server_id == *server,
            JoinedWhen::Servers(servers) => user
                .server_id
                .is_some_and(|server| servers.contains(&server)),
            JoinedWhen::Maps {
                maps,
                servers,
                away,
            } => {
                if user.server_id.is_some_and(|server| away.contains(&server)) {
                    return false;
                }
                if let Some(map) = state.and_then(|state| state.map.as_ref()) {
                    return map.mode.as_deref() == Some("casual")
                        && maps.contains(&map.name)
                        && map.phase.as_deref() != Some("gameover");
                }
                let Some(server) = user.server_id else {
                    return false;
                };
                // A final score: the user is on a server about to load another map.
                if user.score.as_deref().is_some_and(is_match_over) {
                    return false;
                }
                servers.contains(&server)
                    || (user.official && user.map.as_ref().is_some_and(|map| maps.contains(map)))
            }
        }
    }
}

/// A friend's target: the user and the friend share one request (03 §4.1). Either side
/// unanswered makes the whole snapshot unknown. A join on the lobby maps counts the friend
/// only on one of Valve's servers on one of `maps` (02 JC-4).
pub(super) fn friend(
    answer: &Answer,
    user: SteamId64,
    friend: SteamId64,
    maps: Option<&[String]>,
) -> Option<(Presence, TargetView)> {
    let user = presence_of(answer, user)?;
    let them = presence_of(answer, friend)?;
    let view = TargetView {
        name: Some(them.persona_name.clone()).filter(|name| !name.is_empty()),
        supported: them.in_supported_mode
            && maps.is_none_or(|maps| {
                them.official && them.map.as_ref().is_some_and(|map| maps.contains(map))
            }),
        connect: them.connect.clone(),
        join_as: Some(friend),
        status_key: Some(them.status_key.clone()),
        prime: None,
        joined: JoinedWhen::Friend(them.server_id),
    };
    Some((user, view))
}

/// A map, server or lobby target (03 §7; 09 LB-4, LB-5): the first joinable player who shows a
/// connect, players coming best server first.
pub(super) fn maps(
    answer: &Answer,
    user: SteamId64,
    candidates: &[SteamId64],
    join: &JoinId,
    source: &dyn MapSource,
    state: Option<&UserState>,
) -> Option<(Presence, TargetView)> {
    let user_presence = presence_of(answer, user)?;
    let maps = source.maps(join);
    let targets = source.servers(join);
    let on_map: Vec<(SteamId64, Presence)> = candidates
        .iter()
        .filter_map(|id| Some((*id, presence_of(answer, *id)?)))
        .filter(|(_, player)| {
            player.official
                && player.map.as_ref().is_some_and(|map| maps.contains(map))
                && (targets.is_empty()
                    || player
                        .server_id
                        .is_some_and(|server| targets.contains(&server)))
        })
        .collect();
    let rules = source.prime(join);
    // A server the user picked is joined whatever "Prime only" says.
    let prime_only = targets.is_empty() && rules.is_some_and(|rules| rules.only);
    let mut prime_on_server: BTreeMap<Option<GameServerId>, u64> = BTreeMap::new();
    if rules.is_some() {
        for (_, player) in &on_map {
            if player.prime_sign {
                *prime_on_server.entry(player.server_id).or_default() += 1;
            }
        }
    }
    let own_server = if state.is_some_and(|state| !state.in_match()) {
        None
    } else {
        user_presence.server_id
    };
    // Excluded servers, and with "Prime only" those counted not Prime, even when a
    // candidate moved onto them (04 §7.7, §8.6).
    let pass_over = source.passes_over(join);
    let not_prime_here: BTreeSet<GameServerId> = if prime_only {
        on_map
            .iter()
            .filter(|(id, _)| pass_over.not_prime_players.contains(id))
            .filter_map(|(_, player)| player.server_id)
            .collect()
    } else {
        BTreeSet::new()
    };
    let passed = |server: Option<GameServerId>| {
        server.is_some_and(|server| {
            pass_over.excluded.contains(&server)
                || (prime_only
                    && (pass_over.not_prime_servers.contains(&server)
                        || not_prime_here.contains(&server)))
        })
    };
    let running: Vec<&(SteamId64, Presence)> = on_map
        .iter()
        .filter(|(_, player)| !passed(player.server_id))
        .filter(|(_, player)| !prime_only || prime_on_server.contains_key(&player.server_id))
        .filter(|(_, player)| !player.score.as_deref().is_some_and(is_match_over))
        .collect();
    let joinable: Vec<&&(SteamId64, Presence)> = running
        .iter()
        .filter(|(_, player)| own_server.is_none() || player.server_id != own_server)
        .collect();
    let servers = running
        .iter()
        .filter_map(|(_, player)| player.server_id)
        .collect();
    let pick = joinable.iter().find(|(_, player)| player.connect.is_some());
    let prime = rules.map(|rules| {
        let mut facts = json!({
            "only": prime_only,
            "players": pick.map_or(0, |(_, player)| prime_on_server.get(&player.server_id).copied().unwrap_or(0)),
        });
        if rules.checks {
            facts["check"] = pick
                .and_then(|(_, player)| source.verdict(join, player.server_id?))
                .unwrap_or(Value::Null);
        }
        facts
    });
    let view = TargetView {
        name: source.label(join),
        supported: !joinable.is_empty(),
        connect: pick.and_then(|(_, player)| player.connect.clone()),
        join_as: pick.map(|(id, _)| *id),
        status_key: pick.map(|(id, player)| format!("{id}\n{}", player.status_key)),
        prime,
        joined: if targets.is_empty() {
            JoinedWhen::Maps {
                maps,
                servers,
                away: pass_over.excluded.clone(),
            }
        } else {
            JoinedWhen::Servers(targets)
        },
    };
    Some((user_presence, view))
}
