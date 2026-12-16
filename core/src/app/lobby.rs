//! The lobby in the app (09): its inputs, the step that keeps its attempts in line with
//! what it wants after every event, and what the page draws of it.

use std::collections::BTreeSet;

use serde::Serialize;

use super::{App, Effect, JoinRequest};
use crate::gsi_state::UserState;
use crate::join::{EndReason, JoinId, Record, Status};
use crate::lobby::{AfterEnd, LobbyServer, Member, User, Want, landed};
use crate::location::Location;
use crate::maps::targets::LobbyTarget;
use crate::steam::presence::GameServerId;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// The lobby's two attempts, each with what it stands for.
const ATTEMPTS: [(JoinId, Want); 2] = [
    (JoinId::LobbyServer, Want::Server),
    (JoinId::LobbyMaps, Want::Maps),
];

/// The lobby's inputs (09 LB-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LobbyInput {
    /// A map's box in the lobby maps window: in or out.
    Map(String),
    /// "Uncheck all" in the lobby maps window: every map out (09 LB-16). One input, not a
    /// toggle per map, so a second click before the next snapshot checks nothing again.
    ClearMaps,
    /// "Check all" in the lobby maps window: every map the window lists as casual's goes in
    /// (09 LB-16; owner, 2026-12-15). One input, as Uncheck all.
    CheckAllMaps,
    /// A friend's in-lobby square.
    Member(SteamId64),
    /// "Wait on another server".
    WaitElsewhere(bool),
    /// "Pause in the menu" (LB-8).
    PauseInMenu(bool),
    /// "Stop".
    Stop,
}

/// A place the state block names: a map's name and its score (09 LB-3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// The map's name.
    pub map: String,
    /// The score, "3 : 1"; none while unknown.
    pub score: Option<String>,
}

/// Where the user waits while the lobby server is full (09 LB-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WaitsAt {
    /// In CS2's menu.
    Menu,
    /// On the current server, with the check box off or off a lobby map.
    Here,
    /// On another server of a lobby map, the check box on.
    Elsewhere,
}

/// The lobby's state, as the state block draws it (09 LB-3, LB-8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LobbyState {
    /// The search has not started.
    SetUp,
    /// Quiet in the menu after a match (LB-8).
    Quiet,
    /// No lobby server.
    WaitingNoServer,
    /// The lobby server is elsewhere, and its attempt waits.
    WaitingFull {
        /// The lobby server.
        server: Place,
        /// The members on it.
        members: Vec<String>,
        /// Where the user waits.
        at: WaitsAt,
        /// The user's own place, while on a server.
        here: Option<Place>,
    },
    /// A lobby attempt is connecting.
    Connecting {
        /// The lobby server, when the attempt is toward it.
        server: Option<Place>,
    },
    /// On the lobby server, members elsewhere.
    IsHere {
        /// The server.
        server: Place,
        /// The members on it.
        here: Vec<String>,
        /// The members in casual elsewhere.
        others: Vec<String>,
        /// Where the first of them plays.
        others_place: Option<Place>,
    },
    /// The user and every member in casual on the lobby server.
    Together {
        /// The server.
        server: Place,
    },
    /// CS2 shows `gameover` on the user's server.
    Over,
    /// No members: the user plays a lobby map.
    Alone {
        /// The server.
        server: Place,
    },
}

/// A map's chip (09 LB-1, LB-14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyChip {
    /// The map's code.
    pub map: String,
    /// Its name.
    pub label: String,
    /// In the lobby.
    pub on: bool,
    /// In the lobby but no longer in casual's maps: not searched, with "not in casual". The
    /// window draws its box checked, as it is still among the lobby's maps (09 LB-14).
    pub gone: bool,
}

/// The lobby as the page draws it (09 LB-16).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one fact the page draws on its own"
)]
pub struct LobbyView {
    /// The chips: casual's maps, then the lobby's maps that left them.
    pub chips: Vec<LobbyChip>,
    /// The names of the lobby's maps still in casual, in casual's order.
    pub maps: Vec<String>,
    /// The members' names, in the order added.
    pub members: Vec<String>,
    /// "Wait on another server".
    pub wait_elsewhere: bool,
    /// "Pause in the menu" (LB-8).
    pub pause_in_menu: bool,
    /// The search runs, quiet or not: every row's Join is off (LB-9).
    pub running: bool,
    /// Start search may be clicked: the lobby has a map in casual (LB-1), and no plain join
    /// runs (LB-9).
    pub can_start: bool,
    /// The state.
    pub state: LobbyState,
}

/// The lobby's facts at a moment.
struct Facts {
    location: Location,
    state: Option<UserState>,
    active: Vec<String>,
    members: Vec<Member>,
    server: Option<LobbyServer>,
    joinable: bool,
    /// The user is on the excluded server the search leaves: the user counts as on no lobby
    /// map (04 §7.7; owner, 2026-12-16).
    leaving: bool,
}

impl App {
    /// Start search may be clicked: the lobby has a map in casual (LB-1), and no plain join
    /// runs (LB-9).
    fn can_start(&self, facts: &Facts) -> bool {
        !facts.active.is_empty() && !self.joins.any_plain_running()
    }

    /// A lobby input (09 LB-1, LB-9).
    pub(super) fn lobby_input(&mut self, now: UnixMs, input: LobbyInput, out: &mut Vec<Effect>) {
        match input {
            LobbyInput::Map(map) => {
                if self.lobby.toggle_map(&map) {
                    self.settings.lobby_maps = self.lobby.maps().to_vec();
                    out.push(Effect::SaveSettings(self.settings.clone()));
                }
            }
            LobbyInput::ClearMaps => {
                if self.lobby.clear_maps() {
                    self.settings.lobby_maps = Vec::new();
                    out.push(Effect::SaveSettings(self.settings.clone()));
                }
            }
            LobbyInput::CheckAllMaps => {
                let mut changed = false;
                for map in self.lobby_window_maps(now) {
                    if !self.lobby.maps().contains(&map) {
                        changed |= self.lobby.toggle_map(&map);
                    }
                }
                if changed {
                    self.settings.lobby_maps = self.lobby.maps().to_vec();
                    out.push(Effect::SaveSettings(self.settings.clone()));
                }
            }
            LobbyInput::Member(id) => {
                if self.account.friends().contains(&id) {
                    self.lobby.toggle_member(id);
                }
            }
            LobbyInput::WaitElsewhere(on) => {
                if self.lobby.set_wait_elsewhere(on) {
                    self.settings.lobby_wait_elsewhere_off = !on;
                    out.push(Effect::SaveSettings(self.settings.clone()));
                }
            }
            LobbyInput::PauseInMenu(on) => {
                if self.lobby.set_pause_in_menu(on) {
                    self.settings.lobby_pause_in_menu_off = !on;
                    out.push(Effect::SaveSettings(self.settings.clone()));
                }
            }
            LobbyInput::Stop => self.stop_lobby(now, "stop", out),
        }
    }

    /// Stops the search, its settings kept (09 LB-13): its attempts end.
    pub(super) fn stop_lobby(&mut self, now: UnixMs, why: &str, out: &mut Vec<Effect>) {
        if !self.lobby.running() {
            return;
        }
        self.lobby.stop();
        out.push(Effect::Journal(
            Record::new(now, "lobby-stop").with("reason", why.to_owned()),
        ));
        self.lobby_attempts(now, &[], &[], out);
    }

    /// Whether "Exclude" on the server asks "Start a new search?" (04 §7.7; owner,
    /// 2026-12-16): the user plays on it, in a casual match on a lobby map, and with the
    /// server excluded no lobby server would draw the user elsewhere, so the search would have
    /// nothing to do; and the search may start, or runs. Members on the server do not count
    /// once it is excluded: the user leaves them.
    pub(super) fn may_leave(&self, now: UnixMs, server: GameServerId) -> bool {
        let facts = self.lobby_facts_skipping(now, Some(server));
        let on_lobby_map = facts
            .location
            .map_to_block
            .as_ref()
            .is_some_and(|map| facts.active.contains(map));
        facts.location.server == Some(server)
            && on_lobby_map
            && facts.server.is_none()
            && (self.lobby.running() || self.can_start(&facts))
    }

    /// "Start a new search", the yes to the question after "Exclude" (04 §7.7; owner,
    /// 2026-12-16): the search goes for another server of a lobby map while the user plays
    /// on, and moves the user once a slot shows. It starts as Start search does; a search
    /// that runs looks again. Nothing happens once the question no longer stands.
    pub(super) fn new_search(&mut self, now: UnixMs, server: GameServerId, out: &mut Vec<Effect>) {
        if !self.finder.is_excluded(server) || !self.may_leave(now, server) {
            return;
        }
        self.lobby.set_leave(Some(server));
        out.push(Effect::Journal(Record::new(now, "new-search")));
        if self.lobby.running() && !self.lobby.quiet() {
            self.lobby.start();
            self.lobby_step(now, out);
        } else {
            self.join(now, JoinRequest::Lobby, out);
        }
    }

    /// "Start search", once the credentials and the CS2 check have let it (09 LB-12). A
    /// lobby with no map in casual does not start (LB-1).
    pub(super) fn start_lobby(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        if self.lobby.active_maps(self.casual.rotation()).is_empty() {
            return;
        }
        self.lobby.start();
        out.push(Effect::Journal(
            Record::new(now, "lobby-start")
                .with("maps", self.lobby.maps().join(","))
                .with("members", self.lobby.members().len()),
        ));
        self.lobby_step(now, out);
    }

    /// The lobby's target for the join engine (09 LB-4, LB-5).
    pub(super) fn lobby_target(&self, now: UnixMs) -> LobbyTarget {
        let facts = self.lobby_facts(now);
        LobbyTarget {
            servers: facts.server.as_ref().map_or_else(Vec::new, |server| {
                server
                    .targets()
                    .map(|entry| (entry.server, entry.map.clone(), entry.members.clone()))
                    .collect()
            }),
            maps: facts.active,
        }
    }

    /// After every event: what CS2 shows, how the lobby's attempts ended, and the attempts
    /// started or cancelled to match what the lobby wants (09 LB-4 to LB-8, LB-13).
    pub(super) fn lobby_step(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        self.lobby.keep_members(self.account.friends());
        let state = self.user_state(now);
        let runs = ATTEMPTS.iter().any(|(join, _)| self.joins.is_running(join));
        self.lobby.on_cs2(
            state.as_ref().map(UserState::in_match),
            state
                .as_ref()
                .is_some_and(|state| state.in_match() && state.mode() == Some("casual")),
            runs,
        );
        // A reset takes the attempts away with their ends: it stops the search (LB-13).
        if self.joins.resets() != self.lobby_resets_seen {
            self.lobby_resets_seen = self.joins.resets();
            self.stop_lobby(now, EndReason::Reset.as_str(), out);
        }
        let mut facts = self.lobby_facts(now);
        // The search needs a map in casual: the last one taken out, or gone from casual's
        // maps, stops it (LB-1, LB-14).
        if facts.active.is_empty() {
            self.stop_lobby(now, "no-map", out);
        }
        let target = facts.server.as_ref().map(|server| server.server);
        for (join, want) in &ATTEMPTS {
            let Some((number, reason)) = self.joins.end_of(join) else {
                continue;
            };
            if self.lobby_ends_seen.get(join) == Some(&number) {
                continue;
            }
            self.lobby_ends_seen.insert(join.clone(), number);
            // Joined: Steam showed the user off the server it was to leave (04 §7.7).
            if *want == Want::Maps && reason == EndReason::Joined {
                self.lobby.set_leave(None);
            }
            if !self.lobby.running() {
                continue;
            }
            if let AfterEnd::Stops(reason) = self.lobby.attempt_ended(*want, reason, target) {
                out.push(Effect::Journal(
                    Record::new(now, "lobby-stop").with("reason", reason.as_str()),
                ));
                self.lobby_attempts(now, &[], &[], out);
            }
        }
        // Off the server it was to leave, the search forgets it (04 §7.7); the facts follow.
        if self.lobby.leave().is_some() && self.lobby.leave() != facts.location.server {
            self.lobby.set_leave(None);
            facts = self.lobby_facts(now);
        } else if self.lobby.leave().is_none() && facts.leaving {
            facts = self.lobby_facts(now);
        }
        let user = User {
            server: facts.location.server,
            casual_map: if facts.leaving {
                None
            } else {
                facts.location.map_to_block.as_deref()
            },
        };
        let wants = self
            .lobby
            .wants(facts.server.as_ref(), user, &facts.active, facts.joinable);
        let mut landed = if self.lobby.running() {
            landed(facts.server.as_ref(), user, &facts.active)
        } else {
            Vec::new()
        };
        // On an excluded server `lobby-maps` has not joined (04 §7.7): left running, it would
        // move the user off the lobby server.
        if facts
            .location
            .server
            .is_some_and(|server| self.finder.is_excluded(server))
        {
            landed.retain(|want| *want != Want::Maps);
        }
        self.lobby_attempts(now, &wants, &landed, out);
    }

    /// Starts the attempts in `wants` that do not run, and cancels the others, but for those
    /// in `landed`: the user is where they went, and the engine ends them as joined
    /// (03 §4.4), which its own-arrival check needs (03 §5.2; 09 LB-12).
    fn lobby_attempts(
        &mut self,
        now: UnixMs,
        wants: &[Want],
        landed: &[Want],
        out: &mut Vec<Effect>,
    ) {
        for (join, want) in &ATTEMPTS {
            let wanted = wants.contains(want);
            let runs = self.joins.is_running(join);
            if landed.contains(want) {
                continue;
            }
            if wanted && !runs {
                let Ok(credentials) = self.account.usable(now) else {
                    self.stop_lobby(now, "credentials", out);
                    return;
                };
                self.start_attempt(now, join, credentials, None, out);
            } else if !wanted && runs {
                let commands = self.joins.cancel(now, join, EndReason::Lobby);
                self.join_commands(commands, out);
            }
        }
    }

    fn lobby_facts(&self, now: UnixMs) -> Facts {
        self.lobby_facts_skipping(now, None)
    }

    /// The servers that cannot be the lobby server (04 §7.7, §8.6; owner, 2026-12-16): the
    /// excluded ones, and with "Prime only" those that count not Prime, as map joins skip
    /// them. Each app has its own: nothing passes between the members' apps.
    fn lobby_skips(&self, location: &Location) -> BTreeSet<GameServerId> {
        let mut skips = self.finder.excluded().clone();
        if self.finder.prime_only() {
            skips.extend(self.finder.not_prime_server_ids(location));
        }
        skips
    }

    /// The facts, as if `extra` were skipped too: what excluding it would make of them.
    fn lobby_facts_skipping(&self, now: UnixMs, extra: Option<GameServerId>) -> Facts {
        let location = self.location(now);
        let state = self.user_state(now);
        let active = self.lobby.active_maps(self.casual.rotation());
        let over_here = state
            .as_ref()
            .and_then(|state| state.map.as_ref())
            .is_some_and(|map| map.phase.as_deref() == Some("gameover"))
            .then_some(location.server)
            .flatten();
        let members: Vec<Member> = self
            .lobby
            .members()
            .iter()
            .filter_map(|id| self.roster.member(*id))
            .map(|mut member| {
                // CS2 says at once that the user's match is over; Steam's copy lags.
                if over_here.is_some() && member.server == over_here {
                    member.over = true;
                }
                member
            })
            .collect();
        // A skipped server is no place to gather: neither the members nor the user on it
        // count toward the lobby server (04 §7.7, §8.6).
        let mut skips = self.lobby_skips(&location);
        skips.extend(extra);
        let counted: Vec<Member> = members
            .iter()
            .filter(|member| !member.server.is_some_and(|server| skips.contains(&server)))
            .cloned()
            .collect();
        let skipped_here = location
            .server
            .is_some_and(|server| skips.contains(&server));
        // "Start a new search" leaves the excluded server the user is on, members there or
        // not: it is no lobby server (04 §7.7).
        let leaving = self.lobby.running()
            && location.server.is_some()
            && self.lobby.leave() == location.server;
        let user = User {
            server: location.server,
            casual_map: if leaving {
                None
            } else {
                location.map_to_block.as_deref()
            },
        };
        let gathering = User {
            casual_map: if skipped_here { None } else { user.casual_map },
            ..user
        };
        let server = crate::lobby::lobby_server(&active, gathering, &counted);
        let joinable = self
            .finder
            .maps(&location, self.casual.names())
            .iter()
            .any(|entry| entry.free_servers > 0 && active.contains(&entry.map));
        Facts {
            location,
            state,
            active,
            members,
            server,
            joinable,
            leaving,
        }
    }

    /// The lobby server's id while the search runs, for the rows' marks (09 LB-16).
    pub(super) fn lobby_server_id(
        &self,
        now: UnixMs,
    ) -> Option<crate::steam::presence::GameServerId> {
        if !self.lobby.running() {
            return None;
        }
        self.lobby_facts(now).server.map(|server| server.server)
    }

    /// The maps the lobby maps window lists as casual's, in its order: the rotation, or
    /// while it is unknown the maps seen and the lobby's own (09 LB-16).
    fn lobby_window_maps(&self, now: UnixMs) -> Vec<String> {
        let names = self.casual.names();
        let rotation = self.casual.rotation();
        let facts = self.lobby_facts(now);
        rotation.map_or_else(
            || {
                let shown = self.finder.maps(&facts.location, names);
                let mut maps = self
                    .casual
                    .maps(shown.iter().map(|entry| entry.map.as_str()));
                for map in self.lobby.maps() {
                    if !maps.contains(map) {
                        maps.push(map.clone());
                    }
                }
                maps
            },
            <[String]>::to_vec,
        )
    }

    /// The lobby as the page draws it (09 LB-3, LB-16).
    pub(super) fn lobby_view(&self, now: UnixMs) -> LobbyView {
        let names = self.casual.names();
        let facts = self.lobby_facts(now);
        let casual = self.lobby_window_maps(now);
        let mut chips: Vec<LobbyChip> = casual
            .iter()
            .map(|map| LobbyChip {
                map: map.clone(),
                label: names.label(map),
                on: self.lobby.maps().contains(map),
                gone: false,
            })
            .collect();
        for map in self.lobby.maps() {
            if !casual.contains(map) {
                chips.push(LobbyChip {
                    map: map.clone(),
                    label: names.label(map),
                    on: false,
                    gone: true,
                });
            }
        }
        LobbyView {
            chips,
            maps: facts.active.iter().map(|map| names.label(map)).collect(),
            members: self
                .lobby
                .members()
                .iter()
                .map(|id| self.roster.name(*id))
                .collect(),
            wait_elsewhere: self.lobby.wait_elsewhere(),
            pause_in_menu: self.lobby.pause_in_menu(),
            running: self.lobby.running(),
            can_start: self.can_start(&facts),
            state: self.lobby_state(&facts),
        }
    }

    /// The user's own place, from CS2: its map and score.
    fn own_place(&self, facts: &Facts) -> Option<Place> {
        let map = facts.state.as_ref()?.map.as_ref()?;
        Some(Place {
            map: self.casual.names().label(&map.name),
            score: map.score.map(|score| format!("{} : {}", score.ct, score.t)),
        })
    }

    /// The lobby server's place: CS2's score while the user is on it, else a member's.
    fn server_place(&self, facts: &Facts, server: &LobbyServer) -> Place {
        let own = if server.user {
            self.own_place(facts).and_then(|place| place.score)
        } else {
            None
        };
        Place {
            map: self.casual.names().label(&server.map),
            score: own.or_else(|| server.members.first().and_then(|id| self.roster.score(*id))),
        }
    }

    fn names(&self, ids: impl IntoIterator<Item = SteamId64>) -> Vec<String> {
        ids.into_iter().map(|id| self.roster.name(id)).collect()
    }

    fn lobby_state(&self, facts: &Facts) -> LobbyState {
        if !self.lobby.running() {
            return LobbyState::SetUp;
        }
        if self.lobby.quiet() {
            return LobbyState::Quiet;
        }
        let own = facts.state.as_ref().and_then(|state| state.map.as_ref());
        if own.is_some_and(|map| {
            map.mode.as_deref() == Some("casual") && map.phase.as_deref() == Some("gameover")
        }) {
            return LobbyState::Over;
        }
        if let Some(server) = facts.server.as_ref().filter(|server| server.user) {
            return self.on_lobby_server(facts, server);
        }
        // On a server this app skips, with no lobby server elsewhere and no wish to leave, the
        // search sits where the user plays: say so as it would there, alone or with the
        // members on it (04 §7.7).
        if facts.server.is_none() && !facts.leaving {
            let user = User {
                server: facts.location.server,
                casual_map: facts.location.map_to_block.as_deref(),
            };
            if let Some(server) = crate::lobby::lobby_server(&facts.active, user, &facts.members)
                .filter(|server| server.user)
            {
                return self.on_lobby_server(facts, &server);
            }
        }
        let connecting = |join: &JoinId| {
            self.joins
                .view(join)
                .is_some_and(|view| view.status == Status::Connecting)
        };
        if connecting(&JoinId::LobbyServer) {
            return LobbyState::Connecting {
                server: facts
                    .server
                    .as_ref()
                    .map(|server| self.server_place(facts, server)),
            };
        }
        if connecting(&JoinId::LobbyMaps) {
            return LobbyState::Connecting { server: None };
        }
        let Some(server) = &facts.server else {
            return LobbyState::WaitingNoServer;
        };
        let in_match = own.is_some() || facts.location.server.is_some();
        let on_lobby_map = !facts.leaving
            && facts
                .location
                .map_to_block
                .as_ref()
                .is_some_and(|map| facts.active.contains(map));
        let at = if !in_match {
            WaitsAt::Menu
        } else if self.lobby.wait_elsewhere() && on_lobby_map {
            WaitsAt::Elsewhere
        } else {
            WaitsAt::Here
        };
        LobbyState::WaitingFull {
            server: self.server_place(facts, server),
            members: self.names(server.members.iter().copied()),
            at,
            here: if in_match {
                self.own_place(facts)
            } else {
                None
            },
        }
    }

    /// The user on the lobby server: alone, all together, or with members elsewhere.
    fn on_lobby_server(&self, facts: &Facts, server: &LobbyServer) -> LobbyState {
        let place = self.server_place(facts, server);
        if facts.members.is_empty() && self.lobby.members().is_empty() {
            return LobbyState::Alone { server: place };
        }
        let others: Vec<&Member> = facts
            .members
            .iter()
            .filter(|member| member.casual && member.server != Some(server.server))
            .collect();
        if others.is_empty() {
            return LobbyState::Together { server: place };
        }
        LobbyState::IsHere {
            server: place,
            here: self.names(server.members.iter().copied()),
            others: self.names(others.iter().map(|member| member.id)),
            others_place: others.first().and_then(|member| {
                Some(Place {
                    map: self.casual.names().label(member.map.as_deref()?),
                    score: self.roster.score(member.id),
                })
            }),
        }
    }
}
