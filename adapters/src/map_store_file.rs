//! `map-finder.json` in the data folder: the pool and the lists of the map finder (04 §13).

use std::io;
use std::path::{Path, PathBuf};

use casual_core::map_store::MapStore;

use crate::json_file::{JsonFile, JsonLoad, Layout, SaveError};

/// The file's name in the data folder.
pub const FILE_NAME: &str = "map-finder.json";

/// Larger writes are refused (04 `STORE_MAX_BYTES`). Every list at its limit still fits.
pub const MAX_BYTES: usize = 5 * 1024 * 1024;

/// What a load found.
#[derive(Debug, PartialEq, Eq)]
pub enum MapLoaded {
    /// No store yet.
    Missing,
    /// The store, with junk entries left out (04 §13.2).
    Read(MapStore),
    /// The file held no store. It now sits at `kept_as`, and the finder starts empty.
    Broken {
        /// Where the file was moved.
        kept_as: PathBuf,
    },
}

/// The map finder's store file.
#[derive(Debug)]
pub struct MapStoreFile {
    file: JsonFile,
}

impl MapStoreFile {
    /// The store in `data_dir`. Nothing is read until [`MapStoreFile::load`].
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            file: JsonFile::new(data_dir.join(FILE_NAME), Layout::Compact, Some(MAX_BYTES)),
        }
    }

    /// Reads the store.
    ///
    /// # Errors
    ///
    /// The file is there but could not be read; writes then wait for a load that works.
    pub fn load(&mut self) -> io::Result<MapLoaded> {
        Ok(match self.file.load()? {
            JsonLoad::Missing => MapLoaded::Missing,
            JsonLoad::Object(object) => MapLoaded::Read(MapStore::from_json(object)),
            JsonLoad::Broken { kept_as } => MapLoaded::Broken { kept_as },
        })
    }

    /// Writes the store whole (04 §13.4).
    ///
    /// # Errors
    ///
    /// Before a load has worked, past [`MAX_BYTES`], or when the write fails. The file is
    /// then as it was.
    pub fn save(&self, store: &MapStore) -> Result<(), SaveError> {
        self.file.save(store.to_json())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use casual_core::map_store::{
        FriendList, FriendsOfFriends, NotPrimeMark, PoolEntry, PoolFriends,
    };
    use casual_core::steam::presence::GameServerId;
    use casual_core::steam_id::SteamId64;
    use casual_core::time::UnixMs;
    use serde_json::json;

    use super::*;
    use crate::test_dir::TestDir;

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    fn ids(count: u64, from: u64) -> Vec<SteamId64> {
        (0..count).map(|i| id(from + i)).collect()
    }

    /// An official server's id: anonymous, account type 4.
    fn server(n: u64) -> GameServerId {
        GameServerId::parse(&(90_071_992_547_409_920 + n).to_string()).unwrap()
    }

    fn loaded(dir: &TestDir) -> MapStoreFile {
        let mut file = MapStoreFile::new(dir.path());
        file.load().unwrap();
        file
    }

    // spec: 04 §13.4
    #[test]
    fn round_trips_the_store_and_reads_a_missing_file_as_missing() {
        let dir = TestDir::new();
        assert_eq!(
            MapStoreFile::new(dir.path()).load().unwrap(),
            MapLoaded::Missing
        );

        let mut store = MapStore::default();
        store.pool.insert(
            id(1),
            PoolEntry {
                last_seen: UnixMs(1),
                map: String::new(),
            },
        );
        loaded(&dir).save(&store).unwrap();
        assert_eq!(
            MapStoreFile::new(dir.path()).load().unwrap(),
            MapLoaded::Read(store)
        );
    }

    // spec: 04 §13.4
    #[test]
    fn a_store_with_every_list_at_its_limit_still_fits() {
        let dir = TestDir::new();
        let now = UnixMs(1_762_500_000_000);
        let pool_ids = ids(5000, 0);
        let store = MapStore {
            pool: pool_ids
                .iter()
                .map(|&player| {
                    (
                        player,
                        PoolEntry {
                            last_seen: now,
                            map: "de_ancient".to_owned(),
                        },
                    )
                })
                .collect(),
            pool_friends: PoolFriends {
                ids: ids(20_000, 100_000),
                crawled: pool_ids.iter().map(|&player| (player, now)).collect(),
            },
            fof: FriendsOfFriends {
                ids: ids(5000, 200_000),
                fetched_at: now,
                friends_count: 300,
            },
            prime: ids(20_000, 300_000)
                .into_iter()
                .map(|player| (player, now))
                .collect::<BTreeMap<_, _>>(),
            friend_lists: (0..250)
                .map(|i| {
                    (
                        id(400_000 + i),
                        FriendList {
                            at: now,
                            ids: ids(200, 500_000 + i * 200),
                        },
                    )
                })
                .collect(),
            // The not-Prime marks have no cap (04 §8.6); a thousand servers marked, with
            // ten players each, still fit beside every list at its limit.
            not_prime_servers: (0..1000)
                .map(|i| (server(i), now))
                .collect::<BTreeMap<_, _>>(),
            not_prime: ids(10_000, 600_000)
                .into_iter()
                .enumerate()
                .map(|(i, player)| {
                    (
                        player,
                        NotPrimeMark {
                            at: now,
                            servers: [server(i as u64 / 10)].into(),
                        },
                    )
                })
                .collect(),
            other: serde_json::Map::new(),
        };
        loaded(&dir).save(&store).unwrap();
        let size = fs::metadata(dir.path().join(FILE_NAME)).unwrap().len();
        assert!(size < 5 * 1024 * 1024, "{size}");
    }

    // spec: 04 §13.4
    #[test]
    fn a_store_too_big_is_refused_and_the_file_stays_as_it_was() {
        let dir = TestDir::new();
        let file = loaded(&dir);
        file.save(&MapStore::default()).unwrap();
        let before = fs::read(dir.path().join(FILE_NAME)).unwrap();

        let mut huge = MapStore::default();
        huge.other
            .insert("blob".into(), json!("x".repeat(6 * 1024 * 1024)));
        assert!(matches!(file.save(&huge), Err(SaveError::TooBig { .. })));
        assert_eq!(fs::read(dir.path().join(FILE_NAME)).unwrap(), before);
    }
}
