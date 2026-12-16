//! The Servers tab, 0.9's Maps tab, as the page draws it (04 §10): the status, the map
//! rows and their servers with their facts and the friends on them, the sources
//! and the key. Buttons and their reasons
//! come from these facts in the page (04 §10.4 to §10.6).

use std::collections::HashMap;

use serde::Serialize;

use super::App;
use super::friends::JoinStatus;
use crate::credential::Credential;
use crate::join::JoinId;
use crate::location::Location;
use crate::maps::lists::{ReadState, Source};
use crate::maps::servers::Server;
use crate::steam::presence::{GameServerId, score_sides};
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
    /// The map rows, in the list's order (04 §7.6).
    pub maps: Vec<MapRow>,
    /// The sources block (04 §10.3).
    pub sources: Sources,
    /// The key line (04 §9.3): the main credential is a key.
    pub main_is_key: bool,
    /// A key is saved for the lists.
    pub key_saved: bool,
    /// The current server, else the last one, for the state block's line (04 §7.7).
    pub place: Option<super::places::PlaceView>,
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
    /// Servers with a player who counts as Prime (04 §8.3).
    pub prime_servers: usize,
    /// The user plays this map.
    pub here: bool,
    /// The map's join.
    pub join: Option<JoinStatus>,
    /// Its servers, best first (04 §10.5).
    pub rows: Vec<ServerRow>,
}

/// A server row (04 §10.5).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is a fact of its own that picks the row's word or button"
)]
pub struct ServerRow {
    /// The server's id.
    pub server: String,
    /// The two sides' rounds.
    pub score: Option<[u32; 2]>,
    /// Rounds played.
    pub rounds: Option<u32>,
    /// The match is over.
    pub over: bool,
    /// The user's own server.
    pub here: bool,
    /// Players who count as Prime (04 §8.3).
    pub prime_players: usize,
    /// The friend check's finding, `{verdict, reason}` (04 §8.5).
    pub check: Option<serde_json::Value>,
    /// The friends in casual on it, by the names their rows show (04 §10.5).
    pub friends: Vec<String>,
    /// The lobby server, while the lobby's search runs (09 LB-16).
    pub lobby_server: bool,
    /// Excluded from map joins for the run: its button is Return (04 §7.7).
    pub excluded: bool,
    /// Counts as not Prime: marked, or a marked player plays on it (04 §8.6).
    pub not_prime: bool,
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

fn server_row(
    app: &App,
    server: &Server,
    location: &Location,
    has_key: bool,
    friends: &HashMap<GameServerId, Vec<String>>,
    lobby_server: Option<GameServerId>,
) -> ServerRow {
    ServerRow {
        server: server.server_id.to_string(),
        score: server
            .score
            .as_deref()
            .and_then(score_sides)
            .map(|(ct, t)| [ct, t]),
        rounds: server.rounds,
        over: server.over,
        here: Some(server.server_id) == location.server,
        prime_players: server.prime_players,
        check: app
            .finder
            .prime_check(server.server_id, has_key)
            .map(|check| check.to_json()),
        friends: friends.get(&server.server_id).cloned().unwrap_or_default(),
        lobby_server: lobby_server == Some(server.server_id),
        excluded: app.finder.is_excluded(server.server_id),
        not_prime: app.finder.counts_not_prime(server),
        join: status(app, &JoinId::Server(server.server_id)),
    }
}

impl App {
    /// The Maps tab at `now`.
    pub(super) fn maps_view(
        &self,
        now: UnixMs,
        location: &Location,
        lobby_server: Option<GameServerId>,
    ) -> MapsView {
        let finder = &self.finder;
        let has_key = self.list_key().is_some();
        let round = finder.round_status();
        let shown = finder.shown_servers(location);
        let friends = self.roster.names_by_server(self.account.friends());
        let maps: Vec<MapRow> = finder
            .maps(location, self.casual.names())
            .into_iter()
            .map(|entry| MapRow {
                label: self.casual.names().label(&entry.map),
                servers: entry.servers,
                prime_servers: entry.prime_servers,
                here: location.map_to_block.as_deref() == Some(entry.map.as_str()),
                join: status(self, &JoinId::Map(entry.map.clone())),
                rows: finder
                    .servers_of(&entry.map, location)
                    .iter()
                    .map(|server| {
                        server_row(self, server, location, has_key, &friends, lobby_server)
                    })
                    .collect(),
                map: entry.map,
            })
            .collect();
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
            place: self.place_view(now),
        }
    }
}
