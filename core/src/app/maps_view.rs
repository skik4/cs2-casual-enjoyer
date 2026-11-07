//! The Maps tab as the page draws it (04 §10): the status, the pinned row, the map rows and
//! their servers with their slot facts, the sources and the key line. Labels and buttons
//! come from these facts in the page (04 §10.4 to §10.6).

use serde::Serialize;

use super::App;
use super::friends::JoinStatus;
use crate::credential::Credential;
use crate::join::JoinId;
use crate::location::Location;
use crate::maps::finder::joinable;
use crate::maps::labels::map_label;
use crate::maps::lists::{ReadState, Source};
use crate::maps::servers::Server;
use crate::steam::presence::score_sides;
use crate::time::UnixMs;

/// The Maps tab.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag picks one of the tab's messages on its own"
)]
pub struct MapsView {
    /// A round runs (04 §10.2).
    pub refreshing: bool,
    /// When the last round with answers ended, in ms.
    pub last_round_at: Option<i64>,
    /// How many players it asked about.
    pub polled: usize,
    /// "Prime only" (04 §8.4).
    pub prime_only: bool,
    /// A main credential is entered (04 §10.2, message 1).
    pub has_credential: bool,
    /// "Prime only" hides every known server (04 §10.2, message 2).
    pub hidden_by_prime_only: bool,
    /// The pinned row, while maps are pinned (04 §12.2).
    pub pinned: Option<PinnedRow>,
    /// The map rows, in the list's order (04 §7.6).
    pub maps: Vec<MapRow>,
    /// The sources block (04 §10.3).
    pub sources: Sources,
    /// The key line (04 §9.3): the main credential is a key.
    pub main_is_key: bool,
    /// A key is saved for the lists.
    pub key_saved: bool,
}

/// The pinned row (04 §12.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PinnedRow {
    /// The pinned maps' names joined by " / ".
    pub label: String,
    /// Free joinable servers of the pinned maps.
    pub free: usize,
    /// The user plays a pinned map.
    pub here: bool,
    /// The pinned-maps join.
    pub join: Option<JoinStatus>,
}

/// A map row (04 §10.4).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRow {
    /// The map's code.
    pub map: String,
    /// Its name.
    pub label: String,
    /// Servers shown.
    pub servers: usize,
    /// Joinable servers with a free slot.
    pub free: usize,
    /// Servers with a player who counts as Prime (04 §8.3).
    pub prime_servers: usize,
    /// The user plays this map.
    pub here: bool,
    /// The map is pinned.
    pub pinned: bool,
    /// The map's join.
    pub join: Option<JoinStatus>,
    /// Its servers, best first (04 §10.5).
    pub rows: Vec<ServerRow>,
}

/// A server row (04 §10.5).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRow {
    /// The server's id.
    pub server: String,
    /// The two sides' rounds.
    pub score: Option<[u32; 2]>,
    /// Rounds played.
    pub rounds: Option<u32>,
    /// The match is over.
    pub over: bool,
    /// A free slot.
    pub free: bool,
    /// The user's own server.
    pub here: bool,
    /// Players who count as Prime (04 §8.3).
    pub prime_players: usize,
    /// The friend check's finding, `{verdict, reason}` (04 §8.5).
    pub check: Option<serde_json::Value>,
    /// The server's join.
    pub join: Option<JoinStatus>,
}

/// The sources block (04 §10.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sources {
    /// Pool players.
    pub pool: usize,
    /// Pool players never seen with a sign of Prime.
    pub pool_without_prime: usize,
    /// Friends of pool players.
    pub pool_friends: usize,
    /// Their read.
    pub pool_friends_read: ReadView,
    /// Pool players whose list a read would take.
    pub pool_due: usize,
    /// Friends of friends.
    pub fof: usize,
    /// Their read.
    pub fof_read: ReadView,
    /// When the friends of friends were last read, in ms.
    pub fof_read_at: Option<i64>,
    /// The user's friends, whose lists that read takes.
    pub friends: usize,
    /// A key reads lists (04 §9.1).
    pub has_key: bool,
}

/// A source's read (04 §10.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum ReadView {
    /// No read runs.
    Idle,
    /// Lists done of how many.
    Reading {
        /// Done.
        done: usize,
        /// To do.
        total: usize,
    },
    /// The last read could use no list.
    Error,
}

impl From<ReadState> for ReadView {
    fn from(state: ReadState) -> Self {
        match state {
            ReadState::Idle => Self::Idle,
            ReadState::Reading { done, total } => Self::Reading { done, total },
            ReadState::Error => Self::Error,
        }
    }
}

fn status(app: &App, join: &JoinId) -> Option<JoinStatus> {
    app.joins
        .view(join)
        .and_then(|view| JoinStatus::of(view.status))
}

fn server_row(app: &App, server: &Server, location: &Location, has_key: bool) -> ServerRow {
    ServerRow {
        server: server.server_id.to_string(),
        score: server
            .score
            .as_deref()
            .and_then(score_sides)
            .map(|(ct, t)| [ct, t]),
        rounds: server.rounds,
        over: server.over,
        free: server.free_slot,
        here: Some(server.server_id) == location.server,
        prime_players: server.prime_players,
        check: app
            .finder
            .prime_check(server.server_id, has_key)
            .map(|check| check.to_json()),
        join: status(app, &JoinId::Server(server.server_id)),
    }
}

impl App {
    /// The Maps tab at `now`.
    pub(super) fn maps_view(&self, now: UnixMs, location: &Location) -> MapsView {
        let finder = &self.finder;
        let has_key = self.list_key().is_some();
        let round = finder.round_status();
        let shown = finder.shown_servers(location);
        let maps: Vec<MapRow> = finder
            .maps(location)
            .into_iter()
            .map(|entry| MapRow {
                label: map_label(&entry.map),
                servers: entry.servers,
                free: entry.free_servers,
                prime_servers: entry.prime_servers,
                here: location.map_to_block.as_deref() == Some(entry.map.as_str()),
                pinned: self.keeper.is_pinned(&entry.map),
                join: status(self, &JoinId::Map(entry.map.clone())),
                rows: finder
                    .servers_of(&entry.map, location)
                    .iter()
                    .map(|server| server_row(self, server, location, has_key))
                    .collect(),
                map: entry.map,
            })
            .collect();
        let pins = self.keeper.pins();
        let pinned = (!pins.is_empty()).then(|| PinnedRow {
            label: self.keeper.label(),
            free: shown
                .iter()
                .filter(|server| pins.contains(&server.map))
                .filter(|server| server.free_slot && joinable(server, location))
                .count(),
            here: location
                .map_to_block
                .as_ref()
                .is_some_and(|map| pins.contains(map)),
            join: status(self, &JoinId::PinnedMaps),
        });
        let store = &finder.store;
        MapsView {
            refreshing: round.refreshing,
            last_round_at: round.last_round_at.map(|at| at.0),
            polled: round.polled,
            prime_only: finder.prime_only(),
            has_credential: self.account.credential().is_some(),
            hidden_by_prime_only: finder.prime_only()
                && shown.is_empty()
                && !finder.current_servers(location).is_empty(),
            pinned,
            maps,
            sources: Sources {
                pool: store.pool.len(),
                pool_without_prime: store
                    .pool
                    .keys()
                    .filter(|id| !store.prime.contains_key(id))
                    .count(),
                pool_friends: store.pool_friends.ids.len(),
                pool_friends_read: finder.read_state(Source::PoolFriends).into(),
                pool_due: finder.pool_players_due(now).len(),
                fof: store.fof.ids.len(),
                fof_read: finder.read_state(Source::FriendsOfFriends).into(),
                fof_read_at: (store.fof.fetched_at.0 > 0).then_some(store.fof.fetched_at.0),
                friends: self.account.friends().len(),
                has_key,
            },
            main_is_key: matches!(self.account.credential(), Some(Credential::Key(_))),
            key_saved: self.settings.fof_api_key.is_some(),
        }
    }
}
