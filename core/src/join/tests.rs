//! The join engine against Steam, CS2 and Steam's game log as the tests play them. A
//! simulated clock moves only when the engine waits, so whole minutes run at once.

#![allow(
    clippy::unnecessary_wraps,
    reason = "Steam's answer holds an account or none, so the builders give what it holds"
)]

mod friends;
mod maps;
mod replay;

use std::collections::{BTreeMap, VecDeque};

use super::*;
use crate::credential::Secret;
use crate::gsi_state::{MapBlock, UserState};
use crate::steam::presence::Account;
use crate::steam::rich_presence::RichPresence;
use crate::steam_log::{LineKind, LogLine};

pub(super) const USER: u64 = 1;
pub(super) const FRIEND: u64 = 2;
pub(super) const FRIEND_B: u64 = 3;
pub(super) const CONNECT: &str = "+gcconnect0A1B2C3D4E5F60718293A4B5";
pub(super) const CONNECT_B: &str = "+gcconnect0B0B0B0B0B0B0B0B0B0B0B0B";
/// Anonymous game servers, as Valve's are (account type 4).
pub(super) const FRIEND_SERVER: &str = "90071992547409921";
pub(super) const FRIEND_B_SERVER: &str = "90071992547409922";
pub(super) const OTHER_SERVER: &str = "90071992547409999";
pub(super) const START: i64 = 1_762_500_000_000;

pub(super) fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

pub(super) fn server(text: &str) -> GameServerId {
    GameServerId::parse(text).unwrap()
}

pub(super) fn at(ms: i64) -> UnixMs {
    UnixMs(START + ms)
}

pub(super) fn credentials() -> Credentials {
    Credentials {
        user: id(USER),
        credential: Credential::Key(Secret::new("ABCD1234EFGH5678IJKL9012MNOP3456")),
    }
}

/// An account in CS2 with this rich presence, on this server.
pub(super) fn in_cs2(kv: &str, on: Option<&str>) -> Option<Account> {
    Some(Account {
        persona_name: "player".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(kv),
        server_id: on.map(str::to_owned),
        avatar: None,
    })
}

/// A player in a running casual match on Dust II, with a connect or none.
pub(super) fn casual(connect: Option<&str>, on: &str) -> Option<Account> {
    let connect = connect.map_or(String::new(), |connect| {
        format!(r#""connect" "{connect}" "#)
    });
    in_cs2(
        &format!(
            r#"{connect}"game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:score" "[ 2 : 1 ]""#
        ),
        Some(on),
    )
}

/// A player in a running match of `mode`.
pub(super) fn in_mode(mode: &str, on: Option<&str>) -> Option<Account> {
    in_cs2(
        &format!(r#""game:state" "game" "game:mode" "{mode}" "game:map" "de_inferno""#),
        on,
    )
}

/// A player in CS2's menu.
pub(super) fn in_menu() -> Option<Account> {
    in_cs2(r#""game:state" "lobby" "game:mode" "casual""#, None)
}

/// A player out of CS2.
pub(super) fn out_of_cs2() -> Option<Account> {
    Some(Account {
        persona_name: "player".to_owned(),
        ..Account::default()
    })
}

/// CS2's own state: the menu.
pub(super) fn gsi_menu() -> UserState {
    UserState {
        map: None,
        activity: Some("menu".to_owned()),
        map_loaded_at: None,
    }
}

/// CS2's own state: a match of `mode` on `map`, loaded at `loaded`.
pub(super) fn gsi_match(map: &str, mode: &str, phase: &str, loaded: UnixMs) -> UserState {
    UserState {
        map: Some(MapBlock {
            name: map.to_owned(),
            mode: Some(mode.to_owned()),
            phase: Some(phase.to_owned()),
            score: None,
            round: None,
        }),
        activity: Some("playing".to_owned()),
        map_loaded_at: Some(loaded),
    }
}

/// What the tests play: Steam, CS2's state, Steam's game log and the map finder.
pub(super) trait Model {
    /// Steam's answer to a presence request; an id left out is unanswered.
    fn presence(&mut self, now: UnixMs, ids: &[SteamId64]) -> Answer;
    /// CS2's state from GSI, fresh and of the user's account, at `now`.
    fn gsi(&mut self, _now: UnixMs) -> Option<UserState> {
        None
    }
    /// A join URL handed to Steam.
    fn opened(&mut self, _now: UnixMs, _url: &str) {}
    /// The lines Steam has added to its game log by `now` since the last read.
    fn log_lines(&mut self, _now: UnixMs) -> Vec<LogLine> {
        Vec::new()
    }
}

/// Steam as a table the test edits: each id's account, or none when Steam has no account
/// for it; an id missing from the table is unanswered, as is every id while `failing`.
#[derive(Default)]
pub(super) struct Table {
    pub accounts: BTreeMap<SteamId64, Option<Account>>,
    pub failing: bool,
    pub gsi: Option<UserState>,
    pub asked: Vec<Vec<SteamId64>>,
    /// Lines Steam writes into its game log, each readable from its moment on.
    pub log: Vec<LogLine>,
    log_given: usize,
}

impl Model for Table {
    fn presence(&mut self, _now: UnixMs, ids: &[SteamId64]) -> Answer {
        self.asked.push(ids.to_vec());
        if self.failing {
            return Answer::new();
        }
        ids.iter()
            .filter_map(|id| Some((*id, self.accounts.get(id)?.clone())))
            .collect()
    }
    fn gsi(&mut self, _now: UnixMs) -> Option<UserState> {
        self.gsi.clone()
    }
    fn log_lines(&mut self, now: UnixMs) -> Vec<LogLine> {
        let due: Vec<LogLine> = self.log[self.log_given..]
            .iter()
            .take_while(|line| line.at <= now)
            .copied()
            .collect();
        self.log_given += due.len();
        due
    }
}

/// The players, maps and label of one attempt.
pub(super) type JoinMaps = (Vec<SteamId64>, Vec<String>, Option<String>);

/// A map source the test edits; an attempt listed in `by_join` has players and maps of its
/// own.
#[derive(Default)]
pub(super) struct TestMaps {
    pub candidates: Vec<SteamId64>,
    pub maps: Vec<String>,
    pub label: Option<String>,
    pub prime: Option<PrimeRules>,
    pub verdicts: BTreeMap<GameServerId, Value>,
    pub by_join: std::collections::HashMap<JoinId, JoinMaps>,
    pub pass_over: PassOver,
}

impl MapSource for TestMaps {
    fn candidates(&self, join: &JoinId) -> Vec<SteamId64> {
        self.by_join.get(join).map_or_else(
            || self.candidates.clone(),
            |(players, _, _)| players.clone(),
        )
    }
    fn maps(&self, join: &JoinId) -> Vec<String> {
        self.by_join
            .get(join)
            .map_or_else(|| self.maps.clone(), |(_, maps, _)| maps.clone())
    }
    fn servers(&self, join: &JoinId) -> Vec<GameServerId> {
        match join {
            JoinId::Server(server) => vec![*server],
            _ => Vec::new(),
        }
    }
    fn label(&self, join: &JoinId) -> Option<String> {
        self.by_join
            .get(join)
            .map_or_else(|| self.label.clone(), |(_, _, label)| label.clone())
    }
    fn prime(&self, _: &JoinId) -> Option<PrimeRules> {
        self.prime
    }
    fn verdict(&self, _: &JoinId, server: GameServerId) -> Option<Value> {
        self.verdicts.get(&server).cloned()
    }
    fn passes_over(&self, join: &JoinId) -> PassOver {
        match join {
            JoinId::Map(_) | JoinId::LobbyMaps => self.pass_over.clone(),
            _ => PassOver::default(),
        }
    }
}

/// The engine in a simulated world.
pub(super) struct Sim<M: Model> {
    /// The moment `run_until(0)` names.
    pub base: UnixMs,
    pub now: UnixMs,
    pub joins: Joins,
    pub log: SteamLog,
    pub model: M,
    pub maps: TestMaps,
    pub opened: Vec<(UnixMs, String)>,
    pub journal: Vec<Record>,
    /// Every repaint, with the status it showed.
    pub painted: Vec<(UnixMs, JoinId, Status)>,
    /// The credential of every request, in order.
    pub asked_with: Vec<Credential>,
    /// While set, requests stay out until [`Sim::release`] answers them.
    pub hold: bool,
    held: Vec<Command>,
    queue: VecDeque<Command>,
}

/// A line of Steam's game log at `ms`, its stamp cut to the second.
pub(super) fn log_line(ms: i64, kind: LineKind) -> LogLine {
    LogLine {
        at: crate::steam_log::second_of(at(ms)),
        kind,
    }
}

/// A log that has shown CS2 running since the start, as process 7.
pub(super) fn log_cs2_open() -> SteamLog {
    SteamLog::read_back([log_line(-60_000, LineKind::Cs2Started { pid: 7 })])
}

impl<M: Model> Sim<M> {
    /// A world with a readable Steam log that has never shown CS2, so it answers nothing
    /// about CS2 being open, as without the log, but judges own arrivals.
    pub fn new(model: M) -> Self {
        Self {
            base: at(0),
            now: at(0),
            joins: Joins::default(),
            log: SteamLog::read_back([]),
            model,
            maps: TestMaps::default(),
            opened: Vec::new(),
            journal: Vec::new(),
            painted: Vec::new(),
            asked_with: Vec::new(),
            hold: false,
            held: Vec::new(),
            queue: VecDeque::new(),
        }
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "the tests start attempts from ids they make on the spot"
    )]
    pub fn start(&mut self, join: JoinId) {
        self.start_as(join, credentials());
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "the tests start attempts from ids they make on the spot"
    )]
    pub fn start_as(&mut self, join: JoinId, credentials: Credentials) {
        let state = self.model.gsi(self.now);
        let mut world = World {
            now: self.now,
            user_state: state.as_ref(),
            log: &mut self.log,
            maps: &self.maps,
        };
        let commands = self.joins.start(&mut world, &join, credentials, None);
        self.queue.extend(commands);
        self.drain();
    }

    /// The credential in use changes; whether anything happened.
    pub fn renew(&mut self, credentials: &Credentials) -> bool {
        let commands = self
            .joins
            .credentials_changed(self.now, credentials, &mut self.log);
        let any = !commands.is_empty();
        self.queue.extend(commands);
        self.drain();
        any
    }

    /// Steam turns `secret` down; whether anything happened.
    pub fn turned_down(&mut self, secret: &Secret) -> bool {
        let commands = self.joins.credential_turned_down(self.now, secret);
        let any = !commands.is_empty();
        self.queue.extend(commands);
        self.drain();
        any
    }

    pub fn cancel(&mut self, join: &JoinId, reason: EndReason) {
        let commands = self.joins.cancel(self.now, join, reason);
        self.queue.extend(commands);
        self.drain();
    }

    pub fn reset(&mut self) {
        let commands = self.joins.reset_all(self.now, &mut self.log);
        self.queue.extend(commands);
        self.drain();
    }

    /// Runs the engine until `ms` after the start, answering each request at once.
    pub fn run_until(&mut self, ms: i64) {
        let until = UnixMs(self.base.0 + ms);
        self.drain();
        while let Some(next) = self.joins.next_wake().filter(|next| *next <= until) {
            self.now = self.now.max(next);
            let state = self.model.gsi(self.now);
            let mut world = World {
                now: self.now,
                user_state: state.as_ref(),
                log: &mut self.log,
                maps: &self.maps,
            };
            let commands = self.joins.wake(&mut world);
            self.queue.extend(commands);
            self.drain();
        }
        self.now = self.now.max(until);
    }

    fn drain(&mut self) {
        while let Some(command) = self.queue.pop_front() {
            match command {
                held @ Command::AskPresence { .. } if self.hold => self.held.push(held),
                Command::AskPresence {
                    attempt,
                    ids,
                    credential,
                } => {
                    self.asked_with.push(credential);
                    let answer = self.model.presence(self.now, &ids);
                    let state = self.model.gsi(self.now);
                    let mut world = World {
                        now: self.now,
                        user_state: state.as_ref(),
                        log: &mut self.log,
                        maps: &self.maps,
                    };
                    let commands = self.joins.on_presence(&mut world, &attempt, &answer);
                    self.queue.extend(commands);
                }
                Command::ReadSteamLog { attempt } => {
                    let lines = self.model.log_lines(self.now);
                    self.log.take(lines);
                    let state = self.model.gsi(self.now);
                    let mut world = World {
                        now: self.now,
                        user_state: state.as_ref(),
                        log: &mut self.log,
                        maps: &self.maps,
                    };
                    let commands = self.joins.on_log_read(&mut world, &attempt);
                    self.queue.extend(commands);
                }
                Command::Open(url) => {
                    self.model.opened(self.now, &url);
                    self.opened.push((self.now, url));
                }
                Command::Journal(record) => self.journal.push(record),
                Command::Changed(join) => {
                    let status = self
                        .joins
                        .view(&join)
                        .map_or(Status::Cancelled, |view| view.status);
                    self.painted.push((self.now, join, status));
                }
            }
        }
    }

    /// Answers the oldest request held out, from the model as it is now.
    pub fn release(&mut self) {
        let hold = std::mem::replace(&mut self.hold, false);
        if !self.held.is_empty() {
            let request = self.held.remove(0);
            self.queue.push_back(request);
            self.drain();
        }
        self.hold = hold;
    }

    /// The URLs opened, in order.
    pub fn urls(&self) -> Vec<&str> {
        self.opened.iter().map(|(_, url)| url.as_str()).collect()
    }

    /// The statuses painted for `join`, in order.
    pub fn statuses(&self, join: &JoinId) -> Vec<Status> {
        self.painted
            .iter()
            .filter(|(_, painted, _)| painted == join)
            .map(|(_, _, status)| *status)
            .collect()
    }

    pub fn status(&self, join: &JoinId) -> Option<Status> {
        self.joins.view(join).map(|view| view.status)
    }

    /// The journal's records of `event`.
    pub fn records(&self, event: &str) -> Vec<&Record> {
        self.journal
            .iter()
            .filter(|record| record.event == event)
            .collect()
    }

    pub fn end_reason(&self, join: &JoinId) -> Option<String> {
        self.records("attempt-end")
            .iter()
            .filter(|record| record.get("join") == Some(&Value::from(join.to_string())))
            .map(|record| record.get("reason").unwrap().as_str().unwrap().to_owned())
            .next_back()
    }
}

/// The URL that joins `player` through `connect`.
pub(super) fn url(player: u64, connect: &str) -> String {
    format!("steam://rungame/730/{}/{connect}", id(player))
}

impl<M: Model> Sim<M> {
    /// A world whose clock starts at `base`.
    pub fn starting_at(model: M, base: UnixMs) -> Self {
        let mut sim = Self::new(model);
        sim.base = base;
        sim.now = base;
        sim
    }
}
