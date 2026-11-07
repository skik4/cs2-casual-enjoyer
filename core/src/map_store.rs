//! What the map finder keeps across runs, `map-finder.json` version 1 (04 §13).
//!
//! 1.0 reads and writes 0.9's file in 0.9's shape, so going back to 0.9 keeps the pool.
//! Fields a later version adds are kept as they are.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// Friends of friends kept, the first ones read (04 `FOF_MAX_IDS`).
pub const FOF_MAX_IDS: usize = 5000;

/// Friends of pool players kept, the newest lists (04 `POOL_FRIENDS_MAX_IDS`).
pub const POOL_FRIENDS_MAX_IDS: usize = 20_000;

/// A pool player (04 §4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolEntry {
    /// When Steam last showed the player on an official casual server.
    pub last_seen: UnixMs,
    /// The map seen then. Written, and read by nothing (04 smell 14).
    pub map: String,
}

/// Friends of pool players (04 §4.5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoolFriends {
    /// The ids found, oldest first.
    pub ids: Vec<SteamId64>,
    /// When each pool player's list was read.
    pub crawled: BTreeMap<SteamId64, UnixMs>,
}

/// Friends of the user's friends (04 §4.6).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FriendsOfFriends {
    /// The ids found.
    pub ids: Vec<SteamId64>,
    /// When the lists were read, or 0.
    pub fetched_at: UnixMs,
    /// How many friends were asked. Written, and read by nothing (04 smell 14).
    pub friends_count: u64,
}

/// A friends list the friend check read (04 §8.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendList {
    /// When it was read.
    pub at: UnixMs,
    /// The friends; empty for a closed list.
    pub ids: Vec<SteamId64>,
}

/// The map finder's store.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapStore {
    /// The pool, by player (04 §4.4).
    pub pool: BTreeMap<SteamId64, PoolEntry>,
    /// Friends of pool players (04 §4.5).
    pub pool_friends: PoolFriends,
    /// Friends of friends (04 §4.6).
    pub fof: FriendsOfFriends,
    /// When each player was last seen with a sign of Prime (04 §8.2).
    pub prime: BTreeMap<SteamId64, UnixMs>,
    /// The friend check's lists, read longest ago first (04 §8.5).
    pub friend_lists: Vec<(SteamId64, FriendList)>,
    /// Coplay candidates, with when each was found (08, step 4). New in 1.0, written as
    /// `coplayCandidates` and only while there are any; 0.9 ignores it.
    pub coplay: BTreeMap<SteamId64, UnixMs>,
    /// Fields of a later version, kept as they are.
    pub other: Map<String, Value>,
}

impl MapStore {
    /// Reads the store, keeping only what is valid, part by part (04 §13.2). Ids must be
    /// account ids, times whole numbers; anything else is left out, never the whole store.
    #[must_use]
    pub fn from_json(mut object: Map<String, Value>) -> Self {
        object.remove("version");
        let pool = entries(object.remove("pool").as_ref())
            .filter_map(|(id, entry)| {
                Some((
                    id,
                    PoolEntry {
                        last_seen: millis(entry.get("lastSeen")?)?,
                        map: entry
                            .get("map")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                    },
                ))
            })
            .collect();
        let prime = entries(object.remove("prime").as_ref())
            .filter_map(|(id, at)| Some((id, millis(at)?)))
            .collect();
        let coplay = entries(object.remove("coplayCandidates").as_ref())
            .filter_map(|(id, at)| Some((id, millis(at)?)))
            .collect();
        let fof = object.remove("fof").as_ref().and_then(|fof| {
            let mut ids = id_list(fof.get("ids")?.as_array()?);
            ids.truncate(FOF_MAX_IDS);
            Some(FriendsOfFriends {
                ids,
                fetched_at: fof.get("fetchedAt").and_then(millis).unwrap_or(UnixMs(0)),
                friends_count: fof.get("friendsCount").and_then(Value::as_u64).unwrap_or(0),
            })
        });
        let pool_friends = object.remove("poolFriends").as_ref().and_then(|friends| {
            let mut ids = id_list(friends.get("ids")?.as_array()?);
            ids.drain(..ids.len().saturating_sub(POOL_FRIENDS_MAX_IDS));
            Some(PoolFriends {
                ids,
                crawled: entries(friends.get("crawled"))
                    .filter_map(|(id, at)| Some((id, millis(at)?)))
                    .collect(),
            })
        });
        let mut friend_lists: Vec<(SteamId64, FriendList)> =
            entries(object.remove("friendLists").as_ref())
                .filter_map(|(id, list)| {
                    Some((
                        id,
                        FriendList {
                            at: millis(list.get("at")?)?,
                            ids: id_list(list.get("ids")?.as_array()?),
                        },
                    ))
                })
                .collect();
        friend_lists.sort_by_key(|(_, list)| list.at);
        Self {
            pool,
            pool_friends: pool_friends.unwrap_or_default(),
            fof: fof.unwrap_or_default(),
            prime,
            friend_lists,
            coplay,
            other: object,
        }
    }

    /// The store in version 1's shape (04 §13.1).
    #[must_use]
    pub fn to_json(&self) -> Map<String, Value> {
        let mut object = self.other.clone();
        object.insert("version".into(), json!(1));
        object.insert(
            "pool".into(),
            Value::Object(
                self.pool
                    .iter()
                    .map(|(id, entry)| {
                        (
                            id.to_string(),
                            json!({ "lastSeen": entry.last_seen.0, "map": entry.map }),
                        )
                    })
                    .collect(),
            ),
        );
        object.insert(
            "poolFriends".into(),
            json!({
                "ids": ids_json(&self.pool_friends.ids),
                "crawled": times_json(&self.pool_friends.crawled),
            }),
        );
        object.insert(
            "fof".into(),
            json!({
                "ids": ids_json(&self.fof.ids),
                "fetchedAt": self.fof.fetched_at.0,
                "friendsCount": self.fof.friends_count,
            }),
        );
        object.insert("prime".into(), times_json(&self.prime));
        object.insert(
            "friendLists".into(),
            Value::Object(
                self.friend_lists
                    .iter()
                    .map(|(id, list)| {
                        (
                            id.to_string(),
                            json!({ "at": list.at.0, "ids": ids_json(&list.ids) }),
                        )
                    })
                    .collect(),
            ),
        );
        if !self.coplay.is_empty() {
            object.insert("coplayCandidates".into(), times_json(&self.coplay));
        }
        object
    }
}

/// The entries of an object whose keys are account ids; other keys are left out.
fn entries(value: Option<&Value>) -> impl Iterator<Item = (SteamId64, &Value)> {
    value
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(key, value)| Some((SteamId64::parse(key)?, value)))
}

/// The account ids of a list, in order; anything else is left out.
fn id_list(values: &[Value]) -> Vec<SteamId64> {
    values
        .iter()
        .filter_map(Value::as_str)
        .filter_map(SteamId64::parse)
        .collect()
}

/// A time in milliseconds, written by 0.9 as a whole number.
fn millis(value: &Value) -> Option<UnixMs> {
    value.as_i64().map(UnixMs)
}

fn ids_json(ids: &[SteamId64]) -> Value {
    Value::Array(ids.iter().map(|id| json!(id.to_string())).collect())
}

fn times_json(times: &BTreeMap<SteamId64, UnixMs>) -> Value {
    Value::Object(
        times
            .iter()
            .map(|(id, at)| (id.to_string(), json!(at.0)))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&format!("{}", 76_561_198_000_000_000 + n)).unwrap()
    }

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(object) = value else {
            panic!("an object")
        };
        object
    }

    // spec: 04 §13.1, 04 §13.2
    #[test]
    fn reads_what_0_9_wrote_and_writes_it_back_the_same() {
        let written = object(json!({
            "version": 1,
            "pool": { id(1).to_string(): { "lastSeen": 1_000, "map": "de_dust2" } },
            "poolFriends": { "ids": [id(2).to_string()], "crawled": { id(1).to_string(): 900 } },
            "fof": { "ids": [id(3).to_string()], "fetchedAt": 800, "friendsCount": 12 },
            "prime": { id(4).to_string(): 700 },
            "friendLists": {
                id(5).to_string(): { "at": 600, "ids": [id(6).to_string()] },
                id(7).to_string(): { "at": 500, "ids": [] },
            },
        }));
        let store = MapStore::from_json(written.clone());
        assert_eq!(store.pool[&id(1)].map, "de_dust2");
        assert_eq!(store.friend_lists[0].0, id(7));
        assert_eq!(store.to_json(), written);
    }

    // spec: 04 §13.2
    #[test]
    fn junk_entries_are_left_out_and_the_rest_is_kept() {
        let store = MapStore::from_json(object(json!({
            "pool": {
                id(1).to_string(): { "lastSeen": 1_000 },
                "not an id": { "lastSeen": 1_000 },
                id(2).to_string(): { "lastSeen": "yesterday" },
                id(3).to_string(): "not an entry",
            },
            "prime": { id(4).to_string(): 700, id(5).to_string(): null },
            "fof": { "ids": [id(6).to_string(), "123", 5], "fetchedAt": "never" },
            "poolFriends": { "ids": "not a list", "crawled": {} },
            "friendLists": {
                id(7).to_string(): { "at": 600 },
                id(8).to_string(): { "at": 500, "ids": [id(9).to_string(), "x"] },
            },
        })));
        assert_eq!(store.pool.keys().copied().collect::<Vec<_>>(), vec![id(1)]);
        assert_eq!(store.pool[&id(1)].map, "");
        assert_eq!(store.prime.keys().copied().collect::<Vec<_>>(), vec![id(4)]);
        assert_eq!(store.fof.ids, vec![id(6)]);
        assert_eq!(store.fof.fetched_at, UnixMs(0));
        assert_eq!(store.pool_friends, PoolFriends::default());
        assert_eq!(store.friend_lists.len(), 1);
        assert_eq!(store.friend_lists[0].1.ids, vec![id(9)]);
    }

    // spec: 04 §13.2
    #[test]
    fn friends_of_friends_keep_the_first_and_pool_friends_the_last() {
        let ids = |count: u64, from: u64| -> Vec<String> {
            (0..count).map(|i| id(from + i).to_string()).collect()
        };
        let store = MapStore::from_json(object(json!({
            "fof": { "ids": ids(5001, 0) },
            "poolFriends": { "ids": ids(20_001, 10_000), "crawled": {} },
        })));
        assert_eq!(store.fof.ids.len(), FOF_MAX_IDS);
        assert_eq!(store.fof.ids[0], id(0));
        assert_eq!(store.pool_friends.ids.len(), POOL_FRIENDS_MAX_IDS);
        assert_eq!(store.pool_friends.ids[0], id(10_001));
    }

    // spec: 08 B4
    #[test]
    fn coplay_candidates_keep_the_time_they_were_found_and_are_written_only_while_any_wait() {
        let store = MapStore::from_json(object(json!({
            "coplayCandidates": { id(1).to_string(): 5_000, "junk": 1, id(2).to_string(): "x" },
        })));
        assert_eq!(store.coplay, BTreeMap::from([(id(1), UnixMs(5_000))]));
        assert_eq!(
            store.to_json().get("coplayCandidates"),
            Some(&json!({ id(1).to_string(): 5_000 }))
        );
        assert_eq!(MapStore::default().to_json().get("coplayCandidates"), None);
    }

    #[test]
    fn fields_of_a_later_version_are_kept() {
        let store = MapStore::from_json(object(json!({ "candidates": { "a": 1 } })));
        assert_eq!(store.to_json()["candidates"], json!({ "a": 1 }));
    }
}
