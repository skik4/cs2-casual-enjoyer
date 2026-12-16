//! Starting a join (03 §2): the credentials first (owner's decision of 2026-11-07), then
//! whether the user is in CS2, then the launch offer or the attempt (03 §3).

use serde::Serialize;

use super::account::Missing;
use super::{App, Effect, PresenceRequest};
use crate::join::{Credentials, JoinId};
use crate::launch::{Ended, LAUNCH_URL, LaunchWait, Tick};
use crate::location::{InCs2, Step, in_cs2, steam_says};
use crate::maps::targets::PickedServer;
use crate::steam::presence::GameServerId;
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// A Join click (03 §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JoinRequest {
    /// A friend's row.
    Friend(SteamId64),
    /// A friend's map square: join once the friend plays a lobby map (02 JC-4). The page
    /// sends no maps; the click takes the lobby's then, so a CS2 launch or check in between
    /// changes nothing.
    FriendOnMaps(SteamId64, Vec<String>),
    /// A map row.
    Map(String),
    /// A server row: the map of the card clicked, and the label "<map> <score>" of the
    /// click (04 §11.1).
    Server {
        /// The server.
        server: GameServerId,
        /// Its map at the click.
        map: String,
        /// The label at the click.
        label: String,
    },
    /// "Start search" in the lobby's block (09 LB-1, LB-12).
    Lobby,
}

impl JoinRequest {
    /// The attempt's id; the lobby's search stands for its maps' attempt.
    #[must_use]
    pub fn id(&self) -> JoinId {
        match self {
            Self::Friend(id) | Self::FriendOnMaps(id, _) => JoinId::Friend(*id),
            Self::Map(map) => JoinId::Map(map.clone()),
            Self::Server { server, .. } => JoinId::Server(*server),
            Self::Lobby => JoinId::LobbyMaps,
        }
    }
}

/// A button of the launch offer, which the state block draws (03 §3, 05 §10.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchButton {
    /// Launch CS2, or Try Again after a launch that did not reach the menu.
    Launch,
    /// Close: no join starts, and a launch under way is called off.
    Close,
}

/// The launch's phase, which the state block draws (03 §3, 05 §10.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LaunchPhase {
    /// The offer, with Close and Launch CS2.
    Offer,
    /// The launch under way, with the spinner and Close.
    Launching,
    /// The launch did not reach the menu: Close and Retry.
    Failed,
    /// The footer's offer found CS2 running already: "CS2 is already running", with Close
    /// alone (05 §10.4, §10.5).
    Running,
}

/// The launch offer and its launch.
#[derive(Debug, Clone, Default)]
pub struct Launch {
    phase: Option<LaunchPhase>,
    join: Option<JoinRequest>,
    wait: Option<LaunchWait>,
    /// The footer's question to Steam, while it is out (05 §10.5).
    offer_check: Option<u64>,
}

impl Launch {
    /// The launch's phase; none while no launch shows.
    #[must_use]
    pub const fn phase(&self) -> Option<LaunchPhase> {
        self.phase
    }

    /// Whether the footer's offer is asking Steam, so its control reads as busy (05 §10.5).
    #[must_use]
    pub const fn offer_busy(&self) -> bool {
        self.offer_check.is_some()
    }

    /// Whether the launch holds a join's question rather than the footer's offer.
    #[must_use]
    pub const fn for_join(&self) -> bool {
        self.join.is_some()
    }

    /// The moment the launch wants to be woken.
    #[must_use]
    pub fn next_wake(&self) -> Option<UnixMs> {
        self.wait.as_ref().and_then(LaunchWait::next_wake)
    }

    /// CS2's state changed: whether the launch has reached the menu now.
    pub fn on_gsi(&mut self, state: Option<&crate::gsi_state::UserState>) -> bool {
        self.wait
            .as_mut()
            .and_then(|wait| wait.on_gsi(state))
            .is_some_and(|ended| ended == Ended::Ready)
    }
}

/// The text key that tells what a join is missing (03 §2; owner's decision of 2026-11-07).
const fn missing_key(missing: Missing) -> &'static str {
    match missing {
        Missing::Credential => "joinBlocked.credential",
        Missing::SteamId => "joinBlocked.steamId",
        Missing::Expired => "notice.tokenExpired",
        Missing::TurnedDown => "joinBlocked.turnedDown",
    }
}

impl App {
    /// A Join click (03 §2). A row whose attempt runs shows Cancel instead, which comes as a
    /// cancel; a second click for the same target while its CS2 check is out replaces the
    /// first, so one attempt starts.
    pub(super) fn join(&mut self, now: UnixMs, request: JoinRequest, out: &mut Vec<Effect>) {
        // A join on the lobby maps takes them at the click: those checked and in the
        // rotation (02 JC-4, 09 LB-14). With none, there is nothing to wait for.
        let request = match request {
            JoinRequest::FriendOnMaps(id, maps) if maps.is_empty() => {
                let maps = self.lobby.active_maps(self.casual.rotation());
                if maps.is_empty() {
                    return;
                }
                JoinRequest::FriendOnMaps(id, maps)
            }
            other => other,
        };
        let lobby = request == JoinRequest::Lobby;
        // A quiet search starts again at Start search (09 LB-8).
        let searching = self.lobby.running() && !self.lobby.quiet();
        if (lobby && searching) || (!lobby && self.joins.is_running(&request.id())) {
            return;
        }
        // A plain join and the search exclude each other: the page shows the other's
        // button off, and a click that comes anyway does nothing (09 LB-9).
        if (lobby && self.joins.any_plain_running()) || (!lobby && self.lobby.running()) {
            return;
        }
        let credentials = match self.account.usable(now) {
            Ok(credentials) => credentials,
            Err(missing) => {
                self.notify_error(&[missing_key(missing)]);
                return;
            }
        };
        let state = self.user_state(now);
        match in_cs2(InCs2::Running, &self.log, state.as_ref(), true) {
            Step::Answered(Some(false)) => self.offer_for_join(request),
            Step::Answered(_) => self.start_join(now, &request, credentials, out),
            Step::AskSteam => {
                let number = self.number();
                out.push(Effect::AskPresence {
                    request: PresenceRequest::Cs2Check(number),
                    credential: credentials.credential.clone(),
                    ids: vec![credentials.user],
                });
                self.cs2_check = Some((number, request));
            }
        }
    }

    /// Steam's answer to the CS2 check (03 §3): not in CS2 offers the launch; in CS2, or no
    /// answer, starts the join, since a launch offered for a CS2 that may run is wrong.
    pub(super) fn cs2_checked(
        &mut self,
        now: UnixMs,
        number: u64,
        answer: &crate::join::Answer,
        out: &mut Vec<Effect>,
    ) {
        let Some((_, request)) = self.cs2_check.take_if(|(asked, _)| *asked == number) else {
            return;
        };
        let Ok(credentials) = self.account.usable(now) else {
            return;
        };
        let said = steam_says(
            InCs2::Running,
            answer.get(&credentials.user).map(Option::as_ref),
        );
        if said == Some(false) {
            self.offer_for_join(request);
        } else {
            self.start_join(now, &request, credentials, out);
        }
    }

    /// Starts the attempt (03 §2, steps 3 to 5), or the lobby's search (09 LB-12).
    pub(super) fn start_join(
        &mut self,
        now: UnixMs,
        request: &JoinRequest,
        credentials: Credentials,
        out: &mut Vec<Effect>,
    ) {
        // Steam's answer to the CS2 check or the launch may come after the other kind has
        // started: the exclusion holds then too (09 LB-9).
        let lobby = *request == JoinRequest::Lobby;
        if (lobby && self.joins.any_plain_running()) || (!lobby && self.lobby.running()) {
            return;
        }
        if lobby {
            self.start_lobby(now, out);
            return;
        }
        if let JoinRequest::Server { server, map, label } = request {
            self.picked.insert(
                *server,
                PickedServer {
                    map: map.clone(),
                    label: label.clone(),
                },
            );
        }
        let maps = match request {
            JoinRequest::FriendOnMaps(_, maps) => Some(maps.clone()),
            _ => None,
        };
        self.start_attempt(now, &request.id(), credentials, maps, out);
    }

    /// Starts an attempt in the engine: a row's, or one of the lobby's.
    pub(super) fn start_attempt(
        &mut self,
        now: UnixMs,
        join: &JoinId,
        credentials: Credentials,
        maps: Option<Vec<String>>,
        out: &mut Vec<Effect>,
    ) {
        let state = self.user_state(now);
        let commands = self.with_world(now, state.as_ref(), |joins, world| {
            joins.start(world, join, credentials, maps)
        });
        self.join_commands(commands, out);
    }

    /// A join's question takes the launch, from the footer's offer too, and calls off a
    /// launch under way (03 §3).
    fn offer_for_join(&mut self, request: JoinRequest) {
        self.launch = super::Launch {
            phase: Some(LaunchPhase::Offer),
            join: Some(request),
            wait: None,
            offer_check: None,
        };
    }

    /// The footer's offer, with no join waiting (05 §10.5). Never over a launch that shows,
    /// and never while its own question is out. It asks first whether the user is in CS2,
    /// since "Waiting for CS2" only says CS2 has posted nothing, which a CS2 still starting
    /// does too: a CS2 running gets no second launch.
    pub(super) fn offer_launch(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        if self.launch.phase.is_some() || self.launch.offer_check.is_some() {
            return;
        }
        let state = self.user_state(now);
        let usable = self.account.usable(now);
        match in_cs2(InCs2::Running, &self.log, state.as_ref(), usable.is_ok()) {
            Step::Answered(Some(true)) => self.launch.phase = Some(LaunchPhase::Running),
            // The footer's Launch CS2 launches, as the block's does: one click, not two
            // (owner, 2026-12-16).
            Step::Answered(_) => self.start_launch(now, out),
            Step::AskSteam => {
                if let Ok(credentials) = usable {
                    let number = self.number();
                    self.launch.offer_check = Some(number);
                    out.push(Effect::AskPresence {
                        request: PresenceRequest::OfferCheck(number),
                        credential: credentials.credential,
                        ids: vec![credentials.user],
                    });
                }
            }
        }
    }

    /// Steam's answer to the footer's question (05 §10.5): CS2 running says so, with Close
    /// alone; no, or no answer, launches CS2 (owner, 2026-12-16). Nothing opens when a join's
    /// question took the launch meanwhile, or when CS2 has posted since.
    pub(super) fn offer_checked(
        &mut self,
        now: UnixMs,
        number: u64,
        answer: &crate::join::Answer,
        out: &mut Vec<Effect>,
    ) {
        if self.launch.offer_check != Some(number) {
            return;
        }
        self.launch.offer_check = None;
        if self.launch.phase.is_some() || self.user_state(now).is_some() {
            return;
        }
        let user = self.account.steam_id();
        let running =
            user.and_then(|user| steam_says(InCs2::Running, answer.get(&user).map(Option::as_ref)));
        if running == Some(true) {
            self.launch.phase = Some(LaunchPhase::Running);
        } else {
            self.start_launch(now, out);
        }
    }

    /// Launches CS2: the launching phase, its wait, and Steam's run link (05 §10.2).
    fn start_launch(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        self.launch.phase = Some(LaunchPhase::Launching);
        self.launch.wait = Some(LaunchWait::start(now));
        out.push(Effect::Open(LAUNCH_URL.to_owned()));
    }

    /// A button of the launch offer (03 §3).
    pub(super) fn launch_button(
        &mut self,
        now: UnixMs,
        button: LaunchButton,
        out: &mut Vec<Effect>,
    ) {
        match button {
            LaunchButton::Launch => {
                if matches!(
                    self.launch.phase,
                    Some(LaunchPhase::Offer | LaunchPhase::Failed)
                ) {
                    self.start_launch(now, out);
                }
            }
            LaunchButton::Close => self.launch = super::Launch::default(),
        }
    }

    /// The launch's wait at a wake (05 §10.2).
    pub(super) fn launch_tick(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        let Some(wait) = self.launch.wait.as_mut() else {
            return;
        };
        match wait.tick(now) {
            Tick::Wait => {}
            Tick::Ask(number) => match self.account.usable(now) {
                Ok(credentials) => out.push(Effect::AskPresence {
                    request: PresenceRequest::LaunchCheck(number),
                    credential: credentials.credential,
                    ids: vec![credentials.user],
                }),
                Err(_) => {
                    wait.answer(now, number, None);
                }
            },
            Tick::Ended(Ended::Ready) => self.launch_ready(now, out),
            Tick::Ended(Ended::TimedOut) => {
                self.launch.wait = None;
                self.launch.phase = Some(LaunchPhase::Failed);
            }
        }
    }

    /// Steam's answer to "is the user in CS2's menu" while a launch waits.
    pub(super) fn launch_checked(
        &mut self,
        now: UnixMs,
        number: u64,
        answer: &crate::join::Answer,
        out: &mut Vec<Effect>,
    ) {
        let user = self.account.steam_id();
        let Some(wait) = self.launch.wait.as_mut() else {
            return;
        };
        let in_menu = user
            .and_then(|user| steam_says(InCs2::InItsMenu, answer.get(&user).map(Option::as_ref)));
        if wait.answer(now, number, in_menu) == Some(Ended::Ready) {
            self.launch_ready(now, out);
        }
    }

    /// CS2 reached its menu: the launch ends, and the join waiting on it starts.
    pub(super) fn launch_ready(&mut self, now: UnixMs, out: &mut Vec<Effect>) {
        let launch = std::mem::take(&mut self.launch);
        if let Some(request) = launch.join
            && let Ok(credentials) = self.account.usable(now)
        {
            self.start_join(now, &request, credentials, out);
        }
    }
}
