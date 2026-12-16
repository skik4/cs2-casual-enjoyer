//! What the page draws: one snapshot of the app, sent after every change. It carries facts
//! and text keys, never a token or a key (02 §2; owner's decision of 2026-11-07); the page
//! puts the words in the user's language.

use std::collections::BTreeMap;

use serde::Serialize;

use super::App;
use super::account::{Expiry, FieldLook, Panel};
use super::friends::{FriendRow, JoinStatus, RowLobby};
use super::joining::LaunchPhase;
use crate::credential::CredentialKind;
use crate::gsi_state::{Indicator, indicator};
use crate::join::JoinId;
use crate::steam::avatar::AvatarSize;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// The whole app as the page draws it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The language picked, `en` or `ru`; none until the user picks one (07 I3).
    pub language: Option<&'static str>,
    /// The tutorial was finished or skipped: it does not start by itself (07 T2).
    pub tutorial_done: bool,
    /// The account panel or bar.
    pub account: AccountView,
    /// The custom friends on Settings (02 CF-1, CF-7).
    pub custom: super::CustomView,
    /// The Friends tab's rows, unordered.
    pub friends: Vec<FriendRow>,
    /// A round has answered with a friends list loaded, so an empty list says so (02 FL-6).
    pub friends_loaded: bool,
    /// Every running attempt and every one in its JOINED display, in the order they started
    /// (03 §10). The state block shows the last (03 §11; owner's answer of 2026-11-27).
    pub joins: Vec<JoinView>,
    /// The CS2 launch, which the state block draws (03 §3, 05 §10.4).
    pub launch: Option<LaunchView>,
    /// The footer's offer is asking Steam: its control reads as busy (05 §10.5).
    pub launch_offer_busy: bool,
    /// The footer's GSI indicator (05 §6).
    pub gsi: &'static str,
    /// The notification shown (02 §17).
    pub notification: Option<Notification>,
    /// The Maps tab (04 §10).
    pub maps: super::MapsView,
    /// The lobby (09).
    pub lobby: super::LobbyView,
    /// The footer's update notice (07 §10).
    pub update: UpdateView,
}

/// The footer's update notice (07 §10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    /// `off`, `idle`, `checking`, `available`, `failed`, `downloading`, `waiting`, `ready`
    /// or `installing`; an automatic check reads `idle`, since the user sees nothing of it
    /// (07 U13, U16).
    pub phase: &'static str,
    /// The version on offer.
    pub version: Option<String>,
    /// Bytes in, while downloading.
    pub transferred: Option<u64>,
    /// Bytes in all, once known.
    pub total: Option<u64>,
    /// The answer to the user's own check, `latest` or `failed`, with a serial (07 U16).
    pub answer: Option<Keyed>,
}

/// The Account tab: its profile, or its setup (02 §16).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one fact the panel draws on its own"
)]
pub struct AccountView {
    /// `setup`, `working` or `editing` (02 AP-1): the setup with no Close, the profile, or
    /// the setup with Close.
    pub panel: &'static str,
    /// The account id in use (02 SI-1).
    pub steam_id: Option<String>,
    /// The saved account id, which the id field shows at the start.
    pub saved_steam_id: Option<String>,
    /// An id the field takes now: a resolved profile name (02 SI-4). The serial tells a new
    /// fill from the last.
    pub steam_id_fill: Option<Keyed>,
    /// The persona name, once Steam has named the account (02 AP-5).
    pub name: Option<String>,
    /// The medium picture (02 AP-6).
    pub avatar: Option<String>,
    /// `token` or `key`, for the credential in use.
    pub kind: Option<&'static str>,
    /// When the token in use expires, in ms.
    pub expires_at: Option<i64>,
    /// The token line's state (02 EX-2, RJ-3): `ok`, `warn`, `expired` or `turnedDown`. The
    /// app wakes as it changes, so a snapshot never carries a stale one (02 EX-3).
    pub state: &'static str,
    /// The saved credential, for the token field's placeholder (02 §2, 1.0).
    pub saved_kind: Option<&'static str>,
    /// When the saved token expires, in ms.
    pub saved_expires_at: Option<i64>,
    /// The token field's look (02 VA-5).
    pub token_look: &'static str,
    /// The id field's look (02 VA-4).
    pub steam_id_look: &'static str,
    /// Load is enabled (02 VA-3).
    pub load_enabled: bool,
    /// A load runs (02 LD-5).
    pub loading: bool,
    /// A profile name is being resolved (02 SI-4).
    pub resolving: bool,
}

/// A text key with a serial, so the page can tell a new one from the one it shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Keyed {
    /// The serial.
    pub serial: u64,
    /// The key, or the value.
    pub value: String,
}

/// One attempt, as the state block shows it (03 §11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinView {
    /// The attempt's id, as the journal writes it; Cancel sends it back.
    pub id: String,
    /// `friend`, `map` or `server`.
    pub kind: &'static str,
    /// The friend's id, the map's code or the server's id: the row the block reads the
    /// name's fallbacks and the place from.
    pub target: Option<String>,
    /// The attempt's own name: the friend's Steam name, or the label.
    pub name: Option<String>,
    /// Its status.
    pub status: JoinStatus,
    /// A friend join on the lobby maps: their names, which the block's sentence lists
    /// while it waits for one (02 JC-4); empty for any other join.
    pub maps: Vec<String>,
}

/// The CS2 launch, which the state block draws (03 §3, 05 §10.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchView {
    /// What it shows.
    pub phase: LaunchPhase,
    /// A join waits on it; otherwise it is the footer's offer.
    pub for_join: bool,
}

/// A notification's kind (02 §17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NotificationKind {
    /// An error.
    Error,
    /// The privacy warning (02 NT-6).
    Privacy,
}

/// The notification shown; a new one replaces it (02 §17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    /// Tells a new notification from the one shown.
    pub serial: u64,
    /// Its kind.
    pub kind: NotificationKind,
    /// Its text keys, joined by ". " (02 LD-3).
    pub keys: Vec<&'static str>,
    /// The values the texts name.
    pub params: BTreeMap<&'static str, String>,
}

impl Notification {
    /// An error.
    #[must_use]
    pub fn error(serial: u64, keys: &[&'static str], params: Vec<(&'static str, String)>) -> Self {
        Self {
            serial,
            kind: NotificationKind::Error,
            keys: keys.to_vec(),
            params: params.into_iter().collect(),
        }
    }

    /// The privacy warning, linking to the settings of `user` (02 NT-6).
    #[must_use]
    pub fn privacy(serial: u64, user: SteamId64) -> Self {
        Self {
            serial,
            kind: NotificationKind::Privacy,
            keys: vec!["notice.privacy"],
            params: BTreeMap::from([("steamId", user.to_string())]),
        }
    }
}

const fn look(look: FieldLook) -> &'static str {
    match look {
        FieldLook::Empty => "empty",
        FieldLook::Invalid => "invalid",
        FieldLook::Expired => "expired",
        FieldLook::Valid => "valid",
    }
}

const fn kind(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::Token => "token",
        CredentialKind::Key => "key",
    }
}

const fn indicator_name(indicator: Indicator) -> &'static str {
    match indicator {
        Indicator::Active => "active",
        Indicator::OtherAccount => "otherAccount",
        Indicator::Restart => "restart",
        Indicator::Waiting => "waiting",
        Indicator::Unavailable => "unavailable",
        Indicator::Error => "error",
    }
}

/// Reads an attempt's id as the journal and the bar write it (03 §1).
#[must_use]
pub fn parse_join_id(text: &str) -> Option<JoinId> {
    match text {
        "lobby-maps" => return Some(JoinId::LobbyMaps),
        "lobby-server" => return Some(JoinId::LobbyServer),
        _ => {}
    }
    if let Some(map) = text.strip_prefix("map-") {
        return (!map.is_empty()).then(|| JoinId::Map(map.to_owned()));
    }
    if let Some(server) = text.strip_prefix("srv-") {
        return crate::steam::presence::GameServerId::parse(server).map(JoinId::Server);
    }
    SteamId64::parse(text).map(JoinId::Friend)
}

impl App {
    /// The snapshot at `now`.
    #[must_use]
    pub fn snapshot(&self, now: UnixMs) -> Snapshot {
        let location = self.location(now);
        let lobby_server = self.lobby_server_id(now);
        Snapshot {
            language: self.settings.language.map(crate::settings::Language::code),
            tutorial_done: self.settings.tutorial_done,
            account: self.account_view(now),
            custom: self.custom_view(),
            friends: self.roster.friend_rows(
                self.account.friends(),
                &self.joins,
                &location,
                self.casual.names(),
                RowLobby {
                    members: self.lobby.members(),
                    server: lobby_server,
                },
            ),
            friends_loaded: self.account.has_friends() && self.roster.answered(),
            joins: self.join_views(),
            launch: self.launch.phase().map(|phase| LaunchView {
                phase,
                for_join: self.launch.for_join(),
            }),
            launch_offer_busy: self.launch.offer_busy(),
            gsi: indicator_name(indicator(
                now,
                &self.gsi,
                &self.log,
                self.gsi_setup,
                self.account.steam_id(),
            )),
            notification: self.notification.clone(),
            maps: self.maps_view(now, &location, lobby_server),
            lobby: self.lobby_view(now),
            update: self.update_view(),
        }
    }

    fn update_view(&self) -> UpdateView {
        use crate::update::{Phase, UserAnswer};
        let (phase, version, transferred, total) = match self.updater.phase() {
            Phase::Off => ("off", None, None, None),
            Phase::Idle | Phase::Checking { by_user: false } => ("idle", None, None, None),
            Phase::Checking { by_user: true } => ("checking", None, None, None),
            Phase::Available { version, failed } => (
                if *failed { "failed" } else { "available" },
                Some(version.clone()),
                None,
                None,
            ),
            Phase::Downloading {
                version,
                transferred,
                total,
            } => (
                "downloading",
                Some(version.clone()),
                Some(*transferred),
                *total,
            ),
            Phase::WaitingForJoins { version } => ("waiting", Some(version.clone()), None, None),
            Phase::Ready { version } => ("ready", Some(version.clone()), None, None),
            Phase::Installing { version } => ("installing", Some(version.clone()), None, None),
        };
        UpdateView {
            phase,
            version,
            transferred,
            total,
            answer: self.updater.answer().map(|(serial, answer)| Keyed {
                serial,
                value: match answer {
                    UserAnswer::Latest => "latest",
                    UserAnswer::Failed => "failed",
                }
                .to_owned(),
            }),
        }
    }

    fn account_view(&self, now: UnixMs) -> AccountView {
        let account = &self.account;
        let expires_at = account.expires_at();
        // 02 EX-2, RJ-3: the core's answer alone; the page words it and never decides it.
        let state = if account.turned_down() {
            "turnedDown"
        } else {
            match account.expiry(now) {
                Some(Expiry::Expired) => "expired",
                Some(Expiry::LastHour) => "warn",
                Some(Expiry::Fresh) | None => "ok",
            }
        };
        let saved = account.saved_credential();
        let me = self.me.as_ref();
        AccountView {
            panel: match account.panel(now) {
                Panel::Setup => "setup",
                Panel::Working => "working",
                Panel::Editing => "editing",
            },
            steam_id: account.steam_id().map(|id| id.to_string()),
            saved_steam_id: account.saved_steam_id().map(|id| id.to_string()),
            steam_id_fill: self.steam_id_fill.as_ref().map(|(serial, id)| Keyed {
                serial: *serial,
                value: id.to_string(),
            }),
            name: me
                .map(|me| me.persona_name.clone())
                .filter(|name| !name.is_empty()),
            avatar: me
                .and_then(|me| me.avatar)
                .map(|avatar| avatar.url(AvatarSize::Medium)),
            kind: account.kind().map(kind),
            expires_at: expires_at.map(|at| at.0),
            state,
            saved_kind: saved.map(|(saved, _)| kind(saved)),
            saved_expires_at: saved.and_then(|(_, at)| at).map(|at| at.0),
            token_look: look(account.token_look(now)),
            steam_id_look: look(account.steam_id_look()),
            load_enabled: account.load_enabled(now),
            loading: account.loading(),
            resolving: account.resolving(),
        }
    }

    /// The attempts the window shows, in the order they started: a new start for an id
    /// whose attempt was cancelled comes after the others, though the engine keeps it in
    /// the old one's place.
    fn join_views(&self) -> Vec<JoinView> {
        let mut views = self.joins.views();
        views.sort_by_key(|view| view.number);
        views
            .into_iter()
            .filter_map(|view| {
                let status = JoinStatus::of(view.status)?;
                let (kind, target) = match &view.join {
                    JoinId::Friend(id) => ("friend", Some(id.to_string())),
                    JoinId::Map(map) => ("map", Some(map.clone())),
                    JoinId::Server(server) => ("server", Some(server.to_string())),
                    // The lobby's attempts show in its own block (09 LB-3, LB-9).
                    JoinId::LobbyMaps | JoinId::LobbyServer => return None,
                };
                Some(JoinView {
                    id: view.join.to_string(),
                    kind,
                    target,
                    name: view.name,
                    status,
                    maps: view
                        .maps
                        .iter()
                        .flatten()
                        .map(|map| self.casual.names().label(map))
                        .collect(),
                })
            })
            .collect()
    }
}
