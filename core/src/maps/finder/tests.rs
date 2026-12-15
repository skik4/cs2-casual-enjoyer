//! The map finder against Steam as the tests play it.

#![allow(
    clippy::unnecessary_wraps,
    reason = "Steam's answer holds an account or none, so the builders give what it holds"
)]

use std::collections::{BTreeMap, VecDeque};

use super::*;
use crate::gsi_state::MapBlock;
use crate::location::OwnMatch;
use crate::maps::checks::{Check, Reason, Verdict};
use crate::maps::lists::{ReadState, Source};
use crate::steam::requests::SteamError;
use crate::steam::rich_presence::RichPresence;

const SERVER_A: &str = "90071992547409921";
const SERVER_B: &str = "90071992547409922";
const USER: u64 = 1;

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn ids(range: std::ops::Range<u64>) -> Vec<SteamId64> {
    range.map(id).collect()
}

fn server(text: &str) -> GameServerId {
    GameServerId::parse(text).unwrap()
}

fn at(ms: i64) -> UnixMs {
    UnixMs(1_762_500_000_000 + ms)
}

/// A player on an official casual server.
fn official(map: &str, score: &str, connect: bool, on: &str, prime: bool) -> Option<Account> {
    let connect = if connect {
        r#""connect" "+gcconnectAABBCCDD" "#
    } else {
        ""
    };
    let trail = if prime { "1" } else { "0" };
    Some(Account {
        persona_name: "p".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(&format!(
            r##"{connect}"game:state" "game" "game:mode" "casual" "game:map" "{map}" "game:score" "{score}" "game:server" "kv" "steam_display" "#display_GameKnownMapScore" "game:xptrail" "{trail}""##
        )),
        server_id: Some(on.to_owned()),
        avatar: None,
    })
}

fn in_menu() -> Option<Account> {
    Some(Account {
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(r#""game:state" "lobby""#),
        ..Account::default()
    })
}

/// The finder with Steam played as tables.
struct Test {
    now: UnixMs,
    finder: MapFinder,
    accounts: BTreeMap<SteamId64, Option<Account>>,
    lists: BTreeMap<SteamId64, Result<Vec<SteamId64>, SteamError>>,
    failing: bool,
    can_ask: bool,
    has_key: bool,
    friends: Vec<SteamId64>,
    location: Location,
    asked: Vec<Vec<SteamId64>>,
    read: Vec<SteamId64>,
    saved: usize,
    journal: Vec<Record>,
    queue: VecDeque<MapCommand>,
}

fn context<'a>(
    test_now: UnixMs,
    can_ask: bool,
    has_key: bool,
    friends: &'a [SteamId64],
    location: &'a Location,
) -> MapContext<'a> {
    MapContext {
        now: test_now,
        user: Some(id(USER)),
        can_ask,
        has_key,
        friends,
        location,
    }
}

macro_rules! ctx {
    ($test:expr) => {
        context(
            $test.now,
            $test.can_ask,
            $test.has_key,
            &$test.friends,
            &$test.location,
        )
    };
}

impl Test {
    fn new() -> Self {
        Self {
            now: at(0),
            finder: MapFinder::new(MapStore::default(), at(0)),
            accounts: BTreeMap::new(),
            lists: BTreeMap::new(),
            failing: false,
            can_ask: true,
            has_key: true,
            friends: Vec::new(),
            location: Location::default(),
            asked: Vec::new(),
            read: Vec::new(),
            saved: 0,
            journal: Vec::new(),
            queue: VecDeque::new(),
        }
    }

    fn drain(&mut self) {
        while let Some(command) = self.queue.pop_front() {
            match command {
                MapCommand::AskPresence { request, ids } => {
                    self.asked.push(ids.clone());
                    let answer: crate::join::Answer = if self.failing {
                        crate::join::Answer::new()
                    } else {
                        ids.iter()
                            .filter_map(|id| Some((*id, self.accounts.get(id)?.clone())))
                            .collect()
                    };
                    let more = self.finder.on_presence(&ctx!(self), request, &answer);
                    self.queue.extend(more);
                }
                MapCommand::ReadFriends { request, whose } => {
                    self.read.push(whose);
                    let result = self
                        .lists
                        .get(&whose)
                        .cloned()
                        .unwrap_or(Err(SteamError::Network));
                    let more = self.finder.on_friends_list(&ctx!(self), request, result);
                    self.queue.extend(more);
                }
                MapCommand::Save(_) => self.saved += 1,
                MapCommand::Journal(record) => self.journal.push(record),
                MapCommand::Changed => {}
            }
        }
    }

    fn round(&mut self) {
        let commands = self.finder.start_round(&ctx!(self));
        self.queue.extend(commands);
        self.drain();
    }

    fn poll(&mut self, on: bool) {
        let commands = self.finder.set_polling(on, &ctx!(self));
        self.queue.extend(commands);
        self.drain();
    }

    fn run_until(&mut self, ms: i64) {
        while let Some(next) = self.finder.next_wake().filter(|next| *next <= at(ms)) {
            self.now = self.now.max(next);
            let commands = self.finder.wake(&ctx!(self));
            self.queue.extend(commands);
            self.drain();
        }
        self.now = self.now.max(at(ms));
    }

    fn gsi(&mut self, mode: &str, observed: Option<SteamId64>, listed: &[SteamId64]) {
        let state = UserState {
            map: Some(MapBlock {
                name: "de_dust2".to_owned(),
                mode: Some(mode.to_owned()),
                phase: Some("live".to_owned()),
                score: None,
                round: None,
            }),
            activity: Some("playing".to_owned()),
            map_loaded_at: None,
        };
        let commands = self
            .finder
            .on_gsi(&ctx!(self), Some(&state), observed, listed);
        self.queue.extend(commands);
        self.drain();
    }

    /// Players of Steam's coplay file become seeds (08, B3); says how many did.
    fn coplay_seeds(&mut self, ids: &[SteamId64]) -> usize {
        let (added, commands) = self.finder.add_seeds(&ctx!(self), ids);
        self.queue.extend(commands);
        self.drain();
        added
    }

    fn read_lists(&mut self, source: Source) -> bool {
        let (started, commands) = self.finder.read_lists(source, &ctx!(self));
        self.queue.extend(commands);
        self.drain();
        started
    }
}

// spec: 04 §5.1
#[test]
fn a_round_asks_friends_seeds_and_the_pool_most_recent_first_never_the_user() {
    let mut test = Test::new();
    test.friends = vec![id(USER), id(10), id(11)];
    test.finder.store.pool.insert(
        id(20),
        PoolEntry {
            last_seen: at(-5_000),
            map: String::new(),
        },
    );
    test.finder.store.pool.insert(
        id(21),
        PoolEntry {
            last_seen: at(-1_000),
            map: String::new(),
        },
    );
    test.finder.seeds.push(id(30));
    test.round();
    assert_eq!(test.asked[0], vec![id(10), id(11), id(30), id(21), id(20)]);
}

// spec: 08 B3, 04 §4.3, 04 §4.4
#[test]
fn coplay_players_are_seeds_asked_about_once_and_only_official_ones_join_the_pool() {
    let mut test = Test::new();
    test.finder.store.pool.insert(
        id(20),
        PoolEntry {
            last_seen: at(-1_000),
            map: String::new(),
        },
    );
    test.accounts.insert(
        id(40),
        official("de_dust2", "[ 2 : 1 ]", true, SERVER_A, false),
    );
    test.accounts.insert(id(41), in_menu());
    assert_eq!(
        test.coplay_seeds(&[id(40), id(41), id(20)]),
        2,
        "a pool player is no seed"
    );
    assert_eq!(test.asked, vec![vec![id(40), id(41)]], "asked at once");
    assert!(test.finder.store.pool.contains_key(&id(40)));
    assert!(!test.finder.store.pool.contains_key(&id(41)));
    assert_eq!(test.journal[0].event, "seeds");
    assert_eq!(
        test.coplay_seeds(&[id(40), id(41)]),
        0,
        "answered once, not asked again this run"
    );
    assert_eq!(test.asked.len(), 1);
}

// spec: 04 §5.1
#[test]
fn friends_of_pool_players_and_of_friends_take_the_room_left_a_different_slice_each_time() {
    let mut test = Test::new();
    test.friends = ids(100..100 + 2_990);
    test.finder.store.pool_friends.ids = ids(5_000..5_008);
    test.finder.store.fof.ids = ids(6_000..6_004);
    test.round();
    test.round();
    assert_eq!(test.asked[0].len(), MAX_IDS_PER_ROUND);
    assert_eq!(
        &test.asked[0][2_990..],
        &ids(5_000..5_008)[..8]
            .iter()
            .chain(&ids(6_000..6_002))
            .copied()
            .collect::<Vec<_>>()[..]
    );
    assert_eq!(test.asked[1][2_990..2_992], [id(6_002), id(6_003)]);
}

// spec: 04 §4.3, 04 §4.4
#[test]
fn seeds_are_asked_at_once_and_only_official_ones_join_the_pool() {
    let mut test = Test::new();
    test.accounts.insert(
        id(40),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, false),
    );
    test.accounts.insert(id(41), in_menu());
    test.gsi("casual", Some(id(40)), &[id(41), id(42)]);
    assert_eq!(test.asked, vec![vec![id(40), id(41), id(42)]]);
    assert!(test.finder.store.pool.contains_key(&id(40)));
    assert!(!test.finder.store.pool.contains_key(&id(41)));
    let record = &test.journal[0];
    assert_eq!(record.event, "seeds");
    assert_eq!(record.get("asked"), Some(&Value::from(3)));
    assert_eq!(record.get("answered"), Some(&Value::from(2)));
    assert_eq!(record.get("pooled"), Some(&Value::from(1)));
    // Answered ones are not asked again; the unanswered one rides with the next new seed.
    test.gsi("casual", Some(id(41)), &[id(42), id(43)]);
    assert_eq!(test.asked[1], vec![id(42), id(43)]);
}

// spec: 04 §4.3
#[test]
fn players_of_a_match_in_another_mode_are_not_asked_about() {
    let mut test = Test::new();
    test.gsi("competitive", Some(id(40)), &[id(41)]);
    assert_eq!(test.asked.len(), 0);
}

// spec: 04 §4.2, 04 §4.4
#[test]
fn friends_on_official_servers_feed_the_list_but_never_join_the_pool() {
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, false),
    );
    test.round();
    assert_eq!(test.finder.store.pool.len(), 0);
    assert_eq!(
        test.finder
            .maps(&test.location, &crate::maps::labels::MapNames::default())
            .len(),
        1
    );
}

// spec: 04 §4.4
#[test]
fn a_pool_player_seen_again_stays_another_month_and_old_ones_go() {
    // A month, 30 days (owner, 2026-12-15; 0.9 kept two weeks).
    assert_eq!(POOL_TTL_MS, 30 * 24 * 60 * 60 * 1000);
    let mut test = Test::new();
    test.finder.store.pool.insert(
        id(20),
        PoolEntry {
            last_seen: at(-POOL_TTL_MS + 1_000),
            map: String::new(),
        },
    );
    test.finder.store.pool.insert(
        id(21),
        PoolEntry {
            last_seen: at(-POOL_TTL_MS + 1_000),
            map: String::new(),
        },
    );
    test.accounts.insert(
        id(20),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, false),
    );
    test.round();
    test.now = at(5_000);
    test.round();
    assert_eq!(test.finder.store.pool[&id(20)].last_seen, at(5_000));
    assert!(!test.finder.store.pool.contains_key(&id(21)));
}

// spec: 04 §8.2
#[test]
fn a_sign_of_prime_is_remembered_after_it_fades() {
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, true),
    );
    test.round();
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 2 : 1 ]", false, SERVER_A, false),
    );
    test.round();
    let servers = test.finder.shown_servers(&test.location);
    assert_eq!(servers[0].prime_players, 1);
}

// spec: 04 §5.2
#[test]
fn a_round_steam_answered_not_at_all_keeps_the_servers_known() {
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, false),
    );
    test.round();
    test.failing = true;
    test.round();
    assert_eq!(test.finder.shown_servers(&test.location).len(), 1);
    assert_eq!(test.finder.round_status().last_round_at, Some(at(0)));
}

// spec: 04 §5.2, 06 §8
#[test]
fn without_a_credential_steam_takes_a_round_does_nothing() {
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.can_ask = false;
    test.round();
    assert_eq!(test.asked.len(), 0);
}

// spec: 04 §6.1
#[test]
fn polling_runs_a_round_at_once_then_every_30_s_and_stops_with_no_need() {
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.poll(true);
    test.run_until(65_000);
    assert_eq!(test.asked.len(), 3);
    test.poll(false);
    test.run_until(200_000);
    assert_eq!(test.asked.len(), 3);
}

// spec: 04 §7.4
#[test]
fn the_users_server_follows_cs2_when_it_moves_on_to_its_next_map() {
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 8 : 2 ]", true, SERVER_A, true),
    );
    test.round();
    test.location = Location {
        server: Some(server(SERVER_A)),
        in_cs2: true,
        own_match: Some(OwnMatch {
            map: "de_mirage".to_owned(),
            over: false,
        }),
        map_to_block: None,
    };
    let servers = test.finder.current_servers(&test.location);
    assert_eq!(servers[0].map, "de_mirage");
    assert!(!servers[0].free_slot);
    assert_eq!(servers[0].players.len(), 0);
    assert_eq!(
        servers[0].prime_players, 0,
        "its players are gone, their Prime too"
    );
}

// spec: 04 §7.5, 04 §7.6, 04 §11.1
#[test]
fn candidates_come_best_server_first_and_skip_finished_matches_and_the_users_server() {
    let mut test = Test::new();
    test.friends = vec![id(10), id(11), id(12)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 5 : 5 ]", false, SERVER_A, false),
    );
    test.accounts.insert(
        id(11),
        official("de_dust2", "[ 1 : 0 ]", true, SERVER_B, false),
    );
    test.accounts.insert(
        id(12),
        official("de_dust2", "[ 8 : 1 ]", true, "90071992547409923", false),
    );
    test.round();
    let maps = vec!["de_dust2".to_owned()];
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location),
        vec![id(11), id(10)]
    );
    test.location.server = Some(server(SERVER_B));
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location),
        vec![id(10)]
    );
}

// spec: 04 §8.4
#[test]
fn prime_only_keeps_the_list_and_map_joins_to_servers_with_a_sign_but_not_a_server_picked() {
    let mut test = Test::new();
    test.friends = vec![id(10), id(11)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, false),
    );
    test.accounts.insert(
        id(11),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_B, true),
    );
    test.round();
    test.finder.set_prime_only(true);
    assert_eq!(test.finder.shown_servers(&test.location).len(), 1);
    let maps = vec!["de_dust2".to_owned()];
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location),
        vec![id(11)]
    );
    assert_eq!(
        test.finder
            .candidates_for_server("de_dust2", server(SERVER_A), &test.location),
        vec![id(10)]
    );
}

// spec: 04 §7.5, 04 §7.7
#[test]
fn an_excluded_server_is_no_candidate_for_a_map_join_and_return_brings_it_back() {
    let mut test = Test::new();
    test.friends = vec![id(10), id(11)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, false),
    );
    test.accounts.insert(
        id(11),
        official("de_dust2", "[ 2 : 1 ]", true, SERVER_B, false),
    );
    test.round();
    let maps = vec!["de_dust2".to_owned()];
    assert_eq!(
        test.finder.exclude(server(SERVER_A), true),
        vec![MapCommand::Changed]
    );
    assert!(test.finder.is_excluded(server(SERVER_A)));
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location),
        vec![id(11)]
    );
    assert_eq!(
        test.finder.shown_servers(&test.location).len(),
        2,
        "the list keeps it, with Return in place of Join"
    );
    assert_eq!(
        test.finder
            .candidates_for_server("de_dust2", server(SERVER_A), &test.location),
        vec![id(10)],
        "a server join is not a map join"
    );
    let names = MapNames::default();
    assert_eq!(test.finder.maps(&test.location, &names)[0].free_servers, 1);
    test.finder.exclude(server(SERVER_A), false);
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location).len(),
        2
    );
}

// spec: 04 §8.6
#[test]
fn a_server_marked_not_prime_or_one_with_a_marked_player_is_left_out_with_prime_only_and_turning_the_mark_off_undoes_both()
 {
    let mut test = Test::new();
    test.friends = vec![id(10), id(11), id(12)];
    for n in 10..13 {
        test.finder.store.pool.insert(
            id(n),
            PoolEntry {
                last_seen: test.now,
                map: String::new(),
            },
        );
    }
    // Server A: a player with a sign and one without.
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, true),
    );
    test.accounts.insert(
        id(11),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, false),
    );
    // Server B: a player with a sign.
    test.accounts.insert(
        id(12),
        official("de_dust2", "[ 3 : 1 ]", true, SERVER_B, true),
    );
    test.round();
    test.finder.set_prime_only(true);
    let maps = vec!["de_dust2".to_owned()];
    assert_eq!(test.finder.shown_servers(&test.location).len(), 2);
    let players = test
        .finder
        .players_without_prime(server(SERVER_A), &test.location);
    assert_eq!(
        players,
        vec![id(11)],
        "the player with a sign is left alone"
    );
    test.finder
        .mark_not_prime(server(SERVER_A), &players, true, test.now);
    assert!(test.finder.marked_not_prime(server(SERVER_A)));
    assert!(!test.finder.store.not_prime.contains_key(&id(10)));
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location),
        vec![id(12)],
        "a marked server goes, though a player with a sign is on it"
    );
    // The marked player moves to server B, beside a player with a sign.
    test.accounts.insert(
        id(11),
        official("de_dust2", "[ 3 : 1 ]", true, SERVER_B, false),
    );
    test.now = at(30_000);
    test.round();
    assert!(
        test.finder
            .candidates_for_maps(&maps, &test.location)
            .is_empty(),
        "a server with a marked player counts as not Prime"
    );
    test.finder.set_prime_only(false);
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location).len(),
        3,
        "without Prime only a mark changes nothing"
    );
    test.finder.set_prime_only(true);
    test.finder
        .mark_not_prime(server(SERVER_A), &[], false, test.now);
    assert!(test.finder.store.not_prime.is_empty());
    assert!(test.finder.store.not_prime_servers.is_empty());
    assert_eq!(
        test.finder.candidates_for_maps(&maps, &test.location).len(),
        3,
        "turning the mark off undoes both"
    );
}

// spec: 04 §8.6
#[test]
fn a_player_marked_from_two_servers_keeps_the_mark_while_one_of_them_stays_marked() {
    let mut test = Test::new();
    test.finder
        .mark_not_prime(server(SERVER_A), &[id(11)], true, test.now);
    test.finder
        .mark_not_prime(server(SERVER_B), &[id(11)], true, test.now);
    test.finder
        .mark_not_prime(server(SERVER_B), &[], false, test.now);
    assert!(test.finder.store.not_prime.contains_key(&id(11)));
    test.finder
        .mark_not_prime(server(SERVER_A), &[], false, test.now);
    assert!(test.finder.store.not_prime.is_empty());
}

/// A Prime player on server A, with a friends list.
fn prime_on_a(test: &mut Test, list: Result<Vec<SteamId64>, SteamError>) {
    test.friends = vec![id(10)];
    test.accounts.insert(
        id(10),
        official("de_dust2", "[ 1 : 1 ]", true, SERVER_A, true),
    );
    test.lists.insert(id(10), list);
}

fn check_of(test: &Test) -> Option<Check> {
    test.finder.prime_check(server(SERVER_A), test.has_key)
}

// spec: 04 §8.5
#[test]
fn a_prime_player_with_no_friend_on_the_server_marks_it_alone() {
    let mut test = Test::new();
    prime_on_a(&mut test, Ok(vec![id(50)]));
    test.accounts.insert(id(50), in_menu());
    test.round();
    assert_eq!(check_of(&test).map(|c| c.verdict), Some(Verdict::Alone));
}

// spec: 04 §8.5
#[test]
fn a_friend_there_without_a_sign_of_prime_only_dims_the_mark() {
    let mut test = Test::new();
    prime_on_a(&mut test, Ok(vec![id(50)]));
    test.accounts.insert(
        id(50),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, false),
    );
    test.round();
    assert_eq!(check_of(&test).map(|c| c.verdict), Some(Verdict::Friend));
    test.finder.set_prime_only(true);
    assert_eq!(
        test.finder.shown_servers(&test.location).len(),
        1,
        "the list stays"
    );
    assert_eq!(
        check_of(&test).unwrap().to_json(),
        serde_json::json!({ "verdict": "friend", "reason": null })
    );
}

// spec: 04 §8.5
#[test]
fn friends_there_with_a_sign_mark_it_prime_friends() {
    let mut test = Test::new();
    prime_on_a(&mut test, Ok(vec![id(50)]));
    test.accounts.insert(
        id(50),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, true),
    );
    test.round();
    assert_eq!(
        check_of(&test).map(|c| c.verdict),
        Some(Verdict::PrimeFriends)
    );
}

// spec: 04 §8.2, 04 §8.5
#[test]
fn a_friends_sign_of_prime_seen_by_the_check_is_remembered_wherever_the_friend_plays() {
    let mut test = Test::new();
    prime_on_a(&mut test, Ok(vec![id(50), id(51), id(52)]));
    // With a sign on the same server, with a sign elsewhere, and with none
    test.accounts.insert(
        id(50),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, true),
    );
    test.accounts.insert(
        id(51),
        official("de_inferno", "[ 2 : 0 ]", false, SERVER_B, true),
    );
    test.accounts.insert(
        id(52),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, false),
    );
    test.round();
    assert_eq!(check_of(&test).map(|c| c.verdict), Some(Verdict::Friend));
    let prime = &test.finder.store.prime;
    assert!(prime.contains_key(&id(50)));
    assert!(prime.contains_key(&id(51)));
    assert!(!prime.contains_key(&id(52)));
}

// spec: 04 §8.5, 04 §14
#[test]
fn a_closed_list_is_unknown_for_a_day_and_a_failed_read_is_checked_again() {
    let mut test = Test::new();
    prime_on_a(&mut test, Err(SteamError::PrivateFriendsList));
    test.round();
    assert_eq!(
        check_of(&test),
        Some(Check {
            verdict: Verdict::Unknown,
            reason: Some(Reason::Closed)
        })
    );
    test.round();
    assert_eq!(
        test.read.len(),
        1,
        "the closed list is not read again within a day"
    );

    let mut test = Test::new();
    prime_on_a(&mut test, Err(SteamError::RateLimited));
    test.round();
    assert_eq!(
        check_of(&test).map(|c| c.reason),
        Some(Some(Reason::Pending))
    );
    test.lists.insert(id(10), Ok(vec![]));
    test.round();
    assert_eq!(test.read.len(), 2, "a failure is no closed list");
}

// spec: 04 §8.5
#[test]
fn an_unanswered_friend_proves_nobody_absent_and_no_key_reads_nothing() {
    let mut test = Test::new();
    prime_on_a(&mut test, Ok(vec![id(50), id(51)]));
    test.accounts.insert(id(50), in_menu());
    test.round();
    assert_eq!(
        check_of(&test).map(|c| c.reason),
        Some(Some(Reason::Pending))
    );

    let mut test = Test::new();
    prime_on_a(&mut test, Ok(vec![id(50)]));
    test.has_key = false;
    test.round();
    assert_eq!(test.read.len(), 0);
    assert_eq!(check_of(&test).map(|c| c.reason), Some(Some(Reason::NoKey)));
}

// spec: 04 §8.5
#[test]
fn a_run_makes_at_most_four_checks_that_ask_steam() {
    let mut test = Test::new();
    test.friends = ids(10..16);
    for n in 10..16 {
        test.accounts.insert(
            id(n),
            official(
                "de_dust2",
                "[ 1 : 1 ]",
                true,
                &format!("9007199254740{}", 9_930 + n),
                true,
            ),
        );
        test.lists.insert(id(n), Ok(vec![id(n + 100)]));
    }
    test.round();
    assert_eq!(test.read.len(), CHECKS_PER_ROUND_FOR_TEST);
}

const CHECKS_PER_ROUND_FOR_TEST: usize = crate::maps::checks::CHECKS_PER_ROUND;

// spec: 04 §4.5, 04 §9.2
#[test]
fn pool_players_lists_are_read_on_the_click_250_ms_apart_once_a_day() {
    let mut test = Test::new();
    test.finder.store.pool.insert(
        id(20),
        PoolEntry {
            last_seen: at(-1_000),
            map: String::new(),
        },
    );
    test.finder.store.pool.insert(
        id(21),
        PoolEntry {
            last_seen: at(-5_000),
            map: String::new(),
        },
    );
    test.lists
        .insert(id(20), Ok(vec![id(60), id(USER), id(21)]));
    test.lists.insert(id(21), Ok(vec![id(61), id(60)]));
    assert!(test.read_lists(Source::PoolFriends));
    assert_eq!(test.read, vec![id(20)]);
    test.run_until(250);
    assert_eq!(test.read, vec![id(20), id(21)]);
    test.run_until(1_000);
    assert_eq!(test.finder.store.pool_friends.ids, vec![id(60), id(61)]);
    assert_eq!(
        test.finder.reads.state(Source::PoolFriends),
        ReadState::Idle
    );
    assert!(!test.read_lists(Source::PoolFriends), "read within a day");
    test.has_key = false;
    test.now = at(LIST_FRESH_MS + 2_000);
    assert!(!test.read_lists(Source::PoolFriends), "never without a key");
}

// spec: 04 §4.6, 04 §9.4
#[test]
fn friends_of_friends_leave_out_the_user_and_their_friends_and_no_readable_list_is_an_error() {
    let mut test = Test::new();
    test.friends = vec![id(10), id(11)];
    test.lists
        .insert(id(10), Ok(vec![id(USER), id(11), id(70)]));
    test.lists
        .insert(id(11), Err(SteamError::PrivateFriendsList));
    assert!(test.read_lists(Source::FriendsOfFriends));
    test.run_until(1_000);
    assert_eq!(test.finder.store.fof.ids, vec![id(70)]);
    let mut test = Test::new();
    test.friends = vec![id(10)];
    test.finder.store.fof.ids = vec![id(99)];
    test.lists
        .insert(id(10), Err(SteamError::PrivateFriendsList));
    test.read_lists(Source::FriendsOfFriends);
    test.run_until(1_000);
    assert_eq!(
        test.finder.reads.state(Source::FriendsOfFriends),
        ReadState::Error
    );
    assert_eq!(
        test.finder.store.fof.ids,
        vec![id(99)],
        "what was read before stays"
    );
}

// spec: 04 §10.3, 04 §9.2
#[test]
fn clearing_friends_of_friends_stops_a_read_under_way_which_then_adds_nothing() {
    let mut test = Test::new();
    test.friends = vec![id(10), id(11)];
    test.lists.insert(id(10), Ok(vec![id(70)]));
    test.lists.insert(id(11), Ok(vec![id(71)]));
    test.read_lists(Source::FriendsOfFriends);
    test.finder.clear_fof(test.now);
    test.run_until(1_000);
    assert_eq!(test.finder.store.fof.ids.len(), 0);
    assert_eq!(test.read, vec![id(10)]);
}

// spec: 04 §10.3
#[test]
fn clearing_the_pool_can_keep_the_players_seen_with_a_sign_of_prime() {
    let mut test = Test::new();
    test.finder.store.pool.insert(
        id(20),
        PoolEntry {
            last_seen: at(0),
            map: String::new(),
        },
    );
    test.finder.store.pool.insert(
        id(21),
        PoolEntry {
            last_seen: at(0),
            map: String::new(),
        },
    );
    test.finder.store.prime.insert(id(20), at(0));
    test.finder.store.pool_friends.crawled.insert(id(21), at(0));
    assert_eq!(test.finder.clear_pool(test.now, true), 1);
    assert!(test.finder.store.pool.contains_key(&id(20)));
    assert!(
        test.finder.store.pool_friends.crawled.is_empty(),
        "the read mark goes with its player"
    );
}

// spec: 04 §13.3
#[test]
fn the_store_is_saved_once_shortly_after_a_change_and_not_when_nothing_changed() {
    let mut test = Test::new();
    test.accounts.insert(
        id(40),
        official("de_dust2", "[ 1 : 1 ]", false, SERVER_A, false),
    );
    test.gsi("casual", Some(id(40)), &[]);
    test.run_until(SAVE_AFTER_MS - 1);
    assert_eq!(test.saved, 0);
    test.run_until(SAVE_AFTER_MS);
    assert_eq!(test.saved, 1);
    test.accounts.remove(&id(40));
    test.friends = vec![id(10)];
    test.accounts.insert(id(10), in_menu());
    test.round();
    test.run_until(10_000);
    assert_eq!(
        test.saved, 1,
        "a round that changed nothing stored writes nothing"
    );
}
