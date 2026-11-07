//! What the friends-list and vanity methods answer (06 §3.2, §3.3, §3.5). What
//! `GetPlayerLinkDetails` answers is read in [`super::presence`].

use std::collections::HashSet;

use serde_json::Value;

use super::requests::CredentialKind;
use crate::steam_id::SteamId64;

/// How a token's friends list marks a confirmed friend: `efriendrelationship` 3 (06 §3.2).
const TOKEN_FRIEND_RELATIONSHIP: u64 = 3;

/// How a key's friends list marks a confirmed friend (06 §3.2).
const KEY_FRIEND_RELATIONSHIP: &str = "friend";

/// The confirmed friends a friends-list answer names, each once and in Steam's order
/// (06 §3.2, §3.3).
///
/// A token reads `IFriendsListService`, which answers `response.friendslist.friends[]` of
/// `{ulfriendid, efriendrelationship}`. A key reads `ISteamUser`, which answers
/// `friendslist.friends[]` of `{steamid, relationship}`, for the user's own list and for
/// anyone else's. Pending and blocked entries are dropped, and an answer of another shape
/// names nobody.
#[must_use]
pub fn friend_ids(body: &Value, read_with: CredentialKind) -> Vec<SteamId64> {
    let (friends, id_field) = match read_with {
        CredentialKind::Token => (&body["response"]["friendslist"]["friends"], "ulfriendid"),
        CredentialKind::Key => (&body["friendslist"]["friends"], "steamid"),
    };
    let mut seen = HashSet::new();
    friends
        .as_array()
        .into_iter()
        .flatten()
        .filter(|friend| match read_with {
            CredentialKind::Token => {
                friend["efriendrelationship"].as_u64() == Some(TOKEN_FRIEND_RELATIONSHIP)
            }
            CredentialKind::Key => friend["relationship"].as_str() == Some(KEY_FRIEND_RELATIONSHIP),
        })
        .filter_map(|friend| id_of(&friend[id_field]))
        .filter(|id| seen.insert(*id))
        .collect()
}

/// An account id as Steam writes 64-bit ids, a string, or as a plain number.
fn id_of(value: &Value) -> Option<SteamId64> {
    match value {
        Value::String(text) => SteamId64::parse(text),
        Value::Number(number) => SteamId64::parse(&number.as_u64()?.to_string()),
        _ => None,
    }
}

/// What a custom profile name resolves to (06 §3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vanity {
    /// `success` 1: the account the name belongs to.
    Found(SteamId64),
    /// Any other `success`: no profile has that name.
    NoMatch,
}

/// Reads `{response: {success, steamid}}` (06 §3.5). An answer of another shape, or a
/// `success` 1 without a valid id, is none: it tells nothing.
#[must_use]
pub fn vanity(body: &Value) -> Option<Vanity> {
    let response = &body["response"];
    match response["success"].as_i64()? {
        1 => id_of(&response["steamid"]).map(Vanity::Found),
        _ => Some(Vanity::NoMatch),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    fn text(n: u64) -> String {
        id(n).to_string()
    }

    // spec: 06 §3.2
    #[test]
    fn keeps_the_confirmed_friends_of_a_token_answer() {
        let body = json!({ "response": { "friendslist": { "friends": [
            { "ulfriendid": text(1), "efriendrelationship": 3 },
            { "ulfriendid": text(2), "efriendrelationship": 2 },
            { "ulfriendid": "not an id", "efriendrelationship": 3 },
            { "ulfriendid": text(1), "efriendrelationship": 3 },
            { "ulfriendid": 76_561_198_000_000_003_u64, "efriendrelationship": 3 },
        ] } } });
        assert_eq!(friend_ids(&body, CredentialKind::Token), vec![id(1), id(3)]);
    }

    // spec: 06 §3.2, 06 §3.3
    #[test]
    fn keeps_the_confirmed_friends_of_a_key_answer() {
        let body = json!({ "friendslist": { "friends": [
            { "steamid": text(1), "relationship": "friend" },
            { "steamid": text(2), "relationship": "requestrecipient" },
            { "steamid": text(3), "relationship": "friend", "friend_since": 0 },
        ] } });
        assert_eq!(friend_ids(&body, CredentialKind::Key), vec![id(1), id(3)]);
    }

    // spec: 06 §3.2
    #[test]
    fn an_answer_of_another_shape_names_no_friends() {
        let token_shaped = json!({ "response": { "friendslist": { "friends": [
            { "ulfriendid": text(1), "efriendrelationship": 3 },
        ] } } });
        assert_eq!(friend_ids(&token_shaped, CredentialKind::Key), vec![]);
        assert_eq!(friend_ids(&json!({}), CredentialKind::Token), vec![]);
        assert_eq!(friend_ids(&json!([]), CredentialKind::Key), vec![]);
    }

    // spec: 06 §3.5
    #[test]
    fn a_vanity_answer_names_the_account_or_no_match() {
        assert_eq!(
            vanity(&json!({ "response": { "success": 1, "steamid": text(1) } })),
            Some(Vanity::Found(id(1)))
        );
        assert_eq!(
            vanity(&json!({ "response": { "success": 42, "message": "No match" } })),
            Some(Vanity::NoMatch)
        );
        assert_eq!(vanity(&json!({ "response": { "success": 1 } })), None);
        assert_eq!(vanity(&json!({ "response": {} })), None);
    }
}
