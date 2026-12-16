//! The map finder: who is asked in a round, what the answers make of the pool, the Prime
//! marks and the servers, and which servers a join may take (04 §4 to §8).
//!
//! Sans I/O, as the join engine: the shell answers its presence requests and its friends
//! list reads, and writes the store when told.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

use serde_json::{Map, Value};

use super::checks::{self, Check};
use super::labels::MapNames;
use super::servers::{self, MapEntry, Server, build_servers, compare_servers};
use crate::gsi_state::UserState;
use crate::join::Record;
use crate::location::Location;
use crate::map_store::{MapStore, NotPrimeMark, PoolEntry};
use crate::steam::presence::{Account, GameServerId, Presence};
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// How often a round comes while the finder polls: 0.9.7's 30 s, with no measurement
/// recorded (04, constants).
pub const ROUND_MS: i64 = 30_000;

/// The most ids a round asks about: 30 requests at Steam's 100 ids per request (04 §5.1).
pub const MAX_IDS_PER_ROUND: usize = 3000;

/// A pool player not seen on an official casual server this long is dropped: 0.9.7's 14
/// days, with no recorded reason (04 §4.4).
pub const POOL_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// The pool's bound; the most recently seen stay (04 §4.4).
pub const POOL_MAX: usize = 5000;

/// Players remembered with a sign of Prime; those seen longest ago go first (04 §8.2).
pub const PRIME_MAX: usize = 20_000;

/// Seeds waiting for their first look (04 §4.3).
pub const MAX_SEEDS: usize = 3000;

/// How long a list read counts: a pool player's list is not read again within it, and the
/// friend check trusts a list that long (04 §4.5, §8.5).
pub const LIST_FRESH_MS: i64 = 24 * 60 * 60 * 1000;

/// The store is written at most this often: 0.9.7's 2 s (04 §13.3).
pub const SAVE_AFTER_MS: i64 = 2_000;

/// What the finder asks of the shell.
#[derive(Debug, Clone, PartialEq)]
pub enum MapCommand {
    /// Ask Steam where these players are, with the main credential, and hand the answer to
    /// [`MapFinder::on_presence`].
    AskPresence {
        /// The request.
        request: MapRequest,
        /// The ids, in order.
        ids: Vec<SteamId64>,
    },
    /// Read this player's friends list with the friends-list key, and hand the answer to
    /// [`MapFinder::on_friends_list`].
    ReadFriends {
        /// The request.
        request: MapRequest,
        /// Whose list.
        whose: SteamId64,
    },
    /// Write the store (`adapters/src/map_store_file.rs`).
    Save(Map<String, Value>),
    /// Append this record to the join journal.
    Journal(Record),
    /// Tell the view.
    Changed,
}

/// Which request an answer belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapRequest {
    /// A round (04 §5).
    Round(u64),
    /// A look at new seeds (04 §4.3).
    Seeds(u64),
    /// A friends-list read under way (04 §9): which run and which list.
    List(u64),
    /// A friend check's step (04 §8.5).
    Check(u64),
}

/// What the finder reads of the rest of the core at each event.
#[derive(Debug, Clone, Copy)]
pub struct MapContext<'a> {
    /// The moment.
    pub now: UnixMs,
    /// The user's account, never asked about here.
    pub user: Option<SteamId64>,
    /// A credential is entered and Steam has not turned it down (04 §5.2).
    pub can_ask: bool,
    /// A key that reads friends lists is at hand (04 §9.1).
    pub has_key: bool,
    /// The friends: first in every round, and whose lists a read of friends of friends
    /// takes.
    pub friends: &'a [SteamId64],
    /// Where the user is (05 §9).
    pub location: &'a Location,
}

#[derive(Debug, Clone)]
struct Round {
    number: u64,
    ids: Vec<SteamId64>,
    seeds: Vec<SteamId64>,
}

/// The state a round leaves for the view (04 §10.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoundStatus {
    /// A round runs.
    pub refreshing: bool,
    /// When the last round with answers ended.
    pub last_round_at: Option<UnixMs>,
    /// How many ids it asked about.
    pub polled: usize,
}

/// The map finder.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is a state of its own: polling, a round or a seed check asked for again, Prime only"
)]
#[derive(Debug, Default)]
pub struct MapFinder {
    /// The store: pool, Prime marks, friends lists.
    pub store: MapStore,
    seeds: Vec<SteamId64>,
    checked_seeds: HashSet<SteamId64>,
    status_since: HashMap<SteamId64, (String, UnixMs)>,
    servers: Vec<Server>,
    prime_only: bool,
    /// Servers the user excluded from map joins, for the run (04 §7.7).
    excluded: BTreeSet<GameServerId>,
    candidate_offset: usize,
    polling: bool,
    next_round_at: Option<UnixMs>,
    round: Option<Round>,
    round_again: bool,
    last_round: RoundStatus,
    seed_check: Option<(u64, Vec<SteamId64>)>,
    seeds_again: bool,
    next_number: u64,
    pub(super) checks: checks::Checks,
    pub(super) reads: super::lists::Reads,
    save_at: Option<UnixMs>,
    saved_hash: Option<u64>,
}

impl MapFinder {
    /// A finder over the store read at the app's start, pruned at once (04 §13.2).
    #[must_use]
    pub fn new(store: MapStore, now: UnixMs) -> Self {
        let mut finder = Self {
            store,
            ..Self::default()
        };
        finder.saved_hash = Some(hash(&finder.store.to_json()));
        finder.prune(now);
        finder
    }

    /// Turns polling on or off (04 §6.1): the first need runs a round at once, then one
    /// every [`ROUND_MS`]; with no need left, polling stops.
    pub fn set_polling(&mut self, on: bool, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        if on == self.polling {
            return Vec::new();
        }
        self.polling = on;
        if !on {
            self.next_round_at = None;
            return Vec::new();
        }
        self.next_round_at = Some(UnixMs(ctx.now.0 + ROUND_MS));
        self.start_round(ctx)
    }

    /// The moment the finder wants to be woken.
    #[must_use]
    pub fn next_wake(&self) -> Option<UnixMs> {
        [self.next_round_at, self.save_at, self.reads.next_wake()]
            .into_iter()
            .flatten()
            .min()
    }

    /// Wakes the finder: the next round, a list read's next step, a save.
    pub fn wake(&mut self, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        let mut out = Vec::new();
        if let Some(due) = self.next_round_at.filter(|due| *due <= ctx.now) {
            let mut next = due;
            while next <= ctx.now {
                next = UnixMs(next.0 + ROUND_MS);
            }
            self.next_round_at = Some(next);
            out.extend(self.start_round(ctx));
        }
        out.extend(self.wake_reads(ctx));
        if self.save_at.is_some_and(|at| at <= ctx.now) {
            self.save_at = None;
            let json = self.store.to_json();
            let fingerprint = hash(&json);
            if self.saved_hash != Some(fingerprint) {
                self.saved_hash = Some(fingerprint);
                out.push(MapCommand::Save(json));
            }
        }
        out
    }

    /// Runs a round now (04 §5.2): none without a credential Steam takes, and one asked for
    /// while another runs follows right after it.
    pub fn start_round(&mut self, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        if self.round.is_some() {
            self.round_again = true;
            return Vec::new();
        }
        if !ctx.can_ask {
            return Vec::new();
        }
        let ids = self.ids_to_poll(ctx);
        let seeds = self
            .seeds
            .iter()
            .copied()
            .filter(|seed| ids.contains(seed))
            .collect();
        let number = self.number();
        self.round = Some(Round {
            number,
            ids: ids.clone(),
            seeds,
        });
        self.last_round.refreshing = true;
        vec![
            MapCommand::Changed,
            MapCommand::AskPresence {
                request: MapRequest::Round(number),
                ids,
            },
        ]
    }

    /// Steam's answer to a presence request of the finder.
    pub fn on_presence(
        &mut self,
        ctx: &MapContext<'_>,
        request: MapRequest,
        answer: &crate::join::Answer,
    ) -> Vec<MapCommand> {
        let presences = presences(answer);
        match request {
            MapRequest::Round(number) => self.round_answered(ctx, number, &presences),
            MapRequest::Seeds(number) => self.seeds_answered(ctx, number, &presences),
            MapRequest::Check(number) => self.check_answered(ctx, number, &presences),
            MapRequest::List(_) => Vec::new(),
        }
    }

    fn round_answered(
        &mut self,
        ctx: &MapContext<'_>,
        number: u64,
        presences: &[(SteamId64, Presence)],
    ) -> Vec<MapCommand> {
        let Some(round) = self.round.take().filter(|round| round.number == number) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let now = ctx.now;
        // Not one answer: every request failed. What was known stays, so a join under way
        // keeps its candidates and the list does not go blank (04 §5.2).
        let answered = round.ids.is_empty() || !presences.is_empty();
        if answered {
            let seeds: Vec<(SteamId64, Presence)> = presences
                .iter()
                .filter(|(id, _)| round.seeds.contains(id))
                .cloned()
                .collect();
            self.add_to_pool(&seeds, now);
            self.keep_pool_seen(presences, now);
            self.remember_prime(presences, now);
            if !round.seeds.is_empty() {
                out.push(MapCommand::Journal(self.take_seed_answers(
                    now,
                    &round.seeds,
                    presences,
                )));
            }
            self.prune(now);
            self.note_status_changes(presences, now);
            let store = &self.store;
            self.servers = build_servers(
                presences.iter().map(|(id, player)| (*id, player)),
                |id| self.status_since.get(&id).map(|(_, since)| *since),
                |id, player| player.prime_sign || store.prime.contains_key(&id),
            );
            self.checks.keep(presences, &round.ids);
            self.last_round.last_round_at = Some(now);
            self.last_round.polled = round.ids.len();
            self.schedule_save(now);
        }
        self.last_round.refreshing = false;
        out.push(MapCommand::Changed);
        if answered && ctx.has_key && ctx.can_ask {
            out.extend(self.start_checks(ctx));
        }
        if std::mem::take(&mut self.round_again) {
            out.extend(self.start_round(ctx));
        }
        out
    }

    /// The ids of a round, in order (04 §5.1): friends; seeds, from GSI and
    /// from Steam's coplay file alike; the pool, most recently seen first; then, in the room
    /// left, a slice of friends of pool players and friends of friends that starts where the
    /// last one ended. At most [`MAX_IDS_PER_ROUND`], each once, never the user.
    fn ids_to_poll(&mut self, ctx: &MapContext<'_>) -> Vec<SteamId64> {
        let mut ids = Vec::new();
        let mut seen = HashSet::new();
        let mut add = |id: SteamId64, ids: &mut Vec<SteamId64>| {
            if ids.len() < MAX_IDS_PER_ROUND && Some(id) != ctx.user && seen.insert(id) {
                ids.push(id);
            }
        };
        for id in ctx.friends.iter().chain(&self.seeds) {
            add(*id, &mut ids);
        }
        let mut pool: Vec<(&SteamId64, &PoolEntry)> = self.store.pool.iter().collect();
        pool.sort_by_key(|entry| std::cmp::Reverse(entry.1.last_seen));
        for (id, _) in pool {
            add(*id, &mut ids);
        }
        let mut slice_seen = HashSet::new();
        let others: Vec<SteamId64> = self
            .store
            .pool_friends
            .ids
            .iter()
            .chain(&self.store.fof.ids)
            .copied()
            .filter(|id| slice_seen.insert(*id))
            .collect();
        let room = (MAX_IDS_PER_ROUND - ids.len().min(MAX_IDS_PER_ROUND)).min(others.len());
        if room > 0 {
            for step in 0..room {
                add(
                    others[(self.candidate_offset + step) % others.len()],
                    &mut ids,
                );
            }
            self.candidate_offset = (self.candidate_offset + room) % others.len();
        }
        ids
    }

    /// CS2's state changed (04 §4.3): while the user's own match is casual, the player CS2
    /// shows and every player it lists become seeds.
    pub fn on_gsi(
        &mut self,
        ctx: &MapContext<'_>,
        state: Option<&UserState>,
        observed: Option<SteamId64>,
        listed: &[SteamId64],
    ) -> Vec<MapCommand> {
        if state.and_then(UserState::mode) != Some("casual") {
            return Vec::new();
        }
        let ids: Vec<SteamId64> = observed.into_iter().chain(listed.iter().copied()).collect();
        self.add_seeds(ctx, &ids).1
    }

    /// Players of the user's casual match become seeds, from GSI (04 §4.3) or from Steam's
    /// coplay file (08, B2), unless already one, in the pool, or answered about this run,
    /// while fewer than [`MAX_SEEDS`] wait. New seeds are asked about at once, from any tab.
    /// Says how many became seeds.
    pub fn add_seeds(
        &mut self,
        ctx: &MapContext<'_>,
        ids: &[SteamId64],
    ) -> (usize, Vec<MapCommand>) {
        let before = self.seeds.len();
        for id in ids {
            if self.seeds.len() < MAX_SEEDS
                && !self.seeds.contains(id)
                && !self.checked_seeds.contains(id)
                && !self.store.pool.contains_key(id)
            {
                self.seeds.push(*id);
            }
        }
        let added = self.seeds.len() - before;
        if added == 0 {
            return (0, Vec::new());
        }
        (added, self.check_seeds(ctx))
    }

    /// Asks Steam about the waiting seeds; one look at a time, and one asked for meanwhile
    /// follows right after. 1.0 also waits while Steam turns the credential down, as the
    /// rounds do (04 §14, smell 12).
    fn check_seeds(&mut self, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        if self.seed_check.is_some() {
            self.seeds_again = true;
            return Vec::new();
        }
        if !ctx.can_ask || self.seeds.is_empty() {
            return Vec::new();
        }
        let number = self.number();
        let ids = self.seeds.clone();
        self.seed_check = Some((number, ids.clone()));
        vec![MapCommand::AskPresence {
            request: MapRequest::Seeds(number),
            ids,
        }]
    }

    fn seeds_answered(
        &mut self,
        ctx: &MapContext<'_>,
        number: u64,
        presences: &[(SteamId64, Presence)],
    ) -> Vec<MapCommand> {
        let Some((_, ids)) = self.seed_check.take().filter(|(asked, _)| *asked == number) else {
            return Vec::new();
        };
        let now = ctx.now;
        let added = self.add_to_pool(presences, now);
        let primes = self.remember_prime(presences, now);
        let mut out = vec![MapCommand::Journal(
            self.take_seed_answers(now, &ids, presences),
        )];
        if added + primes > 0 {
            self.schedule_save(now);
            out.push(MapCommand::Changed);
        }
        if std::mem::take(&mut self.seeds_again) {
            out.extend(self.check_seeds(ctx));
        }
        out
    }

    /// Settles the seeds Steam answered about, and the journal's `seeds` record (04 §4.3).
    fn take_seed_answers(
        &mut self,
        now: UnixMs,
        ids: &[SteamId64],
        presences: &[(SteamId64, Presence)],
    ) -> Record {
        let (mut answered, mut pooled, mut not_in_game, mut other) = (0, 0, 0, 0);
        for id in ids {
            let Some((_, player)) = presences.iter().find(|(answered, _)| answered == id) else {
                continue;
            };
            answered += 1;
            if player.official {
                pooled += 1;
            } else if !player.in_cs2 {
                not_in_game += 1;
            } else {
                other += 1;
            }
            self.seeds.retain(|seed| seed != id);
            self.checked_seeds.insert(*id);
        }
        Record::new(now, "seeds")
            .with("asked", ids.len())
            .with("answered", answered)
            .with("pooled", pooled)
            .with("notInGame", not_in_game)
            .with("other", other)
    }

    /// Seeds Steam shows on an official server join the pool; nothing else ever does
    /// (04 §4.4).
    fn add_to_pool(&mut self, players: &[(SteamId64, Presence)], now: UnixMs) -> usize {
        let mut added = 0;
        for (id, player) in players.iter().filter(|(_, player)| player.official) {
            let entry = PoolEntry {
                last_seen: now,
                map: player.map.clone().unwrap_or_default(),
            };
            if self.store.pool.insert(*id, entry).is_none() {
                added += 1;
            }
        }
        added
    }

    /// A pool player seen on an official server again stays another 30 days (04 §4.4).
    fn keep_pool_seen(&mut self, players: &[(SteamId64, Presence)], now: UnixMs) {
        for (id, player) in players.iter().filter(|(_, player)| player.official) {
            if let Some(entry) = self.store.pool.get_mut(id) {
                entry.last_seen = now;
                entry.map = player.map.clone().unwrap_or_default();
            }
        }
    }

    /// A sign of Prime is remembered for good (04 §8.2), from the rounds, the seeds and the
    /// friend check's answers alike.
    pub(super) fn remember_prime(
        &mut self,
        players: &[(SteamId64, Presence)],
        now: UnixMs,
    ) -> usize {
        players
            .iter()
            .filter(|(_, player)| player.prime_sign)
            .filter(|(id, _)| self.store.prime.insert(*id, now).is_none())
            .count()
    }

    /// The pool's age and size, the Prime marks' size, the read marks of players gone from the
    /// pool, and stale or excess friend lists (04 §5.2).
    fn prune(&mut self, now: UnixMs) {
        let store = &mut self.store;
        if store.prime.len() > PRIME_MAX {
            let mut marks: Vec<(SteamId64, UnixMs)> =
                store.prime.iter().map(|(id, at)| (*id, *at)).collect();
            marks.sort_by_key(|mark| std::cmp::Reverse(mark.1));
            store.prime = marks.into_iter().take(PRIME_MAX).collect();
        }
        store
            .pool
            .retain(|_, entry| now.0 - entry.last_seen.0 <= POOL_TTL_MS);
        if store.pool.len() > POOL_MAX {
            let mut entries: Vec<(SteamId64, PoolEntry)> =
                std::mem::take(&mut store.pool).into_iter().collect();
            entries.sort_by_key(|entry| std::cmp::Reverse(entry.1.last_seen));
            store.pool = entries.into_iter().take(POOL_MAX).collect();
        }
        let pool = &store.pool;
        store
            .pool_friends
            .crawled
            .retain(|id, _| pool.contains_key(id));
        checks::prune_lists(&mut store.friend_lists, now);
    }

    /// Notes whose status changed this round: a changed key gets the round's time, the first
    /// sighting too, and players not answered are forgotten (04 §7.2).
    fn note_status_changes(&mut self, presences: &[(SteamId64, Presence)], now: UnixMs) {
        let mut next = HashMap::new();
        for (id, player) in presences {
            let since = match self.status_since.get(id) {
                Some((key, since)) if *key == player.status_key => *since,
                _ => now,
            };
            next.insert(*id, (player.status_key.clone(), since));
        }
        self.status_since = next;
    }

    fn schedule_save(&mut self, now: UnixMs) {
        self.save_at.get_or_insert(UnixMs(now.0 + SAVE_AFTER_MS));
    }

    pub(super) fn changed_store(&mut self, now: UnixMs) {
        self.schedule_save(now);
    }

    fn number(&mut self) -> u64 {
        self.next_number += 1;
        self.next_number
    }

    /// "Prime only" (04 §8.4).
    pub fn set_prime_only(&mut self, on: bool) -> Vec<MapCommand> {
        if self.prime_only == on {
            return Vec::new();
        }
        self.prime_only = on;
        vec![MapCommand::Changed]
    }

    /// Whether "Prime only" is on.
    #[must_use]
    pub const fn prime_only(&self) -> bool {
        self.prime_only
    }

    /// Excludes a server from map joins for the run, or returns it (04 §7.7).
    pub fn exclude(&mut self, server: GameServerId, on: bool) -> Vec<MapCommand> {
        let changed = if on {
            self.excluded.insert(server)
        } else {
            self.excluded.remove(&server)
        };
        if changed {
            vec![MapCommand::Changed]
        } else {
            Vec::new()
        }
    }

    /// Whether the user excluded the server for the run (04 §7.7).
    #[must_use]
    pub fn is_excluded(&self, server: GameServerId) -> bool {
        self.excluded.contains(&server)
    }

    /// The excluded servers (04 §7.7).
    #[must_use]
    pub const fn excluded(&self) -> &BTreeSet<GameServerId> {
        &self.excluded
    }

    /// Marks a server not Prime for good with the players without Prime seen on it, or takes
    /// the server's mark off, and with it the players' marks that came from it alone
    /// (04 §8.6).
    pub fn mark_not_prime(
        &mut self,
        server: GameServerId,
        players: &[SteamId64],
        on: bool,
        now: UnixMs,
    ) -> Vec<MapCommand> {
        if on {
            self.store.not_prime_servers.insert(server, now);
            for id in players {
                self.store
                    .not_prime
                    .entry(*id)
                    .or_insert_with(|| NotPrimeMark {
                        at: now,
                        servers: BTreeSet::new(),
                    })
                    .servers
                    .insert(server);
            }
        } else {
            self.store.not_prime_servers.remove(&server);
            for mark in self.store.not_prime.values_mut() {
                mark.servers.remove(&server);
            }
            self.store
                .not_prime
                .retain(|_, mark| !mark.servers.is_empty());
        }
        self.schedule_save(now);
        vec![MapCommand::Changed]
    }

    /// Whether the user marked the server not Prime (04 §8.6).
    #[must_use]
    pub fn marked_not_prime(&self, server: GameServerId) -> bool {
        self.store.not_prime_servers.contains_key(&server)
    }

    /// The servers that count as not Prime (04 §8.6): the marked ones, and those the finder
    /// shows a marked player on. One answer for map joins, `lobby-maps` and the lobby server.
    #[must_use]
    pub fn not_prime_server_ids(&self, location: &Location) -> BTreeSet<GameServerId> {
        self.store
            .not_prime_servers
            .keys()
            .copied()
            .chain(
                self.current_servers(location)
                    .iter()
                    .filter(|server| self.counts_not_prime(server))
                    .map(|server| server.server_id),
            )
            .collect()
    }

    /// Whether a server counts as not Prime: marked, or a marked player plays on it
    /// (04 §8.6).
    #[must_use]
    pub fn counts_not_prime(&self, server: &Server) -> bool {
        self.marked_not_prime(server.server_id)
            || server
                .players
                .iter()
                .any(|player| self.store.not_prime.contains_key(&player.steamid))
    }

    /// The pool players the finder shows on a server who count for nothing as Prime: the
    /// ones a mark "not Prime" takes along (04 §7.7, §8.6).
    #[must_use]
    pub fn players_without_prime(
        &self,
        server: GameServerId,
        location: &Location,
    ) -> Vec<SteamId64> {
        self.current_servers(location)
            .iter()
            .filter(|known| known.server_id == server)
            .flat_map(|known| known.players.iter())
            .filter(|player| !player.prime && self.store.pool.contains_key(&player.steamid))
            .map(|player| player.steamid)
            .collect()
    }

    /// Whether a map join may take the server: joinable, and not excluded (04 §7.5, §7.7).
    #[must_use]
    pub fn map_joinable(&self, server: &Server, location: &Location) -> bool {
        joinable(server, location) && !self.excluded.contains(&server.server_id)
    }

    /// The last round's state, for the status line.
    #[must_use]
    pub const fn round_status(&self) -> RoundStatus {
        self.last_round
    }

    /// The servers as the user should see them (04 §7.4): the user's own server as CS2 has
    /// it when Steam's copy of it disagrees on the map or on the match being over.
    #[must_use]
    pub fn current_servers(&self, location: &Location) -> Vec<Server> {
        let (Some(own), Some(own_match)) = (location.server, location.own_match.as_ref()) else {
            return self.servers.clone();
        };
        self.servers
            .iter()
            .map(|server| {
                if server.server_id != own
                    || (server.map == own_match.map && server.over == own_match.over)
                {
                    return server.clone();
                }
                Server {
                    map: own_match.map.clone(),
                    score: None,
                    rounds: None,
                    over: own_match.over,
                    free_slot: false,
                    // 1.0: its players are gone, and so is their Prime count (04 §14, 15).
                    prime_players: 0,
                    players: Vec::new(),
                    ..server.clone()
                }
            })
            .collect()
    }

    /// The servers shown: all, or with "Prime only" those with a player who counts as Prime
    /// and not counted not Prime (04 §8.4, §8.6).
    #[must_use]
    pub fn shown_servers(&self, location: &Location) -> Vec<Server> {
        self.current_servers(location)
            .into_iter()
            .filter(|server| {
                !self.prime_only || (server.prime_players > 0 && !self.counts_not_prime(server))
            })
            .collect()
    }

    /// The maps of the shown servers, in the list's order (04 §7.6).
    #[must_use]
    pub fn maps(&self, location: &Location, names: &MapNames) -> Vec<MapEntry> {
        servers::maps(
            &self.shown_servers(location),
            |server| self.map_joinable(server, location),
            |map| names.label(map),
        )
    }

    /// A map's shown servers, best first.
    #[must_use]
    pub fn servers_of(&self, map: &str, location: &Location) -> Vec<Server> {
        let mut servers: Vec<Server> = self
            .shown_servers(location)
            .into_iter()
            .filter(|server| server.map == map)
            .collect();
        servers.sort_by(compare_servers);
        servers
    }

    /// The players to join a map through: the joinable shown servers of the maps, best
    /// server first across them (04 §7.6, §11.1).
    #[must_use]
    pub fn candidates_for_maps(&self, maps: &[String], location: &Location) -> Vec<SteamId64> {
        let mut servers: Vec<Server> = self
            .shown_servers(location)
            .into_iter()
            .filter(|server| maps.contains(&server.map) && self.map_joinable(server, location))
            .collect();
        servers.sort_by(compare_servers);
        servers
            .iter()
            .flat_map(|server| server.players.iter().map(|player| player.steamid))
            .collect()
    }

    /// The players to join a server the user picked through, "Prime only" or not, while it
    /// plays the map of the click and is joinable (04 §11.1).
    #[must_use]
    pub fn candidates_for_server(
        &self,
        map: &str,
        server_id: GameServerId,
        location: &Location,
    ) -> Vec<SteamId64> {
        self.current_servers(location)
            .iter()
            .filter(|server| server.map == map && server.server_id == server_id)
            .filter(|server| joinable(server, location))
            .flat_map(|server| server.players.iter().map(|player| player.steamid))
            .collect()
    }

    /// Whether a player counts as Prime: a sign now, or remembered (04 §8.2).
    #[must_use]
    pub fn is_prime(&self, id: SteamId64, player: &Presence) -> bool {
        player.prime_sign || self.store.prime.contains_key(&id)
    }

    /// The friend check's finding for a server, `{verdict, reason}`; none without a Prime
    /// player there (04 §8.5).
    #[must_use]
    pub fn prime_check(&self, server_id: GameServerId, has_key: bool) -> Option<Check> {
        let server = self
            .servers
            .iter()
            .find(|server| server.server_id == server_id)?;
        (server.prime_players > 0).then(|| {
            checks::best(
                server
                    .players
                    .iter()
                    .filter(|player| player.prime)
                    .map(|player| self.checks.of(player.steamid, server_id, has_key)),
                has_key,
            )
        })
    }

    /// Clears the pool, everyone or those never seen with a sign of Prime (04 §10.3): their
    /// read marks go, which seeds were answered is forgotten, and a read of pool players'
    /// friends under way stops. Says how many went.
    pub fn clear_pool(&mut self, now: UnixMs, keep_prime: bool) -> usize {
        let before = self.store.pool.len();
        if keep_prime {
            let prime = &self.store.prime;
            self.store.pool.retain(|id, _| prime.contains_key(id));
        } else {
            self.store.pool.clear();
        }
        let pool = &self.store.pool;
        self.store
            .pool_friends
            .crawled
            .retain(|id, _| pool.contains_key(id));
        self.checked_seeds.clear();
        self.candidate_offset = 0;
        self.reads.stop_pool_friends();
        self.schedule_save(now);
        before - self.store.pool.len()
    }

    /// Clears the friends of pool players and their read marks (04 §10.3).
    pub fn clear_pool_friends(&mut self, now: UnixMs) {
        self.store.pool_friends = crate::map_store::PoolFriends::default();
        self.candidate_offset = 0;
        self.reads.stop_pool_friends();
        self.schedule_save(now);
    }

    /// Clears the friends of friends, stopping a read of them under way (04 §10.3).
    pub fn clear_fof(&mut self, now: UnixMs) {
        self.store.fof = crate::map_store::FriendsOfFriends::default();
        self.candidate_offset = 0;
        self.reads.stop_fof();
        self.schedule_save(now);
    }
}

/// A server a join may take: not over, and not the user's own (04 §7.5).
#[must_use]
pub fn joinable(server: &Server, location: &Location) -> bool {
    !server.over && Some(server.server_id) != location.server
}

/// The answered accounts, read; one Steam has no record of reads as not in CS2.
pub(super) fn presences(answer: &crate::join::Answer) -> Vec<(SteamId64, Presence)> {
    answer
        .iter()
        .map(|(id, account)| {
            (
                *id,
                Presence::of(account.as_ref().unwrap_or(&Account::default())),
            )
        })
        .collect()
}

fn hash(json: &Map<String, Value>) -> u64 {
    let mut hasher = DefaultHasher::new();
    serde_json::to_string(json)
        .unwrap_or_default()
        .hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests;

impl MapFinder {
    pub(super) fn servers_known(&self) -> &[Server] {
        &self.servers
    }

    pub(super) fn next_request_number(&mut self) -> u64 {
        self.number()
    }
}
