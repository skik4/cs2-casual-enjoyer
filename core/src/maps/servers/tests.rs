use super::*;
use crate::steam::presence::Account;
use crate::steam::rich_presence::RichPresence;

const SERVER_A: &str = "90071992547409921";
const SERVER_B: &str = "90071992547409922";

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn server(text: &str) -> GameServerId {
    GameServerId::parse(text).unwrap()
}

/// A player on an official casual server.
fn official(map: &str, score: &str, connect: Option<&str>, on: &str, trail: &str) -> Presence {
    let connect = connect.map_or(String::new(), |connect| {
        format!(r#""connect" "{connect}" "#)
    });
    Presence::of(&Account {
        persona_name: "p".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(&format!(
            r##"{connect}"game:state" "game" "game:mode" "casual" "game:map" "{map}" "game:score" "{score}" "game:server" "kv" "steam_display" "#display_GameKnownMapScore" "game:xptrail" "{trail}""##
        )),
        server_id: Some(on.to_owned()),
        avatar: None,
    })
}

fn build(players: &[(u64, Presence)], since: &[(u64, i64)]) -> Vec<Server> {
    build_servers(
        players.iter().map(|(n, player)| (id(*n), player)),
        |player| {
            since
                .iter()
                .find(|(n, _)| id(*n) == player)
                .map(|(_, at)| UnixMs(*at))
        },
        |_, player| player.prime_sign,
    )
}

// spec: 04 §7.1, 04 §7.3
#[test]
fn groups_official_players_by_server_with_their_score_slot_and_prime() {
    let servers = build(
        &[
            (
                1,
                official("de_dust2", "[ 3 : 1 ]", Some("+gcconnectAA"), SERVER_A, "2"),
            ),
            (2, official("de_dust2", "[ 3 : 1 ]", None, SERVER_A, "0")),
            (3, official("de_mirage", "[ 0 : 0 ]", None, SERVER_B, "0")),
        ],
        &[],
    );
    assert_eq!(servers.len(), 2);
    let dust = &servers[0];
    assert_eq!(dust.server_id, server(SERVER_A));
    assert_eq!(dust.map, "de_dust2");
    assert_eq!(dust.score.as_deref(), Some("[ 3 : 1 ]"));
    assert_eq!(dust.rounds, Some(4));
    assert!(!dust.over);
    assert!(dust.free_slot);
    assert_eq!(dust.prime_players, 1);
    assert_eq!(dust.players.len(), 2);
    assert!(!servers[1].free_slot);
}

// spec: 04 §7.1
#[test]
fn players_off_official_servers_or_without_a_map_count_for_nothing() {
    let community = Presence::of(&Account {
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(
            r#""game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:server" "community""#,
        ),
        server_id: Some("85568392931758174".to_owned()),
        ..Account::default()
    });
    assert_eq!(
        build(&[(1, community), (2, Presence::default())], &[]),
        vec![]
    );
}

// spec: 04 §7.2, 04 §3.3
#[test]
fn a_finished_match_is_marked_over() {
    let servers = build(
        &[(1, official("de_dust2", "[ 8 : 2 ]", None, SERVER_A, "0"))],
        &[],
    );
    assert!(servers[0].over);
}

// spec: 04 §7.2
#[test]
fn after_a_match_the_next_map_of_whoever_changed_last_wins_over_players_still_showing_the_last() {
    let servers = build(
        &[
            (1, official("de_dust2", "[ 8 : 2 ]", None, SERVER_A, "0")),
            (
                2,
                official(
                    "de_mirage",
                    "[ 0 : 0 ]",
                    Some("+gcconnectBB"),
                    SERVER_A,
                    "0",
                ),
            ),
        ],
        &[(1, 1_000), (2, 5_000)],
    );
    let server = &servers[0];
    assert_eq!(server.map, "de_mirage");
    assert!(!server.over);
    assert_eq!(
        server.players.len(),
        1,
        "the player on the old map has not caught up"
    );
    assert_eq!(server.score.as_deref(), Some("[ 0 : 0 ]"));
}

// spec: 04 §7.2
#[test]
fn without_a_history_a_running_match_wins_over_a_finished_one_then_more_rounds() {
    let servers = build(
        &[
            (1, official("de_dust2", "[ 8 : 2 ]", None, SERVER_A, "0")),
            (2, official("de_mirage", "[ 1 : 0 ]", None, SERVER_A, "0")),
        ],
        &[],
    );
    assert_eq!(servers[0].map, "de_mirage");
    let servers = build(
        &[
            (1, official("de_dust2", "[ 2 : 2 ]", None, SERVER_A, "0")),
            (2, official("de_dust2", "[ 3 : 2 ]", None, SERVER_A, "0")),
        ],
        &[],
    );
    assert_eq!(
        servers[0].score.as_deref(),
        Some("[ 3 : 2 ]"),
        "a round apart: the furthest"
    );
}

fn bare(over: bool, free_slot: bool, rounds: Option<u32>) -> Server {
    Server {
        server_id: server(SERVER_A),
        map: "de_dust2".to_owned(),
        score: None,
        rounds,
        over,
        free_slot,
        prime_players: 0,
        players: vec![],
    }
}

// spec: 04 §7.6
#[test]
fn servers_go_running_first_then_with_a_free_slot_then_the_freshest_match() {
    let mut servers = [
        bare(true, true, Some(1)),
        bare(false, false, Some(2)),
        bare(false, true, Some(9)),
        bare(false, true, Some(3)),
    ];
    servers.sort_by(compare_servers);
    let order: Vec<(bool, bool, Option<u32>)> = servers
        .iter()
        .map(|s| (s.over, s.free_slot, s.rounds))
        .collect();
    assert_eq!(
        order,
        vec![
            (false, true, Some(3)),
            (false, true, Some(9)),
            (false, false, Some(2)),
            (true, true, Some(1)),
        ]
    );
}

// spec: 04 §7.6, 04 §8.3
#[test]
fn maps_go_by_joinable_free_servers_then_servers_then_name() {
    let mut dust_free = bare(false, true, Some(1));
    dust_free.prime_players = 1;
    let dust_full = bare(false, false, Some(1));
    let mut mirage_a = bare(false, false, Some(1));
    mirage_a.map = "de_mirage".to_owned();
    let mut mirage_b = mirage_a.clone();
    mirage_b.server_id = server(SERVER_B);
    let mut ancient = bare(false, false, Some(1));
    ancient.map = "de_ancient".to_owned();
    let list = maps(
        [&ancient, &mirage_a, &dust_free, &mirage_b, &dust_full],
        |_| true,
        crate::maps::labels::map_label,
    );
    let order: Vec<(&str, usize, usize, usize)> = list
        .iter()
        .map(|m| (m.map.as_str(), m.servers, m.free_servers, m.prime_servers))
        .collect();
    assert_eq!(
        order,
        vec![
            ("de_dust2", 2, 1, 1),
            ("de_mirage", 2, 0, 0),
            ("de_ancient", 1, 0, 0),
        ]
    );
}
