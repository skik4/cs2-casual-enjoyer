//! What map, server and lobby attempts read every iteration (03 §7; 04 §11; 09 LB-4, LB-5):
//! the join engine's [`MapSource`], made of the finder, the lobby and the servers picked.

use std::collections::HashMap;

use serde_json::Value;

use super::finder::MapFinder;
use super::labels::MapNames;
use crate::join::{JoinId, MapSource, PrimeRules};
use crate::location::Location;
use crate::steam::presence::GameServerId;
use crate::steam_id::SteamId64;

/// A server row's Join: the map of the card clicked, and the label "<map> <score>" of the
/// click (04 §11.1). The join stays on that map (04 §14, smell 20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedServer {
    /// The map the server played at the click.
    pub map: String,
    /// The label at the click.
    pub label: String,
}

/// What the lobby's attempts are after, as it stands now (09 LB-4, LB-5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LobbyTarget {
    /// The lobby's maps still in casual's maps, in casual's order.
    pub maps: Vec<String>,
    /// The lobby server, its map, and the members on it.
    pub server: Option<(GameServerId, String, Vec<SteamId64>)>,
}

/// The finder, the lobby and the servers picked, as the join engine reads them.
#[derive(Debug, Clone, Copy)]
pub struct MapTargets<'a> {
    /// The finder.
    pub finder: &'a MapFinder,
    /// The lobby's target.
    pub lobby: &'a LobbyTarget,
    /// Where the user is.
    pub location: &'a Location,
    /// Server joins, by server.
    pub picked: &'a HashMap<GameServerId, PickedServer>,
    /// A key reads friends lists.
    pub has_key: bool,
    /// The maps' names (04 §10.4).
    pub names: &'a MapNames,
}

impl MapTargets<'_> {
    fn lobby_maps_label(&self) -> String {
        self.lobby
            .maps
            .iter()
            .map(|map| self.names.label(map))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl MapSource for MapTargets<'_> {
    fn candidates(&self, join: &JoinId) -> Vec<SteamId64> {
        match join {
            JoinId::Map(map) => self
                .finder
                .candidates_for_maps(std::slice::from_ref(map), self.location),
            JoinId::Server(server) => self.picked.get(server).map_or_else(Vec::new, |picked| {
                self.finder
                    .candidates_for_server(&picked.map, *server, self.location)
            }),
            JoinId::LobbyMaps => self
                .finder
                .candidates_for_maps(&self.lobby.maps, self.location),
            // The members on the lobby server first, then the finder's players there.
            JoinId::LobbyServer => {
                self.lobby
                    .server
                    .as_ref()
                    .map_or_else(Vec::new, |(server, map, members)| {
                        let mut ids = members.clone();
                        for id in self
                            .finder
                            .candidates_for_server(map, *server, self.location)
                        {
                            if !ids.contains(&id) {
                                ids.push(id);
                            }
                        }
                        ids
                    })
            }
            JoinId::Friend(_) => Vec::new(),
        }
    }

    fn maps(&self, join: &JoinId) -> Vec<String> {
        match join {
            JoinId::Map(map) => vec![map.clone()],
            JoinId::Server(server) => self
                .picked
                .get(server)
                .map(|picked| picked.map.clone())
                .into_iter()
                .collect(),
            JoinId::LobbyMaps => self.lobby.maps.clone(),
            JoinId::LobbyServer => self
                .lobby
                .server
                .as_ref()
                .map(|(_, map, _)| map.clone())
                .into_iter()
                .collect(),
            JoinId::Friend(_) => Vec::new(),
        }
    }

    fn server(&self, join: &JoinId) -> Option<GameServerId> {
        match join {
            JoinId::Server(server) => Some(*server),
            JoinId::LobbyServer => self.lobby.server.as_ref().map(|(server, _, _)| *server),
            _ => None,
        }
    }

    fn label(&self, join: &JoinId) -> Option<String> {
        match join {
            JoinId::Map(map) => Some(self.names.label(map)),
            JoinId::Server(server) => self.picked.get(server).map(|picked| picked.label.clone()),
            JoinId::LobbyMaps => Some(self.lobby_maps_label()),
            JoinId::LobbyServer => self
                .lobby
                .server
                .as_ref()
                .map(|(_, map, _)| self.names.label(map))
                .or_else(|| Some(self.lobby_maps_label())),
            JoinId::Friend(_) => None,
        }
    }

    fn prime(&self, _: &JoinId) -> Option<PrimeRules> {
        Some(PrimeRules {
            only: self.finder.prime_only(),
            checks: true,
        })
    }

    fn verdict(&self, _: &JoinId, server: GameServerId) -> Option<Value> {
        self.finder
            .prime_check(server, self.has_key)
            .map(|check| Value::from(check.verdict_str()))
    }
}
