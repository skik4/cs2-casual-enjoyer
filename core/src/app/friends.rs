//! The Friends and Fake Friends tabs' rows (02 §12 to §15): who is listed, and the slot
//! facts each row draws its label and button from. The page orders the rows by name and
//! filters them (02 FL-2, FL-4), and maps the facts to labels and buttons (02 RW table).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::join::{JoinId, Joins, Status};
use crate::location::Location;
use crate::maps::labels::map_label;
use crate::steam::avatar::AvatarSize;
use crate::steam::presence::{Account, Presence};
use crate::steam_id::SteamId64;

/// One row (02 §13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one slot fact of 02 §13, read on its own"
)]
pub struct FriendRow {
    /// The account id, as text.
    pub steam_id: String,
    /// The persona name; the id for a placeholder (02 RW-2).
    pub name: String,
    /// The full-size picture; none for the drawn silhouette (02 RW-1).
    pub avatar: Option<String>,
    /// Steam showed nothing of the player: the row stands in for them (02 FL-3, FF-5).
    pub placeholder: bool,
    /// In casual (02, Terms).
    pub casual: bool,
    /// A free slot: in casual with a checked connect (02, Terms).
    pub free: bool,
    /// On the user's own server: shown, but not joinable (02 RW-7).
    pub here: bool,
    /// The map's name, in casual with a map (02 RW-3).
    pub map: Option<String>,
    /// The score without brackets, in casual (02 RW-3).
    pub score: Option<String>,
    /// Steam's status text otherwise; none reads "Not in CS2".
    pub status: Option<String>,
    /// The row's join, running or just landed.
    pub join: Option<JoinStatus>,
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
            Status::Joined => Some(Self::Joined),
            Status::Cancelled => None,
        }
    }
}

/// What the rounds said of the friends and fake friends.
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

    /// A fake friend removed: their row goes at once, before the next round (02 FF-8).
    pub fn forget(&mut self, id: SteamId64) {
        self.answer.remove(&id);
        self.last_listed.remove(&id);
    }

    /// Whether a round has answered, so an empty list may say so (02 FL-6).
    #[must_use]
    pub const fn answered(&self) -> bool {
        self.answered
    }

    /// The Friends tab's rows (02 FL-1, FL-3): friends in casual, and friends whose join
    /// runs; never a fake friend.
    #[must_use]
    pub fn friend_rows(
        &self,
        friends: &[SteamId64],
        fake: &[SteamId64],
        joins: &Joins,
        location: &Location,
    ) -> Vec<FriendRow> {
        friends
            .iter()
            .filter(|id| !fake.contains(id))
            .filter_map(|id| {
                let join = JoinId::Friend(*id);
                let account = self.answer.get(id).and_then(Option::as_ref);
                let casual = account.is_some_and(|account| Presence::of(account).in_supported_mode);
                if casual {
                    return Some(row(*id, account, location, joins));
                }
                if !joins.is_running(&join) {
                    return None;
                }
                // Kept while the join runs: the fresh presence while Steam still shows them
                // in CS2, else what they showed when last listed, else a placeholder; never
                // in casual or joinable.
                let shown = account
                    .filter(|account| Presence::of(account).in_cs2)
                    .or_else(|| self.last_listed.get(id));
                let mut kept = match shown {
                    Some(account) => row(*id, Some(account), location, joins),
                    None => placeholder(*id, joins.view(&join).and_then(|view| view.name), joins),
                };
                kept.casual = false;
                kept.free = false;
                kept.here = false;
                Some(kept)
            })
            .collect()
    }

    /// The Fake Friends tab's rows (02 FF-5, FF-6): every fake friend, a placeholder when
    /// Steam shows nothing of them.
    #[must_use]
    pub fn fake_rows(
        &self,
        fake: &[SteamId64],
        joins: &Joins,
        location: &Location,
    ) -> Vec<FriendRow> {
        fake.iter()
            .map(|id| match self.answer.get(id).and_then(Option::as_ref) {
                Some(account) if Presence::of(account).in_cs2 => {
                    row(*id, Some(account), location, joins)
                }
                _ => placeholder(*id, None, joins),
            })
            .collect()
    }
}

/// A row from Steam's answer (02 RW-1 to RW-3, §13 slot facts).
fn row(id: SteamId64, account: Option<&Account>, location: &Location, joins: &Joins) -> FriendRow {
    let Some(account) = account else {
        return placeholder(id, None, joins);
    };
    let presence = Presence::of(account);
    let casual = presence.in_supported_mode;
    let here = casual && location.server.is_some() && location.server == presence.server_id;
    let in_map = casual && presence.map.is_some();
    FriendRow {
        steam_id: id.to_string(),
        name: if account.persona_name.is_empty() {
            id.to_string()
        } else {
            account.persona_name.clone()
        },
        avatar: account.avatar.map(|avatar| avatar.url(AvatarSize::Full)),
        placeholder: false,
        casual,
        free: casual && presence.connect.is_some(),
        here,
        map: presence.map.as_deref().filter(|_| in_map).map(map_label),
        score: presence.score.as_deref().filter(|_| in_map).map(|score| {
            score
                .trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())
                .to_owned()
        }),
        status: if in_map {
            None
        } else {
            account.rich_presence.status().map(str::to_owned)
        },
        join: join_status(id, joins),
    }
}

/// A row for a player Steam showed nothing of (02 FL-3, FF-5): named after the attempt, or
/// by the id; the silhouette; not in CS2.
fn placeholder(id: SteamId64, name: Option<String>, joins: &Joins) -> FriendRow {
    FriendRow {
        steam_id: id.to_string(),
        name: name.unwrap_or_else(|| id.to_string()),
        avatar: None,
        placeholder: true,
        casual: false,
        free: false,
        here: false,
        map: None,
        score: None,
        status: None,
        join: join_status(id, joins),
    }
}

fn join_status(id: SteamId64, joins: &Joins) -> Option<JoinStatus> {
    joins
        .view(&JoinId::Friend(id))
        .and_then(|view| JoinStatus::of(view.status))
}
