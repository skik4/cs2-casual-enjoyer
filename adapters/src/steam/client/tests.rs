//! The client against Steam as the tests play it: every request comes to the test, which
//! answers it when it likes. The clock is paused, so waiting for the tasks to settle is
//! exact and takes no real time.

#![allow(
    clippy::unnecessary_wraps,
    reason = "Steam's replies are results, so that a test can list answers and failures together"
)]

use std::ops::Range;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use casual_core::credential::{Credential, Secret, TokenInfo};
use casual_core::time::UnixMs;
use serde_json::json;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use super::*;

const KEY: &str = "ABCDEF0123456789ABCDEF0123456789";
const OTHER_KEY: &str = "0123456789ABCDEF0123456789ABCDEF";
const TOKEN: &str = "header.payload.signature";

/// Steam, played by the test.
struct FakeSteam {
    asked: mpsc::UnboundedSender<Asked>,
}

impl Transport for FakeSteam {
    async fn get(&self, url: &str) -> Result<HttpAnswer, NoAnswer> {
        let (reply, answer) = oneshot::channel();
        let _ = self.asked.send(Asked {
            url: url.to_owned(),
            reply,
        });
        answer.await.unwrap_or(Err(NoAnswer::Unreachable))
    }
}

/// A request waiting for the test's answer.
struct Asked {
    url: String,
    reply: oneshot::Sender<Result<HttpAnswer, NoAnswer>>,
}

impl Asked {
    fn answer(self, answer: Result<HttpAnswer, NoAnswer>) {
        let _ = self.reply.send(answer);
    }

    /// Answers a presence request: every id asked is an account in CS2.
    fn answer_accounts(self) {
        let ids = self.ids();
        self.answer(accounts_of(&ids));
    }

    /// Answers a summaries request with a name for every id asked, as a key's answer.
    fn answer_summaries(self) {
        let players: Vec<Value> = self
            .ids()
            .iter()
            .map(|id| json!({ "steamid": id.to_string(), "personaname": format!("p{id}") }))
            .collect();
        self.answer(json_answer(&json!({ "response": { "players": players } })));
    }

    /// The ids the request asks about, as `steamids[N]` or as one comma-separated list.
    fn ids(&self) -> Vec<SteamId64> {
        let query = self.url.split_once('?').map_or("", |(_, query)| query);
        form_urlencoded::parse(query.as_bytes())
            .flat_map(|(key, value)| match &*key {
                "steamids" => value.split(',').map(str::to_owned).collect(),
                key if key.starts_with("steamids[") => vec![value.into_owned()],
                _ => vec![],
            })
            .filter_map(|id| SteamId64::parse(&id))
            .collect()
    }
}

struct Harness {
    client: SteamClient<FakeSteam>,
    steam: mpsc::UnboundedReceiver<Asked>,
    changes: Arc<Mutex<Vec<CredentialChange>>>,
}

fn harness() -> Harness {
    let (asked, steam) = mpsc::unbounded_channel();
    let changes = Arc::new(Mutex::new(Vec::new()));
    let told = Arc::clone(&changes);
    let client = SteamClient::new(
        FakeSteam { asked },
        Box::new(move |change| told.lock().unwrap().push(change)),
    );
    Harness {
        client,
        steam,
        changes,
    }
}

impl Harness {
    /// The next request, once it is out.
    async fn next(&mut self) -> Asked {
        self.steam.recv().await.expect("a request")
    }

    /// Whether no request is out that the test has not taken, once every task has run as
    /// far as it can.
    async fn nothing_more_sent(&mut self) -> bool {
        settle().await;
        self.steam.try_recv().is_err()
    }

    fn presence(&self, credential: Credential, ids: Vec<SteamId64>) -> JoinHandle<Accounts> {
        let client = self.client.clone();
        tokio::spawn(async move { client.presence(&credential, &ids).await })
    }
}

/// Lets every task run as far as it can: the paused clock moves on only once all wait.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(1)).await;
}

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn ids(range: Range<u64>) -> Vec<SteamId64> {
    range.map(id).collect()
}

fn key() -> Credential {
    Credential::Key(Secret::new(KEY))
}

fn token() -> Credential {
    Credential::Token {
        token: Secret::new(TOKEN),
        info: TokenInfo {
            steam_id: id(0),
            expires_at: UnixMs(i64::MAX),
        },
    }
}

fn json_answer(body: &Value) -> Result<HttpAnswer, NoAnswer> {
    Ok(HttpAnswer {
        status: 200,
        body: body.to_string().into_bytes(),
    })
}

fn status(status: u16) -> Result<HttpAnswer, NoAnswer> {
    Ok(HttpAnswer {
        status,
        body: b"{}".to_vec(),
    })
}

fn not_json() -> Result<HttpAnswer, NoAnswer> {
    Ok(HttpAnswer {
        status: 200,
        body: b"<html>".to_vec(),
    })
}

/// Steam's answer to a presence request: each of `ids` an account in CS2.
fn accounts_of(ids: &[SteamId64]) -> Result<HttpAnswer, NoAnswer> {
    let accounts: Vec<Value> = ids
        .iter()
        .map(|id| {
            json!({
                "public_data": { "steamid": id.to_string(), "persona_name": format!("p{id}") },
                "private_data": { "game_id": "730" },
            })
        })
        .collect();
    json_answer(&json!({ "response": { "accounts": accounts } }))
}

fn keys(accounts: &Accounts) -> Vec<SteamId64> {
    accounts.keys().copied().collect()
}

// spec: 06 §2, 06 §3.1, 06 §4
#[tokio::test(start_paused = true)]
async fn presence_goes_out_in_gets_of_at_most_100_ids_one_after_the_other() {
    let mut h = harness();
    let call = h.presence(key(), ids(0..250));
    let first = h.next().await;
    assert!(
        first.url.starts_with(&format!(
            "https://api.steampowered.com/IPlayerService/GetPlayerLinkDetails/v1/\
             ?key={KEY}&steamids%5B0%5D={}&steamids%5B1%5D={}&",
            id(0),
            id(1)
        )),
        "{}",
        first.url
    );
    assert_eq!(first.ids(), ids(0..100));
    assert!(h.nothing_more_sent().await, "the next request waits for it");
    first.answer_accounts();
    let second = h.next().await;
    assert_eq!(second.ids(), ids(100..200));
    second.answer_accounts();
    let third = h.next().await;
    assert_eq!(third.ids(), ids(200..250));
    third.answer_accounts();
    let accounts = call.await.unwrap();
    assert_eq!(keys(&accounts), ids(0..250));
    assert!(accounts.values().all(Option::is_some));
}

// spec: 06 §4
#[tokio::test(start_paused = true)]
async fn each_id_is_asked_once_and_nobody_costs_no_request() {
    let mut h = harness();
    let call = h.presence(key(), vec![id(2), id(1), id(2)]);
    let asked = h.next().await;
    assert_eq!(asked.ids(), vec![id(2), id(1)]);
    asked.answer_accounts();
    assert_eq!(keys(&call.await.unwrap()), vec![id(1), id(2)]);
    assert_eq!(h.presence(key(), vec![]).await.unwrap(), Accounts::new());
    assert!(h.nothing_more_sent().await);
}

// spec: 06 §5.1, 06 §12
#[tokio::test(start_paused = true)]
async fn each_id_of_an_answer_is_an_account_or_no_account_and_a_failed_request_answers_none() {
    let mut h = harness();
    let call = h.presence(key(), vec![id(1), id(2)]);
    h.next().await.answer(accounts_of(&[id(1)]));
    let accounts = call.await.unwrap();
    assert!(accounts[&id(1)].is_some());
    assert_eq!(accounts[&id(2)], None, "an answered id without an account");

    for failure in [
        status(503),
        Err(NoAnswer::TimedOut),
        not_json(),
        json_answer(&json!({ "response": {} })),
    ] {
        let shown = format!("{failure:?}");
        let call = h.presence(key(), vec![id(1)]);
        h.next().await.answer(failure);
        assert_eq!(call.await.unwrap(), Accounts::new(), "{shown}");
    }
}

// spec: 06 §7.3
#[tokio::test(start_paused = true)]
async fn a_401_403_429_or_5xx_leaves_the_rest_of_the_batch_unsent_and_unanswered() {
    for code in [401, 403, 429, 500, 503] {
        let mut h = harness();
        let call = h.presence(key(), ids(0..350));
        h.next().await.answer_accounts();
        h.next().await.answer(status(code));
        assert_eq!(keys(&call.await.unwrap()), ids(0..100), "HTTP {code}");
        assert!(h.nothing_more_sent().await, "HTTP {code}");
    }
}

// spec: 06 §7.3, 06 §6
#[tokio::test(start_paused = true)]
async fn other_failures_leave_their_ids_unanswered_and_the_batch_goes_on() {
    for failure in [
        status(400),
        status(404),
        Err(NoAnswer::TimedOut),
        Err(NoAnswer::Unreachable),
        not_json(),
    ] {
        let shown = format!("{failure:?}");
        let mut h = harness();
        let call = h.presence(key(), ids(0..250));
        h.next().await.answer(failure);
        h.next().await.answer_accounts();
        h.next().await.answer_accounts();
        assert_eq!(keys(&call.await.unwrap()), ids(100..250), "{shown}");
    }
}

// spec: 06 §5.3
#[tokio::test(start_paused = true)]
async fn a_few_ids_wait_for_the_request_that_holds_them_not_for_the_whole_batch() {
    let mut h = harness();
    let batch = h.presence(key(), ids(0..350));
    let first = h.next().await;
    let few = h.presence(key(), vec![id(5), id(300)]);
    let own = h.next().await;
    assert_eq!(
        own.ids(),
        vec![id(300)],
        "an id of a request not yet sent is asked again"
    );
    own.answer_accounts();
    settle().await;
    assert!(
        !few.is_finished(),
        "id 5 waits for the request that holds it"
    );
    first.answer_accounts();
    let accounts = few.await.unwrap();
    assert_eq!(keys(&accounts), vec![id(5), id(300)], "only its own ids");
    assert!(accounts.values().all(Option::is_some));
    for _ in 0..3 {
        h.next().await.answer_accounts();
    }
    assert_eq!(batch.await.unwrap().len(), 350);
}

// spec: 06 §5.3, 06 §12
#[tokio::test(start_paused = true)]
async fn a_request_out_is_shared_only_with_callers_of_the_same_credential() {
    let mut h = harness();
    let by_key = h.presence(key(), vec![id(1), id(2)]);
    let keyed = h.next().await;
    let by_token = h.presence(token(), vec![id(1)]);
    let by_other_key = h.presence(Credential::Key(Secret::new(OTHER_KEY)), vec![id(2)]);
    let mut own = vec![h.next().await, h.next().await];
    own.sort_by(|a, b| a.url.cmp(&b.url));
    assert!(own[0].url.contains(&format!("?access_token={TOKEN}&")));
    assert!(own[1].url.contains(&format!("?key={OTHER_KEY}&")));
    keyed.answer_accounts();
    for asked in own {
        asked.answer_accounts();
    }
    assert_eq!(keys(&by_key.await.unwrap()), vec![id(1), id(2)]);
    assert_eq!(keys(&by_token.await.unwrap()), vec![id(1)]);
    assert_eq!(keys(&by_other_key.await.unwrap()), vec![id(2)]);
}

// spec: 06 §5.4
#[tokio::test(start_paused = true)]
async fn nothing_is_kept_once_a_request_has_ended() {
    let mut h = harness();
    for answer_with in [Asked::answer_accounts, Asked::answer_accounts] {
        let call = h.presence(key(), vec![id(1)]);
        answer_with(h.next().await);
        assert!(call.await.unwrap()[&id(1)].is_some());
    }
    let call = h.presence(key(), vec![id(1)]);
    h.next().await.answer(Err(NoAnswer::Unreachable));
    assert_eq!(call.await.unwrap(), Accounts::new());
    let call = h.presence(key(), vec![id(1)]);
    h.next().await.answer_accounts();
    assert!(
        call.await.unwrap()[&id(1)].is_some(),
        "a failed id is asked again"
    );
}

// spec: 06 §8, 02 RJ-1, 02 RJ-3
#[tokio::test(start_paused = true)]
async fn steam_turning_a_credential_down_is_told_once_and_an_answer_takes_it_back() {
    let mut h = harness();
    for (code, turned_down) in [(401, true), (403, true), (429, true), (200, false)] {
        let call = h.presence(key(), vec![id(1)]);
        let asked = h.next().await;
        if code == 200 {
            asked.answer_accounts();
        } else {
            asked.answer(status(code));
        }
        call.await.unwrap();
        assert_eq!(h.client.is_turned_down(&key()), turned_down, "HTTP {code}");
    }
    assert_eq!(
        *h.changes.lock().unwrap(),
        vec![
            CredentialChange::TurnedDown(Secret::new(KEY)),
            CredentialChange::TakenAgain(Secret::new(KEY)),
        ]
    );
}

// spec: 06 §8, 02 RJ-2
#[tokio::test(start_paused = true)]
async fn summaries_mark_a_credential_and_friends_lists_and_vanity_links_never_do() {
    let mut h = harness();
    let client = h.client.clone();
    let lists = tokio::spawn(async move {
        let own = client.own_friends(&key(), id(0)).await;
        let others = client.friends_of(&Secret::new(KEY), id(1)).await;
        let vanity = client.resolve_vanity(&key(), "name").await;
        (own.is_err(), others.is_err(), vanity.is_err())
    });
    for _ in 0..3 {
        h.next().await.answer(status(401));
    }
    assert_eq!(lists.await.unwrap(), (true, true, true));
    assert!(!h.client.is_turned_down(&key()));

    let client = h.client.clone();
    let summaries = tokio::spawn(async move { client.summaries(&key(), &[id(1)]).await });
    h.next().await.answer(status(403));
    assert_eq!(summaries.await.unwrap(), BTreeMap::new());
    assert!(h.client.is_turned_down(&key()));
}

// spec: 06 §1.3, 06 §3.2
#[tokio::test(start_paused = true)]
async fn the_own_friends_list_is_read_through_the_endpoint_of_the_credential() {
    let mut h = harness();
    let client = h.client.clone();
    let by_token = tokio::spawn(async move { client.own_friends(&token(), id(0)).await });
    let asked = h.next().await;
    assert_eq!(
        asked.url,
        format!(
            "https://api.steampowered.com/IFriendsListService/GetFriendsList/v1/\
             ?access_token={TOKEN}&steamid={}",
            id(0)
        )
    );
    asked.answer(json_answer(
        &json!({ "response": { "friendslist": { "friends": [
        { "ulfriendid": id(1).to_string(), "efriendrelationship": 3 },
    ] } } }),
    ));
    assert_eq!(by_token.await.unwrap(), Ok(vec![id(1)]));

    let client = h.client.clone();
    let by_key = tokio::spawn(async move { client.own_friends(&key(), id(0)).await });
    let asked = h.next().await;
    assert_eq!(
        asked.url,
        format!(
            "https://api.steampowered.com/ISteamUser/GetFriendList/v1/\
             ?key={KEY}&relationship=friend&steamid={}",
            id(0)
        )
    );
    asked.answer(json_answer(&json!({ "friendslist": { "friends": [
        { "steamid": id(2).to_string(), "relationship": "friend" },
    ] } })));
    assert_eq!(by_key.await.unwrap(), Ok(vec![id(2)]));
}

// spec: 06 §7.1, 06 §7.2, 06 §7.4, 02 LD-7
#[tokio::test(start_paused = true)]
async fn reading_the_own_friends_list_tells_what_went_wrong() {
    let mut h = harness();
    for (credential, answer, expected) in [
        (key(), status(401), Err(SteamError::PrivateFriendsList)),
        (token(), status(401), Err(SteamError::TokenRejected)),
        (key(), status(403), Err(SteamError::KeyRejected)),
        (key(), status(429), Err(SteamError::RateLimited)),
        (token(), status(502), Err(SteamError::Unavailable)),
        (key(), status(400), Err(SteamError::Other { status: 400 })),
        (key(), Err(NoAnswer::TimedOut), Err(SteamError::Network)),
        (key(), not_json(), Err(SteamError::Unreadable)),
        (
            key(),
            json_answer(&json!({ "unexpected": true })),
            Ok(vec![]),
        ),
    ] {
        let shown = format!("{:?} {answer:?}", credential.kind());
        let client = h.client.clone();
        let call = tokio::spawn(async move { client.own_friends(&credential, id(0)).await });
        h.next().await.answer(answer);
        assert_eq!(call.await.unwrap(), expected, "{shown}");
    }
}

// spec: 06 §3.3, 06 §7.4, 06 §12
#[tokio::test(start_paused = true)]
async fn someone_elses_list_is_read_with_the_key_and_a_closed_list_is_told_from_a_failure() {
    let mut h = harness();
    for (answer, expected) in [
        (
            json_answer(&json!({ "friendslist": { "friends": [
                { "steamid": id(2).to_string(), "relationship": "friend" },
            ] } })),
            Ok(vec![id(2)]),
        ),
        (status(401), Err(SteamError::PrivateFriendsList)),
        (status(403), Err(SteamError::KeyRejected)),
        (status(429), Err(SteamError::RateLimited)),
        (Err(NoAnswer::TimedOut), Err(SteamError::Network)),
    ] {
        let client = h.client.clone();
        let call = tokio::spawn(async move { client.friends_of(&Secret::new(KEY), id(1)).await });
        let asked = h.next().await;
        assert_eq!(
            asked.url,
            format!(
                "https://api.steampowered.com/ISteamUser/GetFriendList/v1/\
                 ?key={KEY}&relationship=friend&steamid={}",
                id(1)
            )
        );
        asked.answer(answer);
        assert_eq!(call.await.unwrap(), expected);
    }
}

// spec: 06 §3.4
#[tokio::test(start_paused = true)]
async fn summaries_go_to_the_endpoint_of_the_credential_100_ids_at_a_time() {
    let mut h = harness();
    let client = h.client.clone();
    let by_key = tokio::spawn(async move { client.summaries(&key(), &ids(0..150)).await });
    let first = h.next().await;
    assert!(
        first.url.starts_with(&format!(
            "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/\
             ?key={KEY}&steamids={}%2C{}%2C",
            id(0),
            id(1)
        )),
        "{}",
        first.url
    );
    assert_eq!(first.ids(), ids(0..100));
    first.answer_summaries();
    let second = h.next().await;
    assert_eq!(second.ids(), ids(100..150));
    second.answer_summaries();
    assert_eq!(by_key.await.unwrap().len(), 150);

    let client = h.client.clone();
    let by_token = tokio::spawn(async move { client.summaries(&token(), &[id(1)]).await });
    let asked = h.next().await;
    assert_eq!(
        asked.url,
        format!(
            "https://api.steampowered.com/ISteamUserOAuth/GetUserSummaries/v1/\
             ?access_token={TOKEN}&steamids={}",
            id(1)
        )
    );
    asked.answer(json_answer(
        &json!({ "players": [{ "steamid": id(1).to_string(), "personaname": "One" }] }),
    ));
    assert_eq!(by_token.await.unwrap()[&id(1)].persona_name, "One");
}

// spec: 06 §7.2, 06 §9
#[tokio::test(start_paused = true)]
async fn a_failed_summaries_request_is_skipped_and_steam_out_of_reach_ends_the_call() {
    let mut h = harness();
    let client = h.client.clone();
    let call = tokio::spawn(async move { client.summaries(&key(), &ids(0..350)).await });
    h.next().await.answer(status(500));
    h.next().await.answer_summaries();
    h.next().await.answer(Err(NoAnswer::Unreachable));
    let found = call.await.unwrap();
    assert_eq!(found.keys().copied().collect::<Vec<_>>(), ids(100..200));
    assert!(h.nothing_more_sent().await);
}

// spec: 06 §3.5, 06 §12
#[tokio::test(start_paused = true)]
async fn a_vanity_name_resolves_to_an_account_or_no_match_and_a_failure_is_an_error() {
    let mut h = harness();
    for (answer, expected) in [
        (
            json_answer(&json!({ "response": { "success": 1, "steamid": id(1).to_string() } })),
            Ok(Vanity::Found(id(1))),
        ),
        (
            json_answer(&json!({ "response": { "success": 42, "message": "No match" } })),
            Ok(Vanity::NoMatch),
        ),
        (status(403), Err(SteamError::KeyRejected)),
        (Err(NoAnswer::Unreachable), Err(SteamError::Network)),
        (json_answer(&json!({})), Err(SteamError::Unreadable)),
    ] {
        let client = h.client.clone();
        let call = tokio::spawn(async move { client.resolve_vanity(&key(), "a name&x=1").await });
        let asked = h.next().await;
        assert_eq!(
            asked.url,
            format!(
                "https://api.steampowered.com/ISteamUser/ResolveVanityURL/v1/\
                 ?key={KEY}&vanityurl=a+name%26x%3D1"
            )
        );
        asked.answer(answer);
        assert_eq!(call.await.unwrap(), expected);
    }
}

// spec: 06 §2, 07 S8
#[tokio::test(start_paused = true)]
async fn a_credential_never_shows_in_what_the_client_reports() {
    let mut h = harness();
    let client = h.client.clone();
    let call = tokio::spawn(async move { client.own_friends(&token(), id(0)).await });
    h.next().await.answer(status(401));
    let error = call.await.unwrap();
    let call = h.presence(token(), vec![id(1)]);
    h.next().await.answer(status(401));
    call.await.unwrap();
    let shown = format!("{error:?} {:?}", h.changes.lock().unwrap());
    assert!(shown.contains("TurnedDown"), "{shown}");
    assert!(!shown.contains(TOKEN), "{shown}");
}
