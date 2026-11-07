//! A Steam played from a file, for the end-to-end tests (test plan, 5): the app runs whole,
//! and no request leaves the machine. Built only with the `e2e` feature; a release has none
//! of it.
//!
//! The scenario is read again at every request, so a test can change Steam while the app
//! runs:
//!
//! ```json
//! {
//!   "accounts": { "<SteamID64>": { "persona_name": "...", "game_id": "730",
//!                                  "rich_presence_kv": "...", "game_server_steam_id": "..." } },
//!   "friends": ["<SteamID64>"]
//! }
//! ```
//!
//! Every request is appended to a log beside it, one line each: the method and how many
//! ids it asked about, so a test can tell when rounds went out.

use std::future::Future;
use std::io::Write as _;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::transport::{HttpAnswer, NoAnswer, Transport};

/// The scenario's file and the request log.
#[derive(Debug, Clone)]
pub struct ScriptedTransport {
    scenario: PathBuf,
    log: PathBuf,
}

impl ScriptedTransport {
    /// Steam as `scenario` says, with the requests logged into `log`.
    #[must_use]
    pub const fn new(scenario: PathBuf, log: PathBuf) -> Self {
        Self { scenario, log }
    }

    fn answer(&self, url: &str) -> HttpAnswer {
        let scenario: Value = std::fs::read_to_string(&self.scenario)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| json!({}));
        let (path, query) = url.split_once('?').unwrap_or((url, ""));
        let params: Vec<(String, String)> = form_urlencoded::parse(query.as_bytes())
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
        let method = path.rsplit('/').nth(2).unwrap_or_default().to_owned();
        let asked: Vec<&str> = params
            .iter()
            .filter(|(key, _)| key.starts_with("steamids["))
            .map(|(_, value)| value.as_str())
            .collect();
        if let Ok(mut log) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log)
        {
            let _ = writeln!(log, "{method} {}", asked.len());
        }
        let body = match method.as_str() {
            "GetPlayerLinkDetails" => {
                let accounts: Vec<Value> = asked
                    .iter()
                    .filter_map(|id| {
                        let account = scenario["accounts"].get(*id)?;
                        Some(json!({
                            "public_data": {
                                "steamid": id,
                                "persona_name": account["persona_name"],
                            },
                            "private_data": {
                                "game_id": account["game_id"],
                                "rich_presence_kv": account["rich_presence_kv"],
                                "game_server_steam_id": account["game_server_steam_id"],
                            },
                        }))
                    })
                    .collect();
                json!({ "response": { "accounts": accounts } })
            }
            "GetFriendsList" => {
                let friends: Vec<Value> = scenario["friends"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|id| json!({ "ulfriendid": id, "efriendrelationship": 3 }))
                    .collect();
                json!({ "response": { "friendslist": { "friends": friends } } })
            }
            "GetFriendList" => {
                let friends: Vec<Value> = scenario["friends"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|id| json!({ "steamid": id, "relationship": "friend" }))
                    .collect();
                json!({ "friendslist": { "friends": friends } })
            }
            _ => {
                return HttpAnswer {
                    status: 404,
                    body: Vec::new(),
                };
            }
        };
        HttpAnswer {
            status: 200,
            body: body.to_string().into_bytes(),
        }
    }
}

impl Transport for ScriptedTransport {
    fn get(&self, url: &str) -> impl Future<Output = Result<HttpAnswer, NoAnswer>> + Send {
        std::future::ready(Ok(self.answer(url)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    #[test]
    fn answers_from_the_scenario_and_logs_each_request() {
        let dir = TestDir::new();
        let scenario = dir.path().join("steam.json");
        std::fs::write(
            &scenario,
            json!({
                "accounts": { "76561198000000002": { "persona_name": "Gabe", "game_id": "730" } },
                "friends": ["76561198000000002"],
            })
            .to_string(),
        )
        .unwrap();
        let steam = ScriptedTransport::new(scenario, dir.path().join("requests.log"));
        let presence = steam.answer(
            "https://api.steampowered.com/IPlayerService/GetPlayerLinkDetails/v1/\
             ?key=K&steamids%5B0%5D=76561198000000002&steamids%5B1%5D=76561198000000003",
        );
        let body: Value = serde_json::from_slice(&presence.body).unwrap();
        assert_eq!(body["response"]["accounts"].as_array().unwrap().len(), 1);
        assert_eq!(
            body["response"]["accounts"][0]["public_data"]["persona_name"],
            "Gabe"
        );
        let list = steam.answer(
            "https://api.steampowered.com/IFriendsListService/GetFriendsList/v1/?access_token=T",
        );
        let body: Value = serde_json::from_slice(&list.body).unwrap();
        assert_eq!(
            body["response"]["friendslist"]["friends"][0]["efriendrelationship"],
            3
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("requests.log")).unwrap(),
            "GetPlayerLinkDetails 2\nGetFriendsList 0\n"
        );
    }
}
