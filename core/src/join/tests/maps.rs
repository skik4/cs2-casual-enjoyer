//! Map, server and pinned-maps attempts (03 §7).

use serde_json::json;

use super::*;

const PLAYER_A: u64 = 21;
const PLAYER_B: u64 = 22;
/// A community server logging on with a token: account type 3.
const COMMUNITY_SERVER: &str = "85568392931758174";

fn dust2() -> JoinId {
    JoinId::Map("de_dust2".to_owned())
}

/// A player on an official casual server: `map`, a running score, a connect or none, and an
/// XP trail when `prime`.
fn official(
    map: &str,
    score: &str,
    connect: Option<&str>,
    on: &str,
    prime: bool,
) -> Option<Account> {
    let connect = connect.map_or(String::new(), |connect| {
        format!(r#""connect" "{connect}" "#)
    });
    let trail = if prime { "2" } else { "0" };
    in_cs2(
        &format!(
            r##"{connect}"game:state" "game" "game:mode" "casual" "game:map" "{map}" "game:score" "{score}" "game:server" "kv" "steam_display" "#display_GameKnownMapScore" "game:xptrail" "{trail}""##
        ),
        Some(on),
    )
}

/// The user on `on` (or nowhere), playing `map` as Steam shows it.
fn user_on(on: Option<&str>, map: &str, score: &str) -> Option<Account> {
    match on {
        Some(on) => official(map, score, None, on, false),
        None => in_cs2("", None),
    }
}

/// A map join for Dust II through players A and B.
fn sim_with(user: Option<Account>, a: Option<Account>, b: Option<Account>) -> Sim<Table> {
    let mut table = Table::default();
    table.accounts.insert(id(USER), user);
    table.accounts.insert(id(PLAYER_A), a);
    table.accounts.insert(id(PLAYER_B), b);
    let mut sim = Sim::new(table);
    sim.maps.candidates = vec![id(PLAYER_A), id(PLAYER_B)];
    sim.maps.maps = vec!["de_dust2".to_owned()];
    sim.maps.label = Some("Dust II".to_owned());
    sim
}

fn set(sim: &mut Sim<Table>, player: u64, account: Option<Account>) {
    sim.model.accounts.insert(id(player), account);
}

// spec: 03 §1
#[test]
fn map_server_and_lobby_ids_never_look_like_an_account_id() {
    for join in [
        dust2(),
        JoinId::Server(server(FRIEND_SERVER)),
        JoinId::LobbyMaps,
        JoinId::LobbyServer,
    ] {
        let text = join.to_string();
        assert!(SteamId64::parse(&text).is_none(), "{text}");
        assert!(join.is_map_kind());
    }
    assert_eq!(dust2().to_string(), "map-de_dust2");
    assert_eq!(
        JoinId::Server(server(FRIEND_SERVER)).to_string(),
        format!("srv-{FRIEND_SERVER}")
    );
    assert_eq!(JoinId::LobbyMaps.to_string(), "lobby-maps");
    assert_eq!(JoinId::LobbyServer.to_string(), "lobby-server");
    assert!(!JoinId::Friend(id(FRIEND)).is_map_kind());
}

// spec: 03 §7, 04 §3.2
#[test]
fn joins_through_the_first_candidate_on_the_map_that_offers_a_connect_and_takes_its_status() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
        official(
            "de_dust2",
            "[ 2 : 1 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            false,
        ),
    );
    sim.start(dust2());
    assert_eq!(sim.urls(), vec![url(PLAYER_B, CONNECT_B)]);
    let snapshot = &sim.records("snapshot")[0];
    let status = snapshot.get("status").unwrap().as_str().unwrap();
    assert!(
        status.starts_with(&format!("{}\n{FRIEND_B_SERVER}\n", id(PLAYER_B))),
        "{status}"
    );
    assert_eq!(
        snapshot.get("joinAs"),
        Some(&json!(id(PLAYER_B).to_string()))
    );
}

// spec: 03 §7
#[test]
fn ignores_candidates_who_moved_to_another_map_a_match_or_a_community_server() {
    for moved in [
        official(
            "de_mirage",
            "[ 1 : 1 ]",
            Some(CONNECT),
            FRIEND_SERVER,
            false,
        ),
        in_mode("competitive", Some(FRIEND_SERVER)),
        official(
            "de_dust2",
            "[ 1 : 1 ]",
            Some(CONNECT),
            COMMUNITY_SERVER,
            false,
        ),
    ] {
        let mut sim = sim_with(user_on(None, "", ""), moved, None);
        sim.start(dust2());
        assert_eq!(sim.urls(), Vec::<&str>::new());
        assert_eq!(sim.status(&dust2()), Some(Status::Missing));
    }
}

// spec: 03 §7, 03 §4.4
#[test]
fn a_server_join_sticks_to_its_server_and_succeeds_there_only() {
    let chosen = JoinId::Server(server(FRIEND_B_SERVER));
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        official(
            "de_dust2",
            "[ 2 : 1 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            false,
        ),
    );
    sim.start(chosen.clone());
    assert_eq!(sim.urls(), vec![url(PLAYER_B, CONNECT_B)]);
    set(
        &mut sim,
        USER,
        user_on(Some(FRIEND_SERVER), "de_dust2", "[ 1 : 1 ]"),
    );
    sim.run_until(1_000);
    assert!(
        sim.joins.is_running(&chosen),
        "another server of the map is no join"
    );
    set(
        &mut sim,
        USER,
        user_on(Some(FRIEND_B_SERVER), "de_dust2", "[ 2 : 1 ]"),
    );
    sim.run_until(1_200);
    assert_eq!(sim.status(&chosen), Some(Status::Joined));
    assert_eq!(chosen.to_string(), format!("srv-{FRIEND_B_SERVER}"));
}

// spec: 03 §7, 03 §4.8
#[test]
fn steam_not_answering_for_the_user_is_unknown() {
    let mut sim = sim_with(
        None,
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.model.accounts.remove(&id(USER));
    sim.start(dust2());
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert_eq!(sim.records("no-answer").len(), 1);
    assert!(sim.joins.is_running(&dust2()));
}

// spec: 03 §4.4
#[test]
fn a_map_join_succeeds_on_any_server_of_the_map() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.start(dust2());
    set(
        &mut sim,
        USER,
        user_on(Some(OTHER_SERVER), "de_dust2", "[ 0 : 0 ]"),
    );
    sim.run_until(400);
    assert_eq!(sim.status(&dust2()), Some(Status::Joined));
}

// spec: 03 §7
#[test]
fn skips_a_finished_match_and_the_users_own_server() {
    let mut sim = sim_with(
        user_on(Some(FRIEND_B_SERVER), "de_dust2", "[ 3 : 3 ]"),
        official("de_dust2", "[ 8 : 2 ]", Some(CONNECT), FRIEND_SERVER, false),
        official(
            "de_dust2",
            "[ 3 : 3 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            false,
        ),
    );
    sim.model.gsi = Some(gsi_match("de_mirage", "casual", "live", at(-60_000)));
    sim.start(dust2());
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert_eq!(sim.status(&dust2()), Some(Status::Missing));
}

// spec: 03 §4.4
#[test]
fn a_map_join_goes_by_the_map_and_mode_cs2_shows_not_by_what_steam_still_shows() {
    // CS2 shows Mirage while Steam still shows the user on Dust II: not joined.
    let mut sim = sim_with(
        user_on(Some(FRIEND_SERVER), "de_dust2", "[ 3 : 3 ]"),
        official("de_dust2", "[ 3 : 3 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.model.gsi = Some(gsi_match("de_mirage", "casual", "live", at(-1_000)));
    sim.start(dust2());
    assert_ne!(sim.status(&dust2()), Some(Status::Joined));
    // A deathmatch on Dust II is no casual match there.
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 3 : 3 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.model.gsi = Some(gsi_match("de_dust2", "deathmatch", "live", at(-1_000)));
    sim.start(dust2());
    assert_ne!(sim.status(&dust2()), Some(Status::Joined));
    // CS2 in a casual Dust II match: joined.
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "live", at(-1_000)));
    sim.run_until(1_000);
    assert!(sim.statuses(&dust2()).contains(&Status::Joined));
}

// spec: 03 §4.4
#[test]
fn without_cs2s_state_a_finished_match_on_the_users_own_server_is_not_a_join() {
    let mut sim = sim_with(
        user_on(Some(FRIEND_SERVER), "de_dust2", "[ 8 : 2 ]"),
        official("de_dust2", "[ 8 : 2 ]", None, FRIEND_SERVER, false),
        official("de_dust2", "[ 2 : 2 ]", None, FRIEND_B_SERVER, false),
    );
    sim.start(dust2());
    sim.run_until(5_000);
    assert!(!sim.statuses(&dust2()).contains(&Status::Joined));
    assert!(sim.joins.is_running(&dust2()), "and the attempt goes on");
}

// spec: 03 §7, 04 §6, 09 LB-4
#[test]
fn a_join_of_several_maps_takes_a_server_of_any_of_them_and_follows_the_lobby() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official(
            "de_mirage",
            "[ 1 : 1 ]",
            Some(CONNECT),
            FRIEND_SERVER,
            false,
        ),
        None,
    );
    sim.maps.maps = vec!["de_dust2".to_owned()];
    sim.maps.label = Some("Dust II".to_owned());
    sim.start(JoinId::LobbyMaps);
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert_eq!(
        sim.joins.view(&JoinId::LobbyMaps).unwrap().name.as_deref(),
        Some("Dust II")
    );
    sim.maps.maps = vec!["de_dust2".to_owned(), "de_mirage".to_owned()];
    sim.maps.label = Some("Dust II, Mirage".to_owned());
    sim.run_until(400);
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
    assert_eq!(
        sim.joins.view(&JoinId::LobbyMaps).unwrap().name.as_deref(),
        Some("Dust II, Mirage"),
        "the name follows the lobby's maps"
    );
}

// spec: 09 LB-17, 07 U10
#[test]
fn the_lobbys_attempts_hold_no_update_and_a_plain_join_does() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
        None,
    );
    sim.maps.maps = vec!["de_dust2".to_owned()];
    sim.maps.label = Some("Dust II".to_owned());
    sim.start(JoinId::LobbyMaps);
    assert!(sim.joins.is_running(&JoinId::LobbyMaps));
    assert!(
        !sim.joins.any_plain_running(),
        "a running search holds nothing"
    );
    sim.start(dust2());
    assert!(
        sim.joins.any_plain_running(),
        "a map join holds the install"
    );
}

// spec: 09 LB-8, 09 LB-12
#[test]
fn a_lobby_search_keeps_looking_after_the_user_leaves_a_match_by_hand() {
    // The owner's decision of 2026-11-08, kept for the lobby (09 LB-8): the menu ends a running
    // search's attempt nothing; Stop does.
    let mut sim = sim_with(
        user_on(Some(OTHER_SERVER), "de_inferno", "[ 0 : 0 ]"),
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
        None,
    );
    sim.model.gsi = Some(gsi_match("de_inferno", "casual", "warmup", at(-4_000)));
    sim.start(JoinId::LobbyMaps);
    sim.run_until(2_000);
    assert_eq!(sim.status(&JoinId::LobbyMaps), Some(Status::Waiting));

    set(&mut sim, USER, in_menu());
    sim.model.gsi = Some(gsi_menu());
    sim.run_until(10_000);
    assert_eq!(
        sim.status(&JoinId::LobbyMaps),
        Some(Status::Waiting),
        "the menu ends nothing"
    );
    assert_eq!(sim.urls(), Vec::<&str>::new());

    set(
        &mut sim,
        PLAYER_A,
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
    );
    sim.run_until(11_000);
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
}

// spec: 03 §7, 04 §8
#[test]
fn with_prime_only_a_server_counts_while_a_candidate_on_it_shows_a_sign_of_prime() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        official(
            "de_dust2",
            "[ 2 : 1 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            true,
        ),
    );
    sim.maps.prime = Some(PrimeRules {
        only: true,
        checks: false,
    });
    sim.start(dust2());
    assert_eq!(sim.urls(), vec![url(PLAYER_B, CONNECT_B)]);
    let prime = sim.records("connect")[0].get("prime").cloned();
    assert_eq!(prime, Some(json!({ "only": true, "players": 1 })));
}

// spec: 03 §7, 04 §8
#[test]
fn with_prime_only_and_no_server_showing_prime_there_is_nothing_to_join() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.maps.prime = Some(PrimeRules {
        only: true,
        checks: false,
    });
    sim.start(dust2());
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert_eq!(sim.status(&dust2()), Some(Status::Missing));
}

// spec: 03 §7, 04 §8
#[test]
fn with_prime_only_off_signs_of_prime_are_only_counted() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, true),
        None,
    );
    sim.maps.prime = Some(PrimeRules {
        only: false,
        checks: false,
    });
    sim.start(dust2());
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
    let prime = sim.records("connect")[0].get("prime").cloned();
    assert_eq!(prime, Some(json!({ "only": false, "players": 1 })));
}

// spec: 04 §7.7
#[test]
fn a_map_attempt_passes_over_an_excluded_server_a_candidate_moved_onto() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        official(
            "de_dust2",
            "[ 2 : 1 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            false,
        ),
    );
    sim.maps.pass_over.excluded.insert(server(FRIEND_SERVER));
    sim.start(dust2());
    assert_eq!(sim.urls(), vec![url(PLAYER_B, CONNECT_B)]);
    let chosen = JoinId::Server(server(FRIEND_SERVER));
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.maps.pass_over.excluded.insert(server(FRIEND_SERVER));
    sim.start(chosen);
    assert_eq!(
        sim.urls(),
        vec![url(PLAYER_A, CONNECT)],
        "a server join is no map join"
    );
}

// spec: 04 §7.7
#[test]
fn on_an_excluded_server_of_the_map_the_user_has_not_joined_and_is_moved() {
    let mut sim = sim_with(
        user_on(Some(OTHER_SERVER), "de_dust2", "[ 3 : 1 ]"),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.start(dust2());
    assert_eq!(
        sim.end_reason(&dust2()).as_deref(),
        Some("joined"),
        "on Dust II already"
    );
    let mut sim = sim_with(
        user_on(Some(OTHER_SERVER), "de_dust2", "[ 3 : 1 ]"),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.maps.pass_over.excluded.insert(server(OTHER_SERVER));
    sim.start(dust2());
    assert_eq!(sim.end_reason(&dust2()), None);
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
}

// spec: 04 §8.6
#[test]
fn with_prime_only_a_map_attempt_passes_over_a_server_with_a_player_marked_not_prime() {
    let candidates = || {
        (
            official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, true),
            official(
                "de_dust2",
                "[ 2 : 1 ]",
                Some(CONNECT_B),
                FRIEND_B_SERVER,
                true,
            ),
        )
    };
    let (a, b) = candidates();
    let mut sim = sim_with(user_on(None, "", ""), a, b);
    sim.maps.prime = Some(PrimeRules {
        only: true,
        checks: false,
    });
    sim.maps.pass_over.not_prime_players.insert(id(PLAYER_A));
    sim.start(dust2());
    assert_eq!(
        sim.urls(),
        vec![url(PLAYER_B, CONNECT_B)],
        "a marked player's server goes, though the player shows a sign"
    );
    let (a, b) = candidates();
    let mut sim = sim_with(user_on(None, "", ""), a, b);
    sim.maps.prime = Some(PrimeRules {
        only: true,
        checks: false,
    });
    sim.maps
        .pass_over
        .not_prime_servers
        .insert(server(FRIEND_SERVER));
    sim.start(dust2());
    assert_eq!(
        sim.urls(),
        vec![url(PLAYER_B, CONNECT_B)],
        "a marked server goes"
    );
    let (a, b) = candidates();
    let mut sim = sim_with(user_on(None, "", ""), a, b);
    sim.maps.prime = Some(PrimeRules {
        only: false,
        checks: false,
    });
    sim.maps.pass_over.not_prime_players.insert(id(PLAYER_A));
    sim.maps
        .pass_over
        .not_prime_servers
        .insert(server(FRIEND_SERVER));
    sim.start(dust2());
    assert_eq!(
        sim.urls(),
        vec![url(PLAYER_A, CONNECT)],
        "without Prime only the marks change nothing"
    );
}

// spec: 03 §7, 04 §8
#[test]
fn a_server_join_is_joined_whatever_prime_only_says() {
    let chosen = JoinId::Server(server(FRIEND_SERVER));
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.maps.prime = Some(PrimeRules {
        only: true,
        checks: false,
    });
    sim.start(chosen);
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
    let prime = sim.records("connect")[0].get("prime").cloned();
    assert_eq!(prime, Some(json!({ "only": false, "players": 0 })));
}

// spec: 03 §7, 04 §8
#[test]
fn the_friend_check_of_the_server_picked_is_noted_and_changes_nothing_about_the_pick() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.maps.prime = Some(PrimeRules {
        only: false,
        checks: true,
    });
    sim.maps
        .verdicts
        .insert(server(FRIEND_SERVER), json!("unknown"));
    sim.start(dust2());
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
    let prime = sim.records("connect")[0].get("prime").cloned();
    assert_eq!(
        prime,
        Some(json!({ "only": false, "players": 0, "check": "unknown" }))
    );
}

// spec: 03 §7, 03 §13
#[test]
fn a_join_that_asks_nothing_about_prime_carries_no_prime_facts() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, true),
        None,
    );
    sim.start(dust2());
    assert_eq!(sim.records("connect")[0].get("prime"), None);
}

// spec: 03 §4.4
#[test]
fn a_server_of_the_map_the_user_just_left_does_not_count_while_cs2_shows_the_menu() {
    let mut sim = sim_with(
        user_on(Some(FRIEND_SERVER), "de_dust2", "[ 3 : 3 ]"),
        official("de_dust2", "[ 3 : 3 ]", None, FRIEND_SERVER, false),
        official(
            "de_dust2",
            "[ 1 : 1 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            false,
        ),
    );
    sim.model.gsi = Some(gsi_menu());
    sim.start(dust2());
    assert_ne!(sim.status(&dust2()), Some(Status::Joined));
    assert_eq!(sim.urls(), vec![url(PLAYER_B, CONNECT_B)]);
}

// spec: 03 §5.1, 03 §10
#[test]
fn a_server_and_its_map_joined_at_once_through_one_player_send_one_connect() {
    let chosen = JoinId::Server(server(FRIEND_SERVER));
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.start(chosen);
    sim.start(dust2());
    sim.run_until(5_000);
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
}

// spec: 03 §5.2
#[test]
fn the_users_own_arrival_renews_every_token_on_the_server_and_no_connect_goes_through_another_player_there()
 {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
    );
    sim.start(dust2());
    sim.model.log.push(log_line(1_000, LineKind::ServerChange));
    sim.run_until(2_000);
    // The user's arrival: A's token renews, and B shows one for the first time.
    set(
        &mut sim,
        PLAYER_A,
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
    );
    set(
        &mut sim,
        PLAYER_B,
        official(
            "de_dust2",
            "[ 1 : 1 ]",
            Some(CONNECT_B),
            FRIEND_SERVER,
            false,
        ),
    );
    sim.run_until(3_000);
    assert_eq!(sim.urls(), vec![url(PLAYER_A, CONNECT)]);
    assert_eq!(sim.records("skip").len(), 1);
}

// spec: 03 §5.1, 03 §5.4
#[test]
fn another_players_token_after_a_refusal_gets_a_connect_and_the_journal_says_why() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", Some(CONNECT), FRIEND_SERVER, false),
        None,
    );
    sim.start(dust2());
    sim.run_until(20_000);
    set(
        &mut sim,
        PLAYER_A,
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
    );
    set(
        &mut sim,
        PLAYER_B,
        official(
            "de_dust2",
            "[ 2 : 2 ]",
            Some(CONNECT_B),
            FRIEND_B_SERVER,
            false,
        ),
    );
    sim.run_until(20_400);
    assert_eq!(
        sim.urls(),
        vec![url(PLAYER_A, CONNECT), url(PLAYER_B, CONNECT_B)]
    );
    let why: Vec<_> = sim
        .records("connect")
        .iter()
        .map(|r| r.get("why").cloned())
        .collect();
    assert_eq!(why, vec![Some(json!("start")), Some(json!("player"))]);
}

// spec: 03 §7, 03 §4.3
#[test]
fn waits_while_every_known_server_of_the_map_is_full() {
    let mut sim = sim_with(
        user_on(None, "", ""),
        official("de_dust2", "[ 1 : 1 ]", None, FRIEND_SERVER, false),
        official("de_dust2", "[ 1 : 2 ]", None, FRIEND_B_SERVER, false),
    );
    sim.start(dust2());
    sim.run_until(5_000);
    assert_eq!(sim.status(&dust2()), Some(Status::Waiting));
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §2, 03 §11
#[test]
fn an_attempt_is_named_after_its_label_before_steam_answers() {
    let mut sim = sim_with(user_on(None, "", ""), None, None);
    sim.hold = true;
    sim.start(dust2());
    assert_eq!(
        sim.joins.view(&dust2()).unwrap().name.as_deref(),
        Some("Dust II")
    );
    assert!(sim.joins.has_running_map_join());
}
