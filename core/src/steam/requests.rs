//! The rules around a Web API request: its size, what its status means, when a batch stops,
//! and when Steam has turned a credential down (06 §4, §7, §8).

use std::collections::HashSet;

pub use crate::credential::CredentialKind;
use crate::credential::Secret;
use crate::steam_id::SteamId64;

/// The most ids one presence request carries. 101 to 200 ids got an empty answer, 250 or
/// more HTTP 400 (measured 2026-10-30); 101 and 150 ids got HTTP 200 with an empty
/// `response` (measured 2026-11-07, 06 §4).
pub const MAX_IDS_PER_REQUEST: usize = 100;

/// The methods the app calls (06 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    /// `IPlayerService/GetPlayerLinkDetails`: where players are.
    PlayerLinkDetails,
    /// The user's own friends list.
    OwnFriendsList,
    /// Someone else's friends list, with a key.
    OthersFriendsList,
    /// A custom profile name to an id, with a key: Steam answers a token 400 (measured
    /// 2026-11-07).
    ResolveVanityUrl,
}

impl Method {
    /// Whether any working token or key may call the method, so that a 401 or 403 there
    /// means Steam turned the credential itself down, not that a profile is private (06 §8).
    /// 1.0 calls no summaries method, so `GetPlayerLinkDetails` is the one left.
    #[must_use]
    pub const fn checks_credential(self) -> bool {
        matches!(self, Self::PlayerLinkDetails)
    }
}

/// What went wrong with a request, as the user reads it (06 §7.1, §7.5; 02 LD-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamError {
    /// Steam turned the token down.
    TokenRejected,
    /// Steam turned the key down.
    KeyRejected,
    /// The user's own friends list, read with a key, is not public.
    PrivateFriendsList,
    /// HTTP 429: too many requests.
    RateLimited,
    /// HTTP 5xx: Steam is down.
    Unavailable,
    /// Any other HTTP status.
    Other {
        /// The status.
        status: u16,
    },
    /// No answer at all: no connection, or none within the timeout.
    Network,
    /// An answer whose body is not JSON. 0.9.7 raised an error without a code here, which
    /// the user read as "Something went wrong" (06 §2).
    Unreadable,
}

/// What an HTTP status means for `method` asked with a credential of `kind`; none for 2xx.
///
/// A 401 to a key on a friends list means the list is private: 14 of 40 lists read on
/// 2026-11-04 were closed that way (06 §3.3). A token reads its owner's list whatever its
/// privacy, so a 401 there can only be the token turned down, as Steam answers a made-up
/// token (measured 2026-11-03, 02 LD-7). Someone else's list is read with a key only.
#[must_use]
pub fn classify(status: u16, method: Method, kind: CredentialKind) -> Option<SteamError> {
    let rejected = match kind {
        CredentialKind::Token => SteamError::TokenRejected,
        CredentialKind::Key => SteamError::KeyRejected,
    };
    let friends_list = matches!(method, Method::OwnFriendsList | Method::OthersFriendsList);
    match status {
        200..=299 => None,
        401 if friends_list && kind == CredentialKind::Key => Some(SteamError::PrivateFriendsList),
        401 | 403 => Some(rejected),
        429 => Some(SteamError::RateLimited),
        500..=599 => Some(SteamError::Unavailable),
        status => Some(SteamError::Other { status }),
    }
}

/// Whether a status leaves the rest of a presence batch unsent: the chunks after it would
/// meet the same answer and only add to the load (06 §7.3).
#[must_use]
pub const fn stops_batch(status: u16) -> bool {
    matches!(status, 401 | 403 | 429 | 500..=599)
}

/// The ids of a batch, each once and in order, in requests of at most
/// [`MAX_IDS_PER_REQUEST`] (06 §4, §5.2). The first ids asked go first, so a batch that
/// stops early has asked the most valuable ones.
#[must_use]
pub fn requests(ids: &[SteamId64]) -> Vec<Vec<SteamId64>> {
    let mut seen = HashSet::new();
    let unique: Vec<SteamId64> = ids.iter().copied().filter(|id| seen.insert(*id)).collect();
    unique
        .chunks(MAX_IDS_PER_REQUEST)
        .map(<[SteamId64]>::to_vec)
        .collect()
}

/// The credentials Steam turned down, for the run only (06 §8; 02 RJ-1 to RJ-5).
///
/// Background polling skips a credential here, so an expired token stops costing a
/// failed request every few seconds overnight. Another credential is not held back.
#[derive(Debug, Default)]
pub struct CredentialState {
    rejected: HashSet<Secret>,
    /// The credentials Steam has answered with a 2xx this run (02 SV-6).
    answered: HashSet<Secret>,
}

impl CredentialState {
    /// Takes in the status Steam gave a request of `method` made with `credential`, and
    /// says whether the credential's mark changed.
    pub fn on_answer(&mut self, method: Method, credential: &Secret, status: u16) -> bool {
        if !method.checks_credential() {
            return false;
        }
        match status {
            401 | 403 => self.rejected.insert(credential.clone()),
            200..=299 => self.rejected.remove(credential),
            _ => false,
        }
    }

    /// Takes in a status, and says whether it is Steam's first 2xx to `credential` this run,
    /// on any method: the answer that proves a key (02 SV-6).
    pub fn first_answer(&mut self, credential: &Secret, status: u16) -> bool {
        (200..=299).contains(&status) && self.answered.insert(credential.clone())
    }

    /// Whether Steam has turned `credential` down and not taken it again since.
    #[must_use]
    pub fn is_rejected(&self, credential: &Secret) -> bool {
        self.rejected.contains(credential)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 06 §7.1, 06 §7.4, 02 LD-7
    #[test]
    fn each_status_reads_as_its_error() {
        use CredentialKind::{Key, Token};
        use Method::{OthersFriendsList, OwnFriendsList, PlayerLinkDetails};
        for (status, method, kind, expected) in [
            (200, PlayerLinkDetails, Key, None),
            (
                401,
                PlayerLinkDetails,
                Token,
                Some(SteamError::TokenRejected),
            ),
            (
                403,
                PlayerLinkDetails,
                Token,
                Some(SteamError::TokenRejected),
            ),
            (403, PlayerLinkDetails, Key, Some(SteamError::KeyRejected)),
            (429, PlayerLinkDetails, Key, Some(SteamError::RateLimited)),
            (503, PlayerLinkDetails, Token, Some(SteamError::Unavailable)),
            (
                404,
                PlayerLinkDetails,
                Key,
                Some(SteamError::Other { status: 404 }),
            ),
            (
                401,
                OwnFriendsList,
                Key,
                Some(SteamError::PrivateFriendsList),
            ),
            (401, OwnFriendsList, Token, Some(SteamError::TokenRejected)),
            (403, OwnFriendsList, Key, Some(SteamError::KeyRejected)),
            (
                401,
                OthersFriendsList,
                Key,
                Some(SteamError::PrivateFriendsList),
            ),
            (403, OthersFriendsList, Key, Some(SteamError::KeyRejected)),
            (429, OthersFriendsList, Key, Some(SteamError::RateLimited)),
        ] {
            assert_eq!(
                classify(status, method, kind),
                expected,
                "{status} {method:?} {kind:?}"
            );
        }
    }

    // spec: 06 §7.3, 02 RJ-6
    #[test]
    fn a_turned_down_credential_a_rate_limit_or_steam_down_stops_the_batch() {
        for status in [401, 403, 429, 500, 503, 599] {
            assert!(stops_batch(status), "{status}");
        }
        for status in [200, 400, 404, 405, 410, 414] {
            assert!(!stops_batch(status), "{status}");
        }
    }

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    // spec: 06 §4, 06 §5.2
    #[test]
    fn a_batch_goes_out_in_requests_of_100_ids_each_id_once_in_order() {
        let ids: Vec<SteamId64> = (0..250).map(id).chain([id(0), id(5)]).collect();
        let requests = requests(&ids);
        assert_eq!(
            requests.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![100, 100, 50]
        );
        assert_eq!(requests[0][0], id(0));
        assert_eq!(requests[2][49], id(249));
        assert_eq!(super::requests(&[]), Vec::<Vec<SteamId64>>::new());
    }

    // spec: 06 §8, 02 RJ-1, 02 RJ-4
    #[test]
    fn a_401_marks_the_credential_turned_down_and_an_answer_takes_it_back() {
        let mut state = CredentialState::default();
        let token = Secret::new("expired.token.value");
        assert!(state.on_answer(Method::PlayerLinkDetails, &token, 401));
        assert!(state.is_rejected(&token));
        assert!(
            !state.on_answer(Method::PlayerLinkDetails, &token, 403),
            "no change"
        );
        assert!(state.on_answer(Method::PlayerLinkDetails, &token, 200));
        assert!(!state.is_rejected(&token));
    }

    // spec: 02 SV-6, 06 §8
    #[test]
    fn a_credentials_first_answer_on_any_method_is_told_once() {
        let mut state = CredentialState::default();
        let key = Secret::new("ABCDEF0123456789ABCDEF0123456789");
        assert!(!state.first_answer(&key, 403), "a refusal proves nothing");
        assert!(state.first_answer(&key, 200));
        assert!(!state.first_answer(&key, 200), "once a run");
        assert!(state.first_answer(&Secret::new("another"), 204));
    }

    // spec: 02 RJ-4
    #[test]
    fn another_credential_is_not_held_back_by_one_steam_turned_down() {
        let mut state = CredentialState::default();
        state.on_answer(Method::PlayerLinkDetails, &Secret::new("old"), 401);
        assert!(!state.is_rejected(&Secret::new("new")));
    }

    // spec: 02 RJ-2, 06 §8
    #[test]
    fn friends_lists_and_vanity_links_never_mark_a_credential() {
        let mut state = CredentialState::default();
        let key = Secret::new("ABCDEF0123456789ABCDEF0123456789");
        for method in [
            Method::OwnFriendsList,
            Method::OthersFriendsList,
            Method::ResolveVanityUrl,
        ] {
            assert!(!state.on_answer(method, &key, 401));
        }
        assert!(!state.is_rejected(&key));
    }

    // spec: 02 RJ-3
    #[test]
    fn other_failures_change_no_mark() {
        let mut state = CredentialState::default();
        let token = Secret::new("a.b.c");
        state.on_answer(Method::PlayerLinkDetails, &token, 401);
        for status in [429, 500, 404] {
            assert!(!state.on_answer(Method::PlayerLinkDetails, &token, status));
        }
        assert!(state.is_rejected(&token));
    }
}
