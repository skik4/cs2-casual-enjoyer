//! The shell's event loop (plan, step 6): the one task that owns the app and the files,
//! carries out the app's effects through the adapters, and shows the page each snapshot.
//!
//! Steam's requests run on tasks of their own and come back as inputs, so a slow answer
//! never holds up a GSI post, a click or a join's next look.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use casual_adapters::coplay_file::CoplayFile;
use casual_adapters::game_log::{GameLogFile, LOOK_INTERVAL};
use casual_adapters::gsi_endpoint::{GsiEndpoint, Post};
use casual_adapters::journal_file::{JournalFile, MAX_LINES_PER_APPEND};
use casual_adapters::map_store_file::{MapLoaded, MapStoreFile};
use casual_adapters::settings_store::{self, SettingsStore};
use casual_adapters::steam::AppTransport;
use casual_adapters::steam::client::{CredentialChange, SteamClient};
use casual_adapters::steam::transport::HttpTransport;
use casual_adapters::win::process_runs;
use casual_adapters::{cs2_package, gsi_setup, locate, opener};
use casual_core::app::{App, Effect, Input, Snapshot};
use casual_core::gsi_state::GsiPost;
use casual_core::join::Record;
use casual_core::map_store::MapStore;
use casual_core::maps::casual::CasualMaps;
use casual_core::steam_id::SteamId64;
use casual_core::steam_log::SteamLog;
use casual_core::time::UnixMs;

use crate::updates::Updates;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, MissedTickBehavior};

/// What reaches the loop.
#[derive(Debug)]
pub enum Event {
    /// An input for the app.
    Input(Box<Input>),
    /// The app quits: flush the journal, then answer.
    Quit(oneshot::Sender<()>),
}

/// Shows a snapshot to the page.
pub type Show = Box<dyn Fn(&Snapshot) + Send>;

/// The moment now, as the core counts it.
#[must_use]
pub fn now() -> UnixMs {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(UnixMs(0), |since| {
            UnixMs(i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
        })
}

/// The UTC day of a moment, for the day's request counts (06 §11).
const fn day_of(at: UnixMs) -> i64 {
    at.0.div_euclid(86_400_000)
}

struct Loop {
    app: App,
    events: mpsc::UnboundedSender<Event>,
    client: Option<SteamClient<AppTransport>>,
    steam_dir: Option<PathBuf>,
    log_file: Option<GameLogFile>,
    coplay: Option<(SteamId64, CoplayFile)>,
    journal: JournalFile,
    journal_lines: Vec<String>,
    settings: SettingsStore,
    map_store: MapStoreFile,
    show: Show,
    requests_day: i64,
    check_run: bool,
    updates: Option<Updates>,
}

/// Runs the loop until the app quits. A check run (`check_run`) writes nothing outside its
/// data folder and opens no link (`CLAUDE.md`, "Safety").
pub async fn run(
    data_dir: PathBuf,
    events: mpsc::UnboundedSender<Event>,
    mut inbox: mpsc::UnboundedReceiver<Event>,
    show: Show,
    check_run: bool,
    updates: Option<Updates>,
) {
    let start = now();
    let (settings, settings_store) = settings_store::load_at_start(&data_dir);
    let (store, map_store) = load_map_store(&data_dir);
    // An end-to-end run plays Steam from a file and leaves the real Steam folder alone.
    let steam_dir = if e2e_scenario().is_some() {
        None
    } else {
        locate::find_steam_dir()
    };
    // Found once, for the GSI setup and casual's maps (05 §3).
    let cs2_dir = steam_dir.as_deref().and_then(locate::find_cs2_dir);
    let (log_file, log) = match steam_dir.as_deref().map(GameLogFile::open) {
        Some(Ok((file, lines))) => (Some(file), SteamLog::read_back(lines)),
        Some(Err(error)) => {
            log::warn!("Steam's game log could not be opened: {}", error.kind());
            (None, SteamLog::unusable())
        }
        None => {
            log::warn!("Steam's folder was not found");
            (None, SteamLog::unusable())
        }
    };
    let client = steam_client(&events, &data_dir);
    let mut this = Loop {
        app: App::new(settings, store, log, start),
        events: events.clone(),
        client,
        steam_dir,
        log_file,
        coplay: None,
        journal: JournalFile::new(&data_dir),
        journal_lines: Vec::new(),
        settings: settings_store,
        map_store,
        show,
        requests_day: day_of(start),
        check_run,
        updates,
    };
    let effects = this.app.start(start);
    this.carry_out(start, effects);
    let effects = this.app.start_updates(start, this.updates.is_some());
    this.carry_out(start, effects);

    let (posts, mut post_inbox) = mpsc::unbounded_channel::<Post>();
    read_casual_maps(cs2_dir.clone(), events.clone());
    // A check run never writes CS2's cfg: it would hand the owner's CS2 the check's own
    // GSI token, and the next real start would have to ask for a restart of CS2.
    let cs2_for_gsi = if check_run { None } else { cs2_dir.as_deref() };
    let gsi = gsi_setup::set_up(&data_dir, cs2_for_gsi, posts).await;
    let _endpoint: Option<GsiEndpoint> = gsi.endpoint;
    this.input(now(), Input::GsiSetup(gsi.setup));

    let mut look = tokio::time::interval(LOOK_INTERVAL);
    look.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let wake = this.app.next_wake(now()).map(|at| instant_of(at, now()));
        tokio::select! {
            event = inbox.recv() => match event {
                Some(Event::Input(input)) => this.input(now(), *input),
                Some(Event::Quit(done)) => {
                    this.quit(now());
                    let _ = done.send(());
                    return;
                }
                None => return,
            },
            Some(post) = post_inbox.recv() => this.post(&post),
            _ = look.tick() => this.look(now()),
            () = sleep_until(wake) => {
                let at = now();
                let effects = this.app.wake(at);
                this.carry_out(at, effects);
            }
        }
    }
}

/// Reads casual's maps out of CS2's package off the loop, and hands them to the app (05
/// §2.1). It only reads, so a check run reads them too. Without CS2 the app keeps the
/// servers' maps and tidied names.
fn read_casual_maps(cs2_dir: Option<PathBuf>, events: mpsc::UnboundedSender<Event>) {
    let Some(cs2_dir) = cs2_dir else {
        return;
    };
    tokio::task::spawn_blocking(move || {
        let files = cs2_package::read_casual_files(&cs2_dir);
        let casual = CasualMaps::read(files.gamemodes.as_deref(), files.names.as_deref());
        let rotation = casual.maps([]).len();
        log::info!(
            "casual's maps from CS2's files: {rotation} maps, {} names",
            casual.names().len()
        );
        let _ = events.send(Event::Input(Box::new(Input::CasualMaps(casual))));
    });
}

/// Sleeps until `wake`, or for ever without one.
async fn sleep_until(wake: Option<Instant>) {
    match wake {
        Some(wake) => tokio::time::sleep_until(wake).await,
        None => std::future::pending().await,
    }
}

/// The tokio instant of a moment of the app's clock.
/// CS2's program, as Steam's game log names it (`...\game\bin\win64\cs2.exe`).
const CS2_EXE: &str = "cs2.exe";

/// The processes of `pids` that Windows says no longer run CS2, asked right before a connect:
/// Steam's game log notes an end about 2 s after it (03 §4.6). A process Windows will not
/// tell about counts as running, so the log decides as before.
fn cs2_gone(pids: &[u32]) -> Vec<u32> {
    let gone: Vec<u32> = pids
        .iter()
        .copied()
        .filter(|pid| process_runs(*pid, CS2_EXE) == Some(false))
        .collect();
    for pid in &gone {
        log::info!("CS2's process {pid} is gone before Steam's log says so");
    }
    gone
}

fn instant_of(at: UnixMs, now: UnixMs) -> Instant {
    let ahead = u64::try_from(at.0 - now.0).unwrap_or(0);
    Instant::now() + Duration::from_millis(ahead)
}

fn load_map_store(data_dir: &Path) -> (MapStore, MapStoreFile) {
    let mut file = MapStoreFile::new(data_dir);
    let store = match file.load() {
        Ok(MapLoaded::Read(store)) => store,
        Ok(MapLoaded::Missing) => MapStore::default(),
        Ok(MapLoaded::Broken { .. }) => {
            log::warn!("map-finder.json held no store and was kept aside");
            MapStore::default()
        }
        Err(error) => {
            log::warn!("map-finder.json could not be read: {}", error.kind());
            MapStore::default()
        }
    };
    (store, file)
}

/// The environment variable that names the scenario file of an end-to-end run.
#[cfg(feature = "e2e")]
const E2E_STEAM_VAR: &str = "CASUAL_ENJOYER_E2E_STEAM";

/// The scenario of an end-to-end run: only in a build with the `e2e` feature.
#[cfg(feature = "e2e")]
fn e2e_scenario() -> Option<PathBuf> {
    std::env::var_os(E2E_STEAM_VAR).map(PathBuf::from)
}

#[cfg(not(feature = "e2e"))]
const fn e2e_scenario() -> Option<PathBuf> {
    None
}

/// The transport: Steam over HTTPS, or the scenario of an end-to-end run.
fn transport(data_dir: &Path) -> Option<AppTransport> {
    #[cfg(feature = "e2e")]
    if let Some(scenario) = e2e_scenario() {
        log::info!("Steam is played from a file: an end-to-end run");
        return Some(AppTransport::Scripted(
            casual_adapters::steam::scripted::ScriptedTransport::new(
                scenario,
                data_dir.join("steam-requests.log"),
            ),
        ));
    }
    let _ = data_dir;
    let Ok(transport) = HttpTransport::new() else {
        log::error!("the HTTPS client could not be built");
        return None;
    };
    Some(AppTransport::Http(transport))
}

fn steam_client(
    events: &mpsc::UnboundedSender<Event>,
    data_dir: &Path,
) -> Option<SteamClient<AppTransport>> {
    let transport = transport(data_dir)?;
    let events = events.clone();
    Some(SteamClient::new(
        transport,
        Box::new(move |change| {
            let input = match change {
                CredentialChange::TurnedDown(secret) => Input::CredentialState {
                    secret,
                    turned_down: true,
                },
                CredentialChange::TakenAgain(secret) => Input::CredentialState {
                    secret,
                    turned_down: false,
                },
                CredentialChange::Answered(secret) => Input::CredentialAnswered(secret),
            };
            let _ = events.send(Event::Input(Box::new(input)));
        }),
    ))
}

impl Loop {
    fn input(&mut self, at: UnixMs, input: Input) {
        let effects = self.app.handle(at, input);
        self.carry_out(at, effects);
    }

    /// A post from CS2: the game log is read first, so the post is judged against it
    /// (05 §7.5).
    fn post(&mut self, post: &Post) {
        let Some(read) = GsiPost::read(&post.state) else {
            return;
        };
        let lines = self.read_log();
        self.input(post.at, Input::Gsi { post: read, lines });
    }

    /// The new lines of the game log; none when it cannot be read now.
    fn read_log(&mut self) -> Vec<casual_core::steam_log::LogLine> {
        let Some(file) = self.log_file.as_mut() else {
            return Vec::new();
        };
        file.read_new().unwrap_or_else(|error| {
            log::warn!("Steam's game log could not be read: {}", error.kind());
            Vec::new()
        })
    }

    /// Once a second: the game log, the coplay file, the journal, the day's requests.
    fn look(&mut self, at: UnixMs) {
        if let Some(file) = self.log_file.as_mut() {
            match file.look() {
                Ok(Some(lines)) => self.input(at, Input::LogLines(lines)),
                Ok(None) => {}
                Err(error) => {
                    log::warn!("Steam's game log could not be read: {}", error.kind());
                    self.input(at, Input::LogUnreadable);
                }
            }
        }
        self.look_coplay(at);
        self.flush_journal();
        if day_of(at) != self.requests_day {
            self.note_requests(at);
            self.requests_day = day_of(at);
        }
    }

    /// The coplay file of the account in use, when it changed (08, step 1).
    fn look_coplay(&mut self, at: UnixMs) {
        let (Some(steam_dir), Some(user)) = (self.steam_dir.as_deref(), self.app.user()) else {
            return;
        };
        if self.coplay.as_ref().is_none_or(|(of, _)| *of != user) {
            self.coplay = Some((user, CoplayFile::new(steam_dir, user)));
        }
        let Some((_, file)) = self.coplay.as_mut() else {
            return;
        };
        match file.look() {
            Ok(Some(entries)) => self.input(at, Input::Coplay(entries)),
            Ok(None) => {}
            Err(error) => log::warn!("the coplay file could not be read: {}", error.kind()),
        }
    }

    /// The day's requests, into the journal (06 §11; owner's decision of 2026-11-07).
    fn note_requests(&mut self, at: UnixMs) {
        let Some(client) = &self.client else {
            return;
        };
        let counts = client.take_request_counts();
        let record = Record::new(at, "requests")
            .with("day", self.requests_day)
            .with("token", counts.token)
            .with("key", counts.key);
        self.journal_lines.push(record.to_line());
    }

    fn flush_journal(&mut self) {
        while !self.journal_lines.is_empty() {
            let batch: Vec<String> = self
                .journal_lines
                .drain(..self.journal_lines.len().min(MAX_LINES_PER_APPEND))
                .collect();
            match self.journal.append(&batch) {
                Ok(0) => {}
                Ok(left_out) => log::warn!("journal: {left_out} lines too long were left out"),
                Err(error) => log::warn!("journal: a batch was lost: {error:?}"),
            }
        }
    }

    /// The app quits (03 §16, "Journal losses"): the day's requests and the journal are
    /// written before it goes.
    fn quit(&mut self, at: UnixMs) {
        self.note_requests(at);
        self.flush_journal();
        log::info!("the app quits");
        // 07 U9: a version downloaded but not installed goes in now, silently.
        let effects = self.app.quitting();
        self.carry_out(at, effects);
    }

    fn carry_out(&mut self, at: UnixMs, effects: Vec<Effect>) {
        let mut changed = false;
        for effect in effects {
            match effect {
                Effect::Changed => changed = true,
                Effect::Journal(record) => self.journal_lines.push(record.to_line()),
                Effect::SaveSettings(settings) => match self.settings.save(&settings) {
                    Ok(problems) => {
                        for problem in problems {
                            log::warn!("settings: {problem:?}");
                        }
                    }
                    Err(error) => log::error!("settings could not be written: {error:?}"),
                },
                Effect::SaveMapStore(json) => {
                    let store = MapStore::from_json(json);
                    if let Err(error) = self.map_store.save(&store) {
                        log::error!("map-finder.json could not be written: {error:?}");
                    }
                }
                Effect::Update(command) => {
                    if let Some(updates) = &self.updates {
                        updates.carry_out(command, &self.events);
                    }
                }
                Effect::Open(_) if self.check_run => log::info!("a check run opens no link"),
                Effect::Open(url) => {
                    if let Err(error) = opener::open(&url) {
                        log::warn!("a link did not open: {error:?}");
                    }
                }
                Effect::ReadSteamAccount => {
                    let id = self
                        .steam_dir
                        .as_deref()
                        .and_then(locate::last_steam_account);
                    let more = self.app.handle(at, Input::SteamAccount(id));
                    self.carry_out(at, more);
                }
                Effect::ReadSteamLog { attempt, pids } => {
                    let lines = self.read_log();
                    let gone = cs2_gone(&pids);
                    let more = self.app.handle(
                        at,
                        Input::LogReadFor {
                            attempt,
                            lines,
                            gone,
                        },
                    );
                    self.carry_out(at, more);
                }
                effect => self.ask_steam(effect),
            }
        }
        if changed {
            (self.show)(&self.app.snapshot(at));
        }
    }

    /// Sends a request to Steam on a task of its own; its answer comes back as an input.
    fn ask_steam(&self, effect: Effect) {
        let Some(client) = self.client.clone() else {
            return;
        };
        let events = self.events.clone();
        tauri::async_runtime::spawn(async move {
            let input = match effect {
                Effect::AskPresence {
                    request,
                    credential,
                    ids,
                } => Input::Presence {
                    request,
                    answer: client.presence(&credential, &ids).await,
                },
                Effect::ReadOwnFriends { load, credentials } => Input::OwnFriends {
                    load,
                    result: client
                        .own_friends(&credentials.credential, credentials.user)
                        .await,
                },
                Effect::ReadFriendsOf {
                    request,
                    key,
                    whose,
                } => Input::FriendsOf {
                    request,
                    result: client.friends_of(&key, whose).await,
                },
                Effect::ResolveVanity { key, name } => {
                    Input::Vanity(client.resolve_vanity(&key, &name).await)
                }
                Effect::ResolveCustomName {
                    serial,
                    key,
                    entry,
                    name,
                } => Input::CustomName {
                    serial,
                    entry,
                    result: client.resolve_vanity(&key, &name).await,
                },
                _ => return,
            };
            let _ = events.send(Event::Input(Box::new(input)));
        });
    }
}
