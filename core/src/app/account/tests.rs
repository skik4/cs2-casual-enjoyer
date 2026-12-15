use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::*;

const KEY: &str = "ABCDEF0123456789ABCDEF0123456789";
const NOW: UnixMs = UnixMs(1_762_500_000_000);
const HOUR: i64 = 60 * 60 * 1000;

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

/// A token of `user` that expires `left` ms after [`NOW`], marked `n` to tell tokens apart.
fn token(user: u64, left: i64, n: u8) -> String {
    let payload = format!(
        r#"{{"sub":"{}","exp":{},"n":{n}}}"#,
        id(user),
        (NOW.0 + left) / 1000
    );
    format!(
        "eyAidHlwIjogIkpXVCJ9.{}.c2lnbmF0dXJl",
        URL_SAFE_NO_PAD.encode(payload)
    )
}

fn saved(user: Option<u64>, auth: Option<&str>, friends: &[u64]) -> Account {
    Account::new(&Settings {
        steam_id: user.map(id),
        auth: auth.map(Secret::new),
        friends_ids: friends.iter().copied().map(id).collect(),
        ..Settings::default()
    })
}

// spec: 02 TF-3, 02 TF-5, 03 §9
#[test]
fn a_new_credential_renews_the_one_in_use_and_the_same_one_again_changes_nothing() {
    let old = token(1, 10 * HOUR, 1);
    let mut account = saved(Some(1), Some(&old), &[2]);
    assert_eq!(account.token_input(NOW, &old), TokenChange::default());
    let pasted = format!(r#"{{"data":{{"webapi_token":"{old}"}}}}"#);
    assert_eq!(
        account.token_input(NOW, &pasted),
        TokenChange::default(),
        "the JSON of the same token is the same token"
    );
    let renewed = account.token_input(NOW, &token(1, 20 * HOUR, 2));
    assert_eq!(renewed.renewed.map(|new| new.user), Some(id(1)));
    let other = account.token_input(NOW, &token(9, 20 * HOUR, 3));
    assert_eq!(
        other.renewed.map(|new| new.user),
        Some(id(9)),
        "another account: the joins reset"
    );
    assert_eq!(
        account.token_input(NOW, "half a tok"),
        TokenChange {
            renewed: Some(Credentials {
                user: id(1),
                credential: Credential::from_input(&token(1, 20 * HOUR, 2)).unwrap()
            }),
            save: false
        },
        "text that is no credential leaves the saved one in use: the renewal saved before"
    );
}

// spec: 02 SV-2, 02 SV-3, 02 SV-4
#[test]
fn a_fresh_token_for_the_saved_account_is_saved_at_once_and_no_other() {
    let old = token(1, 10 * HOUR, 1);
    let mut account = saved(Some(1), Some(&old), &[2]);
    assert!(!account.token_input(NOW, &old).save, "the one saved");
    assert!(
        !account.token_input(NOW, &token(1, -HOUR, 2)).save,
        "an expired token"
    );
    assert!(
        !account.token_input(NOW, &token(9, 10 * HOUR, 3)).save,
        "another account waits for its friends list"
    );
    assert!(
        !account.token_input(NOW, KEY).save,
        "a key waits for a load"
    );
    assert!(account.token_input(NOW, &token(1, 20 * HOUR, 4)).save);
    assert!(
        !account.token_input(NOW, &token(1, 20 * HOUR, 4)).save,
        "saved once"
    );
}

// spec: 02 SI-1
#[test]
fn the_account_id_is_the_tokens_own_or_the_fields_or_the_saved_one() {
    let mut account = saved(Some(1), Some(KEY), &[]);
    assert_eq!(account.steam_id(), Some(id(1)), "the saved one");
    account.steam_id_input(&id(5).to_string());
    assert_eq!(account.steam_id(), Some(id(5)), "the field's, with a key");
    account.steam_id_input("123");
    assert_eq!(account.steam_id(), None);
    account.token_input(NOW, &token(7, HOUR, 1));
    assert_eq!(account.steam_id(), Some(id(7)), "a token names its account");
}

// spec: 02 VA-3, 02 VA-4, 02 VA-5
#[test]
fn the_fields_look_and_load_follow_the_inputs() {
    let mut account = saved(None, None, &[]);
    assert!(!account.load_enabled(NOW));
    assert_eq!(account.token_look(NOW), FieldLook::Empty);
    account.token_input(NOW, "nonsense");
    assert_eq!(account.token_look(NOW), FieldLook::Invalid);
    account.token_input(NOW, &token(1, -1, 1));
    assert_eq!(account.token_look(NOW), FieldLook::Expired);
    assert!(!account.load_enabled(NOW), "an expired token");
    account.token_input(NOW, &token(1, HOUR, 2));
    assert_eq!(account.token_look(NOW), FieldLook::Valid);
    assert!(account.load_enabled(NOW));
    account.token_input(NOW, KEY);
    assert!(!account.load_enabled(NOW), "a key needs an id");
    account.steam_id_input("not an id");
    assert_eq!(account.steam_id_look(), FieldLook::Invalid);
    account.steam_id_input(&id(1).to_string());
    assert_eq!(account.steam_id_look(), FieldLook::Valid);
    assert!(account.load_enabled(NOW));
}

// spec: 02 AP-1
#[test]
fn the_panel_is_forced_until_the_account_works_and_opens_from_the_bar_after() {
    let good = token(1, 10 * HOUR, 1);
    assert_eq!(saved(None, None, &[]).panel(NOW), Panel::Setup);
    assert_eq!(
        saved(Some(1), Some(&good), &[]).panel(NOW),
        Panel::Setup,
        "no friends list yet"
    );
    assert_eq!(
        saved(Some(1), Some(&token(1, -1, 1)), &[2]).panel(NOW),
        Panel::Setup,
        "an expired token"
    );
    assert_eq!(
        saved(None, Some(KEY), &[2]).panel(NOW),
        Panel::Setup,
        "a key without an id"
    );
    let mut account = saved(Some(1), Some(&good), &[2]);
    assert_eq!(account.panel(NOW), Panel::Working);
    account.set_editing(true);
    assert_eq!(account.panel(NOW), Panel::Editing);
    account.token_input(NOW, "nonsense");
    assert_eq!(account.panel(NOW), Panel::Setup);
}

// spec: 02 LD-1, 02 LD-2, 02 LD-3
#[test]
fn a_load_takes_the_fields_or_the_saved_values_and_names_what_is_wrong() {
    assert_eq!(
        saved(None, None, &[]).load_request(),
        Err(LoadRefused::Missing)
    );
    let mut account = saved(Some(1), Some(KEY), &[]);
    assert_eq!(account.load_request().map(|load| load.user), Ok(id(1)));
    account.steam_id_input("12");
    account.token_input(NOW, "x");
    assert_eq!(
        account.load_request(),
        Err(LoadRefused::Invalid {
            steam_id: true,
            auth: true
        })
    );
    account.token_input(NOW, &token(3, HOUR, 1));
    assert_eq!(
        account.load_request().map(|load| load.user),
        Ok(id(3)),
        "a token names its account, whatever the id field holds"
    );
}

// spec: 02 LD-4, 02 LD-6, 02 AP-2
#[test]
fn a_load_for_another_account_pauses_the_list_until_it_works() {
    let mut account = saved(Some(1), Some(KEY), &[2]);
    account.set_editing(true);
    let same = account.load_request().unwrap();
    assert!(account.is_saved(&same));
    account.load_started(&same);
    assert!(account.list_in_use() && account.loading());
    account.load_failed();
    account.steam_id_input(&id(5).to_string());
    let other = account.load_request().unwrap();
    account.load_started(&other);
    assert!(!account.list_in_use(), "the old list is not this account's");
    account.load_worked(&other, vec![id(6)]);
    assert!(account.list_in_use() && !account.loading());
    assert_eq!(account.friends(), [id(6)]);
    assert_eq!(account.saved_steam_id(), Some(id(5)));
    assert_eq!(
        account.panel(NOW),
        Panel::Working,
        "a load closes the panel"
    );
}

// spec: 02 RJ-3, 02 RJ-4, 03 §2
#[test]
fn a_join_needs_a_credential_steam_takes_and_says_what_is_missing() {
    assert_eq!(
        saved(None, None, &[]).usable(NOW).map(|c| c.user),
        Err(Missing::Credential)
    );
    assert_eq!(
        saved(None, Some(KEY), &[]).usable(NOW).map(|c| c.user),
        Err(Missing::SteamId)
    );
    assert_eq!(
        saved(None, Some(&token(1, -1, 1)), &[])
            .usable(NOW)
            .map(|c| c.user),
        Err(Missing::Expired)
    );
    let mut account = saved(Some(1), Some(KEY), &[2]);
    assert_eq!(account.usable(NOW).map(|c| c.user), Ok(id(1)));
    account.set_turned_down(&Secret::new(KEY), true);
    assert_eq!(
        account.usable(NOW).map(|c| c.user),
        Err(Missing::TurnedDown)
    );
    assert!(!account.can_poll());
    account.token_input(NOW, "0123456789ABCDEF0123456789ABCDEF");
    assert!(account.can_poll(), "another credential is not marked");
    account.token_input(NOW, "");
    account.set_turned_down(&Secret::new(KEY), false);
    assert!(account.can_poll(), "Steam took it again");
}

// spec: 02 ST-2
#[test]
fn the_startup_refresh_needs_a_saved_account_a_good_token_and_friends() {
    assert!(saved(Some(1), Some(&token(1, HOUR, 1)), &[2]).ready_for_startup_refresh(NOW));
    assert!(!saved(Some(1), Some(&token(1, -1, 1)), &[2]).ready_for_startup_refresh(NOW));
    assert!(!saved(Some(1), Some(KEY), &[]).ready_for_startup_refresh(NOW));
    assert!(!saved(None, None, &[]).ready_for_startup_refresh(NOW));
    let mut lost_settings = saved(Some(1), None, &[2]);
    assert!(
        !lost_settings.ready_for_startup_refresh(NOW),
        "no credential at all"
    );
    lost_settings.token_input(NOW, KEY);
    assert!(
        lost_settings.ready_for_startup_refresh(NOW),
        "the field's key is the credential in use"
    );
    lost_settings.token_input(NOW, &token(1, -1, 2));
    assert!(
        !lost_settings.ready_for_startup_refresh(NOW),
        "an expired token in the field"
    );
}

// spec: 02 EX-2, 02 EX-3
#[test]
fn a_tokens_time_is_fresh_then_its_last_hour_then_expired_and_changes_at_two_moments() {
    let at = UnixMs(NOW.0 + 2 * HOUR);
    assert_eq!(Expiry::of(at, NOW), Expiry::Fresh);
    assert_eq!(
        Expiry::of(at, UnixMs(at.0 - HOUR)),
        Expiry::Fresh,
        "an hour left is not under an hour"
    );
    assert_eq!(Expiry::of(at, UnixMs(at.0 - HOUR + 1)), Expiry::LastHour);
    assert_eq!(Expiry::of(at, UnixMs(at.0 - 1)), Expiry::LastHour);
    assert_eq!(Expiry::of(at, at), Expiry::Expired, "from its exp on");
    assert_eq!(
        Expiry::changes(at),
        [UnixMs(at.0 - HOUR + 1), at],
        "the first moment of each later stage"
    );
    let account = saved(Some(1), Some(&token(1, 2 * HOUR, 1)), &[2]);
    assert_eq!(account.expiry(NOW), Some(Expiry::Fresh));
    assert_eq!(saved(Some(1), Some(KEY), &[2]).expiry(NOW), None, "a key");
}

// spec: 02 NT-2, 02 EX-4
#[test]
fn the_time_of_each_token_is_told_once_per_stage_and_an_expired_one_met_is_not() {
    let mut account = saved(Some(1), Some(&token(1, 2 * HOUR, 1)), &[2]);
    let later = |ms: i64| UnixMs(NOW.0 + ms);
    assert_eq!(account.expiry_news(NOW), None, "fresh");
    assert_eq!(account.expiry_news(later(HOUR)), None);
    assert_eq!(account.expiry_news(later(HOUR + 1)), Some(Expiry::LastHour));
    assert_eq!(account.expiry_news(later(HOUR + 60_000)), None, "once");
    assert_eq!(account.expiry_news(later(2 * HOUR)), Some(Expiry::Expired));
    assert_eq!(account.expiry_news(later(3 * HOUR)), None, "once");

    let mut account = saved(Some(1), Some(&token(1, 30 * 60_000, 1)), &[2]);
    assert_eq!(
        account.expiry_news(NOW),
        Some(Expiry::LastHour),
        "met in its last hour: told at once"
    );
    account.token_input(NOW, &token(1, 20 * HOUR, 2));
    assert_eq!(account.expiry_news(NOW), None, "a fresh token in its place");
    account.token_input(NOW, &token(1, 30 * 60_000, 1));
    assert_eq!(
        account.expiry_news(NOW),
        None,
        "the first token again: told already"
    );

    let mut account = saved(Some(1), Some(&token(1, -1, 1)), &[2]);
    assert_eq!(account.expiry_news(NOW), None, "met expired");
    assert_eq!(account.expiry_news(later(HOUR)), None);
    let mut account = saved(Some(1), Some(KEY), &[2]);
    assert_eq!(account.expiry_news(NOW), None, "a key has no time");
}
