use serde_json::json;

use super::*;
use crate::steam_log::{LineKind, LogLine};

const USER: &str = "76561198000000001";
const OTHER: &str = "76561198000000002";

fn at(seconds: i64) -> UnixMs {
    UnixMs(1_762_500_000_000 + seconds * 1000)
}

fn user() -> Option<SteamId64> {
    SteamId64::parse(USER)
}

fn post(state: &Value) -> GsiPost {
    GsiPost::read(state).unwrap()
}

fn menu() -> GsiPost {
    post(&json!({ "provider": { "steamid": USER }, "player": { "activity": "menu" } }))
}

fn on_map(name: &str, mode: &str) -> GsiPost {
    post(&json!({
        "provider": { "steamid": USER },
        "map": { "name": name, "mode": mode, "phase": "live", "round": 3,
                 "team_ct": { "score": 2 }, "team_t": { "score": 1 } },
        "player": { "steamid": USER, "activity": "playing", "team": "CT" },
    }))
}

/// A log that has CS2 running since `started`, or none.
fn log_running(started: Option<i64>) -> SteamLog {
    let lines = started.map(|seconds| LogLine {
        at: at(seconds),
        kind: LineKind::Cs2Started { pid: 1 },
    });
    SteamLog::read_back(lines)
}

fn state_after(posts: &[(i64, GsiPost)], now: i64) -> Option<UserState> {
    let log = SteamLog::unusable();
    let mut gsi = Gsi::default();
    for (seconds, post) in posts {
        gsi.on_post(at(*seconds), post.clone(), &log);
    }
    gsi.user_state(at(now), &log, user())
}

// spec: 05 §5.1, 05 §5.2
#[test]
fn reads_the_main_menu_from_a_state_without_a_map() {
    let state = state_after(&[(0, menu())], 0).unwrap();
    assert!(!state.in_match());
    assert!(!state.in_protected_match());
    assert_eq!(state.activity.as_deref(), Some("menu"));
    let empty_name = post(&json!({ "map": { "name": "", "mode": "casual" } }));
    assert_eq!(empty_name.map, None);
}

// spec: 05 §5.1, 05 §5.2
#[test]
fn reads_a_casual_match_and_the_rounds_each_side_has_won() {
    let state = state_after(&[(0, on_map("de_dust2", "casual"))], 0).unwrap();
    let map = state.map.clone().unwrap();
    assert_eq!(map.name, "de_dust2");
    assert_eq!(state.mode(), Some("casual"));
    assert_eq!(map.phase.as_deref(), Some("live"));
    assert_eq!(map.score, Some(Score { ct: 2, t: 1 }));
    assert_eq!(map.round, Some(3));
    assert!(!state.in_protected_match());
    let half = post(
        &json!({ "map": { "name": "de_dust2", "team_ct": { "score": 2 },
                                      "team_t": { "score": "1" } } }),
    );
    assert_eq!(half.map.unwrap().score, None, "both sides or none");
}

// spec: 05 §5.2, 03 §4.5
#[test]
fn a_running_match_in_any_mode_but_casual_and_deathmatch_is_one_a_join_must_not_interrupt() {
    for mode in ["competitive", "premier", "scrimcomp2v2", "rush", "custom"] {
        let state = state_after(&[(0, on_map("de_inferno", mode))], 0).unwrap();
        assert!(state.in_protected_match(), "{mode}");
    }
    for mode in ["casual", "deathmatch"] {
        let state = state_after(&[(0, on_map("de_inferno", mode))], 0).unwrap();
        assert!(!state.in_protected_match(), "{mode}");
    }
    let no_mode = post(&json!({ "map": { "name": "de_inferno" } }));
    assert!(
        state_after(&[(0, no_mode)], 0)
            .unwrap()
            .in_protected_match(),
        "a match without a mode counts as protected (05 S11)"
    );
}

// spec: 05 §5.2
#[test]
fn the_pause_menu_on_a_server_still_counts_as_a_match() {
    let paused = post(&json!({
        "provider": { "steamid": USER },
        "map": { "name": "de_dust2", "mode": "casual" },
        "player": { "activity": "menu" },
    }));
    assert!(state_after(&[(0, paused)], 0).unwrap().in_match());
}

// spec: 05 §5.2
#[test]
fn tolerates_missing_blocks_and_ignores_payloads_that_are_not_objects() {
    assert_eq!(GsiPost::read(&json!({})), Some(GsiPost::default()));
    assert_eq!(GsiPost::read(&json!([1, 2])), None);
    assert_eq!(GsiPost::read(&json!("text")), None);
    let odd = post(
        &json!({ "map": 5, "player": [], "provider": { "steamid": 76_561_198_000_000_001_u64 } }),
    );
    assert_eq!(odd.map, None);
    assert_eq!(odd.provider.as_deref(), Some(USER));
}

// spec: 05 §5.2, 05 §5.3
#[test]
fn has_no_state_before_cs2_posted_anything() {
    let gsi = Gsi::default();
    let log = SteamLog::unusable();
    assert_eq!(gsi.user_state(at(0), &log, user()), None);
    assert!(!gsi.has_posted());
    assert_eq!(gsi.stale_at(), None);
}

// spec: 05 §5.3
#[test]
fn keeps_the_state_while_fresh_and_drops_it_once_cs2_goes_quiet() {
    let log = SteamLog::unusable();
    let mut gsi = Gsi::default();
    gsi.on_post(at(0), menu(), &log);
    assert!(
        gsi.user_state(UnixMs(at(0).0 + FRESH_MS), &log, user())
            .is_some()
    );
    assert!(
        gsi.user_state(UnixMs(at(0).0 + FRESH_MS + 1), &log, user())
            .is_none()
    );
    assert_eq!(gsi.stale_at(), Some(UnixMs(at(0).0 + FRESH_MS + 1)));
    assert!(gsi.has_posted());
}

// spec: 05 §5.3, 05 §7.6
#[test]
fn cs2s_last_state_stops_counting_the_moment_the_log_has_cs2_closed() {
    let mut log = log_running(Some(0));
    let mut gsi = Gsi::default();
    gsi.on_post(at(10), menu(), &log);
    log.take([
        LogLine {
            at: at(12),
            kind: LineKind::Cs2Ended { pid: 1 },
        },
        LogLine {
            at: at(12),
            kind: LineKind::NoCs2Left,
        },
    ]);
    assert!(
        gsi.user_state(at(13), &log, user()).is_none(),
        "long before 15 s"
    );
}

// spec: 05 §5.3
#[test]
fn a_cs2_closed_in_the_very_second_it_posted_counts_as_closed_after_posting() {
    let mut log = log_running(Some(0));
    let mut gsi = Gsi::default();
    gsi.on_post(UnixMs(at(10).0 + 300), menu(), &log);
    log.take([LogLine {
        at: at(10),
        kind: LineKind::Cs2Ended { pid: 1 },
    }]);
    assert!(!gsi.is_fresh(UnixMs(at(10).0 + 900), &log));
}

// spec: 05 §5.4
#[test]
fn records_when_a_map_loads_and_keeps_it_while_the_map_stays() {
    let loaded = |posts: &[(i64, GsiPost)], now| state_after(posts, now).unwrap().map_loaded_at;
    let dust = on_map("de_dust2", "casual");
    assert_eq!(loaded(&[(0, menu()), (5, dust.clone())], 5), Some(at(5)));
    assert_eq!(
        loaded(&[(0, menu()), (5, dust.clone()), (10, dust.clone())], 10),
        Some(at(5))
    );
    let mirage = on_map("de_mirage", "casual");
    assert_eq!(loaded(&[(5, dust.clone()), (10, mirage)], 10), Some(at(10)));
    assert_eq!(
        loaded(&[(5, dust.clone()), (10, menu())], 10),
        Some(at(5)),
        "kept in the menu"
    );
}

// spec: 05 §5.4
#[test]
fn a_map_reported_after_cs2_went_quiet_counts_as_a_new_load() {
    let dust = on_map("de_dust2", "casual");
    let state = state_after(&[(0, dust.clone()), (40, dust)], 40).unwrap();
    assert_eq!(state.map_loaded_at, Some(at(40)));
}

// spec: 05 §5.5
#[test]
fn ignores_a_state_from_another_steam_account() {
    let log = SteamLog::unusable();
    let mut gsi = Gsi::default();
    gsi.on_post(
        at(0),
        post(&json!({ "provider": { "steamid": OTHER } })),
        &log,
    );
    assert!(gsi.other_account(at(0), &log, user()));
    assert_eq!(gsi.user_state(at(0), &log, user()), None);
    assert!(gsi.is_fresh(at(0), &log), "fresh all the same");
}

// spec: 05 §5.5
#[test]
fn skips_the_account_check_while_no_valid_steamid64_is_entered() {
    let log = SteamLog::unusable();
    let mut gsi = Gsi::default();
    gsi.on_post(
        at(0),
        post(&json!({ "provider": { "steamid": OTHER } })),
        &log,
    );
    assert!(!gsi.other_account(at(0), &log, None));
    assert!(gsi.user_state(at(0), &log, None).is_some());
}

// spec: 05 §5.6
#[test]
fn lists_every_player_cs2_reports_the_user_left_out() {
    let log = SteamLog::unusable();
    let mut gsi = Gsi::default();
    let listed = post(&json!({
        "provider": { "steamid": USER },
        "player": { "steamid": OTHER },
        "allplayers": { USER: {}, OTHER: {}, "not an id": {}, "76561198000000003": {} },
    }));
    gsi.on_post(at(0), listed, &log);
    assert_eq!(
        gsi.listed(at(0), &log),
        vec![
            SteamId64::parse(OTHER).unwrap(),
            SteamId64::parse("76561198000000003").unwrap()
        ]
    );
    assert_eq!(gsi.observed(at(0), &log), SteamId64::parse(OTHER));
    assert_eq!(gsi.listed(at(20), &log), vec![], "only while fresh");
    gsi.on_post(at(30), menu(), &log);
    assert_eq!(
        gsi.listed(at(30), &log),
        vec![],
        "nobody when CS2 sends no list"
    );
    assert_eq!(gsi.observed(at(30), &log), None);
}

fn indicator_after(
    posts: &[(i64, GsiPost)],
    log: &SteamLog,
    setup: Option<Setup>,
    now: i64,
) -> Indicator {
    let mut gsi = Gsi::default();
    for (seconds, post) in posts {
        gsi.on_post(at(*seconds), post.clone(), log);
    }
    indicator(at(now), &gsi, log, setup, user())
}

// spec: 05 §6
#[test]
fn the_indicator_follows_the_setup_status_until_cs2_posts() {
    let log = SteamLog::unusable();
    let new_cfg = Some(Setup::Ready { changed: true });
    assert_eq!(indicator_after(&[], &log, new_cfg, 0), Indicator::Restart);
    assert_eq!(
        indicator_after(&[], &log, Some(Setup::Ready { changed: false }), 0),
        Indicator::Waiting
    );
    assert_eq!(indicator_after(&[], &log, None, 0), Indicator::Waiting);
    assert_eq!(
        indicator_after(&[], &log, Some(Setup::Cs2NotFound), 0),
        Indicator::Unavailable
    );
    assert_eq!(
        indicator_after(&[], &log, Some(Setup::Error), 0),
        Indicator::Error
    );
    assert_eq!(
        indicator_after(&[(0, menu())], &log, Some(Setup::Error), 0),
        Indicator::Active
    );
    let other = post(&json!({ "provider": { "steamid": OTHER } }));
    assert_eq!(
        indicator_after(&[(0, other)], &log, new_cfg, 0),
        Indicator::OtherAccount
    );
}

// spec: 05 §6
#[test]
fn after_cs2_has_posted_once_quiet_means_waiting_rather_than_restart() {
    let log = SteamLog::unusable();
    let new_cfg = Some(Setup::Ready { changed: true });
    assert_eq!(
        indicator_after(&[(0, menu())], &log, new_cfg, 60),
        Indicator::Waiting
    );
}

// spec: 05 §6
#[test]
fn a_new_cfg_asks_for_a_restart_only_while_the_cs2_open_at_the_apps_start_still_is() {
    let new_cfg = Some(Setup::Ready { changed: true });
    let open_since_before = log_running(Some(0));
    assert_eq!(
        indicator_after(&[], &open_since_before, new_cfg, 0),
        Indicator::Restart
    );

    let mut closed_since = log_running(Some(0));
    closed_since.take([LogLine {
        at: at(5),
        kind: LineKind::NoCs2Left,
    }]);
    assert_eq!(
        indicator_after(&[], &closed_since, new_cfg, 6),
        Indicator::Waiting
    );

    let never_open = SteamLog::read_back([LogLine {
        at: at(0),
        kind: LineKind::NoCs2Left,
    }]);
    assert_eq!(
        indicator_after(&[], &never_open, new_cfg, 0),
        Indicator::Waiting
    );

    let mut started_after = never_open.clone();
    started_after.take([LogLine {
        at: at(9),
        kind: LineKind::Cs2Started { pid: 7 },
    }]);
    assert_eq!(
        indicator_after(&[], &started_after, new_cfg, 10),
        Indicator::Waiting,
        "a CS2 started after the app reads the new cfg"
    );
}
