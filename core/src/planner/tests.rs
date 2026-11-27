use super::*;

fn at(ms: i64) -> UnixMs {
    UnixMs(1_762_500_000_000 + ms)
}

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn ready() -> Conditions {
    Conditions {
        list_in_use: true,
        friends: vec![id(1), id(2)],
        user: Some(id(0)),
        ..Conditions::default()
    }
}

/// Runs the ticks the planner asks for up to `until`, ending each round at once; returns
/// the moments rounds went out.
fn rounds_until(refresh: &mut FriendsRefresh, until: i64, conditions: &Conditions) -> Vec<i64> {
    let mut sent = Vec::new();
    while let Some(next) = refresh.next_tick().filter(|next| next.0 <= at(until).0) {
        if refresh.tick(next, conditions).is_some() {
            sent.push(next.0 - at(0).0);
            refresh.round_ended();
        }
    }
    sent
}

// spec: 02 AR-1, 02 AR-3
#[test]
fn a_start_sends_a_round_at_once_then_one_every_3_s() {
    let mut refresh = FriendsRefresh::default();
    assert!(refresh.start(at(0), &ready()).is_some());
    refresh.round_ended();
    assert_eq!(
        rounds_until(&mut refresh, 10_000, &ready()),
        vec![3_000, 6_000, 9_000]
    );
}

// spec: 02 AR-1
#[test]
fn a_start_goes_out_whatever_the_checks_but_not_during_the_tutorial_or_with_nobody() {
    let mut refresh = FriendsRefresh::default();
    let minimized = Conditions {
        minimized: true,
        credential_turned_down: true,
        ..ready()
    };
    assert!(refresh.start(at(0), &minimized).is_some());
    let tutorial = Conditions {
        tutorial: true,
        ..ready()
    };
    assert_eq!(FriendsRefresh::default().start(at(0), &tutorial), None);
    let nobody = Conditions {
        friends: vec![],
        ..ready()
    };
    assert_eq!(FriendsRefresh::default().start(at(0), &nobody), None);
}

// spec: 02 AR-1, 02 AR-8
#[test]
fn a_new_start_is_not_held_up_by_a_round_of_the_old_one_that_never_ends() {
    let mut refresh = FriendsRefresh::default();
    refresh.start(at(0), &ready());
    assert!(refresh.start(at(500), &ready()).is_some());
    assert_eq!(refresh.next_tick(), Some(at(3_500)));
}

// spec: 02 AR-5, 02 UL-1
#[test]
fn a_round_asks_for_the_user_and_every_friend_in_one_call() {
    let conditions = Conditions {
        friends: vec![id(1), id(2), id(1), id(0)],
        ..ready()
    };
    let round = FriendsRefresh::default().start(at(0), &conditions).unwrap();
    assert_eq!(round.ids, vec![id(0), id(1), id(2)]);
    let no_user = Conditions {
        user: None,
        ..ready()
    };
    assert_eq!(
        FriendsRefresh::default()
            .start(at(0), &no_user)
            .unwrap()
            .ids,
        vec![id(1), id(2)]
    );
}

// spec: 02 AR-4
#[test]
fn a_round_skips_for_the_tutorial_a_minimized_window_a_turned_down_credential_or_a_list_not_in_use()
{
    let skips = [
        Conditions {
            tutorial: true,
            ..ready()
        },
        Conditions {
            minimized: true,
            ..ready()
        },
        Conditions {
            credential_turned_down: true,
            ..ready()
        },
        Conditions {
            list_in_use: false,
            ..ready()
        },
    ];
    for conditions in skips {
        let mut refresh = FriendsRefresh::default();
        refresh.start(at(0), &ready());
        refresh.round_ended();
        assert_eq!(refresh.tick(at(3_000), &conditions), None, "{conditions:?}");
        assert!(refresh.is_running(), "a skip does not stop the refresh");
        assert!(
            refresh.tick(at(6_000), &ready()).is_some(),
            "{conditions:?}"
        );
    }
}

// spec: 02 AR-7, 09 LB-15
#[test]
fn a_lobby_searching_keeps_the_rounds_going_in_a_minimized_window() {
    let mut refresh = FriendsRefresh::default();
    refresh.start(at(0), &ready());
    refresh.round_ended();
    let searching = Conditions {
        minimized: true,
        lobby: true,
        ..ready()
    };
    assert!(refresh.tick(at(3_000), &searching).is_some());
}

// spec: 02 AR-8
#[test]
fn a_slow_round_is_not_overlapped_by_the_next_ones() {
    let mut refresh = FriendsRefresh::default();
    refresh.start(at(0), &ready());
    assert_eq!(refresh.tick(at(3_000), &ready()), None);
    assert_eq!(refresh.tick(at(6_000), &ready()), None);
    refresh.round_ended();
    assert!(refresh.tick(at(9_000), &ready()).is_some());
}

// spec: 02 AR-7
#[test]
fn no_round_goes_out_minimized_and_the_list_catches_up_the_moment_the_window_is_back() {
    let mut refresh = FriendsRefresh::default();
    refresh.start(at(0), &ready());
    refresh.round_ended();
    let minimized = Conditions {
        minimized: true,
        ..ready()
    };
    assert_eq!(
        rounds_until(&mut refresh, 30_000, &minimized),
        Vec::<i64>::new()
    );
    assert!(refresh.restored(&ready()).is_some(), "at once");
    refresh.round_ended();
    assert_eq!(
        refresh.next_tick(),
        Some(at(33_000)),
        "then the beat as before"
    );
}

// spec: 02 AR-7, 02 AR-2, 02 AR-9
#[test]
fn a_restore_while_the_refresh_is_stopped_asks_nothing() {
    let mut refresh = FriendsRefresh::default();
    assert_eq!(refresh.restored(&ready()), None);
    refresh.start(at(0), &ready());
    refresh.stop();
    assert_eq!(refresh.restored(&ready()), None);
    assert_eq!(refresh.next_tick(), None);
    assert_eq!(refresh.tick(at(3_000), &ready()), None);
}

// spec: 02 AR-3
#[test]
fn a_late_tick_keeps_the_beat_and_sends_one_round() {
    let mut refresh = FriendsRefresh::default();
    refresh.start(at(0), &ready());
    refresh.round_ended();
    assert!(refresh.tick(at(7_400), &ready()).is_some());
    assert_eq!(refresh.next_tick(), Some(at(9_000)));
}
