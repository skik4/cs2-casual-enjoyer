//! The Friends tab's rows (02 §12 to §14): who is listed, and the facts each row draws its
//! second line and button from. The page orders the rows by name and filters them (02 FL-2,
//! FL-4), and maps the facts to the button and its reason (02 RW table).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::join::{JoinId, Joins, Status};
use crate::lobby::Member;
use crate::location::Location;
use crate::maps::labels::MapNames;
use crate::steam::avatar::AvatarSize;
use crate::steam::presence::{Account, GameServerId, Presence, is_match_over};
use crate::steam_id::SteamId64;

/// One row (02 §13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one fact of 02 §13, read on its own"
)]
pub struct FriendRow {
    /// The account id, as text.
    pub steam_id: String,
    /// The persona name; the id for a placeholder (02 RW-2).
    pub name: String,
    /// The full-size picture; none for the drawn silhouette (02 RW-1).
    pub avatar: Option<String>,
    /// Steam showed nothing of the player: the row stands in for them (02 FL-3).
    pub placeholder: bool,
    /// In casual (02, Terms).
    pub casual: bool,
    /// On the user's own server: shown, but not joinable (02 RW-7).
    pub here: bool,
    /// In casual on a server that is not one of Valve's, by the one official test of
    /// [`Presence`]: shown, but not joinable (02 RW-10; owner, 2026-12-16).
    pub community: bool,
    /// The map's name, in casual with a map (02 RW-3).
    pub map: Option<String>,
    /// The score without brackets, in casual (02 RW-3).
    pub score: Option<String>,
    /// Steam's status text otherwise; none reads "Not in CS2".
    pub status: Option<String>,
    /// The row's join, running or just landed.
    pub join: Option<JoinStatus>,
    /// That join is one on the lobby maps: the map square is lit (02 JC-4).
    pub join_on_maps: bool,
    /// A lobby member: the in-lobby square is on (09 LB-1).
    pub in_lobby: bool,
    /// On the lobby server (09 LB-16).
    pub lobby_server: bool,
}

/// What the rows read of the lobby (09 LB-10, LB-16).
#[derive(Debug, Clone, Copy, Default)]
pub struct RowLobby<'a> {
    /// The members.
    pub members: &'a [SteamId64],
    /// The lobby server, while the search runs.
    pub server: Option<GameServerId>,
}

/// A row's join, as its label and button show it (02 §13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum JoinStatus {
    /// Waiting for a slot.
    Waiting,
    /// A connect is out.
    Connecting,
    /// The target left casual.
    Missing,
    /// A join on the lobby maps waits for the friend to play one (02 JC-4).
    WaitingMap,
    /// On the server.
    Joined,
}

impl JoinStatus {
    /// The status a row shows; none for an attempt that has ended.
    #[must_use]
    pub const fn of(status: Status) -> Option<Self> {
        match status {
            Status::Waiting => Some(Self::Waiting),
            Status::Connecting => Some(Self::Connecting),
            Status::Missing => Some(Self::Missing),
            Status::WaitingMap => Some(Self::WaitingMap),
            Status::Joined => Some(Self::Joined),
            Status::Cancelled => None,
        }
    }
}

/// What the rounds said of the friends.
#[derive(Debug, Clone, Default)]
pub struct Roster {
    /// The last round's answers: an id Steam did not answer is absent (02 AR-6).
    answer: BTreeMap<SteamId64, Option<Account>>,
    /// What each friend showed the last time they were listed (02 FL-3).
    last_listed: HashMap<SteamId64, Account>,
    /// A round has answered at least once.
    answered: bool,
}

impl Roster {
    /// A round's answer (02 AR-5, AR-6).
    pub fn take(&mut self, answer: &BTreeMap<SteamId64, Option<Account>>) {
        self.answer.clone_from(answer);
        self.answered = true;
        for (id, account) in answer {
            if let Some(account) = account
                && Presence::of(account).in_supported_mode
            {
                self.last_listed.insert(*id, account.clone());
            }
        }
    }

    /// What the last round said of a player Steam answered about (02 CF-7).
    #[must_use]
    pub fn seen(&self, id: SteamId64) -> Option<&Account> {
        self.answer.get(&id).and_then(Option::as_ref)
    }

    /// Whether a round has answered, so an empty list may say so (02 FL-6).
    #[must_use]
    pub const fn answered(&self) -> bool {
        self.answered
    }

    /// The names of the friends in casual on each server, in the friends list's order, for
    /// the Servers tab's server rows (04 §10.5). A name is the row's own (02 RW-2).
    #[must_use]
    pub fn names_by_server(&self, friends: &[SteamId64]) -> HashMap<GameServerId, Vec<String>> {
        let mut on: HashMap<GameServerId, Vec<String>> = HashMap::new();
        for id in friends {
            let Some(Some(account)) = self.answer.get(id) else {
                continue;
            };
            let presence = Presence::of(account);
            if let (true, Some(server)) = (presence.in_supported_mode, presence.server_id) {
                on.entry(server).or_default().push(name_of(*id, account));
            }
        }
        on
    }

    /// The Friends tab's rows (02 FL-1, FL-3; 09 LB-10): friends in casual, friends in CS2
    /// outside casual, friends whose join runs, and lobby members wherever they are.
    #[must_use]
    pub fn friend_rows(
        &self,
        friends: &[SteamId64],
        joins: &Joins,
        location: &Location,
        names: &MapNames,
        lobby: RowLobby<'_>,
    ) -> Vec<FriendRow> {
        friends
            .iter()
            .filter_map(|id| {
                let join = JoinId::Friend(*id);
                let account = self.answer.get(id).and_then(Option::as_ref);
                let casual = account.is_some_and(|account| Presence::of(account).in_supported_mode);
                let member = lobby.members.contains(id);
                let mut shown = if casual {
                    row(*id, account, location, joins, names)
                } else if joins.is_running(&join)
                    || member
                    || account.is_some_and(|account| Presence::of(account).in_cs2)
                {
                    // Listed while in CS2 outside casual, so they can be put into the lobby
                    // (02 FL-1, 09 LB-10; owner, 2026-12-15), and kept while the join runs or
                    // while a member: the fresh presence while Steam still shows them in
                    // CS2, else what they showed when last listed, else a placeholder;
                    // never in casual or joinable.
                    let seen = account
                        .filter(|account| Presence::of(account).in_cs2)
                        .or_else(|| self.last_listed.get(id));
                    let mut kept = match seen {
                        Some(account) => row(*id, Some(account), location, joins, names),
                        None => {
                            placeholder(*id, joins.view(&join).and_then(|view| view.name), joins)
                        }
                    };
                    kept.casual = false;
                    kept.here = false;
                    kept.community = false;
                    kept
                } else {
                    return None;
                };
                shown.in_lobby = member;
                shown.lobby_server = shown.casual
                    && lobby.server.is_some()
                    && account.and_then(|account| Presence::of(account).server_id) == lobby.server;
                Some(shown)
            })
            .collect()
    }

    /// Where a member is, from the last round's answer; none while Steam has not answered
    /// for them (09 LB-2).
    #[must_use]
    pub fn member(&self, id: SteamId64) -> Option<Member> {
        let account = self.answer.get(&id)?.as_ref()?;
        let presence = Presence::of(account);
        Some(Member {
            id,
            casual: presence.in_supported_mode,
            server: presence.server_id,
            over: presence.score.as_deref().is_some_and(is_match_over),
            connect: presence.connect.is_some(),
            official: presence.official,
            map: presence.map,
        })
    }

    /// A friend's name as their row shows it (02 RW-2), the id while Steam has not named
    /// them.
    #[must_use]
    pub fn name(&self, id: SteamId64) -> String {
        match self.answer.get(&id).and_then(Option::as_ref) {
            Some(account) => name_of(id, account),
            None => self
                .last_listed
                .get(&id)
                .map_or_else(|| id.to_string(), |account| name_of(id, account)),
        }
    }

    /// A friend's score as their row shows it, without brackets (02 RW-3).
    #[must_use]
    pub fn score(&self, id: SteamId64) -> Option<String> {
        let account = self.answer.get(&id)?.as_ref()?;
        Presence::of(account).score.as_deref().map(bare_score)
    }
}

/// A score without its brackets: "[ 3 : 1 ]" reads "3 : 1" (02 RW-3).
fn bare_score(score: &str) -> String {
    score
        .trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())
        .to_owned()
}

/// A row from Steam's answer (02 RW-1 to RW-3, §13's facts).
fn row(
    id: SteamId64,
    account: Option<&Account>,
    location: &Location,
    joins: &Joins,
    names: &MapNames,
) -> FriendRow {
    let Some(account) = account else {
        return placeholder(id, None, joins);
    };
    let presence = Presence::of(account);
    let casual = presence.in_supported_mode;
    let here = casual && location.server.is_some() && location.server == presence.server_id;
    let in_map = casual && presence.map.is_some();
    FriendRow {
        steam_id: id.to_string(),
        name: name_of(id, account),
        avatar: account.avatar.map(|avatar| avatar.url(AvatarSize::Full)),
        placeholder: false,
        casual,
        here,
        community: casual && !presence.official,
        map: presence
            .map
            .as_deref()
            .filter(|_| in_map)
            .map(|map| names.label(map)),
        score: presence.score.as_deref().filter(|_| in_map).map(bare_score),
        status: if in_map {
            None
        } else {
            account.rich_presence.status().map(str::to_owned)
        },
        join: join_status(id, joins),
        join_on_maps: join_on_maps(id, joins),
        in_lobby: false,
        lobby_server: false,
    }
}

/// The persona name; the id when Steam gave none (02 RW-2).
fn name_of(id: SteamId64, account: &Account) -> String {
    if account.persona_name.is_empty() {
        id.to_string()
    } else {
        account.persona_name.clone()
    }
}

/// A row for a player Steam showed nothing of (02 FL-3): named after the attempt, or by the
/// id; the silhouette; not in CS2.
fn placeholder(id: SteamId64, name: Option<String>, joins: &Joins) -> FriendRow {
    FriendRow {
        steam_id: id.to_string(),
        name: name.unwrap_or_else(|| id.to_string()),
        avatar: None,
        placeholder: true,
        casual: false,
        here: false,
        community: false,
        map: None,
        score: None,
        status: None,
        join: join_status(id, joins),
        join_on_maps: join_on_maps(id, joins),
        in_lobby: false,
        lobby_server: false,
    }
}

/// The row's join is one on the lobby maps (02 JC-4).
fn join_on_maps(id: SteamId64, joins: &Joins) -> bool {
    joins
        .view(&JoinId::Friend(id))
        .is_some_and(|view| view.maps.is_some() && JoinStatus::of(view.status).is_some())
}

fn join_status(id: SteamId64, joins: &Joins) -> Option<JoinStatus> {
    joins
        .view(&JoinId::Friend(id))
        .and_then(|view| JoinStatus::of(view.status))
}
