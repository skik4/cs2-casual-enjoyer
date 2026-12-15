//! The Steam Web API client. The app has one, and every feature asks Steam through it, so
//! that requests in flight are shared and every answer reaches the credential state (06).

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use casual_core::credential::{Credential, CredentialKind, Secret};
use casual_core::steam::answers::{self, Vanity};
use casual_core::steam::presence::{self, Account};
use casual_core::steam::requests::{
    self, CredentialState, MAX_IDS_PER_REQUEST, Method, SteamError,
};
use casual_core::steam_id::SteamId64;
use serde_json::Value;
use tokio::sync::watch;

use super::transport::{HttpAnswer, NoAnswer, Transport};

/// Where the Web API lives (06 §2).
pub const STEAM_API: &str = "https://api.steampowered.com";

/// What Steam said about each id asked: its account, or none when Steam has no account for
/// it. An id Steam could not be asked about is absent, so "could not ask" never reads as
/// "no account" or "not in CS2" (06 §5.1).
pub type Accounts = BTreeMap<SteamId64, Option<Account>>;

/// What Steam's answers showed of a credential: turned down, taken again (06 §8), or
/// answered for the first time this run (02 SV-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialChange {
    /// Steam answered 401 or 403 to a method any working credential may call.
    TurnedDown(Secret),
    /// Steam answered such a method again.
    TakenAgain(Secret),
    /// Steam answered the credential with a 2xx for the first time this run, on any method:
    /// proof that it knows a key (02 SV-6).
    Answered(Secret),
}

/// Told every [`CredentialChange`], on the task that saw the answer; it must not block.
pub type CredentialListener = Box<dyn Fn(CredentialChange) + Send + Sync>;

/// The requests sent since the counts were last taken, by the kind of credential that
/// carried them (06 §11; owner's decision of 2026-11-07): counted for the journal, with no
/// limit yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestCounts {
    /// Requests carried by a token.
    pub token: u64,
    /// Requests carried by a key.
    pub key: u64,
}

/// The client. Clones share one state.
pub struct SteamClient<T> {
    inner: Arc<Inner<T>>,
}

impl<T> Clone for SteamClient<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

struct Inner<T> {
    transport: T,
    in_flight: Mutex<InFlight>,
    credentials: Mutex<CredentialState>,
    sent: Mutex<RequestCounts>,
    listener: CredentialListener,
}

/// The presence requests out now, each with its credential and its ids (06 §5.3).
#[derive(Default)]
struct InFlight {
    next_number: u64,
    requests: Vec<Request>,
}

struct Request {
    number: u64,
    secret: Secret,
    ids: HashSet<SteamId64>,
    outcome: Outcome,
}

/// How a presence request ends: none while it is out.
type Outcome = watch::Receiver<Option<Arc<Ended>>>;

/// How a presence request ended.
enum Ended {
    /// Steam answered, about every id of the request.
    Answered(Accounts),
    /// It failed: with this HTTP status, or with no usable answer at all.
    Failed(Option<u16>),
}

impl<T: Transport> SteamClient<T> {
    /// A client that sends its requests through `transport` and tells `listener` when Steam
    /// first answers a credential, turns it down or takes it again.
    pub fn new(transport: T, listener: CredentialListener) -> Self {
        Self {
            inner: Arc::new(Inner {
                transport,
                in_flight: Mutex::default(),
                credentials: Mutex::default(),
                sent: Mutex::default(),
                listener,
            }),
        }
    }

    /// The requests sent since the last call, which starts the counts again (06 §11).
    #[must_use]
    pub fn take_request_counts(&self) -> RequestCounts {
        std::mem::take(&mut *lock(&self.inner.sent))
    }

    /// Whether Steam has turned `credential` down and not taken it again since (06 §8).
    #[must_use]
    pub fn is_turned_down(&self, credential: &Credential) -> bool {
        lock(&self.inner.credentials).is_rejected(credential.secret())
    }

    /// Where the players are: `GetPlayerLinkDetails` for `ids` (06 §3.1).
    ///
    /// - Ids that a request already out with the same credential asks about wait for that
    ///   request alone; the rest go out in requests of at most 100 ids, one after the other
    ///   (06 §4, §5.3). Requests made with another credential are never shared.
    /// - A request that fails leaves its ids unanswered; a 401, 403, 429 or 5xx also leaves
    ///   the requests after it unsent (06 §7.3). The call itself never fails.
    /// - Nothing is kept once a request has ended: the next call asks Steam again (06 §5.4).
    pub async fn presence(&self, credential: &Credential, ids: &[SteamId64]) -> Accounts {
        let mut seen = HashSet::new();
        let ids: Vec<SteamId64> = ids.iter().copied().filter(|id| seen.insert(*id)).collect();
        let (shared, own) = self.inner.share(credential.secret(), ids);
        let (from_shared, from_own) =
            tokio::join!(wait_all(shared), self.presence_batch(credential, &own));
        let mut accounts = from_shared;
        accounts.extend(from_own);
        accounts
    }

    /// Sends `ids` in requests of their own, one after the other, until one stops the batch.
    async fn presence_batch(&self, credential: &Credential, ids: &[SteamId64]) -> Accounts {
        let mut accounts = Accounts::new();
        let total = ids.len().div_ceil(MAX_IDS_PER_REQUEST);
        for (sent, chunk) in (1..).zip(ids.chunks(MAX_IDS_PER_REQUEST)) {
            let ended = self.presence_request(credential, chunk).await;
            match &*ended {
                Ended::Answered(answered) => accounts.extend(answered.clone()),
                Ended::Failed(Some(status)) if requests::stops_batch(*status) => {
                    let unsent = total - sent;
                    log::warn!(
                        "GetPlayerLinkDetails: HTTP {status}, {unsent} requests of the batch not sent"
                    );
                    break;
                }
                Ended::Failed(_) => {}
            }
        }
        accounts
    }

    /// Sends one request. It runs on a task of its own, so that callers waiting for it get
    /// their answer even when the caller that sent it has gone.
    async fn presence_request(&self, credential: &Credential, ids: &[SteamId64]) -> Arc<Ended> {
        let params: Vec<(String, String)> = ids
            .iter()
            .enumerate()
            .map(|(index, id)| (format!("steamids[{index}]"), id.to_string()))
            .collect();
        let url = url(
            "/IPlayerService/GetPlayerLinkDetails/v1/",
            credential,
            &params,
        );
        let (publish, outcome) = watch::channel(None);
        let number = self
            .inner
            .register(credential.secret(), ids, outcome.clone());
        self.inner.count(credential.kind());
        let inner = Arc::clone(&self.inner);
        let secret = credential.secret().clone();
        let asked = ids.to_vec();
        tokio::spawn(async move {
            let started = Instant::now();
            let answer = inner.transport.get(&url).await;
            log_answer(Method::PlayerLinkDetails, asked.len(), &answer, started);
            if let Ok(HttpAnswer { status, .. }) = &answer {
                inner.note(Method::PlayerLinkDetails, &secret, *status);
            }
            publish.send_replace(Some(Arc::new(read_presence(answer, &asked))));
            inner.unregister(number);
        });
        ended(outcome).await
    }

    /// The confirmed friends on the user's own list (06 §3.2). A token reads it with
    /// `IFriendsListService` whatever its privacy; a key with `ISteamUser`, which answers 401
    /// for a list that is not public.
    ///
    /// # Errors
    ///
    /// What went wrong, for the user to read (06 §7.1, §7.2). An answer of an unexpected
    /// shape is no error: it names no friends.
    pub async fn own_friends(
        &self,
        credential: &Credential,
        user: SteamId64,
    ) -> Result<Vec<SteamId64>, SteamError> {
        let user = user.to_string();
        let url = match credential.kind() {
            CredentialKind::Token => url(
                "/IFriendsListService/GetFriendsList/v1/",
                credential,
                &[("steamid", &user)],
            ),
            CredentialKind::Key => url(
                "/ISteamUser/GetFriendList/v1/",
                credential,
                &[("relationship", "friend"), ("steamid", &user)],
            ),
        };
        let body = self
            .call(Method::OwnFriendsList, credential, &url, 1)
            .await?;
        Ok(answers::friend_ids(&body, credential.kind()))
    }

    /// The confirmed friends on someone else's list, read with a Web API key: Steam answers
    /// a token 400 here (06 §3.3).
    ///
    /// # Errors
    ///
    /// A list that is not public is [`SteamError::PrivateFriendsList`], and every other
    /// failure is its own error, so that a passing 429 or timeout does not read as a closed
    /// list (06 §12).
    pub async fn friends_of(
        &self,
        key: &Secret,
        whose: SteamId64,
    ) -> Result<Vec<SteamId64>, SteamError> {
        let credential = Credential::Key(key.clone());
        let url = url(
            "/ISteamUser/GetFriendList/v1/",
            &credential,
            &[("relationship", "friend"), ("steamid", &whose.to_string())],
        );
        let body = self
            .call(Method::OthersFriendsList, &credential, &url, 1)
            .await?;
        Ok(answers::friend_ids(&body, CredentialKind::Key))
    }

    /// The account a custom profile name belongs to, read with a Web API key: Steam answers
    /// a token 400 here (measured 2026-11-07, 06 §3.5). With a token the account needs no
    /// name: the token names it (06 §1.1).
    ///
    /// # Errors
    ///
    /// What went wrong, so that "no such profile" is told from "Steam could not be asked"
    /// (06 §12).
    pub async fn resolve_vanity(&self, key: &Secret, name: &str) -> Result<Vanity, SteamError> {
        let credential = Credential::Key(key.clone());
        let url = url(
            "/ISteamUser/ResolveVanityURL/v1/",
            &credential,
            &[("vanityurl", name)],
        );
        let body = self
            .call(Method::ResolveVanityUrl, &credential, &url, 0)
            .await?;
        answers::vanity(&body).ok_or(SteamError::Unreadable)
    }

    /// Sends one request and reads its body as JSON.
    async fn call(
        &self,
        method: Method,
        credential: &Credential,
        url: &str,
        ids: usize,
    ) -> Result<Value, SteamError> {
        let started = Instant::now();
        self.inner.count(credential.kind());
        let answer = self.inner.transport.get(url).await;
        log_answer(method, ids, &answer, started);
        let HttpAnswer { status, body } = answer.map_err(|_| SteamError::Network)?;
        self.inner.note(method, credential.secret(), status);
        if let Some(error) = requests::classify(status, method, credential.kind()) {
            return Err(error);
        }
        serde_json::from_slice(&body).map_err(|_| SteamError::Unreadable)
    }
}

impl<T> Inner<T> {
    /// Splits `ids` into those a request already out with the same credential asks about,
    /// grouped by that request, and the rest, in order (06 §5.3).
    fn share(
        &self,
        secret: &Secret,
        mut ids: Vec<SteamId64>,
    ) -> (Vec<(Outcome, Vec<SteamId64>)>, Vec<SteamId64>) {
        let in_flight = lock(&self.in_flight);
        let mut shared = Vec::new();
        for request in in_flight.requests.iter().filter(|r| r.secret == *secret) {
            let (covered, rest): (Vec<_>, Vec<_>) =
                ids.into_iter().partition(|id| request.ids.contains(id));
            ids = rest;
            if !covered.is_empty() {
                shared.push((request.outcome.clone(), covered));
            }
        }
        (shared, ids)
    }

    /// Lists a request as out, until [`Self::unregister`].
    fn register(&self, secret: &Secret, ids: &[SteamId64], outcome: Outcome) -> u64 {
        let mut in_flight = lock(&self.in_flight);
        let number = in_flight.next_number;
        in_flight.next_number += 1;
        in_flight.requests.push(Request {
            number,
            secret: secret.clone(),
            ids: ids.iter().copied().collect(),
            outcome,
        });
        number
    }

    /// Counts a request about to go out.
    fn count(&self, kind: CredentialKind) {
        let mut sent = lock(&self.sent);
        match kind {
            CredentialKind::Token => sent.token += 1,
            CredentialKind::Key => sent.key += 1,
        }
    }

    /// Takes a request off the list: only its own entry, never another's.
    fn unregister(&self, number: u64) {
        lock(&self.in_flight)
            .requests
            .retain(|request| request.number != number);
    }

    /// Takes Steam's status for `method` into the credential state, and tells the listener
    /// the credential's first answer of the run (02 SV-6) and when its mark changed (06 §8).
    fn note(&self, method: Method, secret: &Secret, status: u16) {
        let changes = {
            let mut credentials = lock(&self.credentials);
            let mut changes = Vec::new();
            if credentials.first_answer(secret, status) {
                changes.push(CredentialChange::Answered(secret.clone()));
            }
            if credentials.on_answer(method, secret, status) {
                changes.push(if credentials.is_rejected(secret) {
                    CredentialChange::TurnedDown(secret.clone())
                } else {
                    CredentialChange::TakenAgain(secret.clone())
                });
            }
            changes
        };
        for change in changes {
            (self.listener)(change);
        }
    }
}

/// Waits for each shared request, and keeps the ids each was waited for.
async fn wait_all(shared: Vec<(Outcome, Vec<SteamId64>)>) -> Accounts {
    let mut accounts = Accounts::new();
    for (outcome, ids) in shared {
        if let Ended::Answered(answered) = &*ended(outcome).await {
            accounts.extend(
                ids.iter()
                    .filter_map(|id| answered.get(id).map(|account| (*id, account.clone()))),
            );
        }
    }
    accounts
}

/// How a request ended, once it has. A request whose task went away unanswered failed.
async fn ended(mut outcome: Outcome) -> Arc<Ended> {
    outcome
        .wait_for(Option::is_some)
        .await
        .ok()
        .and_then(|ended| ended.clone())
        .unwrap_or_else(|| Arc::new(Ended::Failed(None)))
}

/// A presence answer read: every id asked is an account or no account, unless the request
/// failed or its answer has no `accounts` at all, which proves nothing (06 §5.1, §12).
fn read_presence(answer: Result<HttpAnswer, NoAnswer>, asked: &[SteamId64]) -> Ended {
    match answer {
        Err(_) => Ended::Failed(None),
        Ok(HttpAnswer { status, .. }) if !(200..300).contains(&status) => {
            Ended::Failed(Some(status))
        }
        Ok(HttpAnswer { body, .. }) => serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|body| presence::read_answer(&body, asked))
            .map_or(Ended::Failed(None), Ended::Answered),
    }
}

/// `<base><endpoint>?<credential>&<params>`, form-encoded, so `steamids[0]` goes out as
/// `steamids%5B0%5D` (06 §2). A token goes as `access_token`, a key as `key`.
fn url<K: AsRef<str>, V: AsRef<str>>(
    endpoint: &str,
    credential: &Credential,
    params: &[(K, V)],
) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    let name = match credential.kind() {
        CredentialKind::Token => "access_token",
        CredentialKind::Key => "key",
    };
    query.append_pair(name, credential.secret().expose());
    for (key, value) in params {
        query.append_pair(key.as_ref(), value.as_ref());
    }
    format!("{STEAM_API}{endpoint}?{}", query.finish())
}

/// One line per request at debug, and failures at warn; never the URL, which holds the
/// credential (06 §2).
fn log_answer(method: Method, ids: usize, answer: &Result<HttpAnswer, NoAnswer>, started: Instant) {
    let elapsed = started.elapsed().as_millis();
    match answer {
        Ok(HttpAnswer { status, .. }) if (200..300).contains(status) => {
            log::debug!("{method:?}: {ids} ids, HTTP {status} in {elapsed} ms");
        }
        Ok(HttpAnswer { status, .. }) => {
            log::warn!("{method:?}: {ids} ids, HTTP {status} in {elapsed} ms");
        }
        Err(no_answer) => log::warn!("{method:?}: {ids} ids, {no_answer:?} after {elapsed} ms"),
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
