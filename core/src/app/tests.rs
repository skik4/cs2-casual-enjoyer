//! The app against the world as the tests play it: each input with its moment, and the
//! effects it asks for.

#![allow(
    clippy::unnecessary_wraps,
    reason = "Steam answers an account or none, so the builders give what it holds"
)]

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;

use super::*;
use crate::steam::rich_presence::RichPresence;
use crate::steam_log::LineKind;

const KEY: &str = "ABCDEF0123456789ABCDEF0123456789";
const START: i64 = 1_762_500_000_000;
const HOUR: i64 = 60 * 60 * 1000;
const CONNECT: &str = "+gcconnect0A1B2C3D4E5F60718293A4B5";
const SERVER: &str = "90071992547409921";

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn at(ms: i64) -> UnixMs {
    UnixMs(START + ms)
}

/// A token of `user` that expires `left` ms after the start, marked `n`.
fn token(user: u64, left: i64, n: u8) -> String {
    let payload = format!(
        r#"{{"sub":"{}","exp":{},"n":{n}}}"#,
        id(user),
        (START + left) / 1000
    );
    format!(
        "eyAidHlwIjogIkpXVCJ9.{}.c2lnbmF0dXJl",
        URL_SAFE_NO_PAD.encode(payload)
    )
}

fn settings(user: Option<u64>, auth: Option<&str>, friends: &[u64]) -> Settings {
    Settings {
        steam_id: user.map(id),
        auth: auth.map(Secret::new),
        friends_ids: friends.iter().copied().map(id).collect(),
        tutorial_done: true,
        ..Settings::default()
    }
}

/// A player in casual on Dust II, with a free slot or not.
fn in_casual(free: bool) -> Option<SteamAccount> {
    let connect = if free {
        format!(r#""connect" "{CONNECT}" "#)
    } else {
        String::new()
    };
    Some(SteamAccount {
        persona_name: "friend".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(&format!(
            r#"{connect}"game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:score" "[ 3 : 1 ]""#
        )),
        server_id: Some(SERVER.to_owned()),
        avatar: None,
    })
}

fn out_of_cs2() -> Option<SteamAccount> {
    Some(SteamAccount {
        persona_name: "someone".to_owned(),
        ..SteamAccount::default()
    })
}

fn menu_post(user: u64) -> GsiPost {
    GsiPost::read(&json!({
        "provider": { "steamid": id(user).to_string() },
        "player": { "activity": "menu", "steamid": id(user).to_string() },
    }))
    .unwrap()
}

/// CS2's names for the maps the tests play, as `resource/csgo_english.txt` gives them.
fn cs2_names() -> Input {
    Input::CasualMaps(CasualMaps::read(
        None,
        Some(
            r#""lang" { "Tokens" { "SFUI_Map_de_dust2" "Dust II" "SFUI_Map_de_mirage" "Mirage" } }"#,
        ),
    ))
}

struct Test {
    now: UnixMs,
    app: App,
}

impl Test {
    fn new(settings: Settings, log: SteamLog) -> (Self, Vec<Effect>) {
        let mut app = App::new(settings, MapStore::default(), log, at(0));
        let effects = app.start(at(0));
        (Self { now: at(0), app }, effects)
    }

    fn input(&mut self, input: Input) -> Vec<Effect> {
        self.app.handle(self.now, input)
    }

    fn run_until(&mut self, ms: i64) -> Vec<Effect> {
        let mut effects = Vec::new();
        while let Some(next) = self.app.next_wake(self.now).filter(|next| *next <= at(ms)) {
            self.now = self.now.max(next);
            effects.extend(self.app.wake(self.now));
        }
        self.now = self.now.max(at(ms));
        effects
    }

    fn snapshot(&self) -> Snapshot {
        self.app.snapshot(self.now)
    }
}

fn asks(effects: &[Effect]) -> Vec<(PresenceRequest, Vec<SteamId64>)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::AskPresence { request, ids, .. } => Some((request.clone(), ids.clone())),
            _ => None,
        })
        .collect()
}

fn friend_rounds(effects: &[Effect]) -> usize {
    asks(effects)
        .iter()
        .filter(|(request, _)| *request == PresenceRequest::Friends)
        .count()
}

fn saves(effects: &[Effect]) -> Vec<&Settings> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::SaveSettings(settings) => Some(settings),
            _ => None,
        })
        .collect()
}

fn opened(effects: &[Effect]) -> Vec<&str> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Open(url) => Some(url.as_str()),
            _ => None,
        })
        .collect()
}

fn join_asks(effects: &[Effect]) -> Vec<AttemptRef> {
    asks(effects)
        .into_iter()
        .filter_map(|(request, _)| match request {
            PresenceRequest::Join(attempt) => Some(attempt),
            _ => None,
        })
        .collect()
}

/// The one CS2 check asked for.
fn cs2_check(effects: &[Effect]) -> (u64, Vec<SteamId64>) {
    match asks(effects).as_slice() {
        [(PresenceRequest::Cs2Check(number), ids)] => (*number, ids.clone()),
        other => panic!("a CS2 check, not {other:?}"),
    }
}

fn notification_keys(test: &Test) -> Vec<&'static str> {
    test.snapshot()
        .notification
        .map(|notification| notification.keys)
        .unwrap_or_default()
}

/// A log that has shown CS2 running since before the start.
fn log_open() -> SteamLog {
    SteamLog::read_back([LogLine {
        at: crate::steam_log::second_of(at(-60_000)),
        kind: LineKind::Cs2Started { pid: 7 },
    }])
}

/// A log that has shown CS2 closed.
fn log_closed() -> SteamLog {
    SteamLog::read_back([
        LogLine {
            at: crate::steam_log::second_of(at(-60_000)),
            kind: LineKind::Cs2Started { pid: 7 },
        },
        LogLine {
            at: crate::steam_log::second_of(at(-30_000)),
            kind: LineKind::Cs2Ended { pid: 7 },
        },
        LogLine {
            at: crate::steam_log::second_of(at(-30_000)),
            kind: LineKind::NoCs2Left,
        },
    ])
}

// spec: 02 ST-2, 02 AR-1, 02 AR-5
#[test]
fn a_working_saved_account_starts_the_refresh_at_once_with_the_user_first() {
    let (_, effects) = Test::new(settings(Some(1), Some(KEY), &[2, 3]), SteamLog::unusable());
    assert_eq!(
        asks(&effects),
        vec![(PresenceRequest::Friends, vec![id(1), id(2), id(3)])]
    );
}

// spec: 02 ST-3, 02 SV-2, 02 EX-4
#[test]
fn the_daily_flow_a_fresh_token_pasted_is_saved_and_the_list_comes_back_by_itself() {
    let (mut test, effects) = Test::new(
        settings(Some(1), Some(&token(1, -HOUR, 1)), &[2]),
        SteamLog::unusable(),
    );
    assert_eq!(friend_rounds(&effects), 0, "an expired token polls nothing");
    assert_eq!(test.snapshot().account.panel, "setup");
    let pasted = format!(
        r#"{{"success":1,"data":{{"webapi_token":"{}"}}}}"#,
        token(1, 20 * HOUR, 2)
    );
    let effects = test.input(Input::TokenInput(pasted));
    assert_eq!(
        saves(&effects)[0].auth.as_ref().map(Secret::expose),
        Some(token(1, 20 * HOUR, 2).as_str())
    );
    assert_eq!(friend_rounds(&effects), 1, "no click on Load");
    assert_eq!(test.snapshot().account.panel, "working");
}

// spec: 02 ST-2, 07 S11
#[test]
fn a_key_pasted_for_friends_kept_without_settings_starts_the_refresh_with_no_restart() {
    let (mut test, effects) = Test::new(settings(Some(1), None, &[2, 3]), SteamLog::unusable());
    assert_eq!(friend_rounds(&effects), 0, "no credential polls nothing");
    let effects = test.input(Input::TokenInput(KEY.to_owned()));
    assert_eq!(
        asks(&effects),
        vec![(PresenceRequest::Friends, vec![id(1), id(2), id(3)])],
        "the user first, for the profile, then the friends kept"
    );
    let other_key = "0123456789ABCDEF0123456789ABCDEF";
    let effects = test.input(Input::TokenInput(other_key.to_owned()));
    assert!(
        asks(&effects).is_empty(),
        "once per run: another key starts nothing new"
    );
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::new(),
    });
    assert!(
        friend_rounds(&test.run_until(10_000)) > 0,
        "the beat goes on"
    );
}

// spec: 02 ST-2, 02 AR-1, 07 T2, 07 S11
#[test]
fn the_tutorials_end_with_no_key_holds_nothing_up_and_the_key_pasted_later_starts_the_refresh() {
    let mut lost = settings(Some(1), None, &[2, 3]);
    lost.tutorial_done = false;
    let (mut test, _) = Test::new(lost, SteamLog::unusable());
    test.input(Input::Tutorial(true));
    let effects = test.input(Input::Tutorial(false));
    assert_eq!(friend_rounds(&effects), 0, "no key, no round");
    assert_eq!(friend_rounds(&test.run_until(10_000)), 0);
    let effects = test.input(Input::TokenInput(KEY.to_owned()));
    assert_eq!(
        asks(&effects),
        vec![(PresenceRequest::Friends, vec![id(1), id(2), id(3)])]
    );
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::new(),
    });
    assert!(
        friend_rounds(&test.run_until(20_000)) > 0,
        "the beat goes on"
    );
}

// spec: 02 AR-3, 02 AR-7, 02 AR-8
#[test]
fn rounds_come_every_3_s_but_not_while_minimized_and_one_at_once_on_restore() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), SteamLog::unusable());
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::new(),
    });
    assert_eq!(friend_rounds(&test.run_until(3_000)), 1);
    assert_eq!(
        friend_rounds(&test.run_until(6_000)),
        0,
        "the last round is still out"
    );
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::new(),
    });
    test.input(Input::Minimized(true));
    assert_eq!(friend_rounds(&test.run_until(30_000)), 0);
    assert_eq!(friend_rounds(&test.input(Input::Minimized(false))), 1);
}

// spec: 02 FL-1, 02 FL-3, 02 RW-3, 04 §10.4
#[test]
fn friends_in_casual_are_listed_with_their_map_and_score() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3]), SteamLog::unusable());
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([(id(2), in_casual(true)), (id(3), out_of_cs2())]),
    });
    let snapshot = test.snapshot();
    assert_eq!(snapshot.friends.len(), 1, "out of casual");
    let row = &snapshot.friends[0];
    assert_eq!(row.steam_id, id(2).to_string());
    assert!(row.casual && !row.here);
    assert_eq!(
        row.map.as_deref(),
        Some("Dust2"),
        "tidied before CS2's names are read"
    );
    test.input(cs2_names());
    assert_eq!(test.snapshot().friends[0].map.as_deref(), Some("Dust II"));
    assert_eq!(row.score.as_deref(), Some("3 : 1"));
}

// spec: 02 FL-1, 09 LB-10
#[test]
fn friends_in_cs2_outside_casual_are_listed_not_joinable_and_can_join_the_lobby() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3, 4]), log_open());
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([
            (id(2), in_casual(true)),
            (id(3), user_in_menu()),
            (id(4), out_of_cs2()),
        ]),
    });
    let rows = test.snapshot().friends;
    let listed: Vec<(String, bool, Option<String>)> = rows
        .iter()
        .map(|row| (row.steam_id.clone(), row.casual, row.map.clone()))
        .collect();
    assert_eq!(
        listed,
        [
            (id(2).to_string(), true, Some("Dust2".to_owned())),
            (id(3).to_string(), false, None)
        ],
        "out of CS2 stays unlisted"
    );
    // The menu friend goes into the lobby, and stays a member outside casual.
    test.input(Input::Lobby(LobbyInput::Member(id(3))));
    let rows = test.snapshot().friends;
    assert!(
        rows.iter()
            .any(|row| row.steam_id == id(3).to_string() && row.in_lobby && !row.casual)
    );
}

// spec: 03 §2, 03 §16
#[test]
fn a_join_without_a_usable_credential_says_what_is_missing_and_offers_no_launch() {
    let (mut test, _) = Test::new(settings(None, None, &[]), log_closed());
    let effects = test.input(Input::Join(JoinRequest::Friend(id(2))));
    assert_eq!(asks(&effects).len(), 0);
    assert_eq!(test.snapshot().launch, None);
    assert_eq!(notification_keys(&test), vec!["joinBlocked.credential"]);
    let (mut test, _) = Test::new(
        settings(Some(1), Some(&token(1, -1, 1)), &[2]),
        log_closed(),
    );
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    assert_eq!(notification_keys(&test), vec!["notice.tokenExpired"]);
}

// spec: 03 §3, 05 §10.2
#[test]
fn with_cs2_closed_the_launch_is_offered_and_the_join_starts_at_its_menu() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    let effects = test.input(Input::Join(JoinRequest::Friend(id(2))));
    assert_eq!(join_asks(&effects).len(), 0);
    let launch = test.snapshot().launch.unwrap();
    assert_eq!((launch.phase, launch.for_join), (LaunchPhase::Offer, true));
    let effects = test.input(Input::Launch(LaunchButton::Launch));
    assert_eq!(opened(&effects), vec!["steam://run/730/"]);
    assert_eq!(
        test.input(Input::Launch(LaunchButton::Launch))
            .iter()
            .filter(|effect| matches!(effect, Effect::Open(_)))
            .count(),
        0,
        "pressed twice, one launch"
    );
    test.now = at(5_000);
    let effects = test.input(Input::Gsi {
        post: menu_post(1),
        lines: vec![LogLine {
            at: crate::steam_log::second_of(at(4_000)),
            kind: LineKind::Cs2Started { pid: 8 },
        }],
    });
    assert_eq!(join_asks(&effects).len(), 1, "the menu starts the join");
    assert_eq!(test.snapshot().launch, None);
}

// spec: 03 §3
#[test]
fn closing_the_offer_starts_nothing_and_a_launch_that_never_reaches_the_menu_fails() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    test.input(Input::Launch(LaunchButton::Close));
    assert_eq!(test.snapshot().launch, None);
    test.input(Input::OfferLaunch);
    test.input(Input::Launch(LaunchButton::Launch));
    let effects = test.run_until(crate::launch::LAUNCH_TIMEOUT_MS);
    assert_eq!(join_asks(&effects).len(), 0);
    assert_eq!(
        test.snapshot().launch.map(|launch| launch.phase),
        Some(LaunchPhase::Failed)
    );
}

// spec: 03 §3, 05 §10.1
#[test]
fn with_cs2_open_by_the_log_the_join_starts_at_once() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    let effects = test.input(Input::Join(JoinRequest::Friend(id(2))));
    assert_eq!(join_asks(&effects).len(), 1);
    assert_eq!(test.snapshot().joins[0].id, id(2).to_string());
}

// spec: 03 §3, 05 §10.1
#[test]
fn without_the_log_steam_is_asked_and_cannot_tell_starts_the_join() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), SteamLog::unusable());
    let effects = test.input(Input::Join(JoinRequest::Friend(id(2))));
    let (number, ids) = cs2_check(&effects);
    assert_eq!(ids, vec![id(1)]);
    let effects = test.input(Input::Presence {
        request: PresenceRequest::Cs2Check(number),
        answer: BTreeMap::new(),
    });
    assert_eq!(join_asks(&effects).len(), 1, "no answer is never a no");
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), SteamLog::unusable());
    let effects = test.input(Input::Join(JoinRequest::Friend(id(2))));
    let (number, _) = cs2_check(&effects);
    test.input(Input::Presence {
        request: PresenceRequest::Cs2Check(number),
        answer: BTreeMap::from([(id(1), out_of_cs2())]),
    });
    assert_eq!(
        test.snapshot().launch.map(|launch| launch.phase),
        Some(LaunchPhase::Offer)
    );
}

// spec: 03 §9
#[test]
fn a_key_steam_turns_down_ends_its_joins_and_says_so() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    test.input(Input::CredentialState {
        secret: Secret::new(KEY),
        turned_down: true,
    });
    assert_eq!(test.snapshot().joins.len(), 0);
    assert_eq!(notification_keys(&test), vec!["joinStopped.keyRejected"]);
    assert_eq!(test.snapshot().account.state, "turnedDown");
}

// spec: 03 §9, 02 NT-2
#[test]
fn a_token_steam_turns_down_ends_its_joins_with_the_designs_notice() {
    let saved = token(1, 10 * HOUR, 1);
    let (mut test, _) = Test::new(settings(Some(1), Some(&saved), &[2]), log_open());
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    test.input(Input::CredentialState {
        secret: Secret::new(saved),
        turned_down: true,
    });
    assert_eq!(test.snapshot().joins.len(), 0);
    assert_eq!(notification_keys(&test), vec!["notice.tokenRejected"]);
}

// spec: 02 LD-7, 02 NT-2
#[test]
fn a_failed_load_names_its_notice() {
    let cases = [
        (SteamError::Network, "notice.noConnection"),
        (SteamError::RateLimited, "notice.rateLimited"),
        (SteamError::TokenRejected, "errors.tokenRejected"),
        (SteamError::Unavailable, "errors.steamUnavailable"),
        (SteamError::Other { status: 418 }, "errors.steamError"),
    ];
    for (error, key) in cases {
        let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
        test.input(Input::TokenInput(KEY.to_owned()));
        test.input(Input::SteamIdInput(id(1).to_string()));
        let effects = test.input(Input::Load);
        let Some(Effect::ReadOwnFriends { load, .. }) = effects
            .iter()
            .find(|effect| matches!(effect, Effect::ReadOwnFriends { .. }))
            .cloned()
        else {
            panic!("a load");
        };
        test.input(Input::OwnFriends {
            load,
            result: Err(error),
        });
        assert_eq!(notification_keys(&test), vec![key], "{key}");
        assert_eq!(
            test.snapshot().notification.map(|shown| shown.kind),
            Some(NotificationKind::Error),
            "{key}"
        );
    }
}

// spec: 07 T2, 02 AR-9
#[test]
fn the_tutorial_stops_the_refresh_and_is_remembered_once_it_ends() {
    let mut saved = settings(Some(1), Some(KEY), &[2]);
    saved.tutorial_done = false;
    let (mut test, _) = Test::new(saved, SteamLog::unusable());
    assert!(!test.snapshot().tutorial_done);
    test.input(Input::Tutorial(true));
    assert_eq!(friend_rounds(&test.run_until(10_000)), 0);
    let effects = test.input(Input::Tutorial(false));
    assert!(saves(&effects)[0].tutorial_done);
    assert_eq!(
        friend_rounds(&effects),
        1,
        "the refresh starts again at once"
    );
    assert!(test.snapshot().tutorial_done);
}

// spec: 02 LD-6, 02 AP-2, 02 LD-7, 02 NT-6, 02 SV-5
#[test]
fn a_load_saves_the_account_and_its_list_and_a_closed_list_warns_about_privacy() {
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamIdInput(id(1).to_string()));
    let effects = test.input(Input::Load);
    let Some(Effect::ReadOwnFriends { load, credentials }) = effects
        .iter()
        .find(|effect| matches!(effect, Effect::ReadOwnFriends { .. }))
        .cloned()
    else {
        panic!("a load");
    };
    assert_eq!(credentials.user, id(1));
    assert!(test.snapshot().account.loading);
    let effects = test.input(Input::OwnFriends {
        load,
        result: Err(SteamError::PrivateFriendsList),
    });
    // Steam knows the key: it is saved, with no list for an account never loaded (SV-5).
    let saved = saves(&effects)[0];
    assert_eq!(saved.steam_id, Some(id(1)));
    assert_eq!(saved.auth, Some(Secret::new(KEY)));
    assert_eq!(saved.friends_ids, Vec::<SteamId64>::new());
    let notification = test.snapshot().notification.unwrap();
    assert_eq!(notification.kind, NotificationKind::Privacy);
    assert_eq!(notification.keys, vec!["notice.privacy"]);
    assert_eq!(notification.params.get("steamId"), Some(&id(1).to_string()));
    let effects = test.input(Input::Load);
    let Some(Effect::ReadOwnFriends { load, .. }) = effects
        .iter()
        .find(|effect| matches!(effect, Effect::ReadOwnFriends { .. }))
        .cloned()
    else {
        panic!("a load");
    };
    let effects = test.input(Input::OwnFriends {
        load,
        result: Ok(vec![id(2), id(3)]),
    });
    let saved = saves(&effects)[0];
    assert_eq!(saved.steam_id, Some(id(1)));
    assert_eq!(saved.friends_ids, vec![id(2), id(3)]);
    assert_eq!(friend_rounds(&effects), 1);
    assert_eq!(test.snapshot().account.panel, "working");
    assert_eq!(test.snapshot().notification, None);
}

// spec: 02 SV-5
#[test]
fn a_key_that_meets_a_private_list_is_kept_with_the_saved_friends() {
    let token = token(1, 10 * HOUR, 1);
    let (mut test, _) = Test::new(
        settings(Some(1), Some(&token), &[2, 3]),
        SteamLog::unusable(),
    );
    test.input(Input::TokenInput(KEY.to_owned()));
    let effects = test.input(Input::Load);
    let Some(Effect::ReadOwnFriends { load, credentials }) = effects
        .iter()
        .find(|effect| matches!(effect, Effect::ReadOwnFriends { .. }))
        .cloned()
    else {
        panic!("a load");
    };
    assert_eq!(credentials.user, id(1));
    let effects = test.input(Input::OwnFriends {
        load,
        result: Err(SteamError::PrivateFriendsList),
    });
    let saved = saves(&effects)[0];
    assert_eq!(
        saved.auth,
        Some(Secret::new(KEY)),
        "the key replaces the token"
    );
    assert_eq!(
        saved.friends_ids,
        vec![id(2), id(3)],
        "the list stays as it was"
    );
    assert_eq!(
        friend_rounds(&effects),
        1,
        "the refresh goes on with the key"
    );
    assert_eq!(
        test.snapshot().notification.map(|n| n.kind),
        Some(NotificationKind::Privacy)
    );
}

// spec: 02 SV-6
#[test]
fn a_key_steam_answers_for_the_saved_account_is_saved_at_once_with_no_load() {
    let old = token(1, -HOUR, 1);
    let (mut test, _) = Test::new(settings(Some(1), Some(&old), &[2, 3]), SteamLog::unusable());
    let effects = test.input(Input::TokenInput(KEY.to_owned()));
    assert!(saves(&effects).is_empty(), "not before Steam answers it");
    let effects = test.input(Input::CredentialAnswered(Secret::new(KEY)));
    let saved = saves(&effects);
    assert_eq!(saved.len(), 1);
    assert_eq!(
        saved[0].auth,
        Some(Secret::new(KEY)),
        "the key replaces the token"
    );
    assert_eq!(saved[0].steam_id, Some(id(1)));
    assert_eq!(saved[0].friends_ids, vec![id(2), id(3)], "the list stays");
    let effects = test.input(Input::CredentialAnswered(Secret::new(KEY)));
    assert!(saves(&effects).is_empty(), "saved once");
}

// spec: 02 SV-6, 02 SV-3, 02 SV-4
#[test]
fn a_key_steam_answers_for_another_account_or_out_of_the_field_is_not_saved() {
    let old = token(1, -HOUR, 1);
    let (mut test, _) = Test::new(settings(Some(1), Some(&old), &[2]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamIdInput(id(7).to_string()));
    let effects = test.input(Input::CredentialAnswered(Secret::new(KEY)));
    assert!(
        saves(&effects).is_empty(),
        "another account waits for its load"
    );
    let effects = test.input(Input::SteamIdInput(String::new()));
    assert_eq!(
        saves(&effects).first().map(|saved| saved.auth.clone()),
        Some(Some(Secret::new(KEY))),
        "back on the saved account, the key Steam answered is saved"
    );

    let (mut test, _) = Test::new(settings(Some(1), Some(&old), &[2]), SteamLog::unusable());
    let effects = test.input(Input::CredentialAnswered(Secret::new(KEY)));
    assert!(saves(&effects).is_empty(), "a key not in the field");
    let effects = test.input(Input::TokenInput(KEY.to_owned()));
    assert_eq!(
        saves(&effects).len(),
        1,
        "a key pasted after Steam answered it is saved as it comes"
    );
}

// spec: 02 SV-6, 02 SV-3, 06 §8
#[test]
fn neither_a_token_nor_a_key_turned_down_nor_a_key_with_no_saved_account_is_saved_by_an_answer() {
    let old = token(1, -HOUR, 1);
    let (mut test, _) = Test::new(settings(Some(1), Some(&old), &[2]), SteamLog::unusable());
    let other = token(7, 10 * HOUR, 2);
    test.input(Input::TokenInput(other.clone()));
    let effects = test.input(Input::CredentialAnswered(Secret::new(other)));
    assert!(saves(&effects).is_empty(), "a token waits for its load");

    let (mut test, _) = Test::new(settings(Some(1), Some(&old), &[2]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamIdInput(id(7).to_string()));
    test.input(Input::CredentialAnswered(Secret::new(KEY)));
    test.input(Input::CredentialState {
        secret: Secret::new(KEY),
        turned_down: true,
    });
    let effects = test.input(Input::SteamIdInput(String::new()));
    assert!(saves(&effects).is_empty(), "a key turned down since");

    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamIdInput(id(1).to_string()));
    let effects = test.input(Input::CredentialAnswered(Secret::new(KEY)));
    assert!(
        saves(&effects).is_empty(),
        "no saved account: the load saves it"
    );
}

// spec: 02 §2, 07 §8
#[test]
fn the_snapshot_never_carries_the_token_or_the_key() {
    let mut saved = settings(Some(1), Some(&token(1, 10 * HOUR, 1)), &[2]);
    saved.fof_api_key = Some(Secret::new(KEY));
    let (mut test, _) = Test::new(saved, SteamLog::unusable());
    test.input(Input::TokenInput(token(1, 20 * HOUR, 2)));
    let json = serde_json::to_string(&test.snapshot()).unwrap();
    for secret in [
        token(1, 10 * HOUR, 1),
        token(1, 20 * HOUR, 2),
        KEY.to_owned(),
    ] {
        assert!(!json.contains(&secret));
    }
    assert!(json.contains(r#""kind":"token""#), "{json}");
}

// spec: 04 §6.1
#[test]
fn an_open_maps_tab_polls_while_the_window_is_in_sight() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    let maps = |effects: &[Effect]| {
        asks(effects)
            .iter()
            .filter(|(request, _)| matches!(request, PresenceRequest::Maps(_)))
            .count()
    };
    assert_eq!(maps(&test.input(Input::SetView(View::Maps))), 1);
    test.input(Input::Minimized(true));
    assert_eq!(maps(&test.run_until(120_000)), 0, "minimized");
    test.input(Input::Minimized(false));
    test.input(Input::Focused(false));
    assert_eq!(
        maps(&test.run_until(240_000)),
        0,
        "left for another program with CS2 closed"
    );
}

// spec: 07 L4, 04 §6.1, 02 AP-1
#[test]
fn the_account_tab_asks_steam_for_nothing_of_its_own() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    let maps = |effects: &[Effect]| {
        asks(effects)
            .iter()
            .filter(|(request, _)| matches!(request, PresenceRequest::Maps(_)))
            .count()
    };
    assert_eq!(maps(&test.input(Input::SetView(View::Maps))), 1);
    test.input(Input::SetView(View::Account));
    assert_eq!(maps(&test.run_until(120_000)), 0, "the Servers tab left");
    assert_eq!(test.snapshot().account.panel, "working");
    test.input(Input::EditAccount(true));
    assert_eq!(test.snapshot().account.panel, "editing");
    test.input(Input::EditAccount(false));
    assert_eq!(test.snapshot().account.panel, "working");
}

// spec: 02 NT-2, 02 EX-2, 02 EX-3
#[test]
fn a_tokens_last_hour_is_told_once_as_it_begins_and_its_expiry_takes_its_place() {
    let (mut test, _) = Test::new(
        settings(Some(1), Some(&token(1, 2 * HOUR, 1)), &[2]),
        SteamLog::unusable(),
    );
    assert_eq!(test.snapshot().account.state, "ok");
    test.run_until(HOUR);
    assert_eq!(test.snapshot().account.state, "ok", "an hour left");
    assert_eq!(test.snapshot().notification, None);
    test.run_until(HOUR + 1);
    assert_eq!(
        test.snapshot().account.state,
        "warn",
        "woken as the last hour begins, not a minute later"
    );
    let soon = test.snapshot().notification.unwrap();
    assert_eq!(soon.keys, vec!["notice.tokenSoon"]);
    assert_eq!(
        soon.params.get("expiresAt"),
        Some(&at(2 * HOUR).0.to_string()),
        "the page counts the minutes down from it"
    );
    test.input(Input::DismissNotification);
    test.run_until(2 * HOUR - 1);
    assert_eq!(
        test.snapshot().notification,
        None,
        "closed for this token: not told again"
    );
    test.run_until(2 * HOUR);
    assert_eq!(notification_keys(&test), vec!["notice.tokenExpired"]);
    assert_eq!(test.snapshot().account.state, "expired");
    assert_eq!(test.snapshot().account.panel, "setup");
    test.run_until(3 * HOUR);
    assert_eq!(
        notification_keys(&test),
        vec!["notice.tokenExpired"],
        "once"
    );
}

// spec: 02 NT-2, 02 EX-4
#[test]
fn a_token_met_in_its_last_hour_is_told_at_once_its_expiry_replaces_that_and_a_new_token_ends_both()
{
    let (mut test, _) = Test::new(
        settings(Some(1), Some(&token(1, 30 * 60_000, 1)), &[2]),
        SteamLog::unusable(),
    );
    let soon = test.snapshot().notification.unwrap();
    assert_eq!(soon.keys, vec!["notice.tokenSoon"], "at the start");
    test.run_until(30 * 60_000);
    let expired = test.snapshot().notification.unwrap();
    assert_eq!(expired.keys, vec!["notice.tokenExpired"]);
    assert_ne!(expired.serial, soon.serial, "a new notice in its place");
    test.input(Input::TokenInput(token(1, 20 * HOUR, 2)));
    assert_eq!(test.snapshot().notification, None, "a new token");
    assert_eq!(test.snapshot().account.state, "ok");

    let (mut test, _) = Test::new(
        settings(Some(1), Some(&token(1, 30 * 60_000, 1)), &[2]),
        SteamLog::unusable(),
    );
    test.input(Input::TokenInput(token(1, 20 * HOUR, 2)));
    assert_eq!(
        test.snapshot().notification,
        None,
        "the last hour's goes too"
    );

    let (test, _) = Test::new(
        settings(Some(1), Some(&token(1, -HOUR, 1)), &[2]),
        SteamLog::unusable(),
    );
    assert_eq!(
        test.snapshot().notification,
        None,
        "met expired: the setup says it"
    );
}

// spec: 03 §11
#[test]
fn every_running_join_is_in_the_bar_and_an_id_reads_back() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3]), log_open());
    test.input(cs2_names());
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    test.input(Input::Join(JoinRequest::Map("de_dust2".to_owned())));
    let joins = test.snapshot().joins;
    assert_eq!(
        joins.iter().map(|join| join.kind).collect::<Vec<_>>(),
        vec!["friend", "map"]
    );
    assert_eq!(joins[1].name.as_deref(), Some("Dust II"));
    for join in &joins {
        let id = parse_join_id(&join.id).unwrap();
        test.input(Input::Cancel(id));
    }
    assert_eq!(test.snapshot().joins.len(), 0);
}

// spec: 03 §10, 03 §11
#[test]
fn the_joins_come_in_the_order_they_started_a_start_after_a_cancel_last() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3]), log_open());
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    test.input(Input::Join(JoinRequest::Map("de_dust2".to_owned())));
    test.input(Input::Cancel(JoinId::Friend(id(2))));
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    let server = crate::steam::presence::GameServerId::parse(SERVER).unwrap();
    test.input(Input::Join(JoinRequest::Server {
        server,
        map: "de_dust2".to_owned(),
        label: "Dust II 3 : 1".to_owned(),
    }));
    let joins = test.snapshot().joins;
    let friend = id(2).to_string();
    let server_join = format!("srv-{SERVER}");
    assert_eq!(
        joins
            .iter()
            .map(|join| join.id.as_str())
            .collect::<Vec<_>>(),
        vec!["map-de_dust2", friend.as_str(), server_join.as_str()],
        "the friend's new start comes after the map's"
    );
    assert_eq!(
        joins[2].target.as_deref(),
        Some(SERVER),
        "the block finds the server's row by it"
    );
}

/// A player on an official casual server, with a sign of Prime.
fn on_official(map: &str, server: &str) -> Option<SteamAccount> {
    Some(SteamAccount {
        persona_name: "p".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(&format!(
            r##""connect" "{CONNECT}" "game:state" "game" "game:mode" "casual" "game:map" "{map}" "game:score" "[ 3 : 1 ]" "game:server" "kv" "steam_display" "#display_GameKnownMapScore" "game:xptrail" "1""##
        )),
        server_id: Some(server.to_owned()),
        avatar: None,
    })
}

// spec: 02 RW-10
#[test]
fn a_friend_in_casual_on_a_community_server_is_marked_and_one_on_valves_is_not() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3]), log_open());
    let community = Some(SteamAccount {
        persona_name: "c".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(
            r##""game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:server" "community" "steam_display" "#display_GameKnownMap" "Addon" "3329709053""##,
        ),
        server_id: Some("85568392920039425".to_owned()),
        avatar: None,
    });
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([(id(2), on_official("de_dust2", SERVER)), (id(3), community)]),
    });
    let rows: Vec<(String, bool, bool)> = test
        .snapshot()
        .friends
        .iter()
        .map(|row| (row.steam_id.clone(), row.casual, row.community))
        .collect();
    assert_eq!(
        rows,
        [
            (id(2).to_string(), true, false),
            (id(3).to_string(), true, true)
        ]
    );
}

// spec: 04 §10.2, 04 §10.4, 04 §10.5, 04 §8.3, 05 §2.1
#[test]
fn the_maps_tab_lists_maps_with_their_servers_and_their_facts() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    // A name of CS2's own that tidying could not give, so the rows must read CS2's names.
    test.input(Input::CasualMaps(CasualMaps::read(
        None,
        Some(r#""lang" { "Tokens" { "SFUI_Map_de_mirage" "Mirage 2" } }"#),
    )));
    let effects = test.input(Input::SetView(View::Maps));
    let Some((request, _)) = asks(&effects)
        .into_iter()
        .find(|(request, _)| matches!(request, PresenceRequest::Maps(_)))
    else {
        panic!("a round");
    };
    assert!(test.snapshot().maps.refreshing);
    test.now = at(1_000);
    test.input(Input::Presence {
        request,
        answer: BTreeMap::from([(id(2), on_official("de_mirage", SERVER))]),
    });
    let maps = test.snapshot().maps;
    assert!(!maps.refreshing && maps.has_credential);
    assert_eq!(maps.last_round_at, Some(at(1_000).0));
    let [row] = maps.maps.as_slice() else {
        panic!("one map, not {:?}", maps.maps);
    };
    assert_eq!(
        (row.map.as_str(), row.label.as_str()),
        ("de_mirage", "Mirage 2")
    );
    assert_eq!((row.servers, row.prime_servers), (1, 1));
    let [server] = row.rows.as_slice() else {
        panic!("one server");
    };
    assert_eq!(server.score, Some([3, 1]));
    assert!(!server.over && !server.here);
    assert_eq!(server.prime_players, 1);
    // Without CS2's rotation the lobby's chips are the servers' maps, named alike.
    let chips = test.snapshot().lobby.chips;
    assert_eq!(
        chips
            .iter()
            .map(|chip| (chip.map.as_str(), chip.label.as_str()))
            .collect::<Vec<_>>(),
        [("de_mirage", "Mirage 2")]
    );
}

// spec: 04 §10.5
#[test]
fn a_server_row_names_the_friends_in_casual_on_it() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3, 4]), log_closed());
    let named = |name: &str, account: Option<SteamAccount>| {
        account.map(|account| SteamAccount {
            persona_name: name.to_owned(),
            ..account
        })
    };
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([
            (id(2), named("Kolya", on_official("de_mirage", SERVER))),
            (id(3), named("Misha", on_official("de_mirage", SERVER))),
            (id(4), named("Sasha", out_of_cs2())),
        ]),
    });
    let effects = test.input(Input::SetView(View::Maps));
    let Some((request, _)) = asks(&effects)
        .into_iter()
        .find(|(request, _)| matches!(request, PresenceRequest::Maps(_)))
    else {
        panic!("a round");
    };
    test.input(Input::Presence {
        request,
        answer: BTreeMap::from([
            (id(2), on_official("de_mirage", SERVER)),
            (id(4), on_official("de_mirage", "90071992547409922")),
        ]),
    });
    let maps = test.snapshot().maps;
    let [row] = maps.maps.as_slice() else {
        panic!("one map, not {:?}", maps.maps);
    };
    let friends: Vec<(&str, Vec<&str>)> = row
        .rows
        .iter()
        .map(|server| {
            (
                server.server.as_str(),
                server.friends.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert!(
        friends.contains(&(SERVER, vec!["Kolya", "Misha"])),
        "{friends:?}"
    );
    assert!(
        friends.contains(&("90071992547409922", vec![])),
        "no friend there: {friends:?}"
    );
}

/// A player on an official casual server with no sign of Prime.
fn without_prime(map: &str, server: &str) -> Option<SteamAccount> {
    on_official(map, server).map(|account| SteamAccount {
        rich_presence: RichPresence::parse(&format!(
            r##""connect" "{CONNECT}" "game:state" "game" "game:mode" "casual" "game:map" "{map}" "game:score" "[ 3 : 1 ]" "game:server" "kv" "steam_display" "#display_GameKnownMapScore" "game:xptrail" "0""##
        )),
        ..account
    })
}

/// CS2 in a casual match on `map`, the CTs and the Ts at `score`.
fn scored_post(user: u64, map: &str, score: [u64; 2]) -> GsiPost {
    GsiPost::read(&json!({
        "provider": { "steamid": id(user).to_string() },
        "map": {
            "name": map, "mode": "casual", "phase": "live", "round": 4,
            "team_ct": { "score": score[0] }, "team_t": { "score": score[1] },
        },
        "player": { "activity": "playing", "steamid": id(user).to_string() },
    }))
    .unwrap()
}

/// Answers the map finder's round among `effects`.
fn answer_round(
    test: &mut Test,
    effects: &[Effect],
    answer: BTreeMap<SteamId64, Option<SteamAccount>>,
) {
    let Some((request, _)) = asks(effects)
        .into_iter()
        .find(|(request, _)| matches!(request, PresenceRequest::Maps(_)))
    else {
        panic!("a round");
    };
    test.input(Input::Presence { request, answer });
}

// spec: 04 §7.7, 04 §8.6
#[test]
fn the_last_server_is_the_one_the_user_left_and_excluding_it_skips_it_in_the_search() {
    const OTHER: &str = "90071992547409922";
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    for n in [10, 11, 12, 13] {
        test.app.finder.store.pool.insert(
            id(n),
            crate::map_store::PoolEntry {
                last_seen: at(0),
                map: String::new(),
            },
        );
    }
    test.input(Input::Gsi {
        post: scored_post(1, "de_dust2", [3, 1]),
        lines: Vec::new(),
    });
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([
            (id(1), on_official("de_dust2", SERVER)),
            (id(2), out_of_cs2()),
        ]),
    });
    let effects = test.input(Input::SetView(View::Maps));
    answer_round(
        &mut test,
        &effects,
        BTreeMap::from([
            (id(10), without_prime("de_dust2", SERVER)),
            (id(12), on_official("de_dust2", SERVER)),
            (id(13), without_prime("de_dust2", SERVER)),
            (id(11), on_official("de_dust2", OTHER)),
        ]),
    );
    let place = test.snapshot().maps.place.expect("the current server");
    assert_eq!((place.kind, place.server.as_str()), ("current", SERVER));
    assert_eq!(
        place.score,
        Some([3, 1]),
        "CS2's score, as the lobby's block"
    );
    test.input(Input::Gsi {
        post: menu_post(1),
        lines: Vec::new(),
    });
    let place = test.snapshot().maps.place.expect("the last server");
    assert_eq!((place.kind, place.server.as_str()), ("last", SERVER));
    assert!(!place.excluded && !place.not_prime);
    let server = GameServerId::parse(SERVER).unwrap();
    test.input(Input::ExcludeServer { server, on: true });
    let maps = test.snapshot().maps;
    assert!(maps.place.expect("the last server").excluded);
    let row = maps
        .maps
        .iter()
        .flat_map(|map| &map.rows)
        .find(|row| row.server == SERVER)
        .expect("its row stays");
    assert!(row.excluded);
    assert_eq!(
        test.app
            .finder
            .candidates_for_maps(&["de_dust2".to_owned()], &test.app.location(test.now)),
        vec![id(11)]
    );
    // The players move on; one of them shows a sign of Prime somewhere since.
    let effects = test.run_until(31_000);
    answer_round(
        &mut test,
        &effects,
        BTreeMap::from([
            (id(10), without_prime("de_dust2", OTHER)),
            (id(13), without_prime("de_dust2", OTHER)),
        ]),
    );
    test.app.finder.store.prime.insert(id(13), test.now);
    test.input(Input::NotPrime { server, on: true });
    assert!(
        test.snapshot()
            .maps
            .place
            .expect("the last server")
            .not_prime
    );
    let marked: Vec<SteamId64> = test.app.finder.store.not_prime.keys().copied().collect();
    assert_eq!(
        marked,
        vec![id(10)],
        "the players the last server kept, but not one with a sign of Prime, then or since"
    );
    test.input(Input::ExcludeServer { server, on: false });
    assert!(
        !test
            .snapshot()
            .maps
            .place
            .expect("the last server")
            .excluded
    );
}

// spec: 04 §7.7
#[test]
fn while_steam_still_shows_the_user_on_another_map_the_current_server_waits_for_steam() {
    const OTHER: &str = "90071992547409922";
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    test.input(Input::Gsi {
        post: scored_post(1, "de_dust2", [3, 1]),
        lines: Vec::new(),
    });
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([(id(1), on_official("de_dust2", SERVER))]),
    });
    // CS2 is on Mirage at another server already; Steam still shows Dust II.
    test.input(Input::Gsi {
        post: scored_post(1, "de_mirage", [0, 0]),
        lines: Vec::new(),
    });
    let place = test.snapshot().maps.place.expect("the current server");
    assert_eq!(
        (place.kind, place.server.as_str(), place.score),
        ("current", SERVER, Some([3, 1])),
        "nothing changes until Steam catches up"
    );
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([(id(1), on_official("de_mirage", OTHER))]),
    });
    let place = test.snapshot().maps.place.expect("the current server");
    assert_eq!((place.kind, place.server.as_str()), ("current", OTHER));
    assert_eq!(place.score, Some([0, 0]));
}

/// The user in CS2's menu, as Steam shows them.
fn user_in_menu() -> Option<SteamAccount> {
    Some(SteamAccount {
        persona_name: "me".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(r#""game:state" "lobby""#),
        server_id: None,
        avatar: None,
    })
}

/// The log reads asked for right before a connect, with the processes each is to look at.
fn log_reads(effects: &[Effect]) -> Vec<(AttemptRef, Vec<u32>)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::ReadSteamLog { attempt, pids } => Some((attempt.clone(), pids.clone())),
            _ => None,
        })
        .collect()
}

// spec: 02 JC-4
#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one join on the lobby maps followed from the click to the connect"
)]
fn a_join_on_the_lobby_maps_waits_for_a_map_with_no_time_limit_and_joins_once_the_friend_is_on_one()
{
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    // No lobby map checked: nothing to wait for, nothing starts.
    let effects = test.input(Input::Join(JoinRequest::FriendOnMaps(id(2), Vec::new())));
    assert!(join_asks(&effects).is_empty(), "nothing starts");
    test.input(Input::Lobby(LobbyInput::Map("de_dust2".to_owned())));
    let effects = test.input(Input::Join(JoinRequest::FriendOnMaps(id(2), Vec::new())));
    let start = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Journal(record) if record.event == "attempt-start" => Some(record.clone()),
            _ => None,
        })
        .expect("the attempt starts");
    assert_eq!(start.get("maps"), Some(&serde_json::json!(["de_dust2"])));
    let mut attempt = join_asks(&effects)
        .into_iter()
        .next()
        .expect("it asks Steam");
    // The friend plays Mirage, on one of Valve's servers, with a free slot: no connect, it
    // waits for a map, past the minute a friend out of casual would end the join in.
    let round = crate::planner::FRIENDS_ROUND_MS;
    let mut ms = 0;
    let mut asked = 0;
    while ms < 90_000 {
        let effects = test.input(Input::Presence {
            request: PresenceRequest::Join(attempt.clone()),
            answer: BTreeMap::from([
                (id(1), user_in_menu()),
                (id(2), on_official("de_mirage", SERVER)),
            ]),
        });
        assert!(opened(&effects).is_empty() && log_reads(&effects).is_empty());
        let row = test
            .snapshot()
            .friends
            .into_iter()
            .find(|row| row.steam_id == id(2).to_string())
            .expect("the row stays");
        assert_eq!(row.join, Some(super::friends::JoinStatus::WaitingMap));
        assert!(row.join_on_maps);
        // Once a friends round, not at the join's pace.
        assert!(
            join_asks(&test.run_until(ms + round - 1)).is_empty(),
            "at {ms}"
        );
        ms += round;
        attempt = join_asks(&test.run_until(ms))
            .into_iter()
            .next()
            .expect("it asks again a round later");
        asked += 1;
    }
    assert!(asked >= 20, "{asked}");
    // Mirage checked now: the running join keeps the maps of its click.
    test.input(Input::Lobby(LobbyInput::Map("de_mirage".to_owned())));
    // A community server on Dust II is no lobby map's server; Dust II on Valve's with no
    // slot is, and the join waits for the slot; back on Mirage, it waits for a map again.
    let community = Some(SteamAccount {
        persona_name: "c".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(
            r##""game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:server" "community" "steam_display" "#display_GameKnownMap" "Addon" "3329709053""##,
        ),
        server_id: Some("85568392920039425".to_owned()),
        avatar: None,
    });
    let full_dust = Some(SteamAccount {
        persona_name: "p".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(
            r##""game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:score" "[ 3 : 1 ]" "game:server" "kv" "steam_display" "#display_GameKnownMapScore""##,
        ),
        server_id: Some(SERVER.to_owned()),
        avatar: None,
    });
    for (friend, expected) in [
        (
            on_official("de_mirage", SERVER),
            super::friends::JoinStatus::WaitingMap,
        ),
        (community, super::friends::JoinStatus::WaitingMap),
        (full_dust, super::friends::JoinStatus::Waiting),
        (
            on_official("de_mirage", SERVER),
            super::friends::JoinStatus::WaitingMap,
        ),
    ] {
        let effects = test.input(Input::Presence {
            request: PresenceRequest::Join(attempt.clone()),
            answer: BTreeMap::from([(id(1), user_in_menu()), (id(2), friend)]),
        });
        assert!(log_reads(&effects).is_empty(), "{expected:?}");
        let row = test
            .snapshot()
            .friends
            .into_iter()
            .find(|row| row.steam_id == id(2).to_string())
            .expect("the row stays");
        assert_eq!(row.join, Some(expected));
        ms += round;
        attempt = join_asks(&test.run_until(ms))
            .into_iter()
            .next()
            .expect("it asks again");
    }
    assert_eq!(
        test.snapshot().friends[0].join,
        Some(super::friends::JoinStatus::WaitingMap),
        "no time limit"
    );
    // On Dust II: the usual join, up to the look before the connect.
    let effects = test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([
            (id(1), user_in_menu()),
            (id(2), on_official("de_dust2", SERVER)),
        ]),
    });
    assert_eq!(log_reads(&effects).len(), 1, "the look before the connect");
}

/// A friend's join up to the look before its first connect: the attempt, and the processes
/// the look is to check.
fn join_up_to_the_connect(test: &mut Test) -> (AttemptRef, Vec<u32>) {
    let effects = test.input(Input::Join(JoinRequest::Friend(id(2))));
    let attempt = join_asks(&effects)
        .into_iter()
        .next()
        .expect("the join asks Steam");
    test.now = at(300);
    let effects = test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([(id(1), user_in_menu()), (id(2), in_casual(true))]),
    });
    assert!(opened(&effects).is_empty(), "no connect before the look");
    let reads = log_reads(&effects);
    let [(attempt, pids)] = reads.as_slice() else {
        panic!("one look before the connect, not {reads:?}");
    };
    (attempt.clone(), pids.clone())
}

// spec: 03 §4.6, 03 §4.2
#[test]
fn a_cs2_process_gone_before_steams_log_says_so_gets_no_connect_and_ends_the_join() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    let (attempt, pids) = join_up_to_the_connect(&mut test);
    assert_eq!(pids, [7], "the process Steam's log has running");
    let effects = test.input(Input::LogReadFor {
        attempt,
        lines: Vec::new(),
        gone: vec![7],
    });
    assert!(
        opened(&effects).is_empty(),
        "no connect: it would start CS2 again"
    );
    assert_eq!(test.snapshot().joins.len(), 0);
    let reason = effects.iter().find_map(|effect| match effect {
        Effect::Journal(record) if record.event == "attempt-end" => record.get("reason").cloned(),
        _ => None,
    });
    assert_eq!(reason, Some(json!("cs2-closed")));
}

// spec: 03 §4.6, 03 §4.2
#[test]
fn a_cs2_process_that_still_runs_lets_the_connect_go() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    let (attempt, _) = join_up_to_the_connect(&mut test);
    let effects = test.input(Input::LogReadFor {
        attempt,
        lines: Vec::new(),
        gone: Vec::new(),
    });
    assert_eq!(opened(&effects).len(), 1, "the connect");
}

/// CS2 in a match of `mode` on `map`, from `user`'s account.
fn match_post(user: u64, map: &str, mode: &str) -> GsiPost {
    GsiPost::read(&json!({
        "provider": { "steamid": id(user).to_string() },
        "map": { "name": map, "mode": mode, "phase": "live", "round": 3 },
        "player": { "activity": "playing", "steamid": id(user).to_string() },
    }))
    .unwrap()
}

/// An entry of Steam's coplay file, `seconds` after the start.
fn coplay_entry(player: u64, game_id: u64, seconds: i64) -> Entry {
    Entry {
        player: id(player),
        game_id,
        played_at: UnixMs::from_secs(START / 1000 + seconds),
    }
}

/// The seed checks asked for, with their ids.
fn seed_asks(effects: &[Effect]) -> Vec<(PresenceRequest, Vec<SteamId64>)> {
    asks(effects)
        .into_iter()
        .filter(|(request, _)| matches!(request, PresenceRequest::Maps(MapRequest::Seeds(_))))
        .collect()
}

/// The journal's `coplay` record among `effects`.
fn coplay_record(effects: &[Effect]) -> &Record {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Journal(record) if record.event == "coplay" => Some(record),
            _ => None,
        })
        .expect("a coplay record")
}

// spec: 08 B2, 08 B3, 08 B4
#[test]
fn players_whose_coplay_entries_change_in_a_casual_match_are_asked_about_and_official_ones_pooled()
{
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    test.now = at(1_000);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    let first = vec![coplay_entry(10, 730, 0), coplay_entry(2, 730, 0)];
    let effects = test.input(Input::Coplay(first));
    assert!(
        seed_asks(&effects).is_empty(),
        "the first read is the baseline"
    );
    assert_eq!(coplay_record(&effects).get("seeds"), Some(&json!(0)));
    test.now = at(2_000);
    let effects = test.input(Input::Coplay(vec![
        coplay_entry(10, 730, 75),
        coplay_entry(2, 730, 75),
        coplay_entry(11, 730, 75),
        coplay_entry(12, 570, 75),
    ]));
    let asked = seed_asks(&effects);
    let [(request, ids)] = asked.as_slice() else {
        panic!("one seed check, not {asked:?}");
    };
    assert_eq!(
        *ids,
        [id(10), id(11)],
        "stamped anew or new, but not a friend or another game's"
    );
    let record = coplay_record(&effects);
    assert_eq!(record.get("new"), Some(&json!(4)));
    assert_eq!(record.get("seeds"), Some(&json!(2)));
    test.input(Input::Presence {
        request: request.clone(),
        answer: BTreeMap::from([
            (id(10), on_official("de_dust2", SERVER)),
            (id(11), out_of_cs2()),
        ]),
    });
    assert!(test.app.finder.store.pool.contains_key(&id(10)));
    assert!(!test.app.finder.store.pool.contains_key(&id(11)));
}

// spec: 08 B2
#[test]
fn coplay_changes_in_the_menu_or_in_another_mode_take_nobody() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    test.now = at(1_000);
    test.input(Input::Gsi {
        post: menu_post(1),
        lines: Vec::new(),
    });
    test.input(Input::Coplay(vec![coplay_entry(10, 730, 0)]));
    let effects = test.input(Input::Coplay(vec![
        coplay_entry(10, 730, 75),
        coplay_entry(11, 730, 75),
    ]));
    assert!(seed_asks(&effects).is_empty(), "the menu");
    assert_eq!(coplay_record(&effects).get("new"), Some(&json!(2)));
    assert_eq!(coplay_record(&effects).get("seeds"), Some(&json!(0)));
    test.input(Input::Gsi {
        post: match_post(1, "de_nuke", "competitive"),
        lines: Vec::new(),
    });
    let effects = test.input(Input::Coplay(vec![
        coplay_entry(10, 730, 150),
        coplay_entry(11, 730, 150),
    ]));
    assert!(seed_asks(&effects).is_empty(), "another mode");
}

/// The one footer question asked for.
fn offer_check(effects: &[Effect]) -> u64 {
    match asks(effects).as_slice() {
        [(PresenceRequest::OfferCheck(number), ids)] if *ids == vec![id(1)] => *number,
        other => panic!("one footer question, not {other:?}"),
    }
}

// spec: 05 §10.5, 05 §10.4
#[test]
fn the_footers_launch_says_cs2_runs_already_by_the_log_and_launches_it_at_once_with_it_closed() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    test.input(Input::OfferLaunch);
    assert_eq!(
        test.snapshot().launch.map(|launch| launch.phase),
        Some(LaunchPhase::Running)
    );
    assert_eq!(
        opened(&test.input(Input::Launch(LaunchButton::Launch))).len(),
        0,
        "the hidden Launch does nothing"
    );
    // CS2 closed: the footer's Launch CS2 launches it at once, as the block's Launch does,
    // with no offer to press again (owner, 2026-12-16).
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    assert_eq!(opened(&test.input(Input::OfferLaunch)).len(), 1);
    let launch = test.snapshot().launch.unwrap();
    assert_eq!(
        (launch.phase, launch.for_join),
        (LaunchPhase::Launching, false)
    );
    assert_eq!(
        opened(&test.input(Input::Launch(LaunchButton::Launch))).len(),
        0,
        "a launch under way is not opened again"
    );
}

// spec: 05 §10.5
#[test]
fn without_the_log_the_footer_asks_steam_once_and_says_what_it_answered() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), SteamLog::unusable());
    let number = offer_check(&test.input(Input::OfferLaunch));
    assert!(test.snapshot().launch_offer_busy);
    assert_eq!(
        asks(&test.input(Input::OfferLaunch)).len(),
        0,
        "a second press asks nothing"
    );
    test.input(Input::Presence {
        request: PresenceRequest::OfferCheck(number),
        answer: BTreeMap::from([(id(1), in_casual(false))]),
    });
    assert!(!test.snapshot().launch_offer_busy);
    assert_eq!(
        test.snapshot().launch.map(|launch| launch.phase),
        Some(LaunchPhase::Running)
    );
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), SteamLog::unusable());
    let number = offer_check(&test.input(Input::OfferLaunch));
    let effects = test.input(Input::Presence {
        request: PresenceRequest::OfferCheck(number),
        answer: BTreeMap::new(),
    });
    assert_eq!(opened(&effects).len(), 1, "no answer launches CS2");
    assert_eq!(
        test.snapshot().launch.map(|launch| launch.phase),
        Some(LaunchPhase::Launching)
    );
}

// spec: 05 §10.5
#[test]
fn a_joins_question_while_the_footer_asks_keeps_the_overlay() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), SteamLog::unusable());
    let offer = offer_check(&test.input(Input::OfferLaunch));
    let (check, _) = cs2_check(&test.input(Input::Join(JoinRequest::Friend(id(2)))));
    test.input(Input::Presence {
        request: PresenceRequest::Cs2Check(check),
        answer: BTreeMap::from([(id(1), out_of_cs2())]),
    });
    test.input(Input::Presence {
        request: PresenceRequest::OfferCheck(offer),
        answer: BTreeMap::from([(id(1), in_casual(false))]),
    });
    let launch = test.snapshot().launch.unwrap();
    assert_eq!((launch.phase, launch.for_join), (LaunchPhase::Offer, true));
}

fn update_commands(effects: &[Effect]) -> Vec<UpdateCommand> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Update(command) => Some(*command),
            _ => None,
        })
        .collect()
}

// spec: 07 U10, 07 U7
#[test]
fn an_updates_yes_during_a_join_waits_for_the_join_and_says_so() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    assert_eq!(
        update_commands(&test.app.start_updates(test.now, true)),
        vec![UpdateCommand::Check]
    );
    test.input(Input::UpdateChecked(Ok(Some("1.0.1".to_owned()))));
    assert_eq!(test.snapshot().update.phase, "available");
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    assert_eq!(
        update_commands(&test.input(Input::InstallUpdate)),
        vec![UpdateCommand::Download]
    );
    assert_eq!(
        update_commands(&test.input(Input::UpdateDownloaded)),
        vec![],
        "no restart mid-join"
    );
    assert_eq!(test.snapshot().update.phase, "waiting");
    assert_eq!(
        update_commands(&test.input(Input::Cancel(JoinId::Friend(id(2))))),
        vec![UpdateCommand::Install { restart: true }],
        "the join over, the update goes in"
    );
    assert_eq!(test.snapshot().update.phase, "installing");
}

// spec: 07 U1, 07 U16
#[test]
fn a_development_run_looks_for_no_update_and_the_users_check_is_answered() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    assert_eq!(
        update_commands(&test.app.start_updates(test.now, false)),
        vec![]
    );
    assert_eq!(test.snapshot().update.phase, "off");
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    test.app.start_updates(test.now, true);
    test.input(Input::UpdateChecked(Ok(None)));
    assert_eq!(
        test.snapshot().update.answer,
        None,
        "an automatic check says nothing"
    );
    assert_eq!(
        update_commands(&test.input(Input::CheckForUpdate)),
        vec![UpdateCommand::Check]
    );
    assert_eq!(test.snapshot().update.phase, "checking");
    test.input(Input::UpdateChecked(Err(())));
    assert_eq!(
        test.snapshot().update.answer.map(|answer| answer.value),
        Some("failed".to_owned())
    );
}

// --- The lobby (09) ---

/// A lobby on Dust II, set up by the page's inputs, the friends answered once.
fn lobby_test(log: SteamLog, members: &[u64], answer: &[(u64, Option<SteamAccount>)]) -> Test {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2, 3]), log);
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: answer
            .iter()
            .map(|(n, account)| (id(*n), account.clone()))
            .collect(),
    });
    test.input(Input::Lobby(LobbyInput::Map("de_dust2".to_owned())));
    for member in members {
        test.input(Input::Lobby(LobbyInput::Member(id(*member))));
    }
    test
}

fn lobby_stop_reason(effects: &[Effect]) -> Option<serde_json::Value> {
    effects.iter().find_map(|effect| match effect {
        Effect::Journal(record) if record.event == "lobby-stop" => record.get("reason").cloned(),
        _ => None,
    })
}

fn running_lobby_attempts(test: &Test) -> Vec<JoinId> {
    [JoinId::LobbyServer, JoinId::LobbyMaps]
        .into_iter()
        .filter(|join| test.app.joins.is_running(join))
        .collect()
}

// spec: 09 LB-1, 09 LB-4, 09 LB-12, 09 LB-15
#[test]
fn start_search_runs_the_lobby_maps_attempt_out_of_the_join_list_and_polls_the_finder() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    let lobby = test.snapshot().lobby;
    assert!(lobby.can_start && !lobby.running);
    assert_eq!(lobby.state, LobbyState::SetUp);
    assert_eq!(
        saves(&test.input(Input::Lobby(LobbyInput::WaitElsewhere(false))))
            .last()
            .map(|settings| (
                settings.lobby_maps.clone(),
                settings.lobby_wait_elsewhere_off
            )),
        Some((vec!["de_dust2".to_owned()], true)),
        "the maps and the check box are kept"
    );
    let effects = test.input(Input::Join(JoinRequest::Lobby));
    assert_eq!(
        join_asks(&effects).len(),
        1,
        "the lobby's attempt asks Steam"
    );
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
    let snapshot = test.snapshot();
    assert!(snapshot.lobby.running);
    assert_eq!(snapshot.lobby.state, LobbyState::WaitingNoServer);
    assert!(
        snapshot.joins.is_empty(),
        "the lobby's attempts are no rows"
    );
    assert!(snapshot.maps.refreshing, "the finder polls for the search");
}

// spec: 09 LB-1
#[test]
fn a_lobby_without_a_map_in_casual_cannot_start() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_open());
    assert!(!test.snapshot().lobby.can_start);
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(
        !test.snapshot().lobby.running,
        "Start search with no map does nothing"
    );
    assert!(
        running_lobby_attempts(&test).is_empty(),
        "with no map the search wants nothing"
    );

    // The last map taken out during a search stops it.
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(test.snapshot().lobby.running);
    let effects = test.input(Input::Lobby(LobbyInput::Map("de_dust2".to_owned())));
    assert_eq!(lobby_stop_reason(&effects), Some(json!("no-map")));
    assert_eq!(running_lobby_attempts(&test), Vec::<JoinId>::new());
}

// spec: 09 LB-16, 09 LB-1, 09 LB-14
#[test]
fn uncheck_all_takes_out_every_lobby_map_once_and_stops_a_running_search() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    // A map that left casual goes too (LB-14).
    test.input(Input::Lobby(LobbyInput::Map("de_thera".to_owned())));
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(test.snapshot().lobby.running);
    let effects = test.input(Input::Lobby(LobbyInput::ClearMaps));
    assert_eq!(lobby_stop_reason(&effects), Some(json!("no-map")));
    assert!(
        test.snapshot()
            .lobby
            .chips
            .iter()
            .all(|chip| !chip.on && !chip.gone)
    );
    assert!(
        effects.iter().any(
            |effect| matches!(effect, Effect::SaveSettings(saved) if saved.lobby_maps.is_empty())
        ),
        "the empty list is saved"
    );
    // A second click before the page has the new snapshot checks nothing again.
    let effects = test.input(Input::Lobby(LobbyInput::ClearMaps));
    assert!(test.snapshot().lobby.chips.iter().all(|chip| !chip.on));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::SaveSettings(_))),
        "nothing to save"
    );
}

// spec: 09 LB-16
#[test]
fn check_all_puts_in_every_casual_map_once_and_leaves_the_gone_ones_as_they_are() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    test.input(Input::CasualMaps(CasualMaps::read(
        Some(
            r#""GameModes.txt" { "templates#include" { "t" { "mg_a" "1" } }
            "gameTypes" { "classic" { "gameModes" { "casual" { "mapgroupsMP" { "template#include" "t" } } } } }
            "mapgroups" { "mg_a" { "maps" { "de_mirage" "" "de_inferno" "" } } } }"#,
        ),
        None,
    )));
    test.input(Input::Lobby(LobbyInput::ClearMaps));
    // A map that left casual: it stays as it is.
    test.input(Input::Lobby(LobbyInput::Map("de_thera".to_owned())));
    let effects = test.input(Input::Lobby(LobbyInput::CheckAllMaps));
    let chips: Vec<(String, bool, bool)> = test
        .snapshot()
        .lobby
        .chips
        .iter()
        .map(|chip| (chip.map.clone(), chip.on, chip.gone))
        .collect();
    assert_eq!(
        chips,
        [
            ("de_mirage".to_owned(), true, false),
            ("de_inferno".to_owned(), true, false),
            ("de_thera".to_owned(), false, true),
        ]
    );
    let saved: Vec<Vec<String>> = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::SaveSettings(saved) => Some(saved.lobby_maps.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(saved.len(), 1, "saved once");
    assert!(
        saved[0].contains(&"de_thera".to_owned()),
        "a gone map stays"
    );
    // A second click before the next snapshot checks nothing again.
    let effects = test.input(Input::Lobby(LobbyInput::CheckAllMaps));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::SaveSettings(_))),
        "nothing to save"
    );
}

// spec: 09 LB-13
#[test]
fn a_reset_of_the_joins_stops_the_search() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    test.input(Input::Join(JoinRequest::Lobby));
    let mut out = Vec::new();
    let commands = test.app.joins.reset_all(test.now, &mut test.app.log);
    test.app.join_commands(commands, &mut out);
    let effects = test.input(Input::Focused(true));
    assert_eq!(lobby_stop_reason(&effects), Some(json!("reset")));
    assert!(!test.snapshot().lobby.running);
    assert_eq!(running_lobby_attempts(&test), Vec::<JoinId>::new());
}

// spec: 09 LB-9
#[test]
fn a_plain_join_and_the_search_exclude_each_other() {
    let mut test = lobby_test(log_open(), &[2], &[(1, user_in_menu()), (2, out_of_cs2())]);
    test.input(Input::Join(JoinRequest::Lobby));
    let lobby_attempts = running_lobby_attempts(&test);
    assert_ne!(lobby_attempts, Vec::<JoinId>::new());
    // While the search runs, a plain Join does nothing and stops nothing.
    let effects = test.input(Input::Join(JoinRequest::Friend(id(3))));
    assert_eq!(lobby_stop_reason(&effects), None);
    assert!(!test.app.joins.is_running(&JoinId::Friend(id(3))));
    assert_eq!(running_lobby_attempts(&test), lobby_attempts);
    assert!(test.snapshot().lobby.running);

    // While a plain join runs, Start search is off and does nothing.
    test.input(Input::Lobby(LobbyInput::Stop));
    assert!(test.snapshot().lobby.can_start);
    test.input(Input::Join(JoinRequest::Friend(id(3))));
    assert!(test.app.joins.is_running(&JoinId::Friend(id(3))));
    let lobby = test.snapshot().lobby;
    assert!(!lobby.can_start, "Start search is off beside a plain join");
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(!test.snapshot().lobby.running);
    assert_eq!(running_lobby_attempts(&test), Vec::<JoinId>::new());
    assert_eq!(lobby.members, ["someone"], "the settings stay");

    // Once the plain join ends, the search may start.
    test.input(Input::Cancel(JoinId::Friend(id(3))));
    assert!(test.snapshot().lobby.can_start);
}

// spec: 09 LB-5, 09 LB-6, 09 LB-3
#[test]
fn a_full_lobby_server_is_waited_for_and_the_check_box_adds_any_lobby_map() {
    let mut test = lobby_test(
        log_open(),
        &[2],
        &[(1, user_in_menu()), (2, on_official("de_dust2", SERVER))],
    );
    // Steam shows member 2's connect: SERVER has a free slot.
    test.input(Input::Join(JoinRequest::Lobby));
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyServer]);

    // Full: no connect. With the check box on, any Dust II server meanwhile.
    let mut full = on_official("de_dust2", SERVER).unwrap();
    full.rich_presence = RichPresence::parse(
        r##""game:state" "game" "game:mode" "casual" "game:map" "de_dust2" "game:score" "[ 3 : 1 ]" "game:server" "kv" "steam_display" "#display_GameKnownMapScore""##,
    );
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([(id(1), user_in_menu()), (id(2), Some(full))]),
    });
    assert_eq!(
        running_lobby_attempts(&test),
        [JoinId::LobbyServer, JoinId::LobbyMaps]
    );
    assert!(matches!(
        test.snapshot().lobby.state,
        LobbyState::WaitingFull {
            at: WaitsAt::Menu,
            ..
        }
    ));
    test.input(Input::Lobby(LobbyInput::WaitElsewhere(false)));
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyServer]);
}

// spec: 09 LB-3, 09 LB-16, 09 LB-11
#[test]
fn on_the_lobby_server_with_every_member_the_search_rests_and_the_rows_say_so() {
    let mut test = lobby_test(
        log_open(),
        &[2],
        &[
            (1, on_official("de_dust2", SERVER)),
            (2, on_official("de_dust2", SERVER)),
        ],
    );
    test.input(Input::Join(JoinRequest::Lobby));
    assert_eq!(running_lobby_attempts(&test), Vec::<JoinId>::new());
    let snapshot = test.snapshot();
    assert!(matches!(snapshot.lobby.state, LobbyState::Together { .. }));
    let row = &snapshot.friends[0];
    assert!(row.in_lobby && row.lobby_server);

    // Alone: no members, the user on a lobby map.
    test.input(Input::Lobby(LobbyInput::Member(id(2))));
    assert!(matches!(
        test.snapshot().lobby.state,
        LobbyState::Alone { .. }
    ));
}

// spec: 09 LB-10
#[test]
fn a_member_out_of_casual_stays_listed_and_other_friends_out_of_casual_do_not() {
    let mut test = lobby_test(
        log_open(),
        &[2],
        &[(1, user_in_menu()), (2, out_of_cs2()), (3, out_of_cs2())],
    );
    let friends = test.snapshot().friends;
    assert_eq!(friends.len(), 1);
    assert!(friends[0].in_lobby && !friends[0].casual);
    test.input(Input::Lobby(LobbyInput::Member(id(2))));
    assert!(test.snapshot().friends.is_empty(), "taken out, gone");
}

// spec: 04 §8.4, 09 LB-8
#[test]
fn prime_only_and_pause_in_the_menu_are_on_by_default() {
    let (test, _) = Test::new(Settings::default(), log_open());
    let snapshot = test.snapshot();
    assert!(snapshot.maps.prime_only, "Prime only");
    assert!(snapshot.lobby.pause_in_menu, "Pause in the menu");
}

// spec: 09 LB-8
#[test]
fn with_pause_in_the_menu_leaving_a_lobby_map_makes_the_search_quiet_until_a_casual_match() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    // On by default (owner, 2026-12-16): off, then on again, each kept.
    assert!(test.snapshot().lobby.pause_in_menu, "on by default");
    assert_eq!(
        saves(&test.input(Input::Lobby(LobbyInput::PauseInMenu(false))))
            .last()
            .map(|settings| settings.lobby_pause_in_menu_off),
        Some(true),
        "the setting is kept"
    );
    assert_eq!(
        saves(&test.input(Input::Lobby(LobbyInput::PauseInMenu(true))))
            .last()
            .map(|settings| settings.lobby_pause_in_menu_off),
        Some(false),
        "the setting is kept"
    );
    assert!(test.snapshot().lobby.pause_in_menu);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(
        running_lobby_attempts(&test).is_empty(),
        "playing a lobby map: nothing to search"
    );
    test.now = at(1_000);
    test.input(Input::Gsi {
        post: menu_post(1),
        lines: Vec::new(),
    });
    assert_eq!(test.snapshot().lobby.state, LobbyState::Quiet);
    assert!(
        running_lobby_attempts(&test).is_empty(),
        "the menu starts nothing"
    );
    test.now = at(2_000);
    let effects = test.input(Input::Gsi {
        post: match_post(1, "de_nuke", "casual"),
        lines: Vec::new(),
    });
    assert_eq!(
        running_lobby_attempts(&test),
        [JoinId::LobbyMaps],
        "a casual match on another map wakes it"
    );
    let attempt = join_asks(&effects).pop().expect("the attempt asks Steam");

    // The user lands on Dust II: the attempt is left to end as joined (09 LB-12), not
    // cancelled by the lobby.
    test.now = at(3_000);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
    test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([(id(1), on_official("de_dust2", SERVER))]),
    });
    assert_eq!(
        test.app
            .joins
            .end_of(&JoinId::LobbyMaps)
            .map(|(_, reason)| reason),
        Some(EndReason::Joined)
    );

    // Quiet again in the menu, then Start search wakes it at once.
    test.run_until(5_000);
    test.now = at(6_000);
    test.input(Input::Gsi {
        post: menu_post(1),
        lines: Vec::new(),
    });
    assert_eq!(test.snapshot().lobby.state, LobbyState::Quiet);
    test.input(Input::Join(JoinRequest::Lobby));
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
}

// spec: 04 §7.7, 09 LB-4
#[test]
fn a_new_search_after_excluding_the_server_the_user_is_on_leaves_it_for_another() {
    const OTHER: &str = "90071992547409922";
    let server = GameServerId::parse(SERVER).unwrap();
    let mut test = lobby_test(log_open(), &[], &[(1, on_official("de_dust2", SERVER))]);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::ExcludeServer { server, on: true });
    assert!(
        running_lobby_attempts(&test).is_empty(),
        "excluding alone moves nobody"
    );
    let effects = test.input(Input::NewSearch { server });
    assert!(test.snapshot().lobby.running, "the lobby's search starts");
    assert_eq!(
        running_lobby_attempts(&test),
        [JoinId::LobbyMaps],
        "on a lobby map, the excluded server is no place to stay"
    );
    let attempt = join_asks(&effects).pop().expect("the attempt asks Steam");
    // Steam still shows the user on the excluded server: not joined.
    test.now = at(1_000);
    test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([(id(1), on_official("de_dust2", SERVER))]),
    });
    assert_eq!(test.app.joins.end_of(&JoinId::LobbyMaps), None);
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
    // On another Dust II server, the attempt has joined, and the search forgets the server.
    let effects = test.run_until(10_000);
    let attempt = join_asks(&effects).pop().expect("the attempt asks again");
    test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([(id(1), on_official("de_dust2", OTHER))]),
    });
    assert_eq!(
        test.app
            .joins
            .end_of(&JoinId::LobbyMaps)
            .map(|(_, reason)| reason),
        Some(EndReason::Joined)
    );
    assert_eq!(test.app.lobby.leave(), None);
    assert_eq!(
        running_lobby_attempts(&test),
        Vec::<JoinId>::new(),
        "Steam's stale copy of the user starts no second attempt"
    );
}

// spec: 04 §7.7, 09 LB-5
#[test]
fn a_new_search_leaves_members_on_the_excluded_server_and_ends_with_return() {
    let server = GameServerId::parse(SERVER).unwrap();
    // A member comes to play on the excluded server while the search leaves it: an excluded
    // server is no lobby server, and the search goes on (owner, 2026-12-16).
    let mut test = lobby_test(
        log_open(),
        &[2],
        &[(1, on_official("de_dust2", SERVER)), (2, user_in_menu())],
    );
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::ExcludeServer { server, on: true });
    let effects = test.input(Input::NewSearch { server });
    assert!(effects.iter().any(|effect| matches!(
        effect,
        Effect::Journal(record) if record.event == "new-search"
    )));
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([
            (id(1), on_official("de_dust2", SERVER)),
            (id(2), on_official("de_dust2", SERVER)),
        ]),
    });
    assert_eq!(test.app.lobby.leave(), Some(server));
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);

    // Return takes the wish to leave away with the exclusion.
    let mut test = lobby_test(log_open(), &[], &[(1, on_official("de_dust2", SERVER))]);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::ExcludeServer { server, on: true });
    let attempt = join_asks(&test.input(Input::NewSearch { server }))
        .pop()
        .expect("the attempt asks Steam");
    test.input(Input::ExcludeServer { server, on: false });
    assert_eq!(test.app.lobby.leave(), None);
    // On a lobby map again, the attempt is left to end as joined (09 LB-12).
    test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([(id(1), on_official("de_dust2", SERVER))]),
    });
    assert_eq!(
        test.app
            .joins
            .end_of(&JoinId::LobbyMaps)
            .map(|(_, reason)| reason),
        Some(EndReason::Joined)
    );

    // The last server: Start search does it, so nothing is asked, and a late yes does nothing.
    let mut test = lobby_test(log_open(), &[], &[(1, on_official("de_dust2", SERVER))]);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::Gsi {
        post: menu_post(1),
        lines: Vec::new(),
    });
    let place = test.snapshot().maps.place.expect("the last server");
    assert_eq!(place.kind, "last");
    assert!(!place.may_leave);
    test.input(Input::ExcludeServer { server, on: true });
    test.input(Input::NewSearch { server });
    assert!(!test.snapshot().lobby.running);
    assert_eq!(test.app.lobby.leave(), None);

    // A member plays on the server and the search runs: excluded, it is no lobby server, so
    // the question stands, the block still says they play together, and the yes leaves the
    // member there.
    let mut test = lobby_test(
        log_open(),
        &[2],
        &[
            (1, on_official("de_dust2", SERVER)),
            (2, on_official("de_dust2", SERVER)),
        ],
    );
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(matches!(
        test.snapshot().lobby.state,
        LobbyState::Together { .. }
    ));
    test.input(Input::ExcludeServer { server, on: true });
    let place = test.snapshot().maps.place.expect("the current server");
    assert!(place.may_leave);
    assert!(
        matches!(test.snapshot().lobby.state, LobbyState::Together { .. }),
        "no lobby server, but the search sits with the member"
    );
    test.input(Input::NewSearch { server });
    assert!(test.snapshot().lobby.running);
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
}

// spec: 09 LB-2, 04 §7.7, 04 §8.6
#[test]
fn the_lobby_server_is_never_an_excluded_server_nor_with_prime_only_one_marked_not_prime() {
    const OTHER: &str = "90071992547409922";
    let server = GameServerId::parse(SERVER).unwrap();
    let other = GameServerId::parse(OTHER).unwrap();
    let lobby_server = |test: &Test| {
        test.app
            .lobby_target(test.now)
            .servers
            .first()
            .map(|(id, ..)| *id)
    };
    // Two members on the user's server, one on another: the user's is the lobby server.
    let mut test = lobby_test(
        log_open(),
        &[2, 3],
        &[
            (1, on_official("de_dust2", SERVER)),
            (2, on_official("de_dust2", SERVER)),
            (3, on_official("de_dust2", OTHER)),
        ],
    );
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::Join(JoinRequest::Lobby));
    assert_eq!(lobby_server(&test), Some(server));
    assert_eq!(running_lobby_attempts(&test), Vec::<JoinId>::new());
    // Excluded, it is no place to gather: the member elsewhere draws the user, who plays on
    // meanwhile, and nothing asks (the search goes there anyway).
    test.input(Input::ExcludeServer { server, on: true });
    assert_eq!(lobby_server(&test), Some(other));
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyServer]);
    assert!(
        !test
            .snapshot()
            .maps
            .place
            .expect("the current server")
            .may_leave
    );

    // With "Prime only", a server marked not Prime is no lobby server either; without it, it is.
    let mut test = lobby_test(
        log_open(),
        &[2, 3],
        &[
            (1, on_official("de_dust2", SERVER)),
            (2, on_official("de_dust2", OTHER)),
            (3, on_official("de_dust2", OTHER)),
        ],
    );
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::Join(JoinRequest::Lobby));
    assert_eq!(lobby_server(&test), Some(other));
    test.input(Input::NotPrime {
        server: other,
        on: true,
    });
    test.input(Input::SetPrimeOnly(false));
    assert_eq!(
        lobby_server(&test),
        Some(other),
        "Prime only off: the mark counts for nothing"
    );
    test.input(Input::SetPrimeOnly(true));
    // The user's own server gathers now: the attempt toward the other is there already, and
    // the engine ends it as joined (09 LB-12).
    assert_eq!(lobby_server(&test), Some(server));
}

// spec: 04 §7.7, 09 LB-4
#[test]
fn the_question_stands_on_the_current_server_of_a_lobby_map_and_a_running_search_goes_on() {
    const OTHER: &str = "90071992547409922";
    let server = GameServerId::parse(SERVER).unwrap();
    // Members play on another server: the search goes to them anyway, so nothing is asked.
    let mut test = lobby_test(
        log_open(),
        &[2, 3],
        &[
            (1, on_official("de_dust2", SERVER)),
            (2, on_official("de_dust2", OTHER)),
            (3, on_official("de_dust2", OTHER)),
        ],
    );
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    assert!(
        !test
            .snapshot()
            .maps
            .place
            .expect("the current server")
            .may_leave
    );

    // A plain join runs: the search cannot start, so nothing is asked (09 LB-9).
    let mut test = lobby_test(
        log_open(),
        &[],
        &[(1, on_official("de_dust2", SERVER)), (2, out_of_cs2())],
    );
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    test.input(Input::Join(JoinRequest::Friend(id(2))));
    assert!(
        !test
            .snapshot()
            .maps
            .place
            .expect("the current server")
            .may_leave
    );

    // Off the lobby maps, Start search moves the user anyway: nothing is asked.
    let mut test = lobby_test(log_open(), &[], &[(1, on_official("de_mirage", SERVER))]);
    test.input(Input::Gsi {
        post: match_post(1, "de_mirage", "casual"),
        lines: Vec::new(),
    });
    let place = test.snapshot().maps.place.expect("the current server");
    assert!(!place.may_leave);

    // The search runs and has nothing to do on a lobby map: the yes sends it on, the user
    // playing until a slot shows, with no new start.
    let mut test = lobby_test(log_open(), &[], &[(1, on_official("de_dust2", SERVER))]);
    test.input(Input::Gsi {
        post: match_post(1, "de_dust2", "casual"),
        lines: Vec::new(),
    });
    assert!(
        test.snapshot()
            .maps
            .place
            .expect("the current server")
            .may_leave
    );
    test.input(Input::Join(JoinRequest::Lobby));
    assert!(test.snapshot().lobby.running);
    assert_eq!(running_lobby_attempts(&test), Vec::<JoinId>::new());
    test.input(Input::ExcludeServer { server, on: true });
    let effects = test.input(Input::NewSearch { server });
    assert!(
        !effects.iter().any(|effect| matches!(
            effect,
            Effect::Journal(record) if record.event == "lobby-start"
        )),
        "the running search goes on"
    );
    assert_eq!(running_lobby_attempts(&test), [JoinId::LobbyMaps]);
}

// spec: 09 LB-13
#[test]
fn a_protected_match_stops_the_search_with_its_reason() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    let effects = test.input(Input::Join(JoinRequest::Lobby));
    let attempt = join_asks(&effects).pop().unwrap();
    let competitive = Some(SteamAccount {
        persona_name: "me".to_owned(),
        game_id: Some("730".to_owned()),
        rich_presence: RichPresence::parse(
            r#""game:state" "game" "game:mode" "competitive" "game:map" "de_nuke""#,
        ),
        server_id: Some(SERVER.to_owned()),
        avatar: None,
    });
    test.now = at(300);
    let effects = test.input(Input::Presence {
        request: PresenceRequest::Join(attempt),
        answer: BTreeMap::from([(id(1), competitive)]),
    });
    assert_eq!(lobby_stop_reason(&effects), Some(json!("protected-match")));
    assert!(!test.snapshot().lobby.running);
}

// spec: 09 LB-13
#[test]
fn nothing_to_join_for_a_minute_keeps_the_search_waiting_without_an_attempt() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    let mut effects = test.input(Input::Join(JoinRequest::Lobby));
    // Steam answers the attempt each time: the user in the menu, nobody on Dust II.
    while test.now < at(70_000) {
        for attempt in join_asks(&effects) {
            effects = test.input(Input::Presence {
                request: PresenceRequest::Join(attempt),
                answer: BTreeMap::from([(id(1), user_in_menu())]),
            });
        }
        let next = test.app.next_wake(test.now).unwrap_or(at(70_000));
        test.now = next.max(UnixMs(test.now.0 + 1));
        effects.extend(test.app.wake(test.now));
    }
    assert_eq!(
        test.app
            .joins
            .end_of(&JoinId::LobbyMaps)
            .map(|(_, reason)| reason),
        Some(EndReason::Missing)
    );
    let snapshot = test.snapshot();
    assert!(snapshot.lobby.running, "the search goes on");
    assert_eq!(snapshot.lobby.state, LobbyState::WaitingNoServer);
    assert!(
        running_lobby_attempts(&test).is_empty(),
        "until something shows"
    );
}

// spec: 09 LB-14
#[test]
fn a_lobby_map_off_casuals_maps_shows_gone_and_is_not_searched() {
    let mut test = lobby_test(log_open(), &[], &[(1, user_in_menu())]);
    test.input(Input::CasualMaps(CasualMaps::read(
        Some(
            r#""GameModes.txt" { "templates#include" { "t" { "mg_a" "1" } }
            "gameTypes" { "classic" { "gameModes" { "casual" { "mapgroupsMP" { "template#include" "t" } } } } }
            "mapgroups" { "mg_a" { "maps" { "de_mirage" "" } } } }"#,
        ),
        None,
    )));
    let lobby = test.snapshot().lobby;
    let chips: Vec<(&str, bool, bool)> = lobby
        .chips
        .iter()
        .map(|chip| (chip.map.as_str(), chip.on, chip.gone))
        .collect();
    assert_eq!(
        chips,
        [("de_mirage", false, false), ("de_dust2", false, true)]
    );
    assert!(!lobby.can_start, "Dust II left the rotation");
}

fn asks_steam_account(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|effect| matches!(effect, Effect::ReadSteamAccount))
}

// spec: 02 SI-7
#[test]
fn a_pasted_key_with_no_saved_account_takes_the_account_steam_last_signed_in_with() {
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    let effects = test.input(Input::TokenInput(KEY.to_owned()));
    assert!(asks_steam_account(&effects));
    assert_eq!(test.snapshot().account.steam_id, None);
    test.input(Input::SteamAccount(Some(id(4))));
    let account = test.snapshot().account;
    assert_eq!(account.steam_id, Some(id(4).to_string()));
    let fill = account.steam_id_fill.expect("the page's field is filled");
    assert_eq!(fill.value, id(4).to_string());
    assert!(account.load_enabled, "the key and the SteamID are valid");
    // A file with no account fills nothing.
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamAccount(None));
    assert_eq!(test.snapshot().account.steam_id, None);
    assert!(test.snapshot().account.steam_id_fill.is_none());
}

// spec: 02 SI-7, 02 SI-1
#[test]
fn steams_account_fills_nothing_the_user_typed_a_token_or_a_saved_account_already_names() {
    // A saved account: the key is for it, and nothing is asked.
    let (mut test, _) = Test::new(settings(Some(1), None, &[]), SteamLog::unusable());
    assert!(!asks_steam_account(
        &test.input(Input::TokenInput(KEY.to_owned()))
    ));
    // A token names its account.
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    assert!(!asks_steam_account(
        &test.input(Input::TokenInput(token(2, HOUR, 1)))
    ));
    // Something typed in the SteamID field before the paste.
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    test.input(Input::SteamIdInput("7656".to_owned()));
    assert!(!asks_steam_account(
        &test.input(Input::TokenInput(KEY.to_owned()))
    ));
    // Typed after the ask, before the answer: the answer fills nothing.
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamIdInput(id(5).to_string()));
    test.input(Input::SteamAccount(Some(id(4))));
    assert_eq!(test.snapshot().account.steam_id, Some(id(5).to_string()));
    assert!(test.snapshot().account.steam_id_fill.is_none());
    // The key gone from the field before the answer: nothing either.
    let (mut test, _) = Test::new(settings(None, None, &[]), SteamLog::unusable());
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::TokenInput(String::new()));
    test.input(Input::SteamAccount(Some(id(4))));
    assert_eq!(test.snapshot().account.steam_id, None);
}

fn custom_add(test: &mut Test, field: &str) -> Vec<Effect> {
    test.input(Input::Custom(CustomInput::Add(field.to_owned())))
}

fn name_asks(effects: &[Effect]) -> Vec<(u64, String, String)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::ResolveCustomName {
                serial,
                entry,
                name,
                ..
            } => Some((*serial, entry.clone(), name.clone())),
            _ => None,
        })
        .collect()
}

// spec: 02 CF-2, 02 CF-3, 02 CF-5
#[test]
fn an_add_takes_ids_and_links_skips_friends_and_the_user_and_gives_back_what_failed() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    let field = format!(
        "{}\nhttps://steamcommunity.com/profiles/{}/, {}; {} junk\thttps://steamcommunity.com/id/someone {}",
        id(3),
        id(4),
        id(2),
        id(1),
        id(3)
    );
    let effects = custom_add(&mut test, &field);
    let saved = saves(&effects);
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].custom_friends_ids, vec![id(3), id(4)]);
    assert_eq!(saved[0].friends_ids, vec![id(2)], "Steam's list is its own");
    // The new ids are asked about at once, with the Steam friends (CF-3, AR-5).
    let rounds = asks(&effects);
    assert!(
        rounds
            .iter()
            .any(|(request, ids)| *request == PresenceRequest::Friends
                && ids.contains(&id(3))
                && ids.contains(&id(4))
                && ids.contains(&id(2))),
        "{rounds:?}"
    );
    let names = name_asks(&effects);
    assert_eq!(names.len(), 1);
    assert_eq!(names[0].2, "someone");
    let outcome = test.snapshot().custom.outcome.unwrap();
    assert_eq!(
        (
            outcome.added,
            outcome.listed,
            outcome.own,
            outcome.unreadable,
            outcome.resolving
        ),
        (2, 2, 1, 1, 1)
    );
    assert_eq!(outcome.back, vec!["junk"]);
    // The name Steam does not know goes back into the field too; the outcome is final.
    let (serial, entry, _) = names[0].clone();
    let effects = test.input(Input::CustomName {
        serial,
        entry,
        result: Ok(Vanity::NoMatch),
    });
    assert!(saves(&effects).is_empty(), "nothing changed");
    let outcome = test.snapshot().custom.outcome.unwrap();
    assert_eq!((outcome.not_found, outcome.resolving), (1, 0));
    assert_eq!(
        outcome.back,
        vec!["junk", "https://steamcommunity.com/id/someone"]
    );
    let custom = test.snapshot().custom;
    assert!(custom.usable);
    let listed: Vec<String> = custom.friends.iter().map(|f| f.steam_id.clone()).collect();
    assert_eq!(listed, vec![id(3).to_string(), id(4).to_string()]);
}

// spec: 02 CF-2
#[test]
fn a_profile_name_is_resolved_with_the_accounts_key_else_the_sources_key_else_not_at_all() {
    let link = "https://steamcommunity.com/id/someone";
    // A token and no key: the name goes back.
    let (mut test, _) = Test::new(
        settings(Some(1), Some(&token(1, HOUR, 1)), &[2]),
        log_closed(),
    );
    assert_eq!(name_asks(&custom_add(&mut test, link)).len(), 0);
    let outcome = test.snapshot().custom.outcome.unwrap();
    assert_eq!((outcome.no_key, outcome.back.len()), (1, 1));
    // A token and the player sources' key: that key.
    let mut saved = settings(Some(1), Some(&token(1, HOUR, 1)), &[2]);
    saved.fof_api_key = Some(Secret::new(KEY));
    let (mut test, _) = Test::new(saved, log_closed());
    let effects = custom_add(&mut test, link);
    let (serial, entry, _) = name_asks(&effects)[0].clone();
    assert!(effects.iter().any(
        |effect| matches!(effect, Effect::ResolveCustomName { key, .. } if key.expose() == KEY)
    ));
    // Found: added.
    test.input(Input::CustomName {
        serial,
        entry,
        result: Ok(Vanity::Found(id(5))),
    });
    assert_eq!(test.snapshot().custom.outcome.unwrap().added, 1);
    // An add while a name is being read joins that add (CF-3).
    let other = "https://steamcommunity.com/id/other";
    let effects = custom_add(&mut test, other);
    let (later, other_entry, _) = name_asks(&effects)[0].clone();
    assert_ne!(later, serial);
    custom_add(&mut test, "nothing");
    let outcome = test.snapshot().custom.outcome.unwrap();
    assert_eq!(
        (outcome.serial, outcome.unreadable, outcome.resolving),
        (later, 1, 1)
    );
    // An answer for the earlier add, already final, is dropped and leaves this one whole.
    let effects = test.input(Input::CustomName {
        serial,
        entry: link.to_owned(),
        result: Ok(Vanity::Found(id(6))),
    });
    assert_eq!(saves(&effects).len(), 0);
    let outcome = test.snapshot().custom.outcome.unwrap();
    assert_eq!(
        (outcome.resolving, outcome.back.clone()),
        (1, vec!["nothing".to_owned()])
    );
    test.input(Input::CustomName {
        serial: later,
        entry: other_entry,
        result: Err(SteamError::Network),
    });
    let outcome = test.snapshot().custom.outcome.unwrap();
    assert_eq!((outcome.resolving, outcome.failed), (0, 1));
    assert_eq!(outcome.back, vec!["nothing", other]);
    let listed: Vec<String> = test
        .snapshot()
        .custom
        .friends
        .iter()
        .map(|f| f.steam_id.clone())
        .collect();
    assert_eq!(listed, vec![id(5).to_string()]);
}

// spec: 02 CF-3, 02 LD-4
#[test]
fn an_add_during_a_load_for_another_account_is_kept_but_asks_nothing_until_that_load_ends() {
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    test.input(Input::TokenInput(token(9, HOUR, 1)));
    let effects = test.input(Input::Load);
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ReadOwnFriends { .. }))
    );
    let effects = custom_add(&mut test, &id(3).to_string());
    assert_eq!(saves(&effects)[0].custom_friends_ids, vec![id(3)]);
    assert_eq!(
        friend_rounds(&effects),
        0,
        "the list is not the token's account's"
    );
}

// spec: 02 CF-4
#[test]
fn a_custom_friend_can_be_a_lobby_member() {
    let mut saved = settings(Some(1), Some(KEY), &[]);
    saved.custom_friends_ids = vec![id(3)];
    let (mut test, _) = Test::new(saved, log_open());
    test.input(Input::Lobby(LobbyInput::Member(id(3))));
    assert_eq!(test.app.lobby.members(), &[id(3)]);
    test.input(Input::Lobby(LobbyInput::Member(id(4))));
    assert_eq!(test.app.lobby.members(), &[id(3)], "not a friend");
}

// spec: 02 CF-1, 02 CF-8
#[test]
fn nothing_is_added_before_an_account_is_saved_or_while_the_tutorial_runs() {
    let (mut test, _) = Test::new(settings(None, None, &[]), log_closed());
    assert_eq!(saves(&custom_add(&mut test, &id(3).to_string())).len(), 0);
    assert!(!test.snapshot().custom.usable);
    let (mut test, _) = Test::new(settings(Some(1), Some(KEY), &[2]), log_closed());
    test.input(Input::Tutorial(true));
    assert_eq!(saves(&custom_add(&mut test, &id(3).to_string())).len(), 0);
    assert_eq!(test.snapshot().custom.friends.len(), 0);
    // Nor removed.
    let mut saved = settings(Some(1), Some(KEY), &[2]);
    saved.custom_friends_ids = vec![id(3)];
    let (mut test, _) = Test::new(saved, log_closed());
    test.input(Input::Tutorial(true));
    let effects = test.input(Input::Custom(CustomInput::Remove(vec![id(3)])));
    assert_eq!(saves(&effects).len(), 0);
    assert_eq!(test.snapshot().custom.friends.len(), 1);
}

// spec: 02 CF-4
#[test]
fn custom_friends_are_listed_joined_and_asked_about_as_friends() {
    let mut saved = settings(Some(1), Some(KEY), &[]);
    saved.custom_friends_ids = vec![id(3)];
    let (mut test, effects) = Test::new(saved, log_open());
    assert!(
        asks(&effects)
            .iter()
            .any(|(request, ids)| *request == PresenceRequest::Friends && ids.contains(&id(3))),
        "a start with custom friends alone still asks"
    );
    test.input(Input::Presence {
        request: PresenceRequest::Friends,
        answer: BTreeMap::from([(id(1), out_of_cs2()), (id(3), in_casual(true))]),
    });
    let rows = test.snapshot().friends;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].steam_id, id(3).to_string());
    let custom = test.snapshot().custom;
    assert_eq!(custom.friends[0].name.as_deref(), Some("friend"));
    test.input(Input::Join(JoinRequest::Friend(id(3))));
    assert_eq!(test.snapshot().joins.len(), 1);
}

// spec: 02 CF-7
#[test]
fn a_removal_takes_the_checked_out_saves_and_stops_their_joins() {
    let mut saved = settings(Some(1), Some(KEY), &[2]);
    saved.custom_friends_ids = vec![id(3), id(4)];
    let (mut test, _) = Test::new(saved, log_open());
    test.input(Input::Join(JoinRequest::Friend(id(3))));
    assert_eq!(test.snapshot().joins.len(), 1);
    let effects = test.input(Input::Custom(CustomInput::Remove(vec![id(3), id(2)])));
    assert_eq!(saves(&effects)[0].custom_friends_ids, vec![id(4)]);
    assert_eq!(
        saves(&effects)[0].friends_ids,
        vec![id(2)],
        "a Steam friend stays"
    );
    assert_eq!(test.snapshot().joins.len(), 0, "the join stopped");
    assert!(
        saves(&test.input(Input::Custom(CustomInput::Remove(vec![id(3)])))).is_empty(),
        "nothing left to remove"
    );
}

fn load_with(test: &mut Test, user: u64, result: Result<Vec<SteamId64>, SteamError>) {
    test.input(Input::TokenInput(KEY.to_owned()));
    test.input(Input::SteamIdInput(id(user).to_string()));
    let effects = test.input(Input::Load);
    let Some(Effect::ReadOwnFriends { load, .. }) = effects
        .iter()
        .find(|effect| matches!(effect, Effect::ReadOwnFriends { .. }))
        .cloned()
    else {
        panic!("a load");
    };
    test.input(Input::OwnFriends { load, result });
}

// spec: 02 CF-5, 02 CF-6
#[test]
fn a_load_drops_custom_friends_steam_now_lists_keeps_them_on_a_private_list_and_clears_them_for_another_account()
 {
    let mut saved = settings(Some(1), Some(KEY), &[2]);
    saved.custom_friends_ids = vec![id(3), id(4)];
    // A private list: the custom list stays whole.
    let (mut test, _) = Test::new(saved.clone(), log_closed());
    load_with(&mut test, 1, Err(SteamError::PrivateFriendsList));
    assert_eq!(test.snapshot().custom.friends.len(), 2);
    // The list opened: one of them is a Steam friend now.
    load_with(&mut test, 1, Ok(vec![id(2), id(3)]));
    let listed: Vec<String> = test
        .snapshot()
        .custom
        .friends
        .iter()
        .map(|f| f.steam_id.clone())
        .collect();
    assert_eq!(listed, vec![id(4).to_string()]);
    // Another account: none.
    let (mut test, _) = Test::new(saved, log_closed());
    load_with(&mut test, 9, Ok(vec![id(2)]));
    assert_eq!(test.snapshot().custom.friends.len(), 0);
}
