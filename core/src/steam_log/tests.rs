use super::*;

/// A moment `seconds` into the test's day, with `ms` beyond the whole second.
fn at(seconds: i64) -> UnixMs {
    UnixMs(1_762_500_000_000 + seconds * 1000)
}

fn line(seconds: i64, kind: LineKind) -> LogLine {
    LogLine {
        at: at(seconds),
        kind,
    }
}

fn started(seconds: i64, pid: u32) -> LogLine {
    line(seconds, LineKind::Cs2Started { pid })
}

fn ended(seconds: i64, pid: u32) -> LogLine {
    line(seconds, LineKind::Cs2Ended { pid })
}

fn gone(seconds: i64) -> LogLine {
    line(seconds, LineKind::NoCs2Left)
}

fn change(seconds: i64) -> LogLine {
    line(seconds, LineKind::ServerChange)
}

const STAMP: LocalStamp = LocalStamp {
    year: 2026,
    month: 11,
    day: 7,
    hour: 17,
    minute: 56,
    second: 49,
};

// spec: 05 §7.1
#[test]
fn reads_cs2_starting_and_ending_and_steam_itself_starting() {
    for (text, kind) in [
        (
            r#"AppID 730 adding PID 21664 as a tracked process "D:\Steam\steamapps\common\Counter-Strike Global Offensive\game\bin\win64\cs2.exe" -steam"#,
            LineKind::Cs2Started { pid: 21664 },
        ),
        (
            "AppID 730 no longer tracking PID 21664, exit code 0",
            LineKind::Cs2Ended { pid: 21664 },
        ),
        ("Remove 730 from running list", LineKind::NoCs2Left),
        ("Client version: 1762430000", LineKind::SteamStarted),
        ("SSGL: Game server change [730]", LineKind::ServerChange),
    ] {
        assert_eq!(
            parse_line(&format!("[2026-11-07 17:56:49] {text}")),
            Some((STAMP, kind)),
            "{text}"
        );
    }
}

// spec: 05 §7.1, 05 §8
#[test]
fn ignores_other_games_and_steams_other_lines() {
    for text in [
        "[2026-11-07 17:56:49] AppID 570 adding PID 100 as a tracked process",
        "[2026-11-07 17:56:49] AppID 7300 no longer tracking PID 100",
        "[2026-11-07 17:56:49] Remove 570 from running list",
        "[2026-11-07 17:56:49] SSGL: Game server change [570]",
        "[2026-11-07 17:56:49] SSGL: persona state flags",
        "[2026-11-07 17:56:49] AppID 730 adding PID x as a tracked process",
        "[2026-11-07 17:56:49] AppID 730 adding PID 100 as something else",
        "[2026-13-07 17:56:49] Remove 730 from running list",
        "[2026-11-07 24:00:00] Remove 730 from running list",
        "2026-11-07 17:56:49 Remove 730 from running list",
        "[2026-11-07 17:56:49]Remove 730 from running list",
        "",
    ] {
        assert_eq!(parse_line(text), None, "{text}");
    }
}

// spec: 05 §7.3
#[test]
fn a_cs2_open_when_the_app_starts_is_read_back_from_what_steam_logged() {
    let log = SteamLog::read_back([started(0, 10), ended(5, 10), gone(5), started(9, 11)]);
    assert_eq!(
        log.process_state(),
        ProcessState {
            usable: true,
            seen: true,
            running: true,
            from_app_start: true,
            started_at: Some(at(9)),
            exited_at: Some(at(5)),
        }
    );
    assert_eq!(log.cs2_open(), Some(true));
    assert_eq!(log.open_since_app_start(), Some(true));
}

// spec: 05 §7.3
#[test]
fn cs2_closing_after_the_apps_start_leaves_none_open_and_none_from_before() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.take([ended(20, 10), gone(20)]);
    assert_eq!(log.cs2_open(), Some(false));
    assert_eq!(log.open_since_app_start(), Some(false));
    assert_eq!(log.process_state().exited_at, Some(at(20)));
}

// spec: 05 §7.3
#[test]
fn a_cs2_started_after_the_apps_start_is_open_but_is_not_one_from_before() {
    let mut log = SteamLog::read_back([started(0, 10), ended(1, 10), gone(1)]);
    log.take([started(30, 12)]);
    assert_eq!(log.cs2_open(), Some(true));
    assert_eq!(log.open_since_app_start(), Some(false));
}

// spec: 05 §7.3, 05 §7.7
#[test]
fn a_pid_that_comes_back_for_a_later_cs2_is_not_the_one_from_before() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.take([ended(20, 10), started(25, 10)]);
    assert_eq!(log.cs2_open(), Some(true));
    assert_eq!(log.open_since_app_start(), Some(false));
}

// spec: 05 §7.5, 05 §7.7
#[test]
fn a_log_that_has_never_shown_cs2_tells_nothing() {
    let mut log = SteamLog::read_back([line(0, LineKind::SteamStarted)]);
    assert!(log.process_state().usable);
    assert!(!log.process_state().seen);
    assert_eq!(log.cs2_open(), None);
    assert_eq!(log.open_since_app_start(), None);
    log.take([started(5, 10)]);
    assert_eq!(log.cs2_open(), Some(true), "until CS2 starts once");
}

// spec: 05 §7.3, 05 §7.7
#[test]
fn steam_starting_again_leaves_nothing_of_what_it_tracked_before_and_notes_no_exit() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.take([line(40, LineKind::SteamStarted)]);
    assert_eq!(log.cs2_open(), Some(false));
    assert_eq!(log.open_since_app_start(), Some(false));
    assert_eq!(log.process_state().exited_at, None);
    assert!(!log.closed_since(at(0)), "no exit to tell");
}

// spec: 05 §7.3
#[test]
fn no_cs2_left_notes_an_exit_only_when_a_process_was_tracked() {
    let mut log = SteamLog::read_back([started(0, 10), ended(3, 10)]);
    log.take([gone(9)]);
    assert_eq!(log.process_state().exited_at, Some(at(3)));
    log.take([started(10, 11), gone(12)]);
    assert_eq!(log.process_state().exited_at, Some(at(12)));
}

// spec: 05 §7.2, 05 §7.7
#[test]
fn without_steam_or_without_its_log_cs2s_process_is_unknown() {
    let mut log = SteamLog::unusable();
    log.take([started(0, 10)]);
    assert_eq!(log.process_state(), ProcessState::default());
    assert_eq!(log.cs2_open(), None);
    assert_eq!(log.server_changes_since(at(0)), None);
}

// spec: 05 §7.7
#[test]
fn a_log_that_cannot_be_read_any_more_tells_nothing_until_a_read_works() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.read_failed();
    assert_eq!(log.cs2_open(), None);
    assert_eq!(log.server_changes_since(at(0)), None);
    log.take([]);
    assert_eq!(log.cs2_open(), Some(true));
}

// spec: 05 §7.5
#[test]
fn closed_since_counts_a_close_in_or_after_the_second_of_a_moment() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    assert!(!log.closed_since(at(0)), "open");
    log.take([ended(20, 10), gone(20)]);
    assert!(log.closed_since(UnixMs(at(20).0 + 999)), "the same second");
    assert!(log.closed_since(at(19)));
    assert!(!log.closed_since(at(21)));
    log.take([started(22, 11)]);
    assert!(!log.closed_since(at(19)), "open again");
}

// spec: 05 §7.5
#[test]
fn a_log_never_seen_closing_has_no_close_to_tell() {
    let log = SteamLog::read_back([started(0, 10), line(1, LineKind::SteamStarted)]);
    assert_eq!(log.cs2_open(), Some(false));
    assert!(!log.closed_since(at(0)));
}

// spec: 05 §7.5, 05 §7.7
#[test]
fn a_post_while_the_log_has_cs2_closed_since_before_drops_the_log_for_the_run() {
    let mut log = SteamLog::read_back([started(0, 10), ended(5, 10), gone(5)]);
    assert!(log.needs_read_for_post());
    assert!(log.judge_post(at(30)));
    assert_eq!(log.distrust(), Some(Distrust::MissedStart));
    assert_eq!(log.cs2_open(), None);
    assert_eq!(log.server_changes_since(at(0)), None, "its changes go too");
    assert!(!log.judges_arrivals());
    log.take([started(40, 11)]);
    assert_eq!(log.cs2_open(), None, "for the rest of the run");
}

// spec: 05 §7.5
#[test]
fn a_start_the_last_look_had_not_read_yet_clears_the_post() {
    let mut log = SteamLog::read_back([started(0, 10), ended(5, 10), gone(5)]);
    assert!(log.needs_read_for_post());
    log.take([started(29, 11)]);
    assert!(!log.judge_post(at(30)));
    assert_eq!(log.cs2_open(), Some(true));
}

// spec: 03 §4.6, 05 §7.5
#[test]
fn a_process_windows_finds_gone_ends_then_and_steams_late_line_changes_no_answer() {
    let mut log = SteamLog::read_back([started(0, 10), started(1, 11)]);
    assert_eq!(log.running_pids(), vec![10, 11]);
    log.processes_gone(&[99], at(29));
    assert_eq!(log.process_state().exited_at, None, "no CS2 of the log's");
    log.processes_gone(&[10], at(30));
    assert_eq!(log.cs2_open(), Some(true), "one of two still runs");
    log.processes_gone(&[11], UnixMs(at(31).0 + 100));
    assert_eq!(log.cs2_open(), Some(false));
    assert!(log.closed_since(at(31)));
    assert_eq!(log.open_since_app_start(), Some(false));
    assert_eq!(log.running_pids(), Vec::<u32>::new());
    log.take([ended(33, 10), ended(33, 11), gone(33)]);
    assert_eq!(log.cs2_open(), Some(false), "Steam's lines, 2 s late");
    assert!(log.closed_since(at(31)));
    log.take([started(40, 12)]);
    assert_eq!(log.running_pids(), vec![12], "a new CS2 is checked in turn");
}

// spec: 03 §4.6
#[test]
fn a_log_that_does_not_answer_names_no_process_to_check() {
    assert_eq!(SteamLog::unusable().running_pids(), Vec::<u32>::new());
    let mut log = SteamLog::read_back([started(0, 10), ended(5, 10), gone(5)]);
    assert!(log.judge_post(at(30)));
    log.take([started(40, 11)]);
    assert_eq!(log.running_pids(), Vec::<u32>::new(), "a log not believed");
}

// spec: 05 §7.5
#[test]
fn a_post_from_the_second_cs2_closed_in_came_before_the_close() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.take([ended(20, 10), gone(20)]);
    assert!(!log.judge_post(UnixMs(at(20).0 + 400)));
    assert_eq!(log.cs2_open(), Some(false));
}

// spec: 05 §8
#[test]
fn server_changes_count_from_the_apps_start_and_from_a_moments_own_second() {
    let mut log = SteamLog::read_back([change(0), started(1, 10)]);
    assert_eq!(log.server_changes_since(at(0)), Some(vec![]));
    log.take([change(10), change(20)]);
    assert_eq!(
        log.server_changes_since(UnixMs(at(10).0 + 700)),
        Some(vec![at(10), at(20)])
    );
    assert_eq!(log.server_changes_since(at(11)), Some(vec![at(20)]));
}

// spec: 05 §8
#[test]
fn only_the_newest_server_changes_are_kept() {
    let mut log = SteamLog::read_back([]);
    let count = i64::try_from(MAX_SERVER_CHANGES).unwrap() + 5;
    log.take((0..count).map(change));
    let kept = log.server_changes_since(at(0)).unwrap();
    assert_eq!(kept.len(), MAX_SERVER_CHANGES);
    assert_eq!(kept[0], at(5));
}

// spec: 05 §8, 05 S6
#[test]
fn a_join_missing_from_the_log_stops_it_judging_own_arrivals_until_one_is_found() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.take([change(12)]);
    assert!(log.judges_arrivals());
    assert!(!log.check_join(at(20), at(25)), "no change between");
    assert!(!log.judges_arrivals());
    assert!(log.cs2_open().is_some(), "its process lines still answer");
    log.take([change(31)]);
    assert!(log.check_join(at(30), at(33)));
    assert!(log.judges_arrivals());
    log.check_join(at(40), at(41));
    log.reset_arrivals();
    assert!(
        log.judges_arrivals(),
        "a reset of every attempt trusts it again"
    );
}

// spec: 03 §5.3, 05 §8
#[test]
fn a_self_check_on_a_log_that_cannot_be_read_changes_nothing() {
    let mut log = SteamLog::read_back([started(0, 10)]);
    log.read_failed();
    assert!(!log.check_join(at(20), at(25)));
    assert_eq!(log.arrival_state(), ArrivalLog::Missing);
    log.take([]);
    assert_eq!(log.arrival_state(), ArrivalLog::Usable, "still trusted");
    assert_eq!(SteamLog::unusable().arrival_state(), ArrivalLog::Missing);
}
