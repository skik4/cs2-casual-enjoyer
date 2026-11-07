//! Reading friends lists, only on the user's click and only with a key (04 §4.5, §4.6, §9):
//! the friends of pool players, and the friends of the user's friends.

use std::collections::HashSet;

use super::finder::{LIST_FRESH_MS, MapCommand, MapContext, MapFinder, MapRequest};
use crate::map_store::{FOF_MAX_IDS, FriendsOfFriends, POOL_FRIENDS_MAX_IDS};
use crate::steam::requests::SteamError;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// The pause between two list reads: 0.9.7's 250 ms, with no recorded reason (04 §4.5).
pub const LIST_PAUSE_MS: i64 = 250;

/// Which source a read fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Friends of pool players.
    PoolFriends,
    /// Friends of friends.
    FriendsOfFriends,
}

/// A source's read, as its row shows it (04 §10.3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReadState {
    /// No read runs.
    #[default]
    Idle,
    /// A read runs: lists done of how many.
    Reading {
        /// Lists taken.
        done: usize,
        /// Lists to take.
        total: usize,
    },
    /// The last read could use no list: most likely a wrong key.
    Error,
}

#[derive(Debug)]
struct Run {
    source: Source,
    todo: Vec<SteamId64>,
    done: usize,
    lists_read: usize,
    found: Vec<SteamId64>,
    own: HashSet<SteamId64>,
    step: Step,
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Pausing(UnixMs),
    Reading(u64),
}

/// The two reads.
#[derive(Debug, Default)]
pub struct Reads {
    runs: Vec<Run>,
    pool_friends: ReadState,
    fof: ReadState,
}

impl Reads {
    /// The moment a read's pause ends.
    #[must_use]
    pub fn next_wake(&self) -> Option<UnixMs> {
        self.runs
            .iter()
            .filter_map(|run| match run.step {
                Step::Pausing(at) => Some(at),
                Step::Reading(_) => None,
            })
            .min()
    }

    /// A source's state.
    #[must_use]
    pub const fn state(&self, source: Source) -> ReadState {
        match source {
            Source::PoolFriends => self.pool_friends,
            Source::FriendsOfFriends => self.fof,
        }
    }

    fn running(&self, source: Source) -> bool {
        self.runs.iter().any(|run| run.source == source)
    }

    fn set_state(&mut self, source: Source, state: ReadState) {
        match source {
            Source::PoolFriends => self.pool_friends = state,
            Source::FriendsOfFriends => self.fof = state,
        }
    }

    /// A clear stops the read of its source under way; what it found is dropped (04 §9.2).
    pub fn stop_fof(&mut self) {
        self.runs
            .retain(|run| run.source != Source::FriendsOfFriends);
        self.fof = ReadState::Idle;
    }

    /// A clear of the pool or its players' friends stops their read; what it added stays.
    pub fn stop_pool_friends(&mut self) {
        self.runs.retain(|run| run.source != Source::PoolFriends);
        self.pool_friends = ReadState::Idle;
    }
}

impl MapFinder {
    /// A source's read, as its row shows it (04 §10.3).
    #[must_use]
    pub const fn read_state(&self, source: Source) -> ReadState {
        self.reads.state(source)
    }

    /// The pool players whose list a read takes now: not read in the last day, the most
    /// recently seen first (04 §4.5).
    #[must_use]
    pub fn pool_players_due(&self, now: UnixMs) -> Vec<SteamId64> {
        let mut due: Vec<(SteamId64, UnixMs)> = self
            .store
            .pool
            .iter()
            .filter(|(id, _)| {
                now.0 - self.store.pool_friends.crawled.get(id).map_or(0, |at| at.0)
                    >= LIST_FRESH_MS
            })
            .map(|(id, entry)| (*id, entry.last_seen))
            .collect();
        due.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        due.into_iter().map(|(id, _)| id).collect()
    }

    /// Starts a read at the user's click: none without a key, none while one runs, and for
    /// pool players none with nobody due. Says whether it started.
    pub fn read_lists(&mut self, source: Source, ctx: &MapContext<'_>) -> (bool, Vec<MapCommand>) {
        if !ctx.has_key || self.reads.running(source) {
            return (false, Vec::new());
        }
        let (todo, own) = match source {
            Source::PoolFriends => {
                let due = self.pool_players_due(ctx.now);
                if due.is_empty() {
                    return (false, Vec::new());
                }
                (due, HashSet::new())
            }
            Source::FriendsOfFriends => {
                let own = ctx
                    .user
                    .into_iter()
                    .chain(ctx.real_friends.iter().copied())
                    .collect();
                (ctx.real_friends.to_vec(), own)
            }
        };
        self.reads.set_state(
            source,
            ReadState::Reading {
                done: 0,
                total: todo.len(),
            },
        );
        self.reads.runs.push(Run {
            source,
            todo,
            done: 0,
            lists_read: 0,
            found: Vec::new(),
            own,
            step: Step::Pausing(ctx.now),
        });
        let mut out = vec![MapCommand::Changed];
        out.extend(self.wake_reads(ctx));
        (true, out)
    }

    /// Sends the next list of each read whose pause has ended.
    pub(super) fn wake_reads(&mut self, ctx: &MapContext<'_>) -> Vec<MapCommand> {
        let mut out = Vec::new();
        for index in 0..self.reads.runs.len() {
            let Step::Pausing(at) = self.reads.runs[index].step else {
                continue;
            };
            if at > ctx.now {
                continue;
            }
            let run = &self.reads.runs[index];
            let finished = run.done >= run.todo.len()
                || (run.source == Source::FriendsOfFriends && run.found.len() >= FOF_MAX_IDS);
            if finished {
                continue;
            }
            let whose = run.todo[run.done];
            let number = self.next_request_number();
            self.reads.runs[index].step = Step::Reading(number);
            out.push(MapCommand::ReadFriends {
                request: MapRequest::List(number),
                whose,
            });
        }
        out.extend(self.finish_reads(ctx.now));
        out
    }

    /// A list read for a source (04 §4.5, §4.6). A closed list counts as read and yields
    /// nobody; a key Steam turns down ends the read as an error; any other failure leaves
    /// the player unread, so a pool player stays due (1.0; 04 §14, smell 9).
    pub(super) fn list_read(
        &mut self,
        ctx: &MapContext<'_>,
        number: u64,
        result: Result<Vec<SteamId64>, SteamError>,
    ) -> Vec<MapCommand> {
        let Some(index) = self
            .reads
            .runs
            .iter()
            .position(|run| matches!(run.step, Step::Reading(n) if n == number))
        else {
            return Vec::new();
        };
        let source = self.reads.runs[index].source;
        let whose = self.reads.runs[index].todo[self.reads.runs[index].done];
        let ids = match result {
            Ok(ids) => Some(ids),
            Err(SteamError::PrivateFriendsList) => Some(Vec::new()),
            Err(SteamError::KeyRejected) => {
                self.reads.runs.remove(index);
                self.reads.set_state(source, ReadState::Error);
                self.changed_store(ctx.now);
                return vec![MapCommand::Changed];
            }
            Err(_) => None,
        };
        match source {
            Source::PoolFriends => {
                if let Some(ids) = &ids {
                    self.store.pool_friends.crawled.insert(whose, ctx.now);
                    self.add_pool_friends(ids, ctx.user);
                }
            }
            Source::FriendsOfFriends => {
                let run = &mut self.reads.runs[index];
                if let Some(ids) = ids.filter(|ids| !ids.is_empty()) {
                    run.lists_read += 1;
                    for id in ids {
                        if run.found.len() < FOF_MAX_IDS
                            && !run.own.contains(&id)
                            && !run.found.contains(&id)
                        {
                            run.found.push(id);
                        }
                    }
                }
            }
        }
        let run = &mut self.reads.runs[index];
        run.done += 1;
        run.step = Step::Pausing(UnixMs(ctx.now.0 + super::lists::LIST_PAUSE_MS));
        let (done, total) = (run.done, run.todo.len());
        self.reads
            .set_state(source, ReadState::Reading { done, total });
        let mut out = vec![MapCommand::Changed];
        out.extend(self.finish_reads(ctx.now));
        out
    }

    /// Ends the reads that have taken every list, or found enough.
    fn finish_reads(&mut self, now: UnixMs) -> Vec<MapCommand> {
        let mut out = Vec::new();
        let mut index = 0;
        while index < self.reads.runs.len() {
            let run = &self.reads.runs[index];
            let complete = run.done >= run.todo.len()
                || (run.source == Source::FriendsOfFriends && run.found.len() >= FOF_MAX_IDS);
            if !complete || matches!(run.step, Step::Reading(_)) {
                index += 1;
                continue;
            }
            let run = self.reads.runs.remove(index);
            let state = match run.source {
                Source::FriendsOfFriends if !run.todo.is_empty() && run.lists_read == 0 => {
                    ReadState::Error
                }
                Source::FriendsOfFriends => {
                    self.store.fof = FriendsOfFriends {
                        ids: run.found,
                        fetched_at: now,
                        friends_count: run.todo.len() as u64,
                    };
                    ReadState::Idle
                }
                Source::PoolFriends => ReadState::Idle,
            };
            self.reads.set_state(run.source, state);
            self.changed_store(now);
            out.push(MapCommand::Changed);
        }
        out
    }

    /// Adds friends of a pool player who are not the user, not in the pool and not listed
    /// yet; past the limit the oldest go (04 §4.5).
    fn add_pool_friends(&mut self, ids: &[SteamId64], user: Option<SteamId64>) {
        let list = &mut self.store.pool_friends.ids;
        let mut have: HashSet<SteamId64> = list.iter().copied().collect();
        for id in ids {
            if Some(*id) != user && !self.store.pool.contains_key(id) && have.insert(*id) {
                list.push(*id);
            }
        }
        let extra = list.len().saturating_sub(POOL_FRIENDS_MAX_IDS);
        list.drain(..extra);
    }

    /// A friends list Steam read for the finder: a list read or a friend check.
    pub fn on_friends_list(
        &mut self,
        ctx: &MapContext<'_>,
        request: MapRequest,
        result: Result<Vec<SteamId64>, SteamError>,
    ) -> Vec<MapCommand> {
        match request {
            MapRequest::List(number) => self.list_read(ctx, number, result),
            MapRequest::Check(number) => self.check_list_read(ctx, number, result),
            MapRequest::Round(_) | MapRequest::Seeds(_) => Vec::new(),
        }
    }
}
