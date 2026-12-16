//! The app: every owner of the core in one state machine, the one the shell runs (plan,
//! step 6).
//!
//! The shell hands it [`Input`]s with the moment they happened, carries out the
//! [`Effect`]s it returns, wakes it at [`App::next_wake`], and shows the page the
//! [`Snapshot`] after each change. Nothing here waits or touches the world.

pub mod account;
mod custom;
mod friends;
mod joining;
mod lobby;
mod maps_view;
mod places;
mod snapshot;

use std::collections::HashMap;

use serde_json::{Map, Value};

pub use custom::{CustomFriend, CustomInput, CustomOutcome, CustomView};
pub use friends::FriendRow;
pub use joining::{JoinRequest, LaunchButton, LaunchPhase};
pub use lobby::{LobbyChip, LobbyInput, LobbyState, LobbyView, Place, WaitsAt};
pub use maps_view::{MapRow, MapsView, ReadView, ServerRow, Sources};

pub use snapshot::{
    AccountView, JoinView, Keyed, LaunchView, Notification, NotificationKind, Snapshot, UpdateView,
    parse_join_id,
};

use self::account::{Account, Expiry, LoadRefused};
use self::friends::Roster;
use self::joining::Launch;
use crate::credential::{Credential, CredentialKind, Secret};
use crate::gsi_state::{Gsi, GsiPost, Setup, UserState};
use crate::join::{AttemptRef, Command, Credentials, EndReason, JoinId, Joins, Record, World};
use crate::lobby::Lobby;
use crate::location::{Location, locate};
use crate::map_store::MapStore;
use crate::maps::casual::CasualMaps;
use crate::maps::coplay::{self, Entry};
use crate::maps::finder::{MapCommand, MapContext, MapFinder, MapRequest};
use crate::maps::lists::Source;
use crate::maps::targets::{MapTargets, PickedServer};
use crate::planner::{Conditions, FriendsRefresh};
use crate::settings::{Language, Settings};
use crate::steam::answers::Vanity;
use crate::steam::presence::{Account as SteamAccount, GameServerId, Presence};
use crate::steam::requests::SteamError;
use crate::steam_id::SteamId64;
use crate::steam_log::{LogLine, SteamLog};
use crate::time::UnixMs;
use crate::update::{UpdateCommand, Updater};

/// A tab of the window (07 §2, L4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum View {
    /// Friends.
    #[default]
    Friends,
    /// Maps: the Servers tab.
    Maps,
    /// The Account tab (02 §16): it asks Steam for nothing of its own.
    Account,
}

/// What a presence answer was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresenceRequest {
    /// A friends round (02 AR-5).
    Friends,
    /// A join attempt's iteration (03 §4).
    Join(AttemptRef),
    /// The map finder (04 §5).
    Maps(MapRequest),
    /// "Is the user in CS2", before a join (03 §3).
    Cs2Check(u64),
    /// "Is the user in CS2's menu", while a launch waits (05 §10.2).
    LaunchCheck(u64),
    /// "Is the user in CS2", for the footer's offer (05 §10.5).
    OfferCheck(u64),
}

/// What comes in: the page's commands and the world's answers.
#[derive(Debug, Clone)]
pub enum Input {
    /// The token field's whole text, after each change (02 TF-3).
    TokenInput(String),
    /// The account id field's text, after each change (02 SI-1).
    SteamIdInput(String),
    /// A paste into the account id field: a profile link is read (02 SI-4).
    SteamIdPaste(String),
    /// Load friends, or Refresh friends, from the Account tab; Retry on a notice (02 §8).
    Load,
    /// The Account tab's setup opened for editing, or closed (02 AP-1).
    EditAccount(bool),
    /// Join on a row (03 §2).
    Join(JoinRequest),
    /// Cancel on a row or in the join bar (03 §8).
    Cancel(JoinId),
    /// A button of the launch offer (03 §3).
    Launch(LaunchButton),
    /// The footer's "Waiting for CS2" offer (05 §6).
    OfferLaunch,
    /// The tab shown (04 §6.1).
    SetView(View),
    /// The language picked (07 I3).
    SetLanguage(Language),
    /// The tutorial started, or ended finished or skipped (07 §5).
    Tutorial(bool),
    /// The notification's close button (02 NT-1).
    DismissNotification,
    /// A lobby input: a chip, a square, the check box, Stop (09 LB-1).
    Lobby(LobbyInput),
    /// "Prime only" (04 §8.4).
    SetPrimeOnly(bool),
    /// Read lists, on a click (04 §9.2).
    ReadLists(Source),
    /// Clear the pool, keeping the players seen with a sign of Prime or not (04 §10.3).
    ClearPool {
        /// Keep the players seen with a sign of Prime.
        keep_prime: bool,
    },
    /// Clear the friends of pool players (04 §10.3).
    ClearPoolFriends,
    /// Clear the friends of friends (04 §10.3).
    ClearFof,
    /// The key that reads lists, saved or deleted (04 §9.3).
    SetListKey(Option<String>),
    /// "Exclude server" (on) or "Return" (off), for the run (04 §7.7).
    ExcludeServer {
        /// The server.
        server: GameServerId,
        /// Excluded.
        on: bool,
    },
    /// "Start a new search", asked after "Exclude" (04 §7.7; owner, 2026-12-16).
    NewSearch {
        /// The server just excluded.
        server: GameServerId,
    },
    /// The check box "Not Prime" on the current or last server (04 §8.6).
    NotPrime {
        /// The server.
        server: GameServerId,
        /// Marked.
        on: bool,
    },
    /// The window was minimized or restored, as the window system tells it (02 AR-7).
    Minimized(bool),
    /// The window got or lost the focus (04 §6.2).
    Focused(bool),
    /// Steam's answer to a presence request; an id Steam could not be asked about is absent.
    Presence {
        /// What it was asked for.
        request: PresenceRequest,
        /// Each id's account, or none for no account.
        answer: crate::join::Answer,
    },
    /// The friends list of a load (02 LD-6).
    OwnFriends {
        /// The load's number.
        load: u64,
        /// The confirmed friends, or what went wrong.
        result: Result<Vec<SteamId64>, SteamError>,
    },
    /// Someone's friends list, for the map finder (04 §9).
    FriendsOf {
        /// The request.
        request: MapRequest,
        /// The confirmed friends, or what went wrong.
        result: Result<Vec<SteamId64>, SteamError>,
    },
    /// A custom profile name resolved (02 SI-4).
    Vanity(Result<Vanity, SteamError>),
    /// Add or remove custom friends (02 CF-3, CF-7).
    Custom(CustomInput),
    /// A profile name of a custom friends add, resolved or not (02 CF-2).
    CustomName {
        /// The add's serial.
        serial: u64,
        /// The entry as the field held it.
        entry: String,
        /// The account, or what went wrong.
        result: Result<Vanity, SteamError>,
    },
    /// The account Steam last signed in with on this computer, or none (02 SI-7).
    SteamAccount(Option<SteamId64>),
    /// Steam answered a credential with a 2xx for the first time this run (02 SV-6).
    CredentialAnswered(Secret),
    /// Steam turned a credential down, or took it again (06 §8).
    CredentialState {
        /// The credential.
        secret: Secret,
        /// Turned down, or taken again.
        turned_down: bool,
    },
    /// Lines Steam added to its game log since the last look (05 §7.4).
    LogLines(Vec<LogLine>),
    /// The game log could not be read at this look (05 §7.4).
    LogUnreadable,
    /// The game log read again for an attempt about to connect, and the CS2 processes Windows
    /// says no longer run (03 §4.2, steps 13 and 14; §4.6).
    LogReadFor {
        /// The attempt about to connect.
        attempt: AttemptRef,
        /// The lines Steam added since the last read.
        lines: Vec<LogLine>,
        /// Processes of [`Effect::ReadSteamLog`]'s that Windows says are gone.
        gone: Vec<u32>,
    },
    /// A post from CS2, with the log's lines read just before it (05 §5, §7.5).
    Gsi {
        /// The post.
        post: GsiPost,
        /// The game log's new lines.
        lines: Vec<LogLine>,
    },
    /// How the GSI setup ended (05 §4.4).
    GsiSetup(Setup),
    /// Casual's maps and their names, read out of CS2's package once per start (05 §2.1).
    CasualMaps(CasualMaps),
    /// Steam's coplay file changed (08, step 1).
    Coplay(Vec<Entry>),
    /// A click on the version: look for an update (07 U16).
    CheckForUpdate,
    /// Yes to the update's question, Retry, or Install of a version downloaded (07 U7).
    InstallUpdate,
    /// The answer of a look for an update: a version, none newer, or no answer (07 U6).
    UpdateChecked(Result<Option<String>, ()>),
    /// The download's progress (07 U12).
    UpdateProgress {
        /// Bytes in.
        transferred: u64,
        /// Bytes in all, once known.
        total: Option<u64>,
    },
    /// The download is in (07 U7).
    UpdateDownloaded,
    /// The download broke off (07 U13).
    UpdateDownloadFailed,
    /// The install did not start (07 U13).
    UpdateInstallFailed,
}

/// What the shell carries out.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Ask Steam where these players are, and bring the answer back as [`Input::Presence`].
    AskPresence {
        /// What for.
        request: PresenceRequest,
        /// With which credential.
        credential: Credential,
        /// The ids, in order.
        ids: Vec<SteamId64>,
    },
    /// Read the user's friends list, and bring it back as [`Input::OwnFriends`].
    ReadOwnFriends {
        /// The load's number.
        load: u64,
        /// The account and credential.
        credentials: Credentials,
    },
    /// Read someone's friends list with a key, and bring it back as [`Input::FriendsOf`].
    ReadFriendsOf {
        /// The request.
        request: MapRequest,
        /// The key.
        key: Secret,
        /// Whose list.
        whose: SteamId64,
    },
    /// Resolve a custom profile name with a key, and bring it back as [`Input::Vanity`].
    ResolveVanity {
        /// The key.
        key: Secret,
        /// The name.
        name: String,
    },
    /// Resolve a profile name of a custom friends add with a key, and bring it back as
    /// [`Input::CustomName`] (02 CF-2).
    ResolveCustomName {
        /// The add's serial.
        serial: u64,
        /// The key.
        key: Secret,
        /// The entry as the field held it.
        entry: String,
        /// The name.
        name: String,
    },
    /// Read the account Steam last signed in with on this computer, and bring it back as
    /// [`Input::SteamAccount`] (02 SI-7).
    ReadSteamAccount,
    /// Right before a connect: read the game log now, ask Windows whether the CS2 processes
    /// it has running still run, and bring both back as [`Input::LogReadFor`] (03 §4.2, step
    /// 13; §4.6).
    ReadSteamLog {
        /// The attempt about to connect.
        attempt: AttemptRef,
        /// The CS2 processes the log has running, by id.
        pids: Vec<u32>,
    },
    /// Hand this `steam://` URL to Steam (03 §12, 05 §11).
    Open(String),
    /// Append this record to the join journal.
    Journal(Record),
    /// Write the settings whole.
    SaveSettings(Settings),
    /// Write the map finder's store.
    SaveMapStore(Map<String, Value>),
    /// Look for an update, download it, or install it (07 §10).
    Update(UpdateCommand),
    /// The snapshot changed: show it.
    Changed,
}

/// The whole app.
#[allow(
    clippy::struct_excessive_bools,
    reason = "minimized, focused, the tutorial and the startup refresh are facts of their own"
)]
pub struct App {
    settings: Settings,
    account: Account,
    log: SteamLog,
    gsi: Gsi,
    gsi_setup: Option<Setup>,
    joins: Joins,
    finder: MapFinder,
    lobby: Lobby,
    /// The start number of each lobby attempt whose end the lobby has read (09 LB-13).
    lobby_ends_seen: HashMap<JoinId, u64>,
    /// The engine's resets the lobby has read (09 LB-13).
    lobby_resets_seen: u64,
    casual: CasualMaps,
    picked: HashMap<GameServerId, PickedServer>,
    refresh: FriendsRefresh,
    startup_refresh_done: bool,
    roster: Roster,
    me: Option<SteamAccount>,
    launch: Launch,
    coplay_known: Option<Vec<Entry>>,
    view: View,
    minimized: bool,
    focused: bool,
    tutorial: bool,
    notification: Option<Notification>,
    steam_id_fill: Option<(u64, SteamId64)>,
    /// The last custom friends add (02 CF-3).
    custom: custom::CustomAdds,
    cs2_check: Option<(u64, JoinRequest)>,
    next_number: u64,
    load: Option<(u64, Credentials)>,
    updater: Updater,
    /// The current and the last server (04 §7.7).
    places: places::Places,
}

/// What the map finder's context is made of, owned, so the finder can be borrowed beside it.
struct MapParts {
    user: Option<SteamId64>,
    can_ask: bool,
    has_key: bool,
    location: Location,
}

impl MapParts {
    fn context<'a>(&'a self, now: UnixMs, friends: &'a [SteamId64]) -> MapContext<'a> {
        MapContext {
            now,
            user: self.user,
            can_ask: self.can_ask,
            has_key: self.has_key,
            friends,
            location: &self.location,
        }
    }
}

impl App {
    /// The app at its start (02 §9): the saved settings, the map finder's store and Steam's
    /// game log as read back.
    #[must_use]
    pub fn new(settings: Settings, store: MapStore, log: SteamLog, now: UnixMs) -> Self {
        let mut finder = MapFinder::new(store, now);
        finder.set_prime_only(!settings.maps_prime_only_off);
        let lobby = Lobby::new(
            settings.lobby_maps.clone(),
            !settings.lobby_wait_elsewhere_off,
            !settings.lobby_pause_in_menu_off,
        );
        Self {
            account: Account::new(&settings),
            settings,
            log,
            gsi: Gsi::default(),
            gsi_setup: None,
            joins: Joins::default(),
            finder,
            lobby,
            lobby_ends_seen: HashMap::new(),
            lobby_resets_seen: 0,
            casual: CasualMaps::default(),
            picked: HashMap::new(),
            refresh: FriendsRefresh::default(),
            startup_refresh_done: false,
            roster: Roster::default(),
            me: None,
            launch: Launch::default(),
            coplay_known: None,
            view: View::default(),
            minimized: false,
            focused: true,
            tutorial: false,
            notification: None,
            steam_id_fill: None,
            custom: custom::CustomAdds::default(),
            cs2_check: None,
            places: places::Places::default(),
            next_number: 0,
            load: None,
            updater: Updater::new(false, now).0,
        }
    }

    /// The first moves of a run (02 ST-2): the startup refresh, when the account allows it.
    pub fn start(&mut self, now: UnixMs) -> Vec<Effect> {
        let mut out = Vec::new();
        self.validated(now, &mut out);
        self.expiry_notices(now);
        out.push(Effect::Changed);
        out
    }

    /// Starts looking for updates, in an installed build only (07 U1, U3).
    pub fn start_updates(&mut self, now: UnixMs, installed: bool) -> Vec<Effect> {
        let (updater, commands) = Updater::new(installed, now);
        self.updater = updater;
        let mut out: Vec<Effect> = commands.into_iter().map(Effect::Update).collect();
        out.push(Effect::Changed);
        out
    }

    /// The app quits: a version downloaded but not installed goes in, silently (07 U9).
    #[must_use]
    pub fn quitting(&self) -> Vec<Effect> {
        self.updater
            .quitting()
            .into_iter()
            .map(Effect::Update)
            .collect()
    }

    /// One input, at `now`.
    pub fn handle(&mut self, now: UnixMs, input: Input) -> Vec<Effect> {
        let mut out = Vec::new();
        match input {
            Input::TokenInput(text) => self.token_input(now, &text, &mut out),
            Input::SteamIdInput(text) => {
                self.account.steam_id_input(&text);
                self.validated(now, &mut out);
            }
            Input::SteamIdPaste(text) => self.steam_id_paste(now, &text, &mut out),
            Input::Load => self.load(now, &mut out),
            Input::EditAccount(editing) => self.account.set_editing(editing),
            Input::Join(request) => self.join(now, request, &mut out),
            Input::Cancel(join) => self.cancel(now, &join, &mut out),
            Input::Launch(button) => self.launch_button(now, button, &mut out),
            Input::OfferLaunch => self.offer_launch(now, &mut out),
            Input::SetView(view) => self.view = view,
            Input::SetLanguage(language) => {
                self.settings.language = Some(language);
                out.push(Effect::SaveSettings(self.settings.clone()));
            }
            Input::Tutorial(running) => self.tutorial(now, running, &mut out),
            Input::DismissNotification => self.notification = None,
            Input::Lobby(input) => self.lobby_input(now, input, &mut out),
            maps @ (Input::SetPrimeOnly(_)
            | Input::ReadLists(_)
            | Input::ClearPool { .. }
            | Input::ClearPoolFriends
            | Input::ClearFof
            | Input::SetListKey(_)) => self.maps_input(now, maps, &mut out),
            Input::ExcludeServer { server, on } => self.exclude_server(server, on, &mut out),
            Input::NotPrime { server, on } => self.mark_not_prime(now, server, on, &mut out),
            Input::NewSearch { server } => self.new_search(now, server, &mut out),
            Input::Minimized(minimized) => self.minimized(now, minimized, &mut out),
            Input::Focused(focused) => self.focused = focused,
            Input::Presence { request, answer } => self.presence(now, request, &answer, &mut out),
            Input::OwnFriends { load, result } => self.loaded(now, load, result, &mut out),
            Input::FriendsOf { request, result } => {
                let parts = self.map_parts(now);
                let commands = self.finder.on_friends_list(
                    &parts.context(now, self.account.friends()),
                    request,
                    result,
                );
                self.map_commands(commands, &mut out);
            }
            Input::Vanity(result) => self.vanity(now, result, &mut out),
            Input::Custom(input) => self.custom_input(now, input, &mut out),
            Input::CustomName {
                serial,
                entry,
                result,
            } => self.custom_name(now, serial, entry, result, &mut out),
            Input::SteamAccount(id) => self.steam_account(now, id, &mut out),
            Input::CredentialAnswered(secret) => {
                self.account.credential_answered(&secret);
                self.keep_answered_key(&mut out);
            }
            Input::CredentialState {
                secret,
                turned_down,
            } => self.credential_state(now, &secret, turned_down, &mut out),
            Input::LogLines(lines) => self.log.take(lines),
            Input::LogUnreadable => self.log.read_failed(),
            Input::LogReadFor {
                attempt,
                lines,
                gone,
            } => {
                self.log.take(lines);
                self.log.processes_gone(&gone, now);
                let state = self.user_state(now);
                let commands = self.with_world(now, state.as_ref(), |joins, world| {
                    joins.on_log_read(world, &attempt)
                });
                self.join_commands(commands, &mut out);
            }
            Input::Gsi { post, lines } => self.gsi_post(now, post, lines, &mut out),
            Input::GsiSetup(setup) => self.gsi_setup = Some(setup),
            Input::CasualMaps(casual) => {
                self.casual = casual;
                out.push(Effect::Changed);
            }
            Input::Coplay(entries) => self.coplay(now, entries, &mut out),
            update @ (Input::CheckForUpdate
            | Input::InstallUpdate
            | Input::UpdateChecked(_)
            | Input::UpdateProgress { .. }
            | Input::UpdateDownloaded
            | Input::UpdateDownloadFailed
            | Input::UpdateInstallFailed) => self.update_input(update, &mut out),
        }
        self.track_places(now);
        self.lobby_step(now, &mut out);
        self.update_polling(now, &mut out);
        self.update_waits(&mut out);
        self.expiry_notices(now);
        out.push(Effect::Changed);
        out
    }

    /// The Maps tab's inputs (04 §8.4, §9, §10.3, §12).
    fn maps_input(&mut self, now: UnixMs, input: Input, out: &mut Vec<Effect>) {
        match input {
            Input::SetPrimeOnly(on) => {
                self.finder.set_prime_only(on);
                self.settings.maps_prime_only_off = !on;
                out.push(Effect::SaveSettings(self.settings.clone()));
            }
            Input::ReadLists(source) => {
                let parts = self.map_parts(now);
                let (_, commands) = self
                    .finder
                    .read_lists(source, &parts.context(now, self.account.friends()));
                self.map_commands(commands, out);
            }
            Input::ClearPool { keep_prime } => {
                self.finder.clear_pool(now, keep_prime);
            }
            Input::ClearPoolFriends => self.finder.clear_pool_friends(now),
            Input::ClearFof => self.finder.clear_fof(now),
            Input::SetListKey(key) => {
                self.settings.fof_api_key = key
                    .map(|key| crate::credential::extract(&key))
                    .filter(|key| matches!(Credential::from_input(key), Some(Credential::Key(_))))
                    .map(Secret::new);
                out.push(Effect::SaveSettings(self.settings.clone()));
            }
            _ => {}
        }
    }

    /// The update's inputs (07 §10).
    fn update_input(&mut self, input: Input, out: &mut Vec<Effect>) {
        let running = self.joins.any_plain_running();
        let commands = match input {
            Input::CheckForUpdate => self.updater.user_check(),
            Input::InstallUpdate => self.updater.install(running),
            Input::UpdateChecked(answer) => {
                self.updater.checked(answer);
                Vec::new()
            }
            Input::UpdateProgress { transferred, total } => {
                self.updater.progress(transferred, total);
                Vec::new()
            }
            Input::UpdateDownloaded => self.updater.downloaded(running),
            Input::UpdateDownloadFailed => {
                self.updater.download_failed();
                Vec::new()
            }
            Input::UpdateInstallFailed => {
                self.updater.install_failed();
                Vec::new()
            }
            _ => Vec::new(),
        };
        out.extend(commands.into_iter().map(Effect::Update));
    }

    /// An update waiting for the joins installs once none runs (owner's decision of
    /// 2026-11-08).
    fn update_waits(&mut self, out: &mut Vec<Effect>) {
        let running = self.joins.any_plain_running();
        out.extend(
            self.updater
                .joins_changed(running)
                .into_iter()
                .map(Effect::Update),
        );
    }

    /// The moment the app wants to be woken.
    #[must_use]
    pub fn next_wake(&self, now: UnixMs) -> Option<UnixMs> {
        // 02 EX-2, EX-3: the token's stage changes at these moments, and the snapshot and the
        // expiry's notices follow at once (02 NT-2).
        let expiry = self
            .account
            .expires_at()
            .and_then(|at| Expiry::changes(at).into_iter().find(|moment| *moment > now));
        [
            self.joins.next_wake(),
            self.finder.next_wake(),
            self.refresh.next_tick(),
            self.launch.next_wake(),
            self.updater.next_wake(),
            self.gsi.stale_at().filter(|at| *at > now),
            expiry,
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// Wakes whatever is due at `now`.
    pub fn wake(&mut self, now: UnixMs) -> Vec<Effect> {
        let mut out = Vec::new();
        let state = self.user_state(now);
        let commands = self.with_world(now, state.as_ref(), Joins::wake);
        self.join_commands(commands, &mut out);
        let parts = self.map_parts(now);
        let commands = self
            .finder
            .wake(&parts.context(now, self.account.friends()));
        self.map_commands(commands, &mut out);
        let conditions = self.conditions();
        if let Some(round) = self.refresh.tick(now, &conditions) {
            self.ask_friends(round.ids, &mut out);
        }
        self.launch_tick(now, &mut out);
        out.extend(self.updater.wake(now).into_iter().map(Effect::Update));
        self.track_places(now);
        self.lobby_step(now, &mut out);
        self.update_polling(now, &mut out);
        self.update_waits(&mut out);
        self.expiry_notices(now);
        out.push(Effect::Changed);
        out
    }

    /// The account id in use, whose coplay file the shell watches (08, step 1).
    #[must_use]
    pub fn user(&self) -> Option<SteamId64> {
        self.account.steam_id()
    }

    /// The settings as they stand.
    #[must_use]
    pub const fn settings(&self) -> &Settings {
        &self.settings
    }

    // --- The account (02) ---

    fn token_input(&mut self, now: UnixMs, text: &str, out: &mut Vec<Effect>) {
        let change = self.account.token_input(now, text);
        if let Some(renewed) = change.renewed {
            let commands = self.joins.credentials_changed(now, &renewed, &mut self.log);
            self.join_commands(commands, out);
        }
        if change.save {
            self.account.write_into(&mut self.settings);
            out.push(Effect::SaveSettings(self.settings.clone()));
        }
        self.validated(now, out);
        if self.account.wants_steam_account() {
            out.push(Effect::ReadSteamAccount);
        }
    }

    /// SI-7: Steam's account fills the account id field, if a key still waits for one.
    fn steam_account(&mut self, now: UnixMs, id: Option<SteamId64>, out: &mut Vec<Effect>) {
        let Some(id) = id else { return };
        if !self.account.wants_steam_account() {
            return;
        }
        self.account.steam_id_input(&id.to_string());
        self.steam_id_fill = Some((self.number(), id));
        self.validated(now, out);
    }

    fn steam_id_paste(&mut self, now: UnixMs, text: &str, out: &mut Vec<Effect>) {
        use crate::profile_link::{ProfileLink, parse};
        match parse(text) {
            None => {
                self.account.steam_id_input(text);
                self.validated(now, out);
            }
            Some(ProfileLink::Profile(id)) => {
                self.account.steam_id_input(&id.to_string());
                self.validated(now, out);
            }
            Some(ProfileLink::Vanity(name)) => match self.account.credential().cloned() {
                Some(Credential::Key(key)) => {
                    self.account.set_resolving(true);
                    out.push(Effect::ResolveVanity { key, name });
                }
                _ => self.notify_error(&["validation.vanityNeedsAuth"]),
            },
            Some(ProfileLink::Unrecognized) => {
                self.notify_error(&["validation.unrecognizedSteamUrl"]);
            }
        }
    }

    fn vanity(&mut self, now: UnixMs, result: Result<Vanity, SteamError>, out: &mut Vec<Effect>) {
        self.account.set_resolving(false);
        match result {
            Ok(Vanity::Found(id)) => {
                self.account.steam_id_input(&id.to_string());
                self.notification = None;
                self.steam_id_fill = Some((self.number(), id));
            }
            Ok(Vanity::NoMatch) => self.notify_error(&["validation.vanityNotResolved"]),
            Err(_) => self.notify_error(&["validation.vanityError"]),
        }
        self.validated(now, out);
    }

    fn load(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        if self.account.loading() || self.account.token_expired(now) {
            return;
        }
        match self.account.load_request() {
            Err(LoadRefused::Missing) => {
                self.notify_error(&["errors.pleaseEnterSteamIdAndApiKey"]);
            }
            Err(LoadRefused::Invalid { steam_id, auth }) => {
                let keys: Vec<&'static str> = [
                    (steam_id, "validation.validSteamIdRequired"),
                    (auth, "validation.validAuthRequired"),
                ]
                .into_iter()
                .filter_map(|(wrong, key)| wrong.then_some(key))
                .collect();
                self.notify_error(&keys);
            }
            Ok(credentials) => {
                self.account.load_started(&credentials);
                let load = self.number();
                self.load = Some((load, credentials.clone()));
                out.push(Effect::ReadOwnFriends { load, credentials });
            }
        }
    }

    fn loaded(
        &mut self,
        now: UnixMs,
        load: u64,
        result: Result<Vec<SteamId64>, SteamError>,
        out: &mut Vec<Effect>,
    ) {
        let Some((_, credentials)) = self.load.take_if(|(number, _)| *number == load) else {
            return;
        };
        match result {
            Ok(friends) if friends.is_empty() => {
                self.account.load_failed();
                self.notify_error(&["errors.noFriendsFound"]);
            }
            Ok(friends) => {
                self.notification = None;
                self.load_saved(now, &credentials, friends, out);
            }
            // A key Steam knows meets a private list with 401 (a made-up key gets 403): the
            // key is saved with the list as it was, and the privacy notice stays (02 SV-5).
            Err(SteamError::PrivateFriendsList) => {
                let friends = if self.account.saved_steam_id() == Some(credentials.user) {
                    self.account.steam_friends().to_vec()
                } else {
                    Vec::new()
                };
                self.load_saved(now, &credentials, friends, out);
                self.load_error(SteamError::PrivateFriendsList, credentials.user);
            }
            Err(error) => {
                self.account.load_failed();
                self.load_error(error, credentials.user);
            }
        }
    }

    /// A load that worked (02 LD-6, SV-5): its account, credential and list become the saved
    /// ones, and the refresh starts.
    fn load_saved(
        &mut self,
        now: UnixMs,
        credentials: &Credentials,
        friends: Vec<SteamId64>,
        out: &mut Vec<Effect>,
    ) {
        let commands = self
            .joins
            .credentials_changed(now, credentials, &mut self.log);
        self.join_commands(commands, out);
        self.account.load_worked(credentials, friends);
        self.account.write_into(&mut self.settings);
        out.push(Effect::SaveSettings(self.settings.clone()));
        self.start_refresh(now, out);
        self.validated(now, out);
    }

    /// What a failed friends list says to the user (02 LD-7).
    fn load_error(&mut self, error: SteamError, user: SteamId64) {
        let (key, params): (&'static str, Vec<(&'static str, String)>) = match error {
            SteamError::PrivateFriendsList => {
                self.notification = Some(Notification::privacy(self.number(), user));
                return;
            }
            SteamError::TokenRejected => ("errors.tokenRejected", Vec::new()),
            SteamError::KeyRejected => ("errors.keyRejected", Vec::new()),
            SteamError::RateLimited => ("notice.rateLimited", Vec::new()),
            SteamError::Unavailable => ("errors.steamUnavailable", Vec::new()),
            SteamError::Other { status } => {
                ("errors.steamError", vec![("status", status.to_string())])
            }
            SteamError::Network => ("notice.noConnection", Vec::new()),
            SteamError::Unreadable => (
                "errors.unexpected",
                vec![("message", "unreadable answer".to_owned())],
            ),
        };
        let serial = self.number();
        self.notification = Some(Notification::error(serial, &[key], params));
    }

    fn credential_state(
        &mut self,
        now: UnixMs,
        secret: &Secret,
        turned_down: bool,
        out: &mut Vec<Effect>,
    ) {
        self.account.set_turned_down(secret, turned_down);
        if turned_down {
            let commands = self.joins.credential_turned_down(now, secret);
            if !commands.is_empty() {
                let kind = match self.account.kind() {
                    Some(CredentialKind::Key) => "joinStopped.keyRejected",
                    _ => "notice.tokenRejected",
                };
                self.notify_error(&[kind]);
            }
            self.join_commands(commands, out);
        }
    }

    /// A key Steam has answered, for the saved account, is saved at once (02 SV-6).
    fn keep_answered_key(&mut self, out: &mut Vec<Effect>) {
        if self.account.keep_answered_key() {
            self.account.write_into(&mut self.settings);
            out.push(Effect::SaveSettings(self.settings.clone()));
        }
    }

    /// After a validation (02 §4): a key Steam has answered is saved (SV-6), and the startup
    /// refresh starts, once per run (ST-2).
    fn validated(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        self.keep_answered_key(out);
        if !self.startup_refresh_done
            && !self.tutorial
            && self.account.ready_for_startup_refresh(now)
        {
            self.startup_refresh_done = true;
            self.start_refresh(now, out);
        }
    }

    // --- Friends (02 §10 to §14) ---

    fn conditions(&self) -> Conditions {
        Conditions {
            tutorial: self.tutorial,
            minimized: self.minimized,
            lobby: self.lobby.running() && !self.lobby.quiet(),
            credential_turned_down: self.account.turned_down(),
            list_in_use: self.account.list_in_use(),
            friends: self.account.friends().to_vec(),
            user: self.account.steam_id(),
        }
    }

    /// Starts the friends refresh (02 AR-1): one round at once, then the beat. With no
    /// credential in use nothing starts: a round that cannot go out would never end and would
    /// hold up every later one, and the start would count as the run's one startup refresh
    /// (ST-2). The tutorial's end with the friends of `friends.json` and no key is that case
    /// (07 S11); the key pasted afterwards starts the refresh.
    fn start_refresh(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        if self.account.credential().is_none() {
            return;
        }
        let conditions = self.conditions();
        if let Some(round) = self.refresh.start(now, &conditions) {
            self.startup_refresh_done = true;
            self.ask_friends(round.ids, out);
        }
    }

    fn ask_friends(&self, ids: Vec<SteamId64>, out: &mut Vec<Effect>) {
        if let Some(credential) = self.account.credential() {
            out.push(Effect::AskPresence {
                request: PresenceRequest::Friends,
                credential: credential.clone(),
                ids,
            });
        }
    }

    fn minimized(&mut self, now: UnixMs, minimized: bool, out: &mut Vec<Effect>) {
        let was = std::mem::replace(&mut self.minimized, minimized);
        if was && !minimized {
            let conditions = self.conditions();
            if let Some(round) = self.refresh.restored(&conditions) {
                self.ask_friends(round.ids, out);
            }
        }
        self.update_polling(now, out);
    }

    fn tutorial(&mut self, now: UnixMs, running: bool, out: &mut Vec<Effect>) {
        if running == self.tutorial {
            return;
        }
        self.tutorial = running;
        if running {
            self.refresh.stop();
            self.account.set_editing(true);
            return;
        }
        self.account.set_editing(false);
        if !self.settings.tutorial_done {
            self.settings.tutorial_done = true;
            out.push(Effect::SaveSettings(self.settings.clone()));
        }
        if self.account.has_friends() {
            self.start_refresh(now, out);
        }
    }

    // --- Steam's answers ---

    fn presence(
        &mut self,
        now: UnixMs,
        request: PresenceRequest,
        answer: &crate::join::Answer,
        out: &mut Vec<Effect>,
    ) {
        match request {
            PresenceRequest::Friends => {
                self.refresh.round_ended();
                if let Some(user) = self.account.steam_id()
                    && let Some(account) = answer.get(&user)
                {
                    self.me.clone_from(account);
                }
                self.roster.take(answer);
            }
            PresenceRequest::Join(attempt) => {
                let state = self.user_state(now);
                let commands = self.with_world(now, state.as_ref(), |joins, world| {
                    joins.on_presence(world, &attempt, answer)
                });
                self.join_commands(commands, out);
            }
            PresenceRequest::Maps(request) => {
                let parts = self.map_parts(now);
                let commands = self.finder.on_presence(
                    &parts.context(now, self.account.friends()),
                    request,
                    answer,
                );
                self.map_commands(commands, out);
            }
            PresenceRequest::Cs2Check(number) => self.cs2_checked(now, number, answer, out),
            PresenceRequest::LaunchCheck(number) => self.launch_checked(now, number, answer, out),
            PresenceRequest::OfferCheck(number) => self.offer_checked(now, number, answer, out),
        }
    }

    // --- CS2 and GSI (05) ---

    /// CS2's state now: fresh, and from the account in use (05 §5.2).
    fn user_state(&self, now: UnixMs) -> Option<UserState> {
        self.gsi.user_state(now, &self.log, self.account.steam_id())
    }

    /// Where the user is (05 §9).
    fn location(&self, now: UnixMs) -> Location {
        let presence = self.me.as_ref().map(Presence::of);
        locate(self.user_state(now).as_ref(), &self.log, presence.as_ref())
    }

    fn gsi_post(&mut self, now: UnixMs, post: GsiPost, lines: Vec<LogLine>, out: &mut Vec<Effect>) {
        self.log.take(lines);
        self.log.judge_post(now);
        if let Some(record) = self.joins.gsi_record(now, &post) {
            out.push(Effect::Journal(record));
        }
        self.gsi.on_post(now, post, &self.log);
        let state = self.user_state(now);
        let observed = self.gsi.observed(now, &self.log);
        let listed = self.gsi.listed(now, &self.log);
        let parts = self.map_parts(now);
        let commands = self.finder.on_gsi(
            &parts.context(now, self.account.friends()),
            state.as_ref(),
            observed,
            &listed,
        );
        self.map_commands(commands, out);
        if self.launch.on_gsi(state.as_ref()) {
            self.launch_ready(now, out);
        }
    }

    /// Steam's coplay file was read (08): the players whose entries changed since the last
    /// read become seeds while CS2 shows the user in a casual match, as the players GSI
    /// shows do (owner's decision of 2026-11-08). A change seen in the menu, in another
    /// mode or with CS2 silent takes nobody, the batch Steam writes as the user leaves a
    /// server included: its players were in the match's earlier writes.
    fn coplay(&mut self, now: UnixMs, entries: Vec<Entry>, out: &mut Vec<Effect>) {
        let changed = coplay::changed(&entries, self.coplay_known.as_deref());
        let casual = self.user_state(now).as_ref().and_then(UserState::mode) == Some("casual");
        let (seeds, commands) = if casual && !changed.is_empty() {
            let players =
                coplay::players(&changed, self.account.steam_id(), self.account.friends());
            let parts = self.map_parts(now);
            self.finder
                .add_seeds(&parts.context(now, self.account.friends()), &players)
        } else {
            (0, Vec::new())
        };
        out.push(Effect::Journal(coplay::record(
            now,
            &entries,
            changed.len(),
            seeds,
        )));
        self.map_commands(commands, out);
        self.coplay_known = Some(entries);
    }

    // --- The map finder (04) ---

    /// The key that reads friends lists (04 §9.1): the main credential when it is a key,
    /// else the one saved for this.
    fn list_key(&self) -> Option<Secret> {
        match self.account.credential() {
            Some(Credential::Key(key)) => Some(key.clone()),
            _ => self.settings.fof_api_key.clone(),
        }
    }

    fn map_parts(&self, now: UnixMs) -> MapParts {
        MapParts {
            user: self.account.steam_id(),
            can_ask: self.account.can_poll(),
            has_key: self.list_key().is_some(),
            location: self.location(now),
        }
    }

    fn map_commands(&mut self, commands: Vec<MapCommand>, out: &mut Vec<Effect>) {
        for command in commands {
            match command {
                MapCommand::AskPresence { request, ids } => {
                    if let Some(credential) = self.account.credential() {
                        out.push(Effect::AskPresence {
                            request: PresenceRequest::Maps(request),
                            credential: credential.clone(),
                            ids,
                        });
                    }
                }
                MapCommand::ReadFriends { request, whose } => {
                    if let Some(key) = self.list_key() {
                        out.push(Effect::ReadFriendsOf {
                            request,
                            key,
                            whose,
                        });
                    }
                }
                MapCommand::Save(json) => out.push(Effect::SaveMapStore(json)),
                MapCommand::Journal(record) => out.push(Effect::Journal(record)),
                MapCommand::Changed => {}
            }
        }
    }

    /// Whether the finder polls (04 §6.1): the Maps tab in sight, a map join running, or the
    /// lobby's search, while not quiet (09 LB-15).
    fn update_polling(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        let cs2_open = self.location(now).in_cs2;
        let view = self.view == View::Maps && !self.minimized && (self.focused || cs2_open);
        let join = self.joins.has_running_map_join();
        let keep = self.lobby.running() && !self.lobby.quiet();
        let parts = self.map_parts(now);
        let commands = self.finder.set_polling(
            view || join || keep,
            &parts.context(now, self.account.friends()),
        );
        self.map_commands(commands, out);
    }

    // --- Joins (03) ---

    fn with_world<T>(
        &mut self,
        now: UnixMs,
        state: Option<&UserState>,
        run: impl FnOnce(&mut Joins, &mut World<'_>) -> T,
    ) -> T {
        let location = self.location(now);
        let has_key = self.list_key().is_some();
        let lobby = self.lobby_target(now);
        let targets = MapTargets {
            finder: &self.finder,
            lobby: &lobby,
            location: &location,
            picked: &self.picked,
            has_key,
            names: self.casual.names(),
        };
        let mut world = World {
            now,
            user_state: state,
            log: &mut self.log,
            maps: &targets,
        };
        run(&mut self.joins, &mut world)
    }

    fn join_commands(&self, commands: Vec<Command>, out: &mut Vec<Effect>) {
        for command in commands {
            match command {
                Command::AskPresence {
                    attempt,
                    credential,
                    ids,
                } => out.push(Effect::AskPresence {
                    request: PresenceRequest::Join(attempt),
                    credential,
                    ids,
                }),
                Command::ReadSteamLog { attempt } => out.push(Effect::ReadSteamLog {
                    attempt,
                    pids: self.log.running_pids(),
                }),
                Command::Open(url) => out.push(Effect::Open(url)),
                Command::Journal(record) => out.push(Effect::Journal(record)),
                Command::Changed(_) => {}
            }
        }
    }

    fn cancel(&mut self, now: UnixMs, join: &JoinId, out: &mut Vec<Effect>) {
        if matches!(join, JoinId::LobbyMaps | JoinId::LobbyServer) {
            self.stop_lobby(now, "cancel", out);
            return;
        }
        let commands = self.joins.cancel(now, join, EndReason::Cancelled);
        self.join_commands(commands, out);
    }

    // --- Notifications (02 §17) ---

    /// The token's time, told once per token (02 NT-2; the design session's review of stage
    /// 4): `notice.tokenSoon` as its last hour begins, with its expiry for the minutes the
    /// page counts down; `notice.tokenExpired` in its place at the expiry, closed or not.
    /// Either goes once the token in use no longer says so: a new token, or a key. Both
    /// come from [`Account::expiry`], as the Account tab's dot does (02 EX-2).
    fn expiry_notices(&mut self, now: UnixMs) {
        match self.account.expiry_news(now) {
            Some(Expiry::LastHour) => {
                let serial = self.number();
                let expires_at = self.account.expires_at().map_or(0, |at| at.0);
                self.notification = Some(Notification::error(
                    serial,
                    &["notice.tokenSoon"],
                    vec![("expiresAt", expires_at.to_string())],
                ));
            }
            Some(Expiry::Expired) => self.notify_error(&["notice.tokenExpired"]),
            Some(Expiry::Fresh) | None => {}
        }
        let left = self.account.expiry(now);
        let outdated =
            self.notification
                .as_ref()
                .is_some_and(|shown| match shown.keys.as_slice() {
                    ["notice.tokenSoon"] => left != Some(Expiry::LastHour),
                    ["notice.tokenExpired"] => left != Some(Expiry::Expired),
                    _ => false,
                });
        if outdated {
            self.notification = None;
        }
    }

    fn notify_error(&mut self, keys: &[&'static str]) {
        let serial = self.number();
        self.notification = Some(Notification::error(serial, keys, Vec::new()));
    }

    fn number(&mut self) -> u64 {
        self.next_number += 1;
        self.next_number
    }
}

#[cfg(test)]
mod tests;
