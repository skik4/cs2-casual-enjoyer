//! Friend attempts: the loop of 03 §4, the token rule of §5, the hold of §6, cancels and
//! resets of §8 and §9, and the journal of §13.

use serde_json::json;

use super::*;

fn friend() -> JoinId {
    JoinId::Friend(id(FRIEND))
}

/// The user on `on` in CS2, the friend on their server with `connect` showing.
fn table(user_on: Option<&str>, connect: Option<&str>) -> Table {
    let mut table = Table::default();
    table.accounts.insert(id(USER), in_cs2("", user_on));
    table
        .accounts
        .insert(id(FRIEND), casual(connect, FRIEND_SERVER));
    table
}

fn sim(user_on: Option<&str>, connect: Option<&str>) -> Sim<Table> {
    Sim::new(table(user_on, connect))
}

fn set_friend(sim: &mut Sim<Table>, account: Option<Account>) {
    sim.model.accounts.insert(id(FRIEND), account);
}

fn set_user(sim: &mut Sim<Table>, account: Option<Account>) {
    sim.model.accounts.insert(id(USER), account);
}

/// Steam logs a change of server `ms` after the start.
fn logs_change(sim: &mut Sim<Table>, ms: i64) {
    sim.model.log.push(log_line(ms, LineKind::ServerChange));
}

// spec: 03 §4.2, 03 §5.1, 03 §12
#[test]
fn on_another_server_while_the_friends_has_a_free_slot_opens_the_join_url() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    assert_eq!(sim.status(&friend()), Some(Status::Connecting));
}

// spec: 03 §4.4
#[test]
fn already_on_the_friends_server_joined_on_the_first_snapshot_without_a_connect() {
    let mut sim = sim(Some(FRIEND_SERVER), Some(CONNECT));
    sim.start(friend());
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert_eq!(
        sim.statuses(&friend()),
        vec![Status::Waiting, Status::Joined]
    );
    sim.run_until(JOINED_DISPLAY_MS);
    assert_eq!(sim.status(&friend()), Some(Status::Cancelled));
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("joined"));
}

// spec: 03 §4.4
#[test]
fn neither_side_reporting_a_server_does_not_count_as_joined() {
    let mut sim = sim(None, None);
    set_friend(
        &mut sim,
        in_cs2(r#""game:state" "game" "game:mode" "casual""#, None),
    );
    sim.start(friend());
    assert_ne!(sim.status(&friend()), Some(Status::Joined));
}

// spec: 03 §4.2, 03 §4.3
#[test]
fn no_connect_while_the_friend_is_in_casual_is_waiting_and_nothing_opens() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    sim.run_until(5_000);
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert_eq!(sim.status(&friend()), Some(Status::Waiting));
}

// spec: 03 §4.1
#[test]
fn each_iteration_asks_steam_once_and_waits_200_ms_or_400_ms_after_a_connect() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    assert!(
        sim.model
            .asked
            .iter()
            .all(|ids| *ids == vec![id(USER), id(FRIEND)])
    );
    // A connect at 0 ms, then answers at 400, 600, 800 and 1000 ms.
    assert_eq!(sim.model.asked.len(), 5);
}

// spec: 03 §5.1
#[test]
fn an_unchanged_token_gets_a_single_connect_however_long_it_lasts() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(120_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
}

// spec: 03 §5.1, 03 §6.2
#[test]
fn a_connect_cs2_never_acts_on_turns_into_waiting_for_a_slot_and_a_new_status_sends_nothing() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(LOAD_WINDOW_MS - 400);
    assert_eq!(sim.status(&friend()), Some(Status::Connecting));
    sim.run_until(LOAD_WINDOW_MS + 200);
    assert_eq!(sim.status(&friend()), Some(Status::Waiting));
    // The score moves on, the token stays.
    set_friend(
        &mut sim,
        in_cs2(
            &format!(
                r#""connect" "{CONNECT}" "game:state" "game" "game:mode" "casual" "game:score" "[ 5 : 4 ]""#
            ),
            Some(FRIEND_SERVER),
        ),
    );
    sim.run_until(30_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
}

// spec: 03 §5.1
#[test]
fn a_token_renewed_by_someone_else_after_the_connect_gets_a_connect_at_once() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(3_000);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(3_200);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
}

// spec: 03 §5.2
#[test]
fn the_users_own_arrival_is_logged_and_the_token_it_renews_gets_no_connect() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    logs_change(&mut sim, 1_000);
    sim.run_until(2_000);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(5_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    let skips = sim.records("skip");
    assert_eq!(skips.len(), 1);
    assert_eq!(skips[0].get("why"), Some(&json!("own-arrival")));
    assert_eq!(skips[0].get("connect"), Some(&json!(CONNECT_B)));
    assert_eq!(sim.status(&friend()), Some(Status::Connecting));
}

// spec: 03 §5.2
#[test]
fn without_steams_game_log_every_new_token_gets_a_connect_the_users_own_arrivals_too() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.log = SteamLog::unusable();
    sim.start(friend());
    logs_change(&mut sim, 1_000);
    sim.run_until(2_000);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(5_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
    let notes: Vec<_> = sim
        .records("steam-log")
        .iter()
        .map(|r| r.get("state").cloned())
        .collect();
    assert_eq!(notes, vec![Some(json!("missing"))]);
}

// spec: 03 §5.2
#[test]
fn only_the_first_new_token_after_a_connect_can_be_the_users_own_arrival() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    logs_change(&mut sim, 1_000);
    sim.run_until(2_000);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(3_000);
    let third = "+gcconnect0C0C0C0C0C0C0C0C0C0C0C0C";
    set_friend(&mut sim, casual(Some(third), FRIEND_SERVER));
    sim.run_until(4_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT), url(FRIEND, third)]);
}

// spec: 03 §5.2
#[test]
fn a_server_change_after_the_user_left_the_match_the_connect_went_out_from_is_not_their_arrival() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "gameover", at(-60_000)));
    sim.start(friend());
    // Turned away, the user stays; at the match's end they leave for the menu.
    sim.run_until(10_000);
    sim.model.gsi = Some(gsi_menu());
    set_user(&mut sim, in_cs2("", None));
    logs_change(&mut sim, 10_000);
    sim.run_until(20_000);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(21_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
    assert_eq!(sim.records("skip").len(), 0, "no skip");
    let connects = sim.records("connect");
    assert_eq!(connects[0].get("change"), None);
    assert_eq!(connects[1].get("change"), Some(&json!("left")));
}

// spec: 03 §5.2
#[test]
fn a_server_change_after_cs2_loaded_a_map_since_the_connect_is_not_the_users_arrival() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "gameover", at(-60_000)));
    sim.start(friend());
    // Turned away, the user stays while the server loads its next map; then they leave it,
    // and Steam still shows them there.
    sim.run_until(5_000);
    sim.model.gsi = Some(gsi_match("de_mirage", "casual", "warmup", at(5_000)));
    sim.run_until(10_000);
    sim.model.gsi = Some(UserState {
        map_loaded_at: Some(at(5_000)),
        ..gsi_menu()
    });
    logs_change(&mut sim, 10_000);
    sim.run_until(12_000);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(13_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
    assert_eq!(sim.records("skip").len(), 0, "no skip");
    assert_eq!(
        sim.records("connect")[1].get("change"),
        Some(&json!("map-loaded"))
    );
}

// spec: 03 §5.2
#[test]
fn the_users_arrival_from_a_match_is_theirs_while_cs2_loads_and_steam_shows_the_server_left() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_match("de_inferno", "casual", "live", at(-60_000)));
    sim.start(friend());
    // Accepted: CS2 leaves its server and reports the menu while it loads the friend's.
    sim.run_until(500);
    sim.model.gsi = Some(UserState {
        map_loaded_at: Some(at(-60_000)),
        ..gsi_menu()
    });
    logs_change(&mut sim, 1_000);
    sim.run_until(1_500);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(3_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    let skips = sim.records("skip");
    assert_eq!(skips.len(), 1);
    assert_eq!(skips[0].get("connect"), Some(&json!(CONNECT_B)));
}

// spec: 03 §5.2
#[test]
fn the_users_arrival_from_the_menu_is_theirs_though_steam_shows_them_on_no_server() {
    let mut sim = sim(None, Some(CONNECT));
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    logs_change(&mut sim, 1_000);
    sim.run_until(1_500);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(3_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    assert_eq!(sim.records("skip").len(), 1);
}

// spec: 03 §5.1, 03 §10
#[test]
fn a_token_never_goes_out_twice_not_even_from_a_new_attempt() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    sim.cancel(&friend(), EndReason::Cancelled);
    sim.start(friend());
    sim.run_until(LOAD_WINDOW_MS + 2_000);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    assert_eq!(
        sim.status(&friend()),
        Some(Status::Waiting),
        "counted from the first attempt's use"
    );
}

// spec: 03 §5.1, 03 §5.4
#[test]
fn a_link_that_goes_away_and_comes_back_gets_a_connect_on_its_new_token() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    set_friend(&mut sim, casual(None, FRIEND_SERVER));
    sim.run_until(2_000);
    assert_eq!(sim.status(&friend()), Some(Status::Waiting));
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(3_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
    let why: Vec<_> = sim
        .records("connect")
        .iter()
        .map(|r| r.get("why").cloned())
        .collect();
    assert_eq!(why, vec![Some(json!("start")), Some(json!("link"))]);
}

// spec: 03 §5.3
#[test]
fn a_steam_log_that_missed_a_join_is_not_trusted_until_it_logs_one() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(2_000);
    // Joined, with no server change in the log.
    set_user(&mut sim, in_cs2("", Some(FRIEND_SERVER)));
    sim.run_until(4_000);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("joined"));
    // A new attempt for friend B: its first own-arrival question finds the log untrusted.
    set_user(&mut sim, in_cs2("", Some(OTHER_SERVER)));
    sim.model
        .accounts
        .insert(id(FRIEND_B), casual(Some(CONNECT_B), FRIEND_B_SERVER));
    let friend_b = JoinId::Friend(id(FRIEND_B));
    sim.start(friend_b.clone());
    logs_change(&mut sim, 6_000);
    sim.run_until(7_000);
    sim.model.accounts.insert(
        id(FRIEND_B),
        casual(Some("+gcconnect0D0D0D0D"), FRIEND_B_SERVER),
    );
    sim.run_until(8_000);
    assert_eq!(
        sim.urls(),
        vec![
            url(FRIEND, CONNECT),
            url(FRIEND_B, CONNECT_B),
            url(FRIEND_B, "+gcconnect0D0D0D0D")
        ],
        "untrusted, the renewed token gets its connect"
    );
    let notes: Vec<_> = sim
        .records("steam-log")
        .iter()
        .map(|r| r.get("state").cloned())
        .collect();
    assert_eq!(notes, vec![Some(json!("untrusted"))]);
}

// spec: 03 §5.3
#[test]
fn a_join_steams_log_holds_keeps_it_trusted() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    logs_change(&mut sim, 1_000);
    sim.run_until(2_000);
    set_user(&mut sim, in_cs2("", Some(FRIEND_SERVER)));
    sim.run_until(4_000);
    set_user(&mut sim, in_cs2("", Some(OTHER_SERVER)));
    sim.model
        .accounts
        .insert(id(FRIEND_B), casual(Some(CONNECT_B), FRIEND_B_SERVER));
    let friend_b = JoinId::Friend(id(FRIEND_B));
    sim.start(friend_b);
    logs_change(&mut sim, 6_000);
    sim.run_until(7_000);
    sim.model.accounts.insert(
        id(FRIEND_B),
        casual(Some("+gcconnect0D0D0D0D"), FRIEND_B_SERVER),
    );
    sim.run_until(8_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND_B, CONNECT_B)]
    );
}

// spec: 03 §13, 03 §8
#[test]
fn the_journal_notes_the_attempt_what_steam_showed_each_connect_and_how_it_ended() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    set_user(&mut sim, in_cs2("", Some(FRIEND_SERVER)));
    sim.run_until(1_200);
    let events: Vec<&str> = sim.journal.iter().map(|record| record.event).collect();
    assert_eq!(
        events,
        vec![
            "attempt-start",
            "snapshot",
            "connect",
            "snapshot",
            "attempt-end"
        ]
    );
    let first = &sim.records("snapshot")[0];
    let keys: Vec<&str> = first.fields.iter().map(|(key, _)| *key).collect();
    assert_eq!(
        keys,
        vec![
            "join",
            "userInCS2",
            "userServer",
            "targetSupported",
            "joinAs",
            "connect",
            "status"
        ]
    );
    let second = &sim.records("snapshot")[1];
    let keys: Vec<&str> = second.fields.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["join", "userServer"], "only what changed");
    let connect = &sim.records("connect")[0];
    assert_eq!(connect.get("joinAs"), Some(&json!(id(FRIEND).to_string())));
    assert_eq!(connect.get("connect"), Some(&json!(CONNECT)));
    assert_eq!(connect.get("why"), Some(&json!("start")));
    assert_eq!(connect.get("prime"), None);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("joined"));
    sim.run_until(5_000);
    assert_eq!(sim.records("attempt-end").len(), 1, "an attempt ends once");
}

// spec: 03 §8
#[test]
fn a_cancel_is_noted_with_its_reason_and_paints_cancelled_once() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    sim.cancel(&friend(), EndReason::Cancelled);
    sim.cancel(&friend(), EndReason::Missing);
    sim.run_until(5_000);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("cancelled"));
    assert_eq!(sim.records("attempt-end").len(), 1);
    let statuses = sim.statuses(&friend());
    assert_eq!(statuses.last(), Some(&Status::Cancelled));
    assert_eq!(
        statuses
            .iter()
            .filter(|status| **status == Status::Cancelled)
            .count(),
        1,
        "{statuses:?}"
    );
    assert_eq!(sim.model.asked.len(), 1, "the loop stopped");
}

// spec: 03 §4.9
#[test]
fn an_answer_arriving_after_a_cancel_is_ignored() {
    for (user_on, connect) in [
        (Some(FRIEND_SERVER), Some(CONNECT)),
        (Some(OTHER_SERVER), Some(CONNECT)),
        (Some(OTHER_SERVER), None),
    ] {
        let mut sim = sim(user_on, connect);
        sim.hold = true;
        sim.start(friend());
        sim.cancel(&friend(), EndReason::Cancelled);
        sim.release();
        assert_eq!(sim.urls(), Vec::<&str>::new());
        assert_eq!(
            sim.statuses(&friend()),
            vec![Status::Waiting, Status::Cancelled]
        );
    }
}

// spec: 03 §4.9
#[test]
fn cancel_and_start_again_while_the_old_snapshot_is_out_the_old_loop_never_acts() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.hold = true;
    sim.start(friend());
    sim.cancel(&friend(), EndReason::Cancelled);
    sim.start(friend());
    sim.release();
    assert_eq!(sim.urls(), Vec::<&str>::new(), "the old answer is dropped");
    sim.release();
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
}

// spec: 03 §4.9, 03 §10
#[test]
fn friend_a_joined_while_friend_bs_snapshot_is_out_and_bs_answer_opens_nothing() {
    let mut sim = sim(Some(FRIEND_SERVER), Some(CONNECT));
    sim.model
        .accounts
        .insert(id(FRIEND_B), casual(Some(CONNECT_B), FRIEND_B_SERVER));
    let friend_b = JoinId::Friend(id(FRIEND_B));
    sim.hold = true;
    sim.start(friend_b.clone());
    sim.hold = false;
    sim.start(friend());
    assert_eq!(sim.status(&friend()), Some(Status::Joined));
    assert_eq!(sim.end_reason(&friend_b).as_deref(), Some("other-joined"));
    sim.release();
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §4.4
#[test]
fn the_end_of_a_joined_display_does_not_cancel_a_newer_attempt_for_the_friend() {
    let mut sim = sim(Some(FRIEND_SERVER), Some(CONNECT));
    sim.start(friend());
    assert_eq!(sim.status(&friend()), Some(Status::Joined));
    sim.cancel(&friend(), EndReason::Cancelled);
    set_user(&mut sim, in_cs2("", Some(OTHER_SERVER)));
    sim.start(friend());
    sim.run_until(JOINED_DISPLAY_MS + 1_000);
    assert!(sim.joins.is_running(&friend()));
}

// spec: 03 §2
#[test]
fn a_second_start_while_the_attempt_runs_or_shows_joined_starts_no_second_loop() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    sim.start(friend());
    assert_eq!(sim.model.asked.len(), 1);
    assert_eq!(sim.records("attempt-start").len(), 1);
    let mut joined = Sim::new(table(Some(FRIEND_SERVER), Some(CONNECT)));
    joined.start(friend());
    joined.start(friend());
    assert_eq!(joined.records("attempt-start").len(), 1);
}

// spec: 03 §4.8
#[test]
fn steam_not_answering_does_not_cancel_and_sends_nothing() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.failing = true;
    sim.start(friend());
    sim.run_until(MISSING_TIMEOUT_MS);
    assert_eq!(sim.urls(), Vec::<&str>::new());
    assert!(sim.joins.is_running(&friend()));
    assert_eq!(sim.status(&friend()), Some(Status::Waiting));
    assert_eq!(
        sim.records("no-answer").len(),
        1,
        "the first failure of a streak"
    );
}

// spec: 03 §4.8
#[test]
fn steam_failing_for_longer_than_a_minute_in_a_row_cancels_the_attempt() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.failing = true;
    sim.start(friend());
    sim.run_until(MISSING_TIMEOUT_MS + 400);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("no-answer"));
}

// spec: 03 §4.8
#[test]
fn a_real_answer_in_between_starts_the_failure_budget_over() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.model.failing = true;
    sim.start(friend());
    sim.run_until(50_000);
    sim.model.failing = false;
    sim.run_until(50_400);
    sim.model.failing = true;
    sim.run_until(100_000);
    assert!(sim.joins.is_running(&friend()));
    assert_eq!(sim.records("no-answer").len(), 2);
    sim.run_until(111_000);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("no-answer"));
}

// spec: 03 §4.6, 05 §7.6
#[test]
fn cs2_closed_by_the_log_ends_a_waiting_join_at_once_though_cs2s_state_is_fresh() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_menu());
    sim.log = SteamLog::read_back([
        log_line(-60_000, LineKind::Cs2Started { pid: 7 }),
        log_line(-1_000, LineKind::Cs2Ended { pid: 7 }),
    ]);
    sim.start(friend());
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("cs2-closed"));
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §4.6, 03 §4.2
#[test]
fn a_cs2_that_closes_between_the_snapshot_and_the_connect_gets_no_connect() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.log = log_cs2_open();
    sim.model
        .log
        .push(log_line(0, LineKind::Cs2Ended { pid: 7 }));
    sim.start(friend());
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("cs2-closed"));
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §4.6
#[test]
fn with_cs2_open_by_the_log_steam_not_showing_the_user_in_cs2_does_not_end_the_join() {
    let mut sim = sim(None, Some(CONNECT));
    sim.log = log_cs2_open();
    set_user(&mut sim, out_of_cs2());
    sim.start(friend());
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
}

// spec: 03 §4.6
#[test]
fn without_the_log_steam_not_showing_the_user_in_cs2_ends_the_join() {
    let mut sim = sim(None, Some(CONNECT));
    set_user(&mut sim, out_of_cs2());
    sim.start(friend());
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("left-cs2"));
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §4.6
#[test]
fn leaving_cs2_ends_the_attempt_for_good_and_coming_back_does_not_resume_it() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    set_user(&mut sim, out_of_cs2());
    sim.run_until(400);
    set_user(&mut sim, in_cs2("", Some(OTHER_SERVER)));
    set_friend(&mut sim, casual(Some(CONNECT), FRIEND_SERVER));
    sim.run_until(5_000);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("left-cs2"));
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §4.6, 05 §7.6
#[test]
fn cs2s_own_state_keeps_the_join_while_steam_lags_behind() {
    let mut sim = sim(None, Some(CONNECT));
    set_user(&mut sim, out_of_cs2());
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
}

// spec: 03 §4.7
#[test]
fn a_friend_out_of_casual_is_missing_and_a_minute_of_it_ends_the_attempt() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    set_friend(&mut sim, in_menu());
    sim.start(friend());
    assert_eq!(sim.status(&friend()), Some(Status::Missing));
    sim.run_until(30_000);
    set_friend(&mut sim, casual(None, FRIEND_SERVER));
    sim.run_until(30_200);
    assert_eq!(
        sim.status(&friend()),
        Some(Status::Waiting),
        "the timer starts over"
    );
    set_friend(&mut sim, None);
    sim.run_until(90_200);
    assert!(sim.joins.is_running(&friend()), "no account is missing too");
    sim.run_until(91_000);
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("missing"));
}

// spec: 03 §4.5
#[test]
fn a_running_match_in_a_protected_mode_ends_the_attempt_before_any_connect() {
    for mode in ["competitive", "scrimcomp2v2", "rush", "custom", "premier"] {
        let mut sim = sim(None, Some(CONNECT));
        set_user(&mut sim, in_mode(mode, Some(OTHER_SERVER)));
        sim.start(friend());
        assert_eq!(
            sim.end_reason(&friend()).as_deref(),
            Some("protected-match"),
            "{mode}"
        );
        assert_eq!(sim.urls(), Vec::<&str>::new(), "{mode}");
    }
}

// spec: 03 §4.5
#[test]
fn casual_or_deathmatch_elsewhere_and_queueing_from_the_menu_keep_the_attempt() {
    for user in [
        casual(None, OTHER_SERVER),
        in_mode("deathmatch", Some(OTHER_SERVER)),
        in_cs2(r#""game:state" "lobby" "game:mode" "competitive""#, None),
    ] {
        let mut sim = sim(None, Some(CONNECT));
        set_user(&mut sim, user);
        sim.start(friend());
        assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    }
}

// spec: 03 §4.5, 03 §10
#[test]
fn a_match_starting_cancels_every_running_attempt_on_its_next_snapshot() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.model
        .accounts
        .insert(id(FRIEND_B), casual(None, FRIEND_B_SERVER));
    let friend_b = JoinId::Friend(id(FRIEND_B));
    sim.start(friend());
    sim.start(friend_b.clone());
    set_user(&mut sim, in_mode("competitive", Some(OTHER_SERVER)));
    sim.run_until(400);
    assert_eq!(
        sim.end_reason(&friend()).as_deref(),
        Some("protected-match")
    );
    assert_eq!(
        sim.end_reason(&friend_b).as_deref(),
        Some("protected-match")
    );
}

// spec: 03 §8, 03 §10
#[test]
fn one_attempt_cancelled_by_hand_leaves_the_other_running() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.model
        .accounts
        .insert(id(FRIEND_B), casual(None, FRIEND_B_SERVER));
    let friend_b = JoinId::Friend(id(FRIEND_B));
    sim.start(friend());
    sim.start(friend_b.clone());
    sim.cancel(&friend(), EndReason::Cancelled);
    sim.run_until(2_000);
    assert!(sim.joins.is_running(&friend_b));
}

// spec: 03 §4.8, 03 §4.5
#[test]
fn a_failed_snapshot_does_not_cancel_and_a_match_is_still_caught_after_it() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    sim.model.failing = true;
    sim.run_until(400);
    assert!(sim.joins.is_running(&friend()));
    sim.model.failing = false;
    set_user(&mut sim, in_mode("competitive", Some(OTHER_SERVER)));
    sim.run_until(600);
    assert_eq!(
        sim.end_reason(&friend()).as_deref(),
        Some("protected-match")
    );
}

// spec: 03 §4.5
#[test]
fn only_the_state_a_snapshot_sees_counts() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    set_user(&mut sim, in_mode("competitive", Some(OTHER_SERVER)));
    set_user(&mut sim, casual(None, OTHER_SERVER));
    sim.run_until(1_000);
    assert!(
        sim.joins.is_running(&friend()),
        "a match entered and left between polls"
    );
}

// spec: 03 §4.5
#[test]
fn cs2s_mode_wins_over_steams_and_training_on_the_same_map_may_be_left() {
    // A casual state from CS2 outweighs a stale competitive one from Steam.
    let mut sim = sim(None, Some(CONNECT));
    set_user(&mut sim, in_mode("competitive", Some(OTHER_SERVER)));
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);

    // CS2 reports competitive: cancelled at once, whatever Steam shows.
    let mut sim = Sim::new(table(Some(OTHER_SERVER), Some(CONNECT)));
    sim.model.gsi = Some(gsi_match("de_inferno", "competitive", "live", at(-5_000)));
    sim.start(friend());
    assert_eq!(
        sim.end_reason(&friend()).as_deref(),
        Some("protected-match")
    );

    // Training: Steam shows an offline game on CS2's map and mode.
    let mut sim = Sim::new(table(None, Some(CONNECT)));
    set_user(
        &mut sim,
        in_cs2(
            r#""game:state" "game" "game:mode" "competitive" "game:map" "de_inferno" "game:server" "offline""#,
            None,
        ),
    );
    sim.model.gsi = Some(gsi_match("de_inferno", "competitive", "live", at(-5_000)));
    sim.start(friend());
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);

    // A competitive match just found after training, on another map, is no training.
    let mut sim = Sim::new(table(None, Some(CONNECT)));
    set_user(
        &mut sim,
        in_cs2(
            r#""game:state" "game" "game:mode" "competitive" "game:map" "de_inferno" "game:server" "offline""#,
            None,
        ),
    );
    sim.model.gsi = Some(gsi_match("de_nuke", "competitive", "warmup", at(-1_000)));
    sim.start(friend());
    assert_eq!(
        sim.end_reason(&friend()).as_deref(),
        Some("protected-match")
    );
}

// spec: 03 §6.1
#[test]
fn a_map_loaded_since_the_first_connect_holds_connects_until_steam_confirms_or_15_s_pass() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    // CS2 loads a map 3 s after the connect; Steam lags; a new token shows.
    sim.run_until(3_000);
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "live", at(3_000)));
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(GSI_CONFIRM_MS + 2_800);
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)], "held");
    assert_eq!(sim.status(&friend()), Some(Status::Connecting));
    // The grace ends: the token not yet used gets its connect.
    sim.run_until(GSI_CONFIRM_MS + 3_200);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
}

// spec: 03 §6.1
#[test]
fn steams_confirmation_ends_the_hold_as_joined() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    sim.run_until(3_000);
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "live", at(3_000)));
    sim.run_until(4_000);
    set_user(&mut sim, in_cs2("", Some(FRIEND_SERVER)));
    sim.run_until(4_200);
    assert_eq!(sim.status(&friend()), Some(Status::Joined));
}

// spec: 03 §6.1
#[test]
fn a_map_loaded_before_the_first_connect_holds_nothing() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_match("de_mirage", "casual", "live", at(-10_000)));
    sim.start(friend());
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    set_friend(&mut sim, casual(Some(CONNECT_B), FRIEND_SERVER));
    sim.run_until(1_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT_B)]
    );
}

// spec: 03 §6.2
#[test]
fn a_connect_cs2_loads_no_map_for_while_the_user_plays_elsewhere_waits_for_a_slot() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_match("de_mirage", "casual", "live", at(-60_000)));
    sim.start(friend());
    sim.run_until(LOAD_WINDOW_MS + 400);
    assert_eq!(sim.status(&friend()), Some(Status::Waiting));
}

// spec: 03 §4.4
#[test]
fn a_server_steam_still_shows_after_the_user_left_it_counts_only_once_cs2_has_a_map_again() {
    // In the menu, Steam still on the friend's server: not joined, and a connect goes out.
    let mut sim = sim(Some(FRIEND_SERVER), Some(CONNECT));
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    assert_ne!(sim.status(&friend()), Some(Status::Joined));
    assert_eq!(sim.urls(), vec![url(FRIEND, CONNECT)]);
    // CS2 has a map loaded again: joined.
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "live", at(400)));
    sim.run_until(400);
    assert_eq!(sim.status(&friend()), Some(Status::Joined));

    // Steam lets go of the server, and a later connect lands there: joined at once.
    let mut sim = Sim::new(table(Some(FRIEND_SERVER), Some(CONNECT)));
    sim.model.gsi = Some(gsi_menu());
    sim.start(friend());
    set_user(&mut sim, in_cs2("", None));
    sim.run_until(400);
    set_user(&mut sim, in_cs2("", Some(FRIEND_SERVER)));
    sim.run_until(600);
    assert_eq!(
        sim.status(&friend()),
        Some(Status::Joined),
        "before the map has loaded"
    );

    // In a match there: joined at once, without a connect.
    let mut sim = Sim::new(table(Some(FRIEND_SERVER), Some(CONNECT)));
    sim.model.gsi = Some(gsi_match("de_dust2", "casual", "live", at(-30_000)));
    sim.start(friend());
    assert_eq!(sim.status(&friend()), Some(Status::Joined));
    assert_eq!(sim.urls(), Vec::<&str>::new());
}

// spec: 03 §9
#[test]
fn a_reset_paints_every_attempt_cancelled_stops_the_loops_and_forgets_the_tokens() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    sim.reset();
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("reset"));
    assert_eq!(sim.statuses(&friend()).last(), Some(&Status::Cancelled));
    let asked = sim.model.asked.len();
    sim.run_until(3_000);
    assert_eq!(sim.model.asked.len(), asked, "the loops stopped");
    sim.start(friend());
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT)],
        "another account or credential starts over: no token counts as sent"
    );
}

/// A new key for the user's own account.
fn renewed() -> Credentials {
    Credentials {
        user: id(USER),
        credential: Credential::Key(Secret::new("ZZZZ1234EFGH5678IJKL9012MNOP3456")),
    }
}

/// A key for another account.
fn other_account() -> Credentials {
    Credentials {
        user: id(9),
        credential: Credential::Key(Secret::new("YYYY1234EFGH5678IJKL9012MNOP3456")),
    }
}

// spec: 03 §9, 02 TF-5
#[test]
fn a_new_credential_for_the_same_account_keeps_the_attempts_and_the_used_tokens() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    assert!(!sim.renew(&renewed()), "nothing ends, nothing repaints");
    assert!(sim.joins.is_running(&friend()));
    sim.run_until(2_000);
    assert_eq!(sim.asked_with.last(), Some(&renewed().credential));
    sim.cancel(&friend(), EndReason::Cancelled);
    sim.start(friend());
    sim.run_until(3_000);
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT)],
        "the token sent before the renewal still counts as sent"
    );
}

// spec: 03 §9, 02 TF-5
#[test]
fn a_credential_for_another_account_resets_the_attempts() {
    let mut sim = sim(Some(OTHER_SERVER), Some(CONNECT));
    sim.start(friend());
    sim.run_until(1_000);
    assert!(sim.renew(&other_account()));
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("reset"));
    assert_eq!(sim.status(&friend()), None, "deleted");
    sim.model
        .accounts
        .insert(id(9), in_cs2("", Some(OTHER_SERVER)));
    sim.start_as(friend(), other_account());
    assert_eq!(
        sim.urls(),
        vec![url(FRIEND, CONNECT), url(FRIEND, CONNECT)],
        "another account starts over: no token counts as sent"
    );
}

// spec: 03 §9
#[test]
fn a_start_for_another_account_resets_the_attempts_of_the_first() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    sim.model
        .accounts
        .insert(id(9), in_cs2("", Some(OTHER_SERVER)));
    sim.start_as(JoinId::Friend(id(FRIEND_B)), other_account());
    assert_eq!(sim.end_reason(&friend()).as_deref(), Some("reset"));
    assert!(!sim.joins.is_running(&friend()));
    assert!(sim.joins.is_running(&JoinId::Friend(id(FRIEND_B))));
}

// spec: 03 §9
#[test]
fn a_credential_steam_turns_down_ends_its_running_attempts_at_once() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    sim.run_until(1_000);
    assert!(sim.turned_down(credentials().credential.secret()));
    assert_eq!(
        sim.end_reason(&friend()).as_deref(),
        Some("credential-rejected")
    );
    assert_eq!(sim.status(&friend()), Some(Status::Cancelled));
    let asked = sim.model.asked.len();
    sim.run_until(MISSING_TIMEOUT_MS);
    assert_eq!(
        sim.model.asked.len(),
        asked,
        "no request on a credential bound to fail"
    );
}

// spec: 03 §9
#[test]
fn another_credential_turned_down_leaves_the_attempts_alone() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    sim.start(friend());
    assert!(!sim.turned_down(other_account().credential.secret()));
    assert!(sim.joins.is_running(&friend()));
    assert_eq!(sim.end_reason(&friend()), None);
}

fn post(listed: usize) -> crate::gsi_state::GsiPost {
    let players: serde_json::Map<String, serde_json::Value> = (0..listed)
        .map(|n| (id(100 + n as u64).to_string(), json!({})))
        .collect();
    crate::gsi_state::GsiPost::read(&json!({
        "map": { "name": "de_dust2", "mode": "casual", "phase": "live", "round": 4 },
        "player": { "activity": "playing", "steamid": id(USER).to_string(), "team": "CT" },
        "allplayers": players,
    }))
    .unwrap()
}

// spec: 03 §13, 05 §5.7
#[test]
fn the_journal_notes_cs2s_states_while_an_attempt_runs_and_for_a_minute_after() {
    let mut sim = sim(Some(OTHER_SERVER), None);
    assert!(
        sim.joins.gsi_record(at(0), &post(0)).is_some(),
        "the first post"
    );
    assert!(
        sim.joins.gsi_record(at(1), &post(0)).is_none(),
        "outside attempts"
    );
    sim.start(friend());
    let record = sim.joins.gsi_record(at(100), &post(0)).unwrap();
    assert_eq!(record.event, "gsi");
    assert_eq!(record.get("map"), Some(&json!("de_dust2")));
    assert_eq!(record.get("round"), Some(&json!(4)));
    assert_eq!(record.get("team"), Some(&json!("CT")));
    assert_eq!(record.get("listed"), Some(&json!(0)));
    sim.cancel(&friend(), EndReason::Cancelled);
    assert!(
        sim.joins
            .gsi_record(at(GSI_TRAIL_MS - 1), &post(0))
            .is_some(),
        "the trail"
    );
    assert!(
        sim.joins
            .gsi_record(at(GSI_TRAIL_MS + 1), &post(0))
            .is_none()
    );
}

// spec: 03 §13, 05 §5.7
#[test]
fn outside_attempts_the_journal_notes_only_a_change_in_how_many_players_cs2_lists() {
    let mut joins = Joins::default();
    assert!(joins.gsi_record(at(0), &post(3)).is_some());
    assert!(joins.gsi_record(at(5_000), &post(3)).is_none());
    let record = joins.gsi_record(at(10_000), &post(5)).unwrap();
    assert_eq!(record.get("listed"), Some(&json!(5)));
}
