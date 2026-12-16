//! The join engine: attempts that watch Steam and send CS2 to a free slot (03).
//!
//! Sans I/O. Events and the moment they happen come in; commands go out: ask Steam about
//! these ids, read Steam's game log now, open this `steam://` URL, write this journal
//! record, repaint this attempt. The shell carries the commands out and brings the
//! answers back as events. An attempt waits for one thing at a time, and an answer that
//! comes for an attempt that has ended, or been replaced, is dropped (03 §4.9).
//!
//! The engine runs where nothing slows its timers while CS2 covers the window (03 §4.1).

mod journal;
mod target;

use std::collections::{BTreeSet, HashMap};
use std::fmt;

use serde_json::Value;

pub use journal::{FORMAT_VERSION, Record};
pub use target::Answer;

use crate::credential::{Credential, Secret};
use crate::gsi_state::{GsiPost, UserState};
use crate::steam::presence::GameServerId;
use crate::steam::rich_presence::Connect;
use crate::steam_id::SteamId64;
use crate::steam_log::{ArrivalLog, SteamLog};
use crate::time::UnixMs;

/// The pause after an iteration that sent nothing: the owner's change of 2025-06-15, from
/// 500 ms. Dropping it would gain about 0.1 s on average (measured 2026-10-30, 03 §4.1).
pub const LOOP_PAUSE_MS: i64 = 200;

/// The pause after a connect: 0.9.7's "give the game a moment to act on this attempt
/// before the next one", with no measurement (03 §15).
pub const CONNECT_PAUSE_MS: i64 = 400;

/// A target with nothing to join, or Steam failing, this long in a row ends the attempt:
/// the minute the bar promises, with no recorded reason (03 §4.7, §4.8).
pub const MISSING_TIMEOUT_MS: i64 = 60_000;

/// How long JOINED shows before the attempt is cleared: display only (03 §4.3).
pub const JOINED_DISPLAY_MS: i64 = 1_500;

/// The hold after CS2 loaded a map following the first connect: Steam confirming late; no
/// measurement backs the value (03 §6.1).
pub const GSI_CONFIRM_MS: i64 = 15_000;

/// For the label only: a used token that loaded no map this long turns CONNECTING into
/// WAITING. CS2 loads an accepted connect's map in 3 to 12 s (measured 2026-10-25, 03 §6.2).
pub const LOAD_WINDOW_MS: i64 = 15_000;

/// The used tokens kept, the oldest dropped first: the journal of 2026-10-25 to 11-06 held
/// 87 connects (03 §5.1).
pub const USED_TOKENS_MAX: usize = 500;

/// How long the journal keeps noting CS2's states after an attempt ends, "to see the join
/// land" (03 §13).
pub const GSI_TRAIL_MS: i64 = 60_000;

/// An attempt's id (03 §1). Map, server and lobby ids never look like an account id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum JoinId {
    /// A friend.
    Friend(SteamId64),
    /// A map row: `map-<code>`.
    Map(String),
    /// A server row: `srv-<id>`.
    Server(GameServerId),
    /// The lobby's search of its maps: `lobby-maps` (09 LB-4).
    LobbyMaps,
    /// The lobby's attempt toward the lobby server: `lobby-server` (09 LB-5).
    LobbyServer,
}

impl JoinId {
    /// A map, server or lobby attempt, which reads its players from the map finder and the
    /// lobby.
    #[must_use]
    pub const fn is_map_kind(&self) -> bool {
        !matches!(self, Self::Friend(_))
    }
}

impl fmt::Display for JoinId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Friend(id) => write!(f, "{id}"),
            Self::Map(map) => write!(f, "map-{map}"),
            Self::Server(server) => write!(f, "srv-{server}"),
            Self::LobbyMaps => f.write_str("lobby-maps"),
            Self::LobbyServer => f.write_str("lobby-server"),
        }
    }
}

/// An attempt's status (03 §4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Nothing to send now: no link, or the token sent was turned away.
    Waiting,
    /// A connect is out, or CS2 is on its way.
    Connecting,
    /// The target has nothing to join.
    Missing,
    /// A join on the lobby maps whose friend is not on one of them yet (02 JC-4).
    WaitingMap,
    /// The user is where the attempt wanted.
    Joined,
    /// The attempt has ended.
    Cancelled,
}

/// Why an attempt ended, as the journal's `attempt-end.reason` has it (03 §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    /// The "is joined" rule held.
    Joined,
    /// The user cancelled, or the JOINED display ended.
    Cancelled,
    /// Another attempt saw the user joined.
    OtherJoined,
    /// The user is in a match not to leave.
    ProtectedMatch,
    /// Steam's game log has CS2 closed.
    Cs2Closed,
    /// Without the log, neither GSI nor Steam has the user in CS2.
    LeftCs2,
    /// The target had nothing to join for over a minute.
    Missing,
    /// Steam failed for over a minute in a row.
    NoAnswer,
    /// The start failed after the attempt existed.
    Error,
    /// The lobby no longer wants the attempt (09 LB-4 to LB-6).
    Lobby,
    /// A reset ended the attempt.
    Reset,
    /// Steam turned down the token or key the attempt uses (03 §9; owner's decision of
    /// 2026-11-07).
    CredentialRejected,
}

impl EndReason {
    /// The journal's word for it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Joined => "joined",
            Self::Cancelled => "cancelled",
            Self::OtherJoined => "other-joined",
            Self::ProtectedMatch => "protected-match",
            Self::Cs2Closed => "cs2-closed",
            Self::LeftCs2 => "left-cs2",
            Self::Missing => "missing",
            Self::NoAnswer => "no-answer",
            Self::Error => "error",
            Self::Lobby => "lobby",
            Self::Reset => "reset",
            Self::CredentialRejected => "credential-rejected",
        }
    }
}

/// How Prime counts for a map, server or pinned attempt (03 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimeRules {
    /// "Prime only", as the switch stands this iteration; a server join ignores it.
    pub only: bool,
    /// Whether the friend check's verdict of the server picked goes to the journal.
    pub checks: bool,
}

/// What a map, server or lobby attempt reads every iteration from the map finder and the
/// lobby, so new arrivals and a changed lobby count at once (03 §2, §7; 09 LB-5).
pub trait MapSource {
    /// The players to join through, best server first.
    fn candidates(&self, join: &JoinId) -> Vec<SteamId64>;
    /// The maps the attempt is after: its one map, or the lobby's as they are now.
    fn maps(&self, join: &JoinId) -> Vec<String>;
    /// The servers the attempt is after, any of which joins it: a server row's one, or the
    /// lobby server and the servers tied with it as they are now (09 LB-2); none for a map
    /// attempt.
    fn servers(&self, join: &JoinId) -> Vec<GameServerId>;
    /// The attempt's name: its label, which for the lobby follows its maps and server.
    fn label(&self, join: &JoinId) -> Option<String>;
    /// How Prime counts; none when the attempt asks nothing about Prime.
    fn prime(&self, join: &JoinId) -> Option<PrimeRules>;
    /// The friend check's verdict of a server, for the journal only.
    fn verdict(&self, join: &JoinId, server: GameServerId) -> Option<Value>;
    /// What a map attempt passes over even when a candidate moved onto it: the excluded
    /// servers, and the marks "not Prime" that count while "Prime only" is on (04 §7.7,
    /// §8.6). Nothing for any other attempt.
    fn passes_over(&self, _join: &JoinId) -> PassOver {
        PassOver::default()
    }
}

/// The servers and players a map attempt passes over (04 §7.7, §8.6).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassOver {
    /// Excluded servers, skipped whatever "Prime only" says.
    pub excluded: BTreeSet<GameServerId>,
    /// Servers marked not Prime, skipped while "Prime only" is on.
    pub not_prime_servers: BTreeSet<GameServerId>,
    /// Players marked not Prime: a server they play on is skipped while "Prime only" is on.
    pub not_prime_players: BTreeSet<SteamId64>,
}

/// A map source with nothing in it, for a core with no map finder yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoMaps;

impl MapSource for NoMaps {
    fn candidates(&self, _: &JoinId) -> Vec<SteamId64> {
        Vec::new()
    }
    fn maps(&self, _: &JoinId) -> Vec<String> {
        Vec::new()
    }
    fn servers(&self, join: &JoinId) -> Vec<GameServerId> {
        match join {
            JoinId::Server(server) => vec![*server],
            _ => Vec::new(),
        }
    }
    fn label(&self, _: &JoinId) -> Option<String> {
        None
    }
    fn prime(&self, _: &JoinId) -> Option<PrimeRules> {
        None
    }
    fn verdict(&self, _: &JoinId, _: GameServerId) -> Option<Value> {
        None
    }
}

/// The account and credential of an attempt (03 §2, step 2). The account stays for the
/// attempt's whole life; the credential follows its renewals (02 TF-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    /// The user's account.
    pub user: SteamId64,
    /// The token or key.
    pub credential: Credential,
}

/// One attempt, as an answer for it names it: an answer for an attempt that has since
/// been replaced is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptRef {
    /// The attempt's id.
    pub join: JoinId,
    number: u64,
}

/// What the engine asks of the shell.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Ask Steam where these players are, in one presence call with this credential, and
    /// hand the answer to [`Joins::on_presence`].
    AskPresence {
        /// The attempt asking.
        attempt: AttemptRef,
        /// The attempt's credential.
        credential: Credential,
        /// The user first, then the target's players.
        ids: Vec<SteamId64>,
    },
    /// Read Steam's game log now into the [`SteamLog`], then call [`Joins::on_log_read`]
    /// (03 §4.2, steps 13 and 14).
    ReadSteamLog {
        /// The attempt about to connect.
        attempt: AttemptRef,
    },
    /// Hand this join URL to Steam, without waiting for CS2 (03 §12).
    Open(String),
    /// Append this record to the join journal.
    Journal(Record),
    /// The attempt's status or name changed: repaint its row and the join bar.
    Changed(JoinId),
}

/// What the engine reads of the rest of the core at each event.
pub struct World<'a> {
    /// The moment of the event.
    pub now: UnixMs,
    /// CS2's state from GSI, when fresh and from the entered account (05 §5.2). One per
    /// event, so every decision of an iteration reads the same state (03 §16).
    pub user_state: Option<&'a UserState>,
    /// Steam's game log: whether CS2 is open, and the server changes (05 §7, §8).
    pub log: &'a mut SteamLog,
    /// The map finder and the keeper.
    pub maps: &'a dyn MapSource,
}

/// An attempt as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptView {
    /// The attempt's id.
    pub join: JoinId,
    /// Its status.
    pub status: Status,
    /// Its name: the friend's Steam name, or the label.
    pub name: Option<String>,
    /// Its start: a later start has a higher number, also where a new start took the place
    /// of a cancelled attempt for the same id. Read only by the window, which shows the
    /// attempt started last (owner's answer of 2026-11-27).
    pub number: u64,
    /// A friend join on the lobby maps: the maps it waits for (02 JC-4).
    pub maps: Option<Vec<String>>,
}

/// A connect that went out, or was skipped as the user's own arrival.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Used {
    at: UnixMs,
}

/// What an attempt keeps of a player it followed (03 §5.4).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Watch {
    connect: Option<String>,
    since: UnixMs,
    before: UnixMs,
    previous: Previous,
}

/// What a player showed before their current connect.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Previous {
    /// Nothing known: the player was first seen with it.
    FirstSeen,
    /// No connect: a link appeared.
    Nothing,
    /// Another connect: the token changed.
    Connect,
}

/// The facts of the last snapshot written to the journal (03 §13).
#[derive(Debug, Clone, PartialEq)]
struct SnapshotFacts([(&'static str, Value); 6]);

/// What an attempt waits for.
#[derive(Debug, Clone)]
enum Phase {
    /// Its next request goes out at this moment.
    Pausing(UnixMs),
    /// A presence answer, for these players.
    Asking(Vec<SteamId64>),
    /// A fresh read of Steam's game log, before this connect.
    Reading(Pending),
    /// The JOINED display, until this moment.
    ShowingJoined(UnixMs),
    /// Nothing: the attempt has ended.
    Ended,
}

/// A connect about to go out.
#[derive(Debug, Clone)]
struct Pending {
    connect: Connect,
    join_as: SteamId64,
    name: Option<String>,
    prime: Option<Value>,
    /// The server Steam showed the user on in the answer that found the connect (03 §5.2).
    user_server: Option<GameServerId>,
}

/// What a player's new token is, by Steam's game log and where the user is (03 §5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arrival {
    /// The user's own arrival, which renewed it: no connect.
    Own,
    /// Someone else's doing, or the log cannot tell: a connect.
    Other,
    /// The log has a server change, but it was the user's own move, not an arrival: a
    /// connect, and the journal names the move.
    Moved(&'static str),
}

#[derive(Debug, Clone)]
struct Attempt {
    number: u64,
    status: Status,
    cancelled: bool,
    name: Option<String>,
    /// How it ended first, once it has.
    ended: Option<EndReason>,
    credentials: Credentials,
    started_at: UnixMs,
    first_connect_at: Option<UnixMs>,
    missing_since: Option<UnixMs>,
    failing_since: Option<UnixMs>,
    left_server: Option<GameServerId>,
    watched: HashMap<SteamId64, Watch>,
    sent_here: HashMap<String, Used>,
    journaled: Option<SnapshotFacts>,
    phase: Phase,
    /// A friend join on the lobby maps: the maps it waits for, taken at the click (02 JC-4).
    maps: Option<Vec<String>>,
}

/// Every attempt, and what they share: the account, the used tokens, the last connect, the
/// self-check of Steam's game log, and what the journal last heard of it (03 §10).
#[derive(Debug, Default)]
pub struct Joins {
    /// In the order the ids were first used, which the join bar follows (03 §11).
    attempts: Vec<(JoinId, Attempt)>,
    /// The account the attempts and the used tokens belong to: one at a time (03 §9).
    account: Option<SteamId64>,
    used_tokens: Vec<(String, Used)>,
    last_sent_at: Option<UnixMs>,
    /// Whether CS2 showed the user in a match when the last connect went out (03 §5.2).
    last_sent_in_match: bool,
    join_to_check: Option<(UnixMs, UnixMs)>,
    log_noted: Option<ArrivalLog>,
    next_number: u64,
    gsi_trail_until: Option<UnixMs>,
    gsi_last_listed: Option<usize>,
    /// How many resets there were, so the lobby learns of one (09 LB-13).
    resets: u64,
}

impl Joins {
    /// Starts an attempt once the credentials and the CS2 check have let it (03 §2, steps 3
    /// to 5). An attempt for the same id that is not cancelled, one in its JOINED display
    /// included, makes this start do nothing. Map, server and pinned attempts are named
    /// after their label at once, so the bar names them before Steam answers. A start for
    /// another account than the attempts' resets them first (03 §9).
    pub fn start(
        &mut self,
        world: &mut World<'_>,
        join: &JoinId,
        credentials: Credentials,
        maps: Option<Vec<String>>,
    ) -> Vec<Command> {
        let mut out = Vec::new();
        if self
            .account
            .is_some_and(|account| account != credentials.user)
        {
            out = self.reset_all(world.now, world.log);
        }
        self.account = Some(credentials.user);
        if self.attempt(join).is_some_and(|attempt| !attempt.cancelled) {
            return out;
        }
        self.next_number += 1;
        let attempt = Attempt {
            number: self.next_number,
            status: Status::Waiting,
            cancelled: false,
            name: join.is_map_kind().then(|| world.maps.label(join)).flatten(),
            ended: None,
            credentials,
            started_at: world.now,
            first_connect_at: None,
            missing_since: None,
            failing_since: None,
            left_server: None,
            watched: HashMap::new(),
            sent_here: HashMap::new(),
            journaled: None,
            phase: Phase::Pausing(world.now),
            maps: maps.clone(),
        };
        match self.attempts.iter_mut().find(|(id, _)| id == join) {
            Some((_, old)) => *old = attempt,
            None => self.attempts.push((join.clone(), attempt)),
        }
        let mut record = Record::new(world.now, "attempt-start").with("join", join.to_string());
        if let Some(maps) = maps {
            record = record.with("maps", maps);
        }
        out.push(Command::Journal(record));
        out.push(Command::Changed(join.clone()));
        self.ask(world, join, &mut out);
        out
    }

    /// The moment the engine wants to be woken: the next request of a pausing attempt, or
    /// the end of a JOINED display.
    #[must_use]
    pub fn next_wake(&self) -> Option<UnixMs> {
        self.attempts
            .iter()
            .filter_map(|(_, attempt)| match attempt.phase {
                Phase::Pausing(at) | Phase::ShowingJoined(at) => Some(at),
                _ => None,
            })
            .min()
    }

    /// Wakes the attempts whose moment has come.
    pub fn wake(&mut self, world: &mut World<'_>) -> Vec<Command> {
        let mut out = Vec::new();
        let due: Vec<(JoinId, bool)> = self
            .attempts
            .iter()
            .filter_map(|(join, attempt)| match attempt.phase {
                Phase::Pausing(at) if at <= world.now => Some((join.clone(), false)),
                Phase::ShowingJoined(at) if at <= world.now => Some((join.clone(), true)),
                _ => None,
            })
            .collect();
        for (join, display_ended) in due {
            if display_ended {
                if let Some(attempt) = self.attempt_mut(&join) {
                    attempt.phase = Phase::Ended;
                }
                // The display's end must not cancel a newer attempt: this one's state is
                // still the current one here, since a new start replaces the phase.
                self.cancel_into(world.now, &join, EndReason::Cancelled, &mut out);
            } else {
                self.ask(world, &join, &mut out);
            }
        }
        out
    }

    /// Cancels an attempt (03 §8): the journal notes its first end only, the state becomes
    /// CANCELLED and stays until a new start or a reset, and the loop stops.
    pub fn cancel(&mut self, now: UnixMs, join: &JoinId, reason: EndReason) -> Vec<Command> {
        let mut out = Vec::new();
        self.cancel_into(now, join, reason, &mut out);
        out
    }

    /// The credential in use changed (03 §9, 02 TF-5; owner's decision of 2026-11-07). For
    /// the same account the attempts go on with the new credential and the used tokens stay,
    /// so the daily renewal of a token sends no refused token again. Another account resets.
    pub fn credentials_changed(
        &mut self,
        now: UnixMs,
        new: &Credentials,
        log: &mut SteamLog,
    ) -> Vec<Command> {
        let out = if self.account.is_some_and(|account| account != new.user) {
            self.reset_all(now, log)
        } else {
            for (_, attempt) in &mut self.attempts {
                attempt.credentials.credential = new.credential.clone();
            }
            Vec::new()
        };
        self.account = Some(new.user);
        out
    }

    /// Steam turned a credential down (03 §9; owner's decision of 2026-11-07): every running
    /// attempt that uses it ends at once, reason `credential-rejected`, rather than polling
    /// for a minute with requests bound to fail. Commands come only when an attempt ended,
    /// so the window can say why.
    pub fn credential_turned_down(&mut self, now: UnixMs, secret: &Secret) -> Vec<Command> {
        let mut out = Vec::new();
        let ending: Vec<JoinId> = self
            .attempts
            .iter()
            .filter(|(_, attempt)| {
                attempt.is_running() && attempt.credentials.credential.secret() == secret
            })
            .map(|(join, _)| join.clone())
            .collect();
        for join in ending {
            self.cancel_into(now, &join, EndReason::CredentialRejected, &mut out);
        }
        out
    }

    /// A reset (03 §9): every attempt deleted and painted CANCELLED, the used tokens and the
    /// last connect forgotten, Steam's game log trusted again.
    pub fn reset_all(&mut self, now: UnixMs, log: &mut SteamLog) -> Vec<Command> {
        let mut out = Vec::new();
        self.resets += 1;
        for (join, attempt) in std::mem::take(&mut self.attempts) {
            if attempt.ended.is_none() {
                out.push(Command::Journal(end_record(now, &join, EndReason::Reset)));
                self.note_gsi_trail(now);
            }
            out.push(Command::Changed(join));
        }
        self.used_tokens.clear();
        self.last_sent_at = None;
        self.last_sent_in_match = false;
        self.join_to_check = None;
        self.log_noted = None;
        log.reset_arrivals();
        out
    }

    /// Every attempt the window can show, in the order the ids were first used.
    #[must_use]
    pub fn views(&self) -> Vec<AttemptView> {
        self.attempts
            .iter()
            .map(|(join, attempt)| AttemptView {
                join: join.clone(),
                status: attempt.status,
                name: attempt.name.clone(),
                number: attempt.number,
                maps: attempt.maps.clone(),
            })
            .collect()
    }

    /// An attempt's view, cancelled ones included.
    #[must_use]
    pub fn view(&self, join: &JoinId) -> Option<AttemptView> {
        self.attempt(join).map(|attempt| AttemptView {
            join: join.clone(),
            status: attempt.status,
            name: attempt.name.clone(),
            number: attempt.number,
            maps: attempt.maps.clone(),
        })
    }

    /// How many resets there were (03 §9): a reset takes every attempt away, so the lobby
    /// cannot read their ends (09 LB-13).
    #[must_use]
    pub const fn resets(&self) -> u64 {
        self.resets
    }

    /// How an attempt ended first, with its start's number; none while it runs or for an
    /// id never started (09 LB-13).
    #[must_use]
    pub fn end_of(&self, join: &JoinId) -> Option<(u64, EndReason)> {
        self.attempt(join)
            .and_then(|attempt| attempt.ended.map(|reason| (attempt.number, reason)))
    }

    /// Whether an attempt runs: waiting, connecting or missing, and not cancelled (03 §1).
    #[must_use]
    pub fn is_running(&self, join: &JoinId) -> bool {
        self.attempt(join).is_some_and(Attempt::is_running)
    }

    /// Whether a plain join runs, any attempt but the lobby's: an update's restart waits for
    /// it (07 U10; owner's decision of 2026-11-08), while the lobby's hold nothing (09 LB-17;
    /// owner, 2026-11-29); and the search cannot start beside it (09 LB-9).
    #[must_use]
    pub fn any_plain_running(&self) -> bool {
        self.attempts.iter().any(|(join, attempt)| {
            !matches!(join, JoinId::LobbyMaps | JoinId::LobbyServer) && attempt.is_running()
        })
    }

    /// Whether a map, server or pinned-maps attempt runs, so the map finder keeps polling
    /// (03 §7).
    #[must_use]
    pub fn has_running_map_join(&self) -> bool {
        self.attempts
            .iter()
            .any(|(join, attempt)| join.is_map_kind() && attempt.is_running())
    }

    /// The journal's note of a GSI post (03 §13): every post while an attempt runs and for a
    /// minute after one ends; otherwise only when the number of players CS2 lists changes.
    pub fn gsi_record(&mut self, at: UnixMs, post: &GsiPost) -> Option<Record> {
        let following = self
            .attempts
            .iter()
            .any(|(_, attempt)| attempt.ended.is_none())
            || self.gsi_trail_until.is_some_and(|until| at < until);
        if !following && self.gsi_last_listed == Some(post.all_players) {
            return None;
        }
        self.gsi_last_listed = Some(post.all_players);
        let text =
            |value: Option<&String>| value.map_or(Value::Null, |text| Value::from(text.as_str()));
        let map = post.map.as_ref();
        Some(
            Record::new(at, "gsi")
                .with("map", text(map.map(|map| &map.name)))
                .with("mode", text(map.and_then(|map| map.mode.as_ref())))
                .with("phase", text(map.and_then(|map| map.phase.as_ref())))
                .with(
                    "round",
                    map.and_then(|map| map.round)
                        .map_or(Value::Null, Value::from),
                )
                .with("activity", text(post.activity.as_ref()))
                .with("player", text(post.player.as_ref()))
                .with("team", text(post.team.as_ref()))
                .with("listed", post.all_players),
        )
    }

    fn attempt(&self, join: &JoinId) -> Option<&Attempt> {
        self.attempts
            .iter()
            .find(|(id, _)| id == join)
            .map(|(_, attempt)| attempt)
    }

    fn attempt_mut(&mut self, join: &JoinId) -> Option<&mut Attempt> {
        self.attempts
            .iter_mut()
            .find(|(id, _)| id == join)
            .map(|(_, attempt)| attempt)
    }

    /// The attempt `attempt` names, while it is the current, uncancelled one for its id
    /// (03 §4.9).
    fn alive(&mut self, attempt: &AttemptRef) -> Option<&mut Attempt> {
        self.attempt_mut(&attempt.join)
            .filter(|current| current.number == attempt.number && !current.cancelled)
    }

    /// Sends the attempt's next request: the user and the target's players in one call.
    fn ask(&mut self, world: &World<'_>, join: &JoinId, out: &mut Vec<Command>) {
        let Some(attempt) = self.attempt_mut(join).filter(|attempt| !attempt.cancelled) else {
            return;
        };
        let user = attempt.credentials.user;
        let candidates: Vec<SteamId64> = match join {
            JoinId::Friend(friend) => vec![*friend],
            _ => world
                .maps
                .candidates(join)
                .into_iter()
                .filter(|id| *id != user)
                .collect(),
        };
        let ids = std::iter::once(user)
            .chain(candidates.iter().copied())
            .collect();
        attempt.phase = Phase::Asking(candidates);
        out.push(Command::AskPresence {
            attempt: AttemptRef {
                join: join.clone(),
                number: attempt.number,
            },
            credential: attempt.credentials.credential.clone(),
            ids,
        });
    }

    fn pause(&mut self, join: &JoinId, now: UnixMs, ms: i64) {
        if let Some(attempt) = self.attempt_mut(join) {
            attempt.phase = Phase::Pausing(UnixMs(now.0 + ms));
        }
    }

    fn cancel_into(
        &mut self,
        now: UnixMs,
        join: &JoinId,
        reason: EndReason,
        out: &mut Vec<Command>,
    ) {
        let Some(attempt) = self.attempt_mut(join) else {
            return;
        };
        let first_end = attempt.ended.is_none();
        attempt.ended.get_or_insert(reason);
        attempt.cancelled = true;
        attempt.phase = Phase::Ended;
        let changed = attempt.status != Status::Cancelled;
        attempt.status = Status::Cancelled;
        if first_end {
            out.push(Command::Journal(end_record(now, join, reason)));
            self.note_gsi_trail(now);
        }
        if changed {
            out.push(Command::Changed(join.clone()));
        }
    }

    fn note_gsi_trail(&mut self, now: UnixMs) {
        self.gsi_trail_until = Some(UnixMs(now.0 + GSI_TRAIL_MS));
    }

    /// Sets the status and the name; the window hears only a change of either (03 §4.3).
    fn update(
        &mut self,
        join: &JoinId,
        status: Status,
        name: Option<String>,
        out: &mut Vec<Command>,
    ) {
        let Some(attempt) = self.attempt_mut(join) else {
            return;
        };
        let changed = attempt.status != status || attempt.name != name;
        attempt.status = status;
        attempt.name = name;
        if changed {
            out.push(Command::Changed(join.clone()));
        }
    }
}

impl Attempt {
    const fn is_running(&self) -> bool {
        !self.cancelled
            && matches!(
                self.status,
                Status::Waiting | Status::Connecting | Status::Missing | Status::WaitingMap
            )
    }
}

fn end_record(now: UnixMs, join: &JoinId, reason: EndReason) -> Record {
    Record::new(now, "attempt-end")
        .with("join", join.to_string())
        .with("reason", reason.as_str())
}

mod iteration;

#[cfg(test)]
mod tests;
