//! The bridge between the page and the shell (07 C3): a fixed set of calls. The page sends
//! what the user did, and hears snapshots back; it never gets a token or a key, and every
//! link it asks to open passes the allow-list (07 C6).

use std::sync::{Arc, Mutex, PoisonError};

use casual_adapters::opener;
use casual_core::app::{
    CustomInput, Input, JoinRequest, LaunchButton, LobbyInput, View, parse_join_id,
};
use casual_core::maps::lists::Source;
use casual_core::settings::Language;
use casual_core::steam::presence::GameServerId;
use casual_core::steam_id::SteamId64;
use serde::Deserialize;
use tokio::sync::mpsc;

use crate::runtime::Event;

/// What the page may tell the shell.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum PageInput {
    /// The token field's text (02 TF-3).
    TokenInput { text: String },
    /// The account id field's text (02 SI-1).
    SteamIdInput { text: String },
    /// A paste into the account id field (02 SI-4).
    SteamIdPaste { text: String },
    /// Load friends (02 §8).
    Load,
    /// Add on Settings: the custom friends field's text (02 CF-3).
    CustomFriendsAdd { text: String },
    /// Remove in the custom friends window: the ids checked (02 CF-7).
    CustomFriendsRemove { ids: Vec<String> },
    /// The Account tab's setup opened for editing, or closed (02 AP-1).
    EditAccount { open: bool },
    /// Join (03 §2).
    Join { target: Target },
    /// Cancel an attempt, by its id (03 §8).
    Cancel { id: String },
    /// Launch CS2, or Try Again (03 §3).
    Launch,
    /// Close the launch offer (03 §3).
    CloseLaunch,
    /// The footer's "Waiting for CS2" (05 §6).
    OfferLaunch,
    /// The tab shown.
    SetView { view: ViewName },
    /// The language picked (07 I3).
    SetLanguage { language: String },
    /// The tutorial started or ended (07 §5).
    Tutorial { running: bool },
    /// The notification closed (02 NT-1).
    DismissNotification,
    /// A lobby map's box in the lobby maps window (09 LB-1).
    LobbyMap { map: String },
    /// "Uncheck all" in the lobby maps window (09 LB-16).
    LobbyClearMaps,
    /// "Check all" in the lobby maps window (09 LB-16).
    LobbyCheckAllMaps,
    /// A friend's in-lobby square (09 LB-1).
    LobbyMember { id: String },
    /// "Wait on another server" (09 LB-6).
    LobbyWaitElsewhere { on: bool },
    /// "Pause in the menu" (09 LB-8).
    LobbyPauseInMenu { on: bool },
    /// "Start search" (09 LB-1).
    LobbyStart,
    /// "Stop" (09 LB-13).
    LobbyStop,
    /// Prime only (04 §8.4).
    SetPrimeOnly { on: bool },
    /// Read lists (04 §9.2).
    ReadLists { source: SourceName },
    /// Clear the pool (04 §10.3).
    ClearPool { keep_prime: bool },
    /// Clear the friends of pool players (04 §10.3).
    ClearPoolFriends,
    /// Clear the friends of friends (04 §10.3).
    ClearFof,
    /// Save or delete the key that reads lists (04 §9.3).
    SetListKey { key: Option<String> },
    /// "Exclude server" or "Return" (04 §7.7).
    ExcludeServer { server: String, on: bool },
    /// The check box "Not Prime" (04 §8.6).
    NotPrime { server: String, on: bool },
    /// "Start a new search", asked after "Exclude" (04 §7.7).
    NewSearch { server: String },
    /// The window's focus (04 §6.2).
    Focused { focused: bool },
    /// A click on the version: look for an update (07 U16).
    CheckForUpdate,
    /// Yes to the update, Retry, or Install of a version downloaded (07 U7).
    InstallUpdate,
}

/// A Join's target.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Target {
    /// A friend's row.
    Friend { id: String },
    /// A friend's map square: join once the friend plays a lobby map (02 JC-4).
    FriendOnMaps { id: String },
    /// A map row.
    Map { map: String },
    /// A server row.
    Server {
        server: String,
        map: String,
        label: String,
    },
}

/// A tab (07 L4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewName {
    /// Friends.
    Friends,
    /// Maps: the Servers tab.
    Maps,
    /// The Account tab (02 §16).
    Account,
}

/// A source of lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceName {
    /// Friends of pool players.
    PoolFriends,
    /// Friends of friends.
    FriendsOfFriends,
}

/// The app's input for what the page said; none for values that make no sense.
#[must_use]
pub fn to_input(page: PageInput) -> Option<Input> {
    Some(match page {
        PageInput::TokenInput { text } => Input::TokenInput(text),
        PageInput::SteamIdInput { text } => Input::SteamIdInput(text),
        PageInput::SteamIdPaste { text } => Input::SteamIdPaste(text),
        PageInput::Load => Input::Load,
        PageInput::CustomFriendsAdd { text } => Input::Custom(CustomInput::Add(text)),
        PageInput::CustomFriendsRemove { ids } => Input::Custom(CustomInput::Remove(
            ids.iter()
                .map(|id| SteamId64::parse(id))
                .collect::<Option<Vec<_>>>()?,
        )),
        PageInput::EditAccount { open } => Input::EditAccount(open),
        PageInput::Join { target } => Input::Join(match target {
            Target::Friend { id } => JoinRequest::Friend(SteamId64::parse(&id)?),
            Target::FriendOnMaps { id } => {
                JoinRequest::FriendOnMaps(SteamId64::parse(&id)?, Vec::new())
            }
            Target::Map { map } => JoinRequest::Map(valid_map(map)?),
            Target::Server { server, map, label } => JoinRequest::Server {
                server: GameServerId::parse(&server)?,
                map: valid_map(map)?,
                label,
            },
        }),
        PageInput::Cancel { id } => Input::Cancel(parse_join_id(&id)?),
        PageInput::Launch => Input::Launch(LaunchButton::Launch),
        PageInput::CloseLaunch => Input::Launch(LaunchButton::Close),
        PageInput::OfferLaunch => Input::OfferLaunch,
        PageInput::SetView { view } => Input::SetView(match view {
            ViewName::Friends => View::Friends,
            ViewName::Maps => View::Maps,
            ViewName::Account => View::Account,
        }),
        PageInput::SetLanguage { language } => Input::SetLanguage(Language::parse(&language)?),
        PageInput::Tutorial { running } => Input::Tutorial(running),
        PageInput::DismissNotification => Input::DismissNotification,
        PageInput::LobbyMap { map } => Input::Lobby(LobbyInput::Map(valid_map(map)?)),
        PageInput::LobbyClearMaps => Input::Lobby(LobbyInput::ClearMaps),
        PageInput::LobbyCheckAllMaps => Input::Lobby(LobbyInput::CheckAllMaps),
        PageInput::LobbyMember { id } => Input::Lobby(LobbyInput::Member(SteamId64::parse(&id)?)),
        PageInput::LobbyWaitElsewhere { on } => Input::Lobby(LobbyInput::WaitElsewhere(on)),
        PageInput::LobbyPauseInMenu { on } => Input::Lobby(LobbyInput::PauseInMenu(on)),
        PageInput::LobbyStart => Input::Join(JoinRequest::Lobby),
        PageInput::LobbyStop => Input::Lobby(LobbyInput::Stop),
        PageInput::SetPrimeOnly { on } => Input::SetPrimeOnly(on),
        PageInput::ReadLists { source } => Input::ReadLists(match source {
            SourceName::PoolFriends => Source::PoolFriends,
            SourceName::FriendsOfFriends => Source::FriendsOfFriends,
        }),
        PageInput::ClearPool { keep_prime } => Input::ClearPool { keep_prime },
        PageInput::ClearPoolFriends => Input::ClearPoolFriends,
        PageInput::ClearFof => Input::ClearFof,
        PageInput::SetListKey { key } => Input::SetListKey(key),
        PageInput::ExcludeServer { server, on } => Input::ExcludeServer {
            server: GameServerId::parse(&server)?,
            on,
        },
        PageInput::NotPrime { server, on } => Input::NotPrime {
            server: GameServerId::parse(&server)?,
            on,
        },
        PageInput::NewSearch { server } => Input::NewSearch {
            server: GameServerId::parse(&server)?,
        },
        PageInput::Focused { focused } => Input::Focused(focused),
        PageInput::CheckForUpdate => Input::CheckForUpdate,
        PageInput::InstallUpdate => Input::InstallUpdate,
    })
}

/// A map code as Steam writes them: short, letters, digits and `_` only.
fn valid_map(map: String) -> Option<String> {
    (!map.is_empty()
        && map.len() <= 64
        && map.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
    .then_some(map)
}

/// What the commands share: the loop's inbox and the last snapshot, as JSON.
pub struct Bridge {
    /// The loop's inbox.
    pub events: mpsc::UnboundedSender<Event>,
    /// The last snapshot.
    pub snapshot: Arc<Mutex<Option<serde_json::Value>>>,
    /// A check run opens no link (`CLAUDE.md`, "Safety").
    pub check_run: bool,
}

/// The last snapshot, for a page that has just loaded.
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri hands its state to a command by value"
)]
pub fn snapshot(bridge: tauri::State<'_, Bridge>) -> Option<serde_json::Value> {
    log::info!("the page asked for the snapshot");
    bridge
        .snapshot
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// What the user did. Values that make no sense are dropped.
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri hands its state and arguments to a command by value"
)]
pub fn send(bridge: tauri::State<'_, Bridge>, input: PageInput) {
    if let Some(input) = to_input(input) {
        let _ = bridge.events.send(Event::Input(Box::new(input)));
    }
}

/// Opens a link of the page, a help link or the releases page, if the allow-list lets it
/// out (07 C6). Says whether it went to Windows.
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri hands its state and arguments to a command by value"
)]
pub fn open_link(bridge: tauri::State<'_, Bridge>, url: String) -> bool {
    !bridge.check_run && opener::open(&url).is_ok()
}

/// An error of the page, into the app log, where it is redacted like every line (07 G6).
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri hands its arguments to a command by value"
)]
pub fn report_error(message: String) {
    let message: String = message.chars().take(MAX_PAGE_ERROR_CHARS).collect();
    log::warn!("page: {message}");
}

/// The longest page error kept: enough for a message and its place, not a flood.
const MAX_PAGE_ERROR_CHARS: usize = 500;

/// The app's version, for the footer (07 §2).
#[tauri::command]
#[must_use]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const ID: &str = "76561198000000001";

    fn read(value: serde_json::Value) -> Option<Input> {
        to_input(serde_json::from_value(value).ok()?)
    }

    // spec: 07 C3
    #[test]
    fn the_page_names_its_commands_and_their_values() {
        assert!(matches!(
            read(json!({ "type": "tokenInput", "text": "x" })),
            Some(Input::TokenInput(text)) if text == "x"
        ));
        assert!(matches!(
            read(json!({ "type": "join", "target": { "kind": "friend", "id": ID } })),
            Some(Input::Join(JoinRequest::Friend(_)))
        ));
        assert!(matches!(
            read(json!({ "type": "join", "target": { "kind": "friendOnMaps", "id": ID } })),
            Some(Input::Join(JoinRequest::FriendOnMaps(_, _)))
        ));
        assert!(matches!(
            read(json!({ "type": "join", "target": {
                "kind": "server", "server": "90071992547409921", "map": "de_dust2", "label": "Dust II 3 : 1"
            } })),
            Some(Input::Join(JoinRequest::Server { .. }))
        ));
        assert!(matches!(
            read(json!({ "type": "cancel", "id": "lobby-maps" })),
            Some(Input::Cancel(_))
        ));
        assert!(matches!(
            read(json!({ "type": "clearPool", "keepPrime": true })),
            Some(Input::ClearPool { keep_prime: true })
        ));
        assert!(matches!(
            read(json!({ "type": "setView", "view": "maps" })),
            Some(Input::SetView(View::Maps))
        ));
    }

    // spec: 07 C3, 09 LB-1, 09 LB-16
    #[test]
    fn the_page_names_the_lobby_s_commands() {
        assert!(matches!(
            read(json!({ "type": "lobbyMap", "map": "de_dust2" })),
            Some(Input::Lobby(LobbyInput::Map(map))) if map == "de_dust2"
        ));
        assert!(matches!(
            read(json!({ "type": "customFriendsAdd", "text": "a b" })),
            Some(Input::Custom(CustomInput::Add(text))) if text == "a b"
        ));
        assert!(matches!(
            read(json!({ "type": "customFriendsRemove", "ids": [ID] })),
            Some(Input::Custom(CustomInput::Remove(ids))) if ids.len() == 1
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyClearMaps" })),
            Some(Input::Lobby(LobbyInput::ClearMaps))
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyCheckAllMaps" })),
            Some(Input::Lobby(LobbyInput::CheckAllMaps))
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyMember", "id": ID })),
            Some(Input::Lobby(LobbyInput::Member(_)))
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyWaitElsewhere", "on": false })),
            Some(Input::Lobby(LobbyInput::WaitElsewhere(false)))
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyPauseInMenu", "on": true })),
            Some(Input::Lobby(LobbyInput::PauseInMenu(true)))
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyStart" })),
            Some(Input::Join(JoinRequest::Lobby))
        ));
        assert!(matches!(
            read(json!({ "type": "lobbyStop" })),
            Some(Input::Lobby(LobbyInput::Stop))
        ));
        for value in [
            json!({ "type": "lobbyMap", "map": "de_dust2; quit" }),
            json!({ "type": "lobbyMember", "id": "123" }),
            json!({ "type": "togglePin", "map": "de_dust2" }),
            json!({ "type": "join", "target": { "kind": "pinned" } }),
        ] {
            assert!(read(value.clone()).is_none(), "{value}");
        }
    }

    // spec: 07 C3, 04 §7.7, 04 §8.6
    #[test]
    fn the_page_names_exclude_server_and_not_prime() {
        assert!(matches!(
            read(json!({ "type": "excludeServer", "server": "90071992547409921", "on": true })),
            Some(Input::ExcludeServer { on: true, .. })
        ));
        assert!(matches!(
            read(json!({ "type": "notPrime", "server": "90071992547409921", "on": false })),
            Some(Input::NotPrime { on: false, .. })
        ));
        assert!(read(json!({ "type": "excludeServer", "server": "x", "on": true })).is_none());
        assert!(matches!(
            read(json!({ "type": "newSearch", "server": "90071992547409921" })),
            Some(Input::NewSearch { .. })
        ));
        assert!(read(json!({ "type": "newSearch", "server": "x" })).is_none());
    }

    // spec: 07 L4, 02 AP-1
    #[test]
    fn the_page_names_its_three_tabs() {
        for (name, view) in [
            ("friends", View::Friends),
            ("maps", View::Maps),
            ("account", View::Account),
        ] {
            assert!(
                matches!(read(json!({ "type": "setView", "view": name })), Some(Input::SetView(read)) if read == view),
                "{name}"
            );
        }
    }

    // spec: 07 C4
    #[test]
    fn values_that_make_no_sense_are_dropped() {
        for value in [
            json!({ "type": "join", "target": { "kind": "friend", "id": "123" } }),
            json!({ "type": "join", "target": { "kind": "map", "map": "de_dust2 +exec x" } }),
            json!({ "type": "cancel", "id": "nothing" }),
            json!({ "type": "setLanguage", "language": "de" }),
            json!({ "type": "tokenInput", "text": "x", "extra": 1 }),
            json!({ "type": "noSuchThing" }),
            json!({ "type": "customFriendsRemove", "ids": [ID, "123"] }),
            // 02 §15: the fake friends are gone, and so are their commands and their tab.
            json!({ "type": "addFakeFriend", "text": ID }),
            json!({ "type": "removeFakeFriend", "id": ID }),
            json!({ "type": "setView", "view": "fakeFriends" }),
        ] {
            assert!(read(value.clone()).is_none(), "{value}");
        }
    }
}
