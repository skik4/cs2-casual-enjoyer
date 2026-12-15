//! The account the app runs on (02 §1 to §9, §16): the one module that answers which
//! account is in use and whether it works (02, smell 25).
//!
//! The saved token or key stays here and never goes back to the page (02 §2; owner's
//! decision of 2026-11-07): the page sends what the user types or pastes, and hears back
//! the credential's kind, account, expiry and state.

use std::collections::{HashMap, HashSet};

use crate::credential::{self, Credential, CredentialKind, Secret};
use crate::join::Credentials;
use crate::settings::Settings;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// From this long before its expiry a token is in its last hour (02 EX-2).
pub const EXPIRY_WARNING_MS: i64 = 60 * 60 * 1000;

/// How much time a token has left, as the user is told it (02 EX-2): more than an hour,
/// its last hour, or none. In the order the clock passes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Expiry {
    /// More than an hour left.
    Fresh,
    /// Under an hour left.
    LastHour,
    /// Expired: from the millisecond of its `exp` on (02, smell 19).
    Expired,
}

impl Expiry {
    /// The stage of a token that expires at `expires_at`, at `now`.
    #[must_use]
    pub const fn of(expires_at: UnixMs, now: UnixMs) -> Self {
        let left = expires_at.0 - now.0;
        if left <= 0 {
            Self::Expired
        } else if left < EXPIRY_WARNING_MS {
            Self::LastHour
        } else {
            Self::Fresh
        }
    }

    /// The moments the stage changes: the first millisecond with under an hour left, and
    /// the expiry. The app wakes at each, so the stage is never a minute late (02 EX-3).
    #[must_use]
    pub const fn changes(expires_at: UnixMs) -> [UnixMs; 2] {
        [UnixMs(expires_at.0 - EXPIRY_WARNING_MS + 1), expires_at]
    }
}

/// What the token field holds (02 CR-1, CR-2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum TokenField {
    /// Nothing: the saved credential stays in use.
    #[default]
    Empty,
    /// Text that is neither a token nor a key.
    Invalid,
    /// A token or a key.
    Valid(Credential),
}

/// What the account id field holds (02 SI-1, SI-2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SteamIdField {
    /// Nothing: the saved id stays in use.
    #[default]
    Empty,
    /// Text that is not 17 digits.
    Invalid,
    /// An account id.
    Valid(SteamId64),
}

/// The look of a field (02 VA-4, VA-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldLook {
    /// Empty: neutral.
    Empty,
    /// Red.
    Invalid,
    /// Yellow: a token that has expired.
    Expired,
    /// Green.
    Valid,
}

/// Why the app cannot ask Steam for a join, in the order the user would fix it
/// (03 §2; owner's decision of 2026-11-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// No token or key, or one that is neither.
    Credential,
    /// No valid account id, with a key.
    SteamId,
    /// The token has expired.
    Expired,
    /// Steam turned the token or key down.
    TurnedDown,
}

/// What the Account tab shows (02 §16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    /// The setup with no Close: the app cannot work yet (02 AP-1).
    Setup,
    /// The profile and its rows.
    Working,
    /// The setup with Close, opened from the profile or a notice.
    Editing,
}

/// Why a load cannot start (02 LD-2, LD-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadRefused {
    /// An id or a credential is missing: `errors.pleaseEnterSteamIdAndApiKey`.
    Missing,
    /// Either is not valid: the keys of the fields that are not.
    Invalid {
        /// `validation.validSteamIdRequired`.
        steam_id: bool,
        /// `validation.validAuthRequired`.
        auth: bool,
    },
}

/// What a change of the token field asks of the rest of the app (02 TF-3, TF-5, SV-2).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenChange {
    /// The credential in use is another one now: the joins follow it, or reset for another
    /// account.
    pub renewed: Option<Credentials>,
    /// A fresh token for the saved account: write it at once.
    pub save: bool,
}

/// What adding a custom friend did (02 CF-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomAdd {
    /// Put at the end of the list.
    Added,
    /// The user's own account.
    Own,
    /// A friend already: from Steam, or added before.
    Listed,
}

/// The Steam friends, then the custom ones not among them (02 CF-4).
fn merged(steam: &[SteamId64], custom: &[SteamId64]) -> Vec<SteamId64> {
    let mut all = steam.to_vec();
    all.extend(custom.iter().filter(|id| !steam.contains(id)));
    all
}

/// The account: the saved one, the fields, and what Steam said of the credentials.
#[derive(Debug, Clone, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the list in use, a load, the panel opened and a name resolving are facts of their own"
)]
pub struct Account {
    saved_id: Option<SteamId64>,
    saved_auth: Option<Credential>,
    /// The Steam friends of the last load (02 LD-6).
    steam_friends: Vec<SteamId64>,
    /// The friends added by hand, in the order added (02 CF-3, CF-5).
    custom: Vec<SteamId64>,
    /// The friends list in use: the Steam friends, then the custom ones not among them
    /// (02 CF-4).
    friends: Vec<SteamId64>,
    token: TokenField,
    steam_id: SteamIdField,
    turned_down: HashSet<Secret>,
    /// The credentials Steam has answered with a 2xx this run (02 SV-6).
    answered: HashSet<Secret>,
    /// How far each token's time has been told this run (02 NT-2): once per token and stage.
    told: HashMap<Secret, Expiry>,
    list_in_use: bool,
    loading: bool,
    editing: bool,
    resolving: bool,
}

impl Account {
    /// The account as the settings hold it at the start (02 §9, step 7): the friends list
    /// saved is the one in use.
    #[must_use]
    pub fn new(settings: &Settings) -> Self {
        Self {
            saved_id: settings.steam_id,
            saved_auth: settings
                .auth
                .as_ref()
                .and_then(|auth| Credential::from_input(auth.expose())),
            steam_friends: settings.friends_ids.clone(),
            custom: settings.custom_friends_ids.clone(),
            friends: merged(&settings.friends_ids, &settings.custom_friends_ids),
            // A saved account's list is its own, empty or not: a first custom friend added to
            // an empty list is asked about at once (CF-3).
            list_in_use: settings.steam_id.is_some(),
            ..Self::default()
        }
    }

    /// The credential in use: the field's when it holds one, else the saved one. A field
    /// that holds no credential never polls Steam with its text (02, smell 1).
    #[must_use]
    pub fn credential(&self) -> Option<&Credential> {
        match &self.token {
            TokenField::Valid(credential) => Some(credential),
            _ => self.saved_auth.as_ref(),
        }
    }

    /// The account id in use (02 SI-1): a token's own; else the field's, or the saved one
    /// while the field is empty.
    #[must_use]
    pub fn steam_id(&self) -> Option<SteamId64> {
        if let Some(Credential::Token { info, .. }) = self.credential() {
            return Some(info.steam_id);
        }
        match self.steam_id {
            SteamIdField::Valid(id) => Some(id),
            SteamIdField::Empty => self.saved_id,
            SteamIdField::Invalid => None,
        }
    }

    /// The saved account id, for checks against the user's own id (02 FF-1).
    #[must_use]
    pub const fn saved_steam_id(&self) -> Option<SteamId64> {
        self.saved_id
    }

    /// The account and credential a request may go out with, or what is missing
    /// (03 §2; owner's decision of 2026-11-07).
    ///
    /// # Errors
    ///
    /// What the user must fix first.
    pub fn usable(&self, now: UnixMs) -> Result<Credentials, Missing> {
        let credential = self.credential().ok_or(Missing::Credential)?;
        if self.token == TokenField::Invalid {
            return Err(Missing::Credential);
        }
        let user = self.steam_id().ok_or(Missing::SteamId)?;
        if credential.is_expired(now) {
            return Err(Missing::Expired);
        }
        if self.turned_down.contains(credential.secret()) {
            return Err(Missing::TurnedDown);
        }
        Ok(Credentials {
            user,
            credential: credential.clone(),
        })
    }

    /// Whether Steam has turned the credential in use down (02 RJ-3).
    #[must_use]
    pub fn turned_down(&self) -> bool {
        self.credential()
            .is_some_and(|credential| self.turned_down.contains(credential.secret()))
    }

    /// Whether background rounds may ask Steam (02 AR-4): a credential in use that Steam has
    /// not turned down.
    #[must_use]
    pub fn can_poll(&self) -> bool {
        self.credential().is_some() && !self.turned_down()
    }

    /// The friends list in use, while it belongs to the account (02 LD-4): the Steam friends
    /// and the custom ones (CF-4).
    #[must_use]
    pub fn friends(&self) -> &[SteamId64] {
        &self.friends
    }

    /// The Steam friends of the last load, without the custom ones (02 SV-5).
    #[must_use]
    pub fn steam_friends(&self) -> &[SteamId64] {
        &self.steam_friends
    }

    /// The custom friends, in the order added (02 CF-7).
    #[must_use]
    pub fn custom_friends(&self) -> &[SteamId64] {
        &self.custom
    }

    /// Adds a custom friend at the end of the list (02 CF-3).
    pub fn add_custom(&mut self, id: SteamId64) -> CustomAdd {
        if self.saved_id == Some(id) {
            return CustomAdd::Own;
        }
        if self.friends.contains(&id) {
            return CustomAdd::Listed;
        }
        self.custom.push(id);
        self.friends.push(id);
        CustomAdd::Added
    }

    /// Takes custom friends out of the list (02 CF-7); the ids that were in it.
    pub fn remove_custom(&mut self, ids: &[SteamId64]) -> Vec<SteamId64> {
        let gone: Vec<SteamId64> = self
            .custom
            .iter()
            .copied()
            .filter(|id| ids.contains(id))
            .collect();
        self.custom.retain(|id| !gone.contains(id));
        self.friends = merged(&self.steam_friends, &self.custom);
        gone
    }

    /// Whether the friends list belongs to the account and credential in use (02 LD-4).
    #[must_use]
    pub const fn list_in_use(&self) -> bool {
        self.list_in_use
    }

    /// Whether a friends list has been loaded (02 VA-6, `hasFriends`).
    #[must_use]
    pub fn has_friends(&self) -> bool {
        !self.friends.is_empty()
    }

    /// The field changed, typed or pasted (02 TF-3). The text is the field's whole value; a
    /// paste replaces it in the page first (TF-1).
    pub fn token_input(&mut self, now: UnixMs, text: &str) -> TokenChange {
        let before = self.credential().cloned();
        self.token = match credential::extract(text) {
            value if value.is_empty() => TokenField::Empty,
            value => Credential::from_input(&value).map_or(TokenField::Invalid, TokenField::Valid),
        };
        let after = self.credential().cloned();
        let renewed = match (&before, &after) {
            (Some(before), Some(after)) if before.secret() == after.secret() => None,
            (_, Some(after)) => self.steam_id().map(|user| Credentials {
                user,
                credential: after.clone(),
            }),
            (_, None) => None,
        };
        let save = self.fresh_token_for_saved_account(now);
        if save && let TokenField::Valid(credential) = &self.token {
            self.saved_auth = Some(credential.clone());
        }
        TokenChange { renewed, save }
    }

    /// SV-2: the field holds a token with its account and expiry, for the saved account,
    /// not expired, and not the one saved.
    fn fresh_token_for_saved_account(&self, now: UnixMs) -> bool {
        let TokenField::Valid(token @ Credential::Token { info, .. }) = &self.token else {
            return false;
        };
        self.saved_id == Some(info.steam_id)
            && !info.is_expired(now)
            && self
                .saved_auth
                .as_ref()
                .is_none_or(|saved| saved.secret() != token.secret())
    }

    /// Steam answered a request made with `secret` with a 2xx (02 SV-6).
    pub fn credential_answered(&mut self, secret: &Secret) {
        self.answered.insert(secret.clone());
    }

    /// SV-6: the field holds a key Steam has answered and not turned down since, the account
    /// in use is the saved one, and the key is not the saved credential: it becomes the saved
    /// one. Says whether it did.
    pub fn keep_answered_key(&mut self) -> bool {
        let TokenField::Valid(key @ Credential::Key(_)) = &self.token else {
            return false;
        };
        let fresh = self.answered.contains(key.secret())
            && !self.turned_down.contains(key.secret())
            && self.saved_id.is_some()
            && self.steam_id() == self.saved_id
            && self
                .saved_auth
                .as_ref()
                .is_none_or(|saved| saved.secret() != key.secret());
        if fresh {
            self.saved_auth = Some(key.clone());
        }
        fresh
    }

    /// SI-7: the field holds a key, the account id field is empty and no account is saved, so a
    /// key waits for the account Steam last signed in with.
    #[must_use]
    pub fn wants_steam_account(&self) -> bool {
        matches!(self.token, TokenField::Valid(Credential::Key(_)))
            && self.steam_id == SteamIdField::Empty
            && self.saved_id.is_none()
    }

    /// The account id field changed (02 SI-1, SI-2).
    pub fn steam_id_input(&mut self, text: &str) {
        let text = text.trim();
        self.steam_id = if text.is_empty() {
            SteamIdField::Empty
        } else {
            SteamId64::parse(text).map_or(SteamIdField::Invalid, SteamIdField::Valid)
        };
    }

    /// Steam resolves a custom profile name (02 SI-4): the field waits meanwhile.
    pub const fn set_resolving(&mut self, resolving: bool) {
        self.resolving = resolving;
    }

    /// Whether a custom profile name is being resolved.
    #[must_use]
    pub const fn resolving(&self) -> bool {
        self.resolving
    }

    /// Steam turned a credential down, or took it again (02 RJ-1, RJ-4).
    pub fn set_turned_down(&mut self, secret: &Secret, turned_down: bool) {
        if turned_down {
            self.turned_down.insert(secret.clone());
        } else {
            self.turned_down.remove(secret);
        }
    }

    /// The account and credential a load asks Steam with (02 LD-1 to LD-3): the fields',
    /// or the saved ones for a field left empty.
    ///
    /// # Errors
    ///
    /// Why the load cannot start.
    pub fn load_request(&self) -> Result<Credentials, LoadRefused> {
        let credential = match &self.token {
            TokenField::Valid(credential) => Some(Ok(credential)),
            TokenField::Invalid => Some(Err(())),
            TokenField::Empty => self.saved_auth.as_ref().map(Ok),
        };
        let steam_id = match (credential, self.steam_id) {
            (Some(Ok(Credential::Token { info, .. })), _) => Some(Ok(info.steam_id)),
            (_, SteamIdField::Valid(id)) => Some(Ok(id)),
            (_, SteamIdField::Invalid) => Some(Err(())),
            (_, SteamIdField::Empty) => self.saved_id.map(Ok),
        };
        match (steam_id, credential) {
            (Some(Ok(user)), Some(Ok(credential))) => Ok(Credentials {
                user,
                credential: credential.clone(),
            }),
            (None, _) | (_, None) => Err(LoadRefused::Missing),
            (steam_id, credential) => Err(LoadRefused::Invalid {
                steam_id: !matches!(steam_id, Some(Ok(_))),
                auth: !matches!(credential, Some(Ok(_))),
            }),
        }
    }

    /// Whether `load` is for the saved account and credential (02 LD-4).
    #[must_use]
    pub fn is_saved(&self, load: &Credentials) -> bool {
        self.saved_id == Some(load.user)
            && self
                .saved_auth
                .as_ref()
                .is_some_and(|saved| saved.secret() == load.credential.secret())
    }

    /// A load starts (02 LD-4, LD-5): for another account the friends list in use is no
    /// longer the account's, so rounds pause until a load works.
    pub fn load_started(&mut self, load: &Credentials) {
        if (self.saved_id.is_some() || self.saved_auth.is_some()) && !self.is_saved(load) {
            self.list_in_use = false;
        }
        self.loading = true;
    }

    /// A load failed (02 LD-6): the list and its state stay as they were.
    pub const fn load_failed(&mut self) {
        self.loading = false;
    }

    /// A load worked (02 LD-6): its account, credential and list are the saved ones, and the
    /// panel closes (AP-2).
    ///
    /// The custom list belongs to the account: another account starts without one, and a
    /// custom friend the Steam list now holds leaves it (CF-5, CF-6).
    pub fn load_worked(&mut self, load: &Credentials, friends: Vec<SteamId64>) {
        if self.saved_id == Some(load.user) {
            self.custom.retain(|id| !friends.contains(id));
        } else {
            self.custom.clear();
        }
        self.saved_id = Some(load.user);
        self.saved_auth = Some(load.credential.clone());
        self.friends = merged(&friends, &self.custom);
        self.steam_friends = friends;
        self.list_in_use = true;
        self.loading = false;
        self.editing = false;
    }

    /// Whether a load runs (02 LD-5).
    #[must_use]
    pub const fn loading(&self) -> bool {
        self.loading
    }

    /// Opens the setup for editing, or closes it (02 AP-1).
    pub const fn set_editing(&mut self, editing: bool) {
        self.editing = editing;
    }

    /// The settings with the account's saved parts.
    pub fn write_into(&self, settings: &mut Settings) {
        settings.steam_id = self.saved_id;
        settings.auth = self.saved_auth.as_ref().map(|auth| auth.secret().clone());
        settings.friends_ids.clone_from(&self.steam_friends);
        settings.custom_friends_ids.clone_from(&self.custom);
    }

    /// Load is enabled (02 VA-3): an id and a credential that are valid, or a complete saved
    /// account; and no token that has expired; and no load running.
    #[must_use]
    pub fn load_enabled(&self, now: UnixMs) -> bool {
        let fields_valid = self.load_request().is_ok();
        let saved_complete = self.saved_id.is_some() && self.saved_auth.is_some();
        (fields_valid || saved_complete) && !self.token_expired(now) && !self.loading
    }

    /// The token whose expiry counts has expired (02 VA-2): the field's token, else the
    /// saved one.
    #[must_use]
    pub fn token_expired(&self, now: UnixMs) -> bool {
        self.credential()
            .is_some_and(|credential| credential.is_expired(now))
    }

    /// What the Account tab shows (02 AP-1): the setup is forced without a valid credential
    /// or id, with an expired token, or before a friends list is loaded.
    #[must_use]
    pub fn panel(&self, now: UnixMs) -> Panel {
        let forced = self.credential().is_none()
            || self.token == TokenField::Invalid
            || self.steam_id().is_none()
            || self.token_expired(now)
            || !self.has_friends();
        if forced {
            Panel::Setup
        } else if self.editing {
            Panel::Editing
        } else {
            Panel::Working
        }
    }

    /// The token field's look (02 VA-5).
    #[must_use]
    pub fn token_look(&self, now: UnixMs) -> FieldLook {
        match &self.token {
            TokenField::Empty => FieldLook::Empty,
            TokenField::Invalid => FieldLook::Invalid,
            TokenField::Valid(credential) if credential.is_expired(now) => FieldLook::Expired,
            TokenField::Valid(_) => FieldLook::Valid,
        }
    }

    /// The account id field's look (02 VA-4).
    #[must_use]
    pub const fn steam_id_look(&self) -> FieldLook {
        match self.steam_id {
            SteamIdField::Empty => FieldLook::Empty,
            SteamIdField::Invalid => FieldLook::Invalid,
            SteamIdField::Valid(_) => FieldLook::Valid,
        }
    }

    /// The kind of the credential in use, for the panel's account id step (02 SI-3).
    #[must_use]
    pub fn kind(&self) -> Option<CredentialKind> {
        self.credential().map(Credential::kind)
    }

    /// The saved credential, as the field's placeholder names it: its kind and a token's
    /// expiry (02 §2, 1.0).
    #[must_use]
    pub fn saved_credential(&self) -> Option<(CredentialKind, Option<UnixMs>)> {
        self.saved_auth.as_ref().map(|auth| match auth {
            Credential::Key(_) => (CredentialKind::Key, None),
            Credential::Token { info, .. } => (CredentialKind::Token, Some(info.expires_at)),
        })
    }

    /// When the token in use expires: none for a key.
    #[must_use]
    pub fn expires_at(&self) -> Option<UnixMs> {
        match self.credential()? {
            Credential::Key(_) => None,
            Credential::Token { info, .. } => Some(info.expires_at),
        }
    }

    /// How much time the token in use has left (02 EX-2): none for a key. The one answer
    /// to it: the Account tab's dot and the expiry's notices both read it.
    #[must_use]
    pub fn expiry(&self, now: UnixMs) -> Option<Expiry> {
        self.expires_at().map(|at| Expiry::of(at, now))
    }

    /// What the token in use has to tell of its time now, once per token and stage
    /// (02 NT-2): its last hour as it begins, its expiry as it comes. A token first met in
    /// its last hour, at the start or pasted, is told so at once. One first met expired is
    /// told nothing: the setup and its yellow field say it (02 EX-4, VA-5).
    pub fn expiry_news(&mut self, now: UnixMs) -> Option<Expiry> {
        let Some(Credential::Token { token, info }) = self.credential() else {
            return None;
        };
        let (token, stage) = (token.clone(), Expiry::of(info.expires_at, now));
        match self.told.get(&token).copied() {
            None => {
                self.told.insert(token, stage);
                (stage == Expiry::LastHour).then_some(stage)
            }
            Some(before) if stage > before => {
                self.told.insert(token, stage);
                Some(stage)
            }
            // The clock never runs back; a stage told is never told again.
            Some(_) => None,
        }
    }

    /// Whether the startup refresh may start (02 ST-2): a saved account, a credential in use
    /// that has not expired, and a friends list. In 1.0 the credential may be the field's
    /// alone: the account and its friends outlive lost settings in `friends.json` (07 S11),
    /// and a key pasted then starts the refresh with no restart.
    #[must_use]
    pub fn ready_for_startup_refresh(&self, now: UnixMs) -> bool {
        self.saved_id.is_some()
            && self.credential().is_some()
            && !self.token_expired(now)
            && self.has_friends()
    }
}

#[cfg(test)]
mod tests;
