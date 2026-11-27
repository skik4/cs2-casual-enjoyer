//! What map, server and pinned-maps attempts read every iteration (03 §7; 04 §11): the
//! join engine's [`MapSource`], made of the finder, the keeper and the servers picked.

use std::collections::HashMap;

use serde_json::Value;

use super::finder::MapFinder;
use super::keeper::Keeper;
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

/// The finder, the keeper and the servers picked, as the join engine reads them.
#[derive(Debug, Clone, Copy)]
pub struct MapTargets<'a> {
    /// The finder.
    pub finder: &'a MapFinder,
    /// The keeper.
    pub keeper: &'a Keeper,
    /// Where the user is.
    pub location: &'a Location,
    /// Server joins, by server.
    pub picked: &'a HashMap<GameServerId, PickedServer>,
    /// A key reads friends lists.
    pub has_key: bool,
    /// The maps' names (04 §10.4).
    pub names: &'a MapNames,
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
            JoinId::PinnedMaps => self
                .finder
                .candidates_for_maps(self.keeper.pins(), self.location),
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
            JoinId::PinnedMaps => self.keeper.pins().to_vec(),
            JoinId::Friend(_) => Vec::new(),
        }
    }

    fn label(&self, join: &JoinId) -> Option<String> {
        match join {
            JoinId::Map(map) => Some(self.names.label(map)),
            JoinId::Server(server) => self.picked.get(server).map(|picked| picked.label.clone()),
            JoinId::PinnedMaps => Some(self.keeper.label(self.names)),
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
