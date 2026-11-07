use serde_json::json;

use super::*;
use crate::gsi_state::{Gsi, GsiPost};
use crate::steam::rich_presence::RichPresence;
use crate::steam_log::{LineKind, LogLine};
use crate::time::UnixMs;

const OFFICIAL_SERVER: &str = "90071992547409921";

fn at(seconds: i64) -> UnixMs {
    UnixMs(1_762_500_000_000 + seconds * 1000)
}

/// CS2's state from one post.
fn cs2_state(state: &serde_json::Value) -> UserState {
    let log = SteamLog::unusable();
    let mut gsi = Gsi::default();
    gsi.on_post(at(0), GsiPost::read(state).unwrap(), &log);
    gsi.user_state(at(0), &log, None).unwrap()
}

fn cs2_menu() -> UserState {
    cs2_state(&json!({ "player": { "activity": "menu" } }))
}

fn cs2_match(map: &str, mode: &str, phase: &str) -> UserState {
    cs2_state(&json!({ "map": { "name": map, "mode": mode, "phase": phase } }))
}

fn account(kv: &str) -> Account {
    Account {
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(kv),
        server_id: Some(OFFICIAL_SERVER.to_owned()),
        ..Account::default()
    }
}

/// Steam's copy of the user on an official casual server, with `score`.
fn steam_on_server(score: &str) -> Presence {
    Presence::of(&account(&format!(
        r##""game:state" "game" "steam_display" "#display_GameKnownMapScore" "game:mode" "casual" "game:map" "de_dust2" "game:score" "{score}" "game:server" "kv""##
    )))
}

fn log(open: Option<bool>) -> SteamLog {
    match open {
        None => SteamLog::unusable(),
        Some(open) => {
            let mut lines = vec![LogLine {
                at: at(0),
                kind: LineKind::Cs2Started { pid: 1 },
            }];
            if !open {
                lines.push(LogLine {
                    at: at(1),
                    kind: LineKind::NoCs2Left,
                });
            }
            SteamLog::read_back(lines)
        }
    }
}

fn server() -> Option<GameServerId> {
    GameServerId::parse(OFFICIAL_SERVER)
}

// spec: 05 §9, 02 UL-2
#[test]
fn back_in_the_menu_the_user_is_on_no_server_whatever_steam_still_shows() {
    let steam = steam_on_server("[ 3 : 1 ]");
    let location = locate(Some(&cs2_menu()), &log(None), Some(&steam));
    assert_eq!(location.server, None);
    assert_eq!(location.map_to_block, None);
}

// spec: 05 §9
#[test]
fn in_a_match_the_server_comes_from_steam_and_the_map_from_cs2() {
    let steam = steam_on_server("[ 3 : 1 ]");
    let state = cs2_match("de_mirage", "casual", "live");
    let location = locate(Some(&state), &log(None), Some(&steam));
    assert_eq!(location.server, server());
    assert_eq!(location.map_to_block.as_deref(), Some("de_mirage"));
    assert_eq!(
        location.own_match,
        Some(OwnMatch {
            map: "de_mirage".to_owned(),
            over: false
        })
    );
}

// spec: 05 §9
#[test]
fn a_finished_match_or_another_mode_is_no_map_to_block() {
    for state in [
        cs2_match("de_dust2", "casual", "gameover"),
        cs2_match("de_dust2", "competitive", "live"),
    ] {
        assert_eq!(locate(Some(&state), &log(None), None).map_to_block, None);
    }
}

// spec: 05 §9
#[test]
fn without_cs2s_state_steams_presence_stands_in() {
    let playing = steam_on_server("[ 3 : 1 ]");
    let location = locate(None, &log(None), Some(&playing));
    assert_eq!(location.server, server());
    assert_eq!(location.map_to_block.as_deref(), Some("de_dust2"));
    let over = steam_on_server("[ 8 : 2 ]");
    assert_eq!(locate(None, &log(None), Some(&over)).map_to_block, None);
}

// spec: 05 §7.6, 05 §9
#[test]
fn steams_game_log_decides_whether_cs2_runs_over_cs2s_last_state_and_steams_copy() {
    let steam = steam_on_server("[ 3 : 1 ]");
    assert!(!locate(Some(&cs2_menu()), &log(Some(false)), Some(&steam)).in_cs2);
    assert!(locate(None, &log(Some(true)), None).in_cs2);
}

// spec: 05 §7.6, 05 §9
#[test]
fn without_the_log_cs2_posting_or_steam_showing_the_user_in_cs2_is_enough() {
    assert!(locate(Some(&cs2_menu()), &log(None), None).in_cs2);
    assert!(locate(None, &log(None), Some(&steam_on_server("[ 0 : 0 ]"))).in_cs2);
    assert!(!locate(None, &log(None), None).in_cs2);
}

// spec: 05 §10.1, 05 §7.6
#[test]
fn cs2_closed_by_the_log_is_not_in_cs2_and_steam_is_not_asked() {
    for question in [InCs2::Running, InCs2::InItsMenu] {
        assert_eq!(
            in_cs2(question, &log(Some(false)), Some(&cs2_menu()), true),
            Step::Answered(Some(false))
        );
    }
}

// spec: 05 §10.1, 05 §7.6
#[test]
fn cs2_open_by_the_log_is_in_cs2_with_no_request_and_only_the_menu_is_left_to_steam() {
    assert_eq!(
        in_cs2(InCs2::Running, &log(Some(true)), None, true),
        Step::Answered(Some(true))
    );
    assert_eq!(
        in_cs2(InCs2::InItsMenu, &log(Some(true)), None, true),
        Step::AskSteam
    );
}

// spec: 05 §10.1
#[test]
fn a_fresh_state_answers_without_asking_steam() {
    let menu = cs2_menu();
    let playing = cs2_match("de_dust2", "casual", "live");
    assert_eq!(
        in_cs2(InCs2::Running, &log(None), Some(&playing), true),
        Step::Answered(Some(true))
    );
    assert_eq!(
        in_cs2(InCs2::InItsMenu, &log(None), Some(&menu), true),
        Step::Answered(Some(true))
    );
    assert_eq!(
        in_cs2(InCs2::InItsMenu, &log(None), Some(&playing), true),
        Step::Answered(Some(false))
    );
}

// spec: 05 §10.1, 05 S14
#[test]
fn a_log_that_cannot_tell_leaves_the_answer_to_steam_and_without_credentials_it_is_no() {
    assert_eq!(
        in_cs2(InCs2::Running, &log(None), None, true),
        Step::AskSteam
    );
    assert_eq!(
        in_cs2(InCs2::Running, &log(None), None, false),
        Step::Answered(Some(false))
    );
}

// spec: 05 §10.1
#[test]
fn steams_answer_is_in_cs2_by_the_game_id_and_in_the_menu_by_the_lobby_state() {
    let lobby = account(r#""game:state" "lobby""#);
    let playing = account(r#""game:state" "game""#);
    let elsewhere = Account::default();
    assert_eq!(
        steam_says(InCs2::Running, None),
        None,
        "Steam could not be asked"
    );
    assert_eq!(
        steam_says(InCs2::Running, Some(None)),
        Some(false),
        "no account"
    );
    assert_eq!(steam_says(InCs2::Running, Some(Some(&playing))), Some(true));
    assert_eq!(
        steam_says(InCs2::Running, Some(Some(&elsewhere))),
        Some(false)
    );
    assert_eq!(steam_says(InCs2::InItsMenu, Some(Some(&lobby))), Some(true));
    assert_eq!(
        steam_says(InCs2::InItsMenu, Some(Some(&playing))),
        Some(false)
    );
}
