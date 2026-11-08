//! The friend check, "Prime?" (04 §8.5): a mark only, never a filter. A Prime player with a
//! friend without a sign of Prime on the same server may have joined that friend's match.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::finder::{LIST_FRESH_MS, MapCommand, MapContext, MapFinder, MapRequest, joinable};
use super::servers::compare_servers;
use crate::map_store::FriendList;
use crate::steam::presence::{GameServerId, Presence};
use crate::steam::requests::SteamError;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// Checks one run may make that ask Steam anything: about 12 requests on top of a round's
/// 30, where checking a crowd of 40 Prime players at once would add several times that
/// (04 §8.5).
pub const CHECKS_PER_ROUND: usize = 4;

/// Friends lists kept for the check, counted in ids: near 1 MB in the store at about 20
/// bytes an id, inside its 5 MB with every other list full (04 §8.5).
pub const FRIEND_LISTS_MAX_IDS: usize = 50_000;

/// What the check found of a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The list is open and no friend shows there: most likely matchmaking put them there.
    Alone,
    /// Every friend there shows a sign of Prime too.
    PrimeFriends,
    /// No key, a closed list, or not checked yet.
    Unknown,
    /// A friend there shows no sign of Prime.
    Friend,
}

/// Why a verdict is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Not checked yet; it comes within the next rounds.
    Pending,
    /// Only a key reads other people's lists.
    NoKey,
    /// The list is closed.
    Closed,
}

/// A finding: a verdict, and for an unknown one its reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// The verdict.
    pub verdict: Verdict,
    /// Why it is unknown.
    pub reason: Option<Reason>,
}

impl Check {
    const fn unknown(reason: Reason) -> Self {
        Self {
            verdict: Verdict::Unknown,
            reason: Some(reason),
        }
    }

    const fn pending(has_key: bool) -> Self {
        Self::unknown(if has_key {
            Reason::Pending
        } else {
            Reason::NoKey
        })
    }

    /// `{verdict, reason}`, as the journal's connect record carries it (03 §13).
    #[must_use]
    pub fn to_json(&self) -> Value {
        let verdict = match self.verdict {
            Verdict::Alone => "alone",
            Verdict::PrimeFriends => "prime-friends",
            Verdict::Unknown => "unknown",
            Verdict::Friend => "friend",
        };
        let reason = self.reason.map(|reason| match reason {
            Reason::Pending => "pending",
            Reason::NoKey => "no-key",
            Reason::Closed => "closed",
        });
        json!({ "verdict": verdict, "reason": reason })
    }

    /// The server's best player answer wins (04 §8.5): alone, Prime friends, pending, no key,
    /// closed, then a friend without Prime.
    const fn rank(self) -> u8 {
        match (self.reason, self.verdict) {
            (Some(Reason::Pending), _) => 2,
            (Some(Reason::NoKey), _) => 3,
            (Some(Reason::Closed), _) => 4,
            (None, Verdict::Alone) => 0,
            (None, Verdict::PrimeFriends) => 1,
            (None, Verdict::Friend) => 5,
            (None, Verdict::Unknown) => 6,
        }
    }

    const fn settles(self) -> bool {
        matches!(self.verdict, Verdict::Alone | Verdict::PrimeFriends)
    }
}

/// The best of a server's Prime players' findings; pending or no key when there is none.
pub fn best(checks: impl IntoIterator<Item = Check>, has_key: bool) -> Check {
    checks
        .into_iter()
        .min_by_key(|check| check.rank())
        .unwrap_or(Check::pending(has_key))
}

/// The findings, and the run under way.
#[derive(Debug, Default)]
pub struct Checks {
    found: HashMap<SteamId64, (GameServerId, Check)>,
    run: Option<Run>,
}

#[derive(Debug)]
struct Run {
    due: Vec<(SteamId64, GameServerId)>,
    next: usize,
    asked: usize,
    settled: HashSet<GameServerId>,
    step: Option<Step>,
}

#[derive(Debug, Clone, Copy)]
enum Step {
    List {
        number: u64,
        player: SteamId64,
        server: GameServerId,
    },
    Presence {
        number: u64,
        player: SteamId64,
        server: GameServerId,
        friends: usize,
    },
}

impl Checks {
    /// A player's finding on `server`: a check made on another server says nothing here.
    #[must_use]
    pub fn of(&self, player: SteamId64, server: GameServerId, has_key: bool) -> Check {
        match self.found.get(&player) {
            Some((checked_on, check)) if *checked_on == server => *check,
            _ => Check::pending(has_key),
        }
    }

    /// A finding holds while its player stays on that server: it goes when the player is
    /// answered on another server, or is no longer polled; a player polled but unanswered
    /// keeps it (04 §8.5).
    pub fn keep(&mut self, presences: &[(SteamId64, Presence)], polled: &[SteamId64]) {
        self.found.retain(|player, (server, _)| {
            match presences.iter().find(|(id, _)| id == player) {
                Some((_, presence)) => presence.server_id == Some(*server),
                None => polled.contains(player),
            }
        });
    }

    fn settles(&self, player: SteamId64, server: GameServerId) -> bool {
        self.found
            .get(&player)
            .is_some_and(|(on, check)| *on == server && check.settles())
    }
}

impl MapFinder {
    /// Starts the checks after a round with answers, in the background; a run still under
    /// way takes the new round's turn (04 §8.5).
    pub(super) fn start_checks(&mut self, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        if self.checks.run.is_some() {
            return Vec::new();
        }
        let mut settled = HashSet::new();
        let due = self.checks_due(ctx, &mut settled);
        if due.is_empty() {
            return Vec::new();
        }
        self.checks.run = Some(Run {
            due,
            next: 0,
            asked: 0,
            settled,
            step: None,
        });
        self.next_check(ctx)
    }

    /// The players due: Prime players on known servers, servers best to join first, whose
    /// last check was not made on the server they are on now; a server one of whose Prime
    /// players is alone or among Prime friends needs no more.
    fn checks_due(
        &self,
        ctx: &MapContext<'_>,
        settled: &mut HashSet<GameServerId>,
    ) -> Vec<(SteamId64, GameServerId)> {
        let mut servers = self.servers_known().to_vec();
        servers.sort_by(|a, b| {
            joinable(b, ctx.location)
                .cmp(&joinable(a, ctx.location))
                .then_with(|| compare_servers(a, b))
        });
        let mut due = Vec::new();
        for server in &servers {
            let primes: Vec<SteamId64> = server
                .players
                .iter()
                .filter(|player| player.prime)
                .map(|player| player.steamid)
                .collect();
            if primes
                .iter()
                .any(|player| self.checks.settles(*player, server.server_id))
            {
                settled.insert(server.server_id);
                continue;
            }
            for player in primes {
                if self.checks.found.get(&player).map(|(on, _)| *on) != Some(server.server_id) {
                    due.push((player, server.server_id));
                }
            }
        }
        due
    }

    /// The next check of the run, or the run's end.
    fn next_check(&mut self, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        loop {
            let Some(run) = self.checks.run.as_mut() else {
                return Vec::new();
            };
            if run.asked >= CHECKS_PER_ROUND || run.next >= run.due.len() {
                self.checks.run = None;
                return vec![MapCommand::Changed];
            }
            let (player, server) = run.due[run.next];
            run.next += 1;
            if run.settled.contains(&server) {
                continue;
            }
            let list = self
                .store
                .friend_lists
                .iter()
                .find(|(id, list)| *id == player && ctx.now.0 - list.at.0 < LIST_FRESH_MS)
                .map(|(_, list)| list.ids.clone());
            if let Some(ids) = list {
                return self.check_with(ctx, player, server, &ids, false);
            }
            let number = self.next_request_number();
            if let Some(run) = self.checks.run.as_mut() {
                run.step = Some(Step::List {
                    number,
                    player,
                    server,
                });
            }
            return vec![MapCommand::ReadFriends {
                request: MapRequest::Check(number),
                whose: player,
            }];
        }
    }

    /// With the player's list: a closed one leaves them unknown and asks nothing more;
    /// otherwise where the friends are is asked.
    fn check_with(
        &mut self,
        ctx: &MapContext<'_>,
        player: SteamId64,
        server: GameServerId,
        ids: &[SteamId64],
        read_now: bool,
    ) -> Vec<MapCommand> {
        if ids.is_empty() {
            self.checks
                .found
                .insert(player, (server, Check::unknown(Reason::Closed)));
            if let Some(run) = self.checks.run.as_mut() {
                run.asked += usize::from(read_now);
                run.step = None;
            }
            return self.next_check(ctx);
        }
        let number = self.next_request_number();
        if let Some(run) = self.checks.run.as_mut() {
            run.step = Some(Step::Presence {
                number,
                player,
                server,
                friends: ids.len(),
            });
        }
        vec![MapCommand::AskPresence {
            request: MapRequest::Check(number),
            ids: ids.to_vec(),
        }]
    }

    /// A friends list read for the check. A closed list is kept for a day as closed; a read
    /// that failed is kept as nothing, so the player is checked again later (1.0; 04 §14,
    /// smell 10).
    pub(super) fn check_list_read(
        &mut self,
        ctx: &MapContext<'_>,
        number: u64,
        result: Result<Vec<SteamId64>, SteamError>,
    ) -> Vec<MapCommand> {
        let Some(Step::List { player, server, .. }) = self
            .checks
            .run
            .as_ref()
            .and_then(|run| run.step)
            .filter(|step| matches!(step, Step::List { number: n, .. } if *n == number))
        else {
            return Vec::new();
        };
        let ids = match result {
            Ok(ids) => ids,
            Err(SteamError::PrivateFriendsList) => Vec::new(),
            Err(_) => {
                if let Some(run) = self.checks.run.as_mut() {
                    run.asked += 1;
                    run.step = None;
                }
                return self.next_check(ctx);
            }
        };
        self.keep_list(player, ids.clone(), ctx.now);
        self.check_with(ctx, player, server, &ids, true)
    }

    /// Where the friends are (04 §8.5): a friend there without a sign of Prime is "friend";
    /// otherwise, when every friend was answered, "prime-friends" with a friend there and
    /// "alone" without. A friend unanswered leaves no verdict.
    pub(super) fn check_answered(
        &mut self,
        ctx: &MapContext<'_>,
        number: u64,
        presences: &[(SteamId64, Presence)],
    ) -> Vec<MapCommand> {
        let Some(Step::Presence {
            player,
            server,
            friends,
            ..
        }) = self
            .checks
            .run
            .as_ref()
            .and_then(|run| run.step)
            .filter(|step| matches!(step, Step::Presence { number: n, .. } if *n == number))
        else {
            return Vec::new();
        };
        // A friend's sign of Prime is remembered like any other (owner's decision of
        // 2026-11-08; 0.9.7 left these out, with no reason recorded).
        if self.remember_prime(presences, ctx.now) > 0 {
            self.changed_store(ctx.now);
        }
        let there: Vec<&(SteamId64, Presence)> = presences
            .iter()
            .filter(|(_, friend)| friend.server_id == Some(server))
            .collect();
        let verdict = if there.iter().any(|(id, friend)| !self.is_prime(*id, friend)) {
            Some(Verdict::Friend)
        } else if presences.len() >= friends {
            Some(if there.is_empty() {
                Verdict::Alone
            } else {
                Verdict::PrimeFriends
            })
        } else {
            None
        };
        if let Some(verdict) = verdict {
            self.checks.found.insert(
                player,
                (
                    server,
                    Check {
                        verdict,
                        reason: None,
                    },
                ),
            );
        }
        let settles = self.checks.settles(player, server);
        if let Some(run) = self.checks.run.as_mut() {
            run.asked += 1;
            run.step = None;
            if settles {
                run.settled.insert(server);
            }
        }
        self.next_check(ctx)
    }

    /// Keeps a list read now among the newest, and prunes (04 §8.5).
    fn keep_list(&mut self, player: SteamId64, mut ids: Vec<SteamId64>, now: UnixMs) {
        let mut seen = HashSet::new();
        ids.retain(|id| seen.insert(*id));
        self.store.friend_lists.retain(|(id, _)| *id != player);
        self.store
            .friend_lists
            .push((player, FriendList { at: now, ids }));
        prune_lists(&mut self.store.friend_lists, now);
        self.changed_store(now);
    }
}

/// Drops the lists read longest ago while they are stale or the ids are too many (04 §8.5).
pub fn prune_lists(lists: &mut Vec<(SteamId64, FriendList)>, now: UnixMs) {
    let mut total: usize = lists.iter().map(|(_, list)| list.ids.len()).sum();
    let mut drop = 0;
    for (_, list) in lists.iter() {
        let stale = now.0 - list.at.0 >= LIST_FRESH_MS;
        if !stale && total <= FRIEND_LISTS_MAX_IDS {
            break;
        }
        total -= list.ids.len();
        drop += 1;
    }
    lists.drain(..drop);
}

impl Check {
    /// The verdict's word, as the journal's connect record carries it (04 §11.5).
    #[must_use]
    pub const fn verdict_str(&self) -> &'static str {
        match self.verdict {
            Verdict::Alone => "alone",
            Verdict::PrimeFriends => "prime-friends",
            Verdict::Unknown => "unknown",
            Verdict::Friend => "friend",
        }
    }
}
