//! The custom friends (02 §15, CF-1 to CF-8; owner, 2026-12-15): people the user adds by
//! account id or profile link on Settings, for a friends list Steam keeps private. They are
//! friends in every other respect, so this module only adds and removes them; the rest of
//! the app reads them through [`super::account::Account::friends`].

use serde::Serialize;

use super::account::CustomAdd;
use super::{App, Effect};
use crate::credential::{Credential, Secret};
use crate::join::JoinId;
use crate::profile_link::{ProfileLink, parse};
use crate::steam::answers::Vanity;
use crate::steam::avatar::AvatarSize;
use crate::steam::requests::SteamError;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// The custom friends' inputs (02 CF-3, CF-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustomInput {
    /// Add: the field's whole text, one entry or many.
    Add(String),
    /// Remove: the ids checked in the Edit window.
    Remove(Vec<SteamId64>),
}

/// The custom friends as Settings draws them (02 CF-1, CF-3, CF-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomView {
    /// An account is saved, so friends can be added (CF-1).
    pub usable: bool,
    /// The custom friends, in the order added.
    pub friends: Vec<CustomFriend>,
    /// The last add's outcome, while it is the last.
    pub outcome: Option<CustomOutcome>,
}

/// One custom friend in the Edit window (02 CF-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFriend {
    /// The account id.
    pub steam_id: String,
    /// The name Steam gave, once it has answered.
    pub name: Option<String>,
    /// The picture, once Steam has answered.
    pub avatar: Option<String>,
}

/// What an add did, counted by reason (02 CF-3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomOutcome {
    /// The add's serial: the page puts [`Self::back`] into the field once per add.
    pub serial: u64,
    /// Profile names still being resolved; the outcome is final at none.
    pub resolving: usize,
    /// Put into the list.
    pub added: usize,
    /// The user's own account.
    pub own: usize,
    /// A friend already, from Steam or added before.
    pub listed: usize,
    /// Neither a 17-digit account id nor a profile link.
    pub unreadable: usize,
    /// A `/id/` link with no key to resolve it.
    pub no_key: usize,
    /// A `/id/` link Steam knows no profile for.
    pub not_found: usize,
    /// A `/id/` link Steam did not answer about.
    pub failed: usize,
    /// The entries not added for a reason the user can fix, which go back into the field.
    pub back: Vec<String>,
}

/// The last add, and the account it was for: an answer that comes after another account
/// loaded is dropped (CF-5).
#[derive(Debug, Clone, Default)]
pub struct CustomAdds {
    outcome: Option<CustomOutcome>,
    owner: Option<SteamId64>,
}

impl App {
    /// A custom friends input (02 CF-3, CF-7, CF-8).
    pub(super) fn custom_input(&mut self, now: UnixMs, input: CustomInput, out: &mut Vec<Effect>) {
        if self.tutorial || self.account.saved_steam_id().is_none() {
            return;
        }
        match input {
            CustomInput::Add(text) => self.custom_add(now, &text, out),
            CustomInput::Remove(ids) => self.custom_remove(now, &ids, out),
        }
    }

    /// An add while names of the last one are still being read joins it: the counts add
    /// up, and what goes back goes back once every name is read (CF-3).
    fn custom_add(&mut self, now: UnixMs, text: &str, out: &mut Vec<Effect>) {
        let owner = self.account.saved_steam_id();
        let mut outcome = match self.custom.outcome.take() {
            Some(last) if last.resolving > 0 && self.custom.owner == owner => last,
            _ => CustomOutcome {
                serial: self.number(),
                ..CustomOutcome::default()
            },
        };
        let serial = outcome.serial;
        self.custom.owner = owner;
        let key = self.name_key();
        for entry in entries(text) {
            let id = SteamId64::parse(entry).or_else(|| match parse(entry) {
                Some(ProfileLink::Profile(id)) => Some(id),
                Some(ProfileLink::Vanity(name)) => {
                    if let Some(key) = key.clone() {
                        outcome.resolving += 1;
                        out.push(Effect::ResolveCustomName {
                            serial,
                            key,
                            entry: entry.to_owned(),
                            name,
                        });
                    } else {
                        outcome.no_key += 1;
                        outcome.back.push(entry.to_owned());
                    }
                    None
                }
                Some(ProfileLink::Unrecognized) | None => {
                    outcome.unreadable += 1;
                    outcome.back.push(entry.to_owned());
                    None
                }
            });
            if let Some(id) = id {
                self.custom_put(&mut outcome, id);
            }
        }
        self.custom.outcome = Some(outcome);
        self.custom_saved(now, out);
    }

    /// A profile name of an add, resolved or not (02 CF-2). An answer for an add that is no
    /// longer the last, or for an account that is no longer the saved one, is dropped.
    pub(super) fn custom_name(
        &mut self,
        now: UnixMs,
        serial: u64,
        entry: String,
        result: Result<Vanity, SteamError>,
        out: &mut Vec<Effect>,
    ) {
        if self.custom.owner != self.account.saved_steam_id() {
            self.custom = CustomAdds::default();
            return;
        }
        let Some(mut outcome) = self
            .custom
            .outcome
            .take_if(|outcome| outcome.serial == serial && outcome.resolving > 0)
        else {
            return;
        };
        outcome.resolving -= 1;
        match result {
            Ok(Vanity::Found(id)) => self.custom_put(&mut outcome, id),
            Ok(Vanity::NoMatch) => {
                outcome.not_found += 1;
                outcome.back.push(entry);
            }
            Err(_) => {
                outcome.failed += 1;
                outcome.back.push(entry);
            }
        }
        self.custom.outcome = Some(outcome);
        self.custom_saved(now, out);
    }

    fn custom_put(&mut self, outcome: &mut CustomOutcome, id: SteamId64) {
        match self.account.add_custom(id) {
            CustomAdd::Added => outcome.added += 1,
            CustomAdd::Own => outcome.own += 1,
            CustomAdd::Listed => outcome.listed += 1,
        }
    }

    fn custom_remove(&mut self, now: UnixMs, ids: &[SteamId64], out: &mut Vec<Effect>) {
        let gone = self.account.remove_custom(ids);
        if gone.is_empty() {
            return;
        }
        // The line says the section's sentence again: the last add's outcome is old news.
        if self
            .custom
            .outcome
            .as_ref()
            .is_some_and(|outcome| outcome.resolving == 0)
        {
            self.custom.outcome = None;
        }
        for id in gone {
            let join = JoinId::Friend(id);
            if self.joins.is_running(&join) {
                self.cancel(now, &join, out);
            }
        }
        self.custom_saved(now, out);
    }

    /// The list saved at once, and a round at once for the ids it now holds (CF-3), while
    /// the list belongs to the credential in use: a load for another account pauses the
    /// rounds until it works (02 LD-4).
    fn custom_saved(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        let before = self.settings.custom_friends_ids.clone();
        self.account.write_into(&mut self.settings);
        if self.settings.custom_friends_ids != before {
            out.push(Effect::SaveSettings(self.settings.clone()));
            if self.account.list_in_use() {
                self.start_refresh(now, out);
            }
        }
    }

    /// The key a profile name is resolved with: the account's, else the player sources'
    /// (CF-2).
    fn name_key(&self) -> Option<Secret> {
        match self.account.credential() {
            Some(Credential::Key(key)) => Some(key.clone()),
            _ => self.settings.fof_api_key.clone(),
        }
    }

    pub(super) fn custom_view(&self) -> CustomView {
        let current = self.custom.owner == self.account.saved_steam_id();
        CustomView {
            usable: self.account.saved_steam_id().is_some(),
            friends: self
                .account
                .custom_friends()
                .iter()
                .map(|id| {
                    let seen = self.roster.seen(*id);
                    CustomFriend {
                        steam_id: id.to_string(),
                        name: seen
                            .map(|account| account.persona_name.clone())
                            .filter(|name| !name.is_empty()),
                        avatar: seen
                            .and_then(|account| account.avatar)
                            .map(|avatar| avatar.url(AvatarSize::Medium)),
                    }
                })
                .collect(),
            outcome: self.custom.outcome.clone().filter(|_| current),
        }
    }
}

/// The entries of the field's text: split at white space, commas and semicolons (CF-2).
fn entries(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|entry| !entry.is_empty())
}
