//! The lobby (09): its maps, members and check box, the lobby server, and the attempts it
//! wants of the join engine. It never sends a connect itself (09 LB-12): the app starts and
//! cancels the attempts it names.

use crate::join::EndReason;
use crate::steam::presence::GameServerId;
use crate::steam_id::SteamId64;

/// Where a member is, from their Steam presence.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one fact of the member's presence, read on its own"
)]
pub struct Member {
    /// The member.
    pub id: SteamId64,
    /// In casual (02 RW-3's "in a supported mode").
    pub casual: bool,
    /// The server Steam shows.
    pub server: Option<GameServerId>,
    /// The map Steam shows.
    pub map: Option<String>,
    /// The match shows a final score.
    pub over: bool,
    /// Steam shows a connect: the server has a free slot (06 §10).
    pub connect: bool,
    /// On an official server, the only kind the join engine joins (03 §7).
    pub official: bool,
}

/// Where the user is (05 §9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct User<'a> {
    /// The server the user is on.
    pub server: Option<GameServerId>,
    /// The map of the user's casual match not over.
    pub casual_map: Option<&'a str>,
}

/// The lobby server (09 LB-2), and the servers tied with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LobbyServer {
    /// The server.
    pub server: GameServerId,
    /// Its map.
    pub map: String,
    /// The members on it, in the lobby's order.
    pub members: Vec<SteamId64>,
    /// The user is on it: no other server has as many of the lobby, or the user's is the
    /// lowest of those tied, where the others come (09 LB-2). Nowhere to go.
    pub user: bool,
    /// A member on it, or on one of its tied targets, shows a connect.
    pub free_slot: bool,
    /// The other tied servers the user may go for, lower than the user's own when the user is
    /// on one of them: `lobby-server` goes for them too, and joins whichever shows a slot
    /// first (09 LB-2).
    pub ties: Vec<LobbyServer>,
}

impl LobbyServer {
    /// Every server `lobby-server` goes for: this one, then its ties.
    pub fn targets(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self).chain(&self.ties)
    }
}

/// The lobby server (09 LB-2): among the official casual servers on a lobby map whose match
/// is not over, where the user or a member plays, the one with the most of them, the user
/// counted as any member (owner, 2026-11-29). A tie moves only toward a lower server id
/// (owner, 2026-12-16): a user on a tied server goes for the tied servers lower than their
/// own, and stays on the lowest; a user on none goes for them all. Of the targets, one that
/// shows a slot is named first, then the lowest id.
#[must_use]
pub fn lobby_server(maps: &[String], user: User<'_>, members: &[Member]) -> Option<LobbyServer> {
    let mut servers: Vec<LobbyServer> = Vec::new();
    let entry = |servers: &mut Vec<LobbyServer>, server: GameServerId, map: &str| {
        servers
            .iter()
            .position(|entry| entry.server == server)
            .unwrap_or_else(|| {
                servers.push(LobbyServer {
                    server,
                    map: map.to_owned(),
                    members: Vec::new(),
                    user: false,
                    free_slot: false,
                    ties: Vec::new(),
                });
                servers.len() - 1
            })
    };
    for member in members {
        let (Some(server), Some(map)) = (member.server, member.map.as_deref()) else {
            continue;
        };
        if !member.casual
            || !member.official
            || member.over
            || !maps.iter().any(|lobby| lobby == map)
        {
            continue;
        }
        let index = entry(&mut servers, server, map);
        servers[index].members.push(member.id);
        servers[index].free_slot |= member.connect;
    }
    if let (Some(server), Some(map)) = (user.server, user.casual_map)
        && maps.iter().any(|lobby| lobby == map)
    {
        let index = entry(&mut servers, server, map);
        servers[index].user = true;
    }
    let count = |entry: &LobbyServer| entry.members.len() + usize::from(entry.user);
    let most = servers.iter().map(count).max()?;
    let mut top: Vec<LobbyServer> = servers
        .into_iter()
        .filter(|entry| count(entry) == most)
        .collect();
    if top.len() == 1 {
        return top.pop();
    }
    // A tie: every app orders the servers by their id alike, and moves only go down, so two
    // members on two tied servers never go for each other's (09 LB-2, "Swaps").
    if let Some(own) = top.iter().find(|entry| entry.user).cloned() {
        top.retain(|entry| entry.server < own.server);
        if top.is_empty() {
            return Some(own);
        }
    }
    // Named first: one that shows a slot, so the page names where the attempt goes; then
    // the lowest id.
    top.sort_by_key(|entry| (!entry.free_slot, entry.server));
    let mut first = top.remove(0);
    first.free_slot |= top.iter().any(|entry| entry.free_slot);
    first.ties = top;
    Some(first)
}

/// The lobby's attempts whose target the user has reached, which the engine is left to end as
/// joined, rather than cancelled (03 §4.4; 09 LB-12): `lobby-maps` once the user plays a lobby
/// map, `lobby-server` once the user is on the lobby server.
#[must_use]
pub fn landed(server: Option<&LobbyServer>, user: User<'_>, active: &[String]) -> Vec<Want> {
    let mut landed = Vec::new();
    if server.is_some_and(|server| server.user) {
        landed.push(Want::Server);
    }
    if user
        .casual_map
        .is_some_and(|map| active.iter().any(|lobby| lobby == map))
    {
        landed.push(Want::Maps);
    }
    landed
}

/// An attempt the lobby wants running (09 LB-4 to LB-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Want {
    /// `lobby-server`: toward the lobby server.
    Server,
    /// `lobby-maps`: any server of a lobby map with a free slot.
    Maps,
}

/// What a lobby attempt's end means for the search (09 LB-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterEnd {
    /// The search goes on.
    GoesOn,
    /// The search stops, for this reason.
    Stops(EndReason),
}

/// The lobby (09 LB-1): its settings, and whether its search runs.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one fact of 09 LB-1, LB-8 or LB-13, read on its own"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lobby {
    maps: Vec<String>,
    members: Vec<SteamId64>,
    wait_elsewhere: bool,
    /// "Pause in the menu" (09 LB-8).
    pause_in_menu: bool,
    running: bool,
    /// Fallen quiet in the menu (09 LB-8).
    quiet: bool,
    /// `lobby-maps` ended with nothing to join; none starts until something shows (LB-13).
    maps_missing: bool,
    /// The lobby server `lobby-server` ended with nothing to join on; no new attempt toward
    /// it until the lobby server changes (LB-13).
    server_missing: Option<GameServerId>,
    /// The finder showed a joinable server with a free slot at the last step.
    last_joinable: bool,
    /// The lobby server, not the user's, at the last step.
    last_server: Option<GameServerId>,
    /// Whether CS2 showed a match at the last look; none while CS2 says nothing.
    was_in_match: Option<bool>,
    /// The excluded server the user asked to leave with "Start a new search" (04 §7.7;
    /// owner, 2026-12-16): while the user is still on it, it is no lobby map of theirs.
    leave: Option<GameServerId>,
}

impl Lobby {
    /// The lobby of the saved settings: its maps, and the check boxes (09 LB-1).
    #[must_use]
    pub fn new(maps: Vec<String>, wait_elsewhere: bool, pause_in_menu: bool) -> Self {
        Self {
            maps,
            wait_elsewhere,
            pause_in_menu,
            ..Self::default()
        }
    }

    /// The maps, as chosen.
    #[must_use]
    pub fn maps(&self) -> &[String] {
        &self.maps
    }

    /// The members, in the order added.
    #[must_use]
    pub fn members(&self) -> &[SteamId64] {
        &self.members
    }

    /// Whether `id` is a member.
    #[must_use]
    pub fn is_member(&self, id: SteamId64) -> bool {
        self.members.contains(&id)
    }

    /// "Wait on another server".
    #[must_use]
    pub const fn wait_elsewhere(&self) -> bool {
        self.wait_elsewhere
    }

    /// "Pause in the menu".
    #[must_use]
    pub const fn pause_in_menu(&self) -> bool {
        self.pause_in_menu
    }

    /// "Pause in the menu" clicked; off wakes a quiet search (09 LB-8). Returns whether it
    /// changed.
    pub fn set_pause_in_menu(&mut self, on: bool) -> bool {
        let changed = self.pause_in_menu != on;
        self.pause_in_menu = on;
        if !on {
            self.quiet = false;
        }
        changed
    }

    /// Whether the search runs.
    #[must_use]
    pub const fn running(&self) -> bool {
        self.running
    }

    /// Whether the search runs but is quiet in the menu (09 LB-8).
    #[must_use]
    pub const fn quiet(&self) -> bool {
        self.running && self.quiet
    }

    /// The lobby's maps still in casual's maps (09 LB-14), in casual's order. Without CS2's
    /// own list every chosen map counts.
    #[must_use]
    pub fn active_maps(&self, casual: Option<&[String]>) -> Vec<String> {
        match casual {
            Some(casual) => casual
                .iter()
                .filter(|map| self.maps.contains(map))
                .cloned()
                .collect(),
            None => self.maps.clone(),
        }
    }

    /// A chip clicked: the map goes in or out. Returns whether the settings changed.
    pub fn toggle_map(&mut self, map: &str) -> bool {
        if map.is_empty() {
            return false;
        }
        if let Some(index) = self.maps.iter().position(|chosen| chosen == map) {
            self.maps.remove(index);
        } else {
            self.maps.push(map.to_owned());
        }
        true
    }

    /// "Uncheck all" in the lobby maps window: every map goes, those that left casual too
    /// (09 LB-16). Returns whether any was there.
    pub fn clear_maps(&mut self) -> bool {
        if self.maps.is_empty() {
            return false;
        }
        self.maps.clear();
        true
    }

    /// The in-lobby square clicked: the friend goes in or out.
    pub fn toggle_member(&mut self, id: SteamId64) {
        if let Some(index) = self.members.iter().position(|member| *member == id) {
            self.members.remove(index);
        } else {
            self.members.push(id);
        }
    }

    /// Members who left the friends list leave the lobby (09 LB-1).
    pub fn keep_members(&mut self, friends: &[SteamId64]) {
        self.members.retain(|member| friends.contains(member));
    }

    /// The check box. Returns whether it changed.
    pub fn set_wait_elsewhere(&mut self, on: bool) -> bool {
        let changed = self.wait_elsewhere != on;
        self.wait_elsewhere = on;
        changed
    }

    /// "Start search": the search runs, from the menu too (09 LB-1, LB-8).
    pub fn start(&mut self) {
        self.running = true;
        self.quiet = false;
        self.maps_missing = false;
        self.server_missing = None;
    }

    /// "Start a new search" after excluding the server the user is on (04 §7.7): the
    /// search leaves it.
    pub fn set_leave(&mut self, server: Option<GameServerId>) {
        self.leave = server;
    }

    /// The excluded server the search leaves, while the user is on it (04 §7.7).
    #[must_use]
    pub const fn leave(&self) -> Option<GameServerId> {
        self.leave
    }

    /// Stop, or an end that stops the search (09 LB-13). The settings stay.
    pub fn stop(&mut self) {
        self.running = false;
        self.leave = None;
        self.quiet = false;
        self.maps_missing = false;
        self.server_missing = None;
    }

    /// What CS2 shows now (09 LB-8): `in_match` none while it says nothing. With "Pause in
    /// the menu" on, going from a match to the menu while no lobby attempt runs makes the
    /// search quiet; a casual match wakes it.
    pub fn on_cs2(&mut self, in_match: Option<bool>, casual_match: bool, attempt_runs: bool) {
        if self.running {
            if self.pause_in_menu
                && self.was_in_match == Some(true)
                && in_match == Some(false)
                && !attempt_runs
            {
                self.quiet = true;
            }
            if casual_match {
                self.quiet = false;
            }
        }
        self.was_in_match = in_match;
    }

    /// The attempts the search wants now (09 LB-4 to LB-6, LB-13). `joinable` says the
    /// finder shows a joinable server with a free slot on a lobby map.
    pub fn wants(
        &mut self,
        server: Option<&LobbyServer>,
        user: User<'_>,
        active: &[String],
        joinable: bool,
    ) -> Vec<Want> {
        // Something new to join: a server with a free slot shows, or another lobby server.
        let other = server
            .filter(|server| !server.user)
            .map(|server| server.server);
        if (joinable && !self.last_joinable) || (other.is_some() && other != self.last_server) {
            self.maps_missing = false;
        }
        self.last_joinable = joinable;
        self.last_server = other;
        if !self.running || self.quiet || active.is_empty() {
            return Vec::new();
        }
        let on_lobby_map = user
            .casual_map
            .is_some_and(|map| active.iter().any(|lobby| lobby == map));
        let maps = !self.maps_missing;
        match server {
            Some(server) if server.user => Vec::new(),
            Some(server) => {
                let mut wants = Vec::new();
                if self.server_missing != Some(server.server) {
                    wants.push(Want::Server);
                }
                if !server.free_slot && self.wait_elsewhere && !on_lobby_map && maps {
                    wants.push(Want::Maps);
                }
                wants
            }
            None if on_lobby_map || !maps => Vec::new(),
            None => vec![Want::Maps],
        }
    }

    /// A lobby attempt ended by itself (09 LB-13); `server` is the lobby server it went for.
    pub fn attempt_ended(
        &mut self,
        want: Want,
        reason: EndReason,
        server: Option<GameServerId>,
    ) -> AfterEnd {
        match reason {
            EndReason::Joined | EndReason::OtherJoined | EndReason::Lobby => AfterEnd::GoesOn,
            EndReason::Missing => {
                match want {
                    Want::Maps => self.maps_missing = true,
                    Want::Server => self.server_missing = server,
                }
                AfterEnd::GoesOn
            }
            other => {
                self.stop();
                AfterEnd::Stops(other)
            }
        }
    }
}

#[cfg(test)]
mod sim;
#[cfg(test)]
mod tests;
