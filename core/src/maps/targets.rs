//! What map, server and lobby attempts read every iteration (03 §7; 04 §11; 09 LB-4, LB-5):
//! the join engine's [`MapSource`], made of the finder, the lobby and the servers picked.

use std::collections::HashMap;

use serde_json::Value;

use super::finder::MapFinder;
use super::labels::MapNames;
use crate::join::{JoinId, MapSource, PassOver, PrimeRules};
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
    /// The lobby server and the servers tied with it (09 LB-2), each with its map and the
    /// members on it; the first is the one the page names.
    pub servers: Vec<(GameServerId, String, Vec<SteamId64>)>,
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
            // The members on the lobby server and its ties first, then the finder's players
            // there: whoever shows a slot first is joined (09 LB-2).
            JoinId::LobbyServer => {
                let mut ids: Vec<SteamId64> = Vec::new();
                for (_, _, members) in &self.lobby.servers {
                    for id in members {
                        if !ids.contains(id) {
                            ids.push(*id);
                        }
                    }
                }
                for (server, map, _) in &self.lobby.servers {
                    for id in self
                        .finder
                        .candidates_for_server(map, *server, self.location)
                    {
                        if !ids.contains(&id) {
                            ids.push(id);
                        }
                    }
                }
                ids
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
            JoinId::LobbyServer => {
                let mut maps: Vec<String> = Vec::new();
                for (_, map, _) in &self.lobby.servers {
                    if !maps.contains(map) {
                        maps.push(map.clone());
                    }
                }
                maps
            }
            JoinId::Friend(_) => Vec::new(),
        }
    }

    fn servers(&self, join: &JoinId) -> Vec<GameServerId> {
        match join {
            JoinId::Server(server) => vec![*server],
            JoinId::LobbyServer => self
                .lobby
                .servers
                .iter()
                .map(|(server, _, _)| *server)
                .collect(),
            _ => Vec::new(),
        }
    }

    fn label(&self, join: &JoinId) -> Option<String> {
        match join {
            JoinId::Map(map) => Some(self.names.label(map)),
            JoinId::Server(server) => self.picked.get(server).map(|picked| picked.label.clone()),
            JoinId::LobbyMaps => Some(self.lobby_maps_label()),
            JoinId::LobbyServer => self
                .lobby
                .servers
                .first()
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

    fn passes_over(&self, join: &JoinId) -> PassOver {
        match join {
            // The servers the finder counts not Prime, from every player it shows on them;
            // the marked players for a candidate who moves meanwhile (04 §8.6).
            JoinId::Map(_) | JoinId::LobbyMaps => PassOver {
                excluded: self.finder.excluded().clone(),
                not_prime_servers: self
                    .finder
                    .store
                    .not_prime_servers
                    .keys()
                    .copied()
                    .chain(
                        self.finder
                            .current_servers(self.location)
                            .iter()
                            .filter(|server| self.finder.counts_not_prime(server))
                            .map(|server| server.server_id),
                    )
                    .collect(),
                not_prime_players: self.finder.store.not_prime.keys().copied().collect(),
            },
            _ => PassOver::default(),
        }
    }

    fn verdict(&self, _: &JoinId, server: GameServerId) -> Option<Value> {
        self.finder
            .prime_check(server, self.has_key)
            .map(|check| Value::from(check.verdict_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map_store::MapStore;
    use crate::time::UnixMs;

    fn server(n: u64) -> GameServerId {
        GameServerId::parse(&n.to_string()).unwrap()
    }

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    // spec: 09 LB-2, 09 LB-5
    #[test]
    fn the_lobby_server_attempt_goes_for_every_tied_server_members_first() {
        let finder = MapFinder::new(MapStore::default(), UnixMs(0));
        let lobby = LobbyTarget {
            maps: vec!["de_dust2".to_owned(), "de_mirage".to_owned()],
            servers: vec![
                (server(1), "de_dust2".to_owned(), vec![id(3)]),
                (server(2), "de_mirage".to_owned(), vec![id(4), id(3)]),
            ],
        };
        let location = Location::default();
        let picked = HashMap::new();
        let names = MapNames::default();
        let targets = MapTargets {
            finder: &finder,
            lobby: &lobby,
            location: &location,
            picked: &picked,
            has_key: false,
            names: &names,
        };
        let join = JoinId::LobbyServer;
        assert_eq!(targets.candidates(&join), [id(3), id(4)]);
        assert_eq!(targets.servers(&join), [server(1), server(2)]);
        assert_eq!(targets.maps(&join), ["de_dust2", "de_mirage"]);
        // A server row's join stays on its one server; a map join has none.
        assert_eq!(targets.servers(&JoinId::Server(server(7))), [server(7)]);
        assert_eq!(
            targets.servers(&JoinId::LobbyMaps),
            Vec::<GameServerId>::new()
        );
    }

    // spec: 04 §7.7, 04 §8.6, 09 LB-4
    #[test]
    fn map_joins_and_lobby_maps_pass_over_excluded_and_marked_servers_and_the_lobby_server_does_not()
     {
        let mut finder = MapFinder::new(MapStore::default(), UnixMs(0));
        finder.exclude(server(1), true);
        finder.mark_not_prime(server(2), &[id(5)], true, UnixMs(0));
        let lobby = LobbyTarget::default();
        let location = Location::default();
        let picked = HashMap::new();
        let names = MapNames::default();
        let targets = MapTargets {
            finder: &finder,
            lobby: &lobby,
            location: &location,
            picked: &picked,
            has_key: false,
            names: &names,
        };
        for join in [JoinId::Map("de_dust2".to_owned()), JoinId::LobbyMaps] {
            let pass_over = targets.passes_over(&join);
            assert!(pass_over.excluded.contains(&server(1)), "{join}");
            assert!(pass_over.not_prime_servers.contains(&server(2)), "{join}");
            assert!(pass_over.not_prime_players.contains(&id(5)), "{join}");
        }
        for join in [JoinId::LobbyServer, JoinId::Server(server(1))] {
            assert_eq!(targets.passes_over(&join), PassOver::default(), "{join}");
        }
    }
}
