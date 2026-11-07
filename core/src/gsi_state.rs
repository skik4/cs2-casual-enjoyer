//! What CS2 itself reports through GSI, and the owner of that fact: what CS2 does, while its
//! last post is fresh and comes from the entered account (05 §5, §6).

use serde_json::Value;

use crate::steam_id::SteamId64;
use crate::steam_log::SteamLog;
use crate::time::UnixMs;

/// How long a post counts: three of the cfg's 5-s heartbeats. CS2 posts at least once per
/// heartbeat, so a state older than that means it stopped posting: closed, crashed or stuck
/// (05 §5.3).
pub const FRESH_MS: i64 = 15_000;

/// Modes a join may pull the user out of (03 §4.5); any other running match is protected.
const INTERRUPTIBLE_MODES: [&str; 2] = ["casual", "deathmatch"];

/// Both sides' rounds won, when CS2 gives both as integers (05 §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    /// Rounds the CTs have won.
    pub ct: u32,
    /// Rounds the Ts have won.
    pub t: u32,
}

/// The map block of a post, present only while CS2 is on a server with a map loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapBlock {
    /// `map.name`, never empty.
    pub name: String,
    /// `map.mode`.
    pub mode: Option<String>,
    /// `map.phase`: `warmup`, `live`, `intermission`, `gameover`.
    pub phase: Option<String>,
    /// `map.team_ct.score` and `map.team_t.score`.
    pub score: Option<Score>,
    /// `map.round`, for the journal only.
    pub round: Option<i64>,
}

/// A post read: the fields of 05 §5.1, and nothing else of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GsiPost {
    /// `provider.steamid`: the account CS2 runs on.
    pub provider: Option<String>,
    /// The map block, when the user is on a server with a map loaded.
    pub map: Option<MapBlock>,
    /// `player.steamid`: the player CS2 shows, the user or someone they watch.
    pub player: Option<String>,
    /// `player.activity`: `menu`, `playing`, `textinput`.
    pub activity: Option<String>,
    /// `player.team`, for the journal only.
    pub team: Option<String>,
    /// The valid account ids among the keys of `allplayers`, the provider's own left out.
    pub listed: Vec<SteamId64>,
    /// How many players `allplayers` names, for the journal (03 §13).
    pub all_players: usize,
}

impl GsiPost {
    /// Reads a post; none for one that is not an object (05 §5.2).
    #[must_use]
    pub fn read(state: &Value) -> Option<Self> {
        state.as_object()?;
        let text = |value: &Value| match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            _ => None,
        };
        let string = |value: &Value| value.as_str().map(str::to_owned);
        let provider = text(&state["provider"]["steamid"]);
        let map = &state["map"];
        let map = map["name"]
            .as_str()
            .filter(|name| !name.is_empty())
            .map(|name| MapBlock {
                name: name.to_owned(),
                mode: string(&map["mode"]),
                phase: string(&map["phase"]),
                score: score(map),
                round: map["round"].as_i64(),
            });
        let listed = state["allplayers"]
            .as_object()
            .into_iter()
            .flat_map(|players| players.keys())
            .filter(|id| provider.as_deref() != Some(id.as_str()))
            .filter_map(|id| SteamId64::parse(id))
            .collect();
        Some(Self {
            all_players: state["allplayers"]
                .as_object()
                .map_or(0, serde_json::Map::len),
            map,
            player: text(&state["player"]["steamid"]),
            activity: string(&state["player"]["activity"]),
            team: string(&state["player"]["team"]),
            listed,
            provider,
        })
    }
}

/// The rounds each side has won, taken only when both are integers (05 §5.1).
fn score(map: &Value) -> Option<Score> {
    let side = |key: &str| u32::try_from(map[key]["score"].as_u64()?).ok();
    Some(Score {
        ct: side("team_ct")?,
        t: side("team_t")?,
    })
}

/// What CS2 does, from the latest fresh post of the entered account (05 §5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserState {
    /// The post's map block: in a match, on a server with a map loaded. None is the menu,
    /// loading included, since GSI posts menu heartbeats until the map has loaded.
    pub map: Option<MapBlock>,
    /// `player.activity`.
    pub activity: Option<String>,
    /// When the map was loaded, as the posts tell it (05 §5.4).
    pub map_loaded_at: Option<UnixMs>,
}

impl UserState {
    /// In a match: a map block with a name. The pause menu on a server still counts.
    #[must_use]
    pub const fn in_match(&self) -> bool {
        self.map.is_some()
    }

    /// The mode, in a match.
    #[must_use]
    pub fn mode(&self) -> Option<&str> {
        self.map.as_ref()?.mode.as_deref()
    }

    /// In a match a join must never pull the user out of: any mode but casual and
    /// deathmatch, a match without a mode included (05 §5.2, S11). GSI cannot tell offline
    /// training from a real match; the join loop asks Steam for that.
    #[must_use]
    pub fn in_protected_match(&self) -> bool {
        self.in_match()
            && !self
                .mode()
                .is_some_and(|mode| INTERRUPTIBLE_MODES.contains(&mode))
    }

    /// The match is over: phase `gameover`.
    #[must_use]
    pub fn match_over(&self) -> bool {
        self.map
            .as_ref()
            .is_some_and(|map| map.phase.as_deref() == Some("gameover"))
    }
}

/// The owner of what CS2 reports (05 §5).
#[derive(Debug, Clone, Default)]
pub struct Gsi {
    last: Option<(UnixMs, GsiPost)>,
    map_loaded_at: Option<UnixMs>,
}

impl Gsi {
    /// Takes a post that came at `at` (05 §5.3, §5.4). A post in a match counts as a new map
    /// load when the post before it was not fresh, not in a match, or on another map.
    pub fn on_post(&mut self, at: UnixMs, post: GsiPost, log: &SteamLog) {
        let previous = self.fresh_post(at, log);
        if let Some(map) = &post.map {
            let same_map = previous
                .and_then(|previous| previous.map.as_ref())
                .is_some_and(|before| before.name == map.name);
            if !same_map {
                self.map_loaded_at = Some(at);
            }
        }
        self.last = Some((at, post));
    }

    /// Whether anything has posted this run, of any account.
    #[must_use]
    pub const fn has_posted(&self) -> bool {
        self.last.is_some()
    }

    /// The last post while it counts: at most [`FRESH_MS`] old, and not from before a close
    /// the log shows in or after its second (05 §5.3).
    fn fresh_post(&self, now: UnixMs, log: &SteamLog) -> Option<&GsiPost> {
        let (at, post) = self.last.as_ref()?;
        (now.0 - at.0 <= FRESH_MS && !log.closed_since(*at)).then_some(post)
    }

    /// Whether the last post counts at `now`, whatever its account.
    #[must_use]
    pub fn is_fresh(&self, now: UnixMs, log: &SteamLog) -> bool {
        self.fresh_post(now, log).is_some()
    }

    /// When the last post stops counting by age alone: the moment to look again, since
    /// nothing else marks CS2 falling silent (05 §5.3).
    #[must_use]
    pub fn stale_at(&self) -> Option<UnixMs> {
        self.last
            .as_ref()
            .map(|(at, _)| UnixMs(at.0 + FRESH_MS + 1))
    }

    /// Whether a fresh post comes from another account than `expected`. Without a valid
    /// account entered, nothing is checked (05 §5.5).
    #[must_use]
    pub fn other_account(&self, now: UnixMs, log: &SteamLog, expected: Option<SteamId64>) -> bool {
        let Some(expected) = expected else {
            return false;
        };
        self.fresh_post(now, log)
            .and_then(|post| post.provider.as_deref())
            .is_some_and(|provider| provider != expected.to_string())
    }

    /// What CS2 does: none when nothing fresh came, or it came from another account, and
    /// every reader then acts as without GSI (05 §5.2, §5.5).
    #[must_use]
    pub fn user_state(
        &self,
        now: UnixMs,
        log: &SteamLog,
        expected: Option<SteamId64>,
    ) -> Option<UserState> {
        if self.other_account(now, log, expected) {
            return None;
        }
        let post = self.fresh_post(now, log)?;
        Some(UserState {
            map: post.map.clone(),
            activity: post.activity.clone(),
            map_loaded_at: self.map_loaded_at,
        })
    }

    /// The player CS2 shows when it is not the user: someone the user watches, on the
    /// user's server (05 §5.6). Freshness only; the caller checks the account (05 S8).
    #[must_use]
    pub fn observed(&self, now: UnixMs, log: &SteamLog) -> Option<SteamId64> {
        let post = self.fresh_post(now, log)?;
        let own = post.provider.as_deref()?;
        let observed = post.player.as_deref().filter(|player| *player != own)?;
        SteamId64::parse(observed)
    }

    /// The players CS2 lists, the user left out (05 §5.6). Often none: Valve documents the
    /// list for observers and GOTV only.
    #[must_use]
    pub fn listed(&self, now: UnixMs, log: &SteamLog) -> Vec<SteamId64> {
        self.fresh_post(now, log)
            .map(|post| post.listed.clone())
            .unwrap_or_default()
    }

    /// The last post and when it came, whatever its age or account, for the join journal
    /// (05 §5.7).
    #[must_use]
    pub fn last_post(&self) -> Option<(UnixMs, &GsiPost)> {
        self.last.as_ref().map(|(at, post)| (*at, post))
    }
}

/// How the GSI setup of this run ended (05 §4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// Every step done; `changed` when the cfg was written this run.
    Ready {
        /// The cfg was written this run.
        changed: bool,
    },
    /// No CS2 folder: the endpoint listens anyway.
    Cs2NotFound,
    /// A step failed.
    Error,
}

/// The footer's GSI status (05 §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indicator {
    /// A fresh post from the entered account, or with no valid account entered.
    Active,
    /// A fresh post from another account.
    OtherAccount,
    /// The cfg was written this run, and a CS2 open at the app's start may still run on
    /// the old one.
    Restart,
    /// Set up, and nothing to do but start CS2; the one state the user can press.
    Waiting,
    /// CS2 not found.
    Unavailable,
    /// The setup failed.
    Error,
}

/// The footer's status at `now` (05 §6). A fresh post wins over the setup's outcome; a
/// restart is asked for only while the CS2 open at the app's start may still run on the
/// old cfg, and never once anything has posted this run.
#[must_use]
pub fn indicator(
    now: UnixMs,
    gsi: &Gsi,
    log: &SteamLog,
    setup: Option<Setup>,
    expected: Option<SteamId64>,
) -> Indicator {
    if gsi.is_fresh(now, log) {
        return if gsi.other_account(now, log, expected) {
            Indicator::OtherAccount
        } else {
            Indicator::Active
        };
    }
    match setup {
        Some(Setup::Ready { changed: true })
            if !gsi.has_posted() && log.open_since_app_start() != Some(false) =>
        {
            Indicator::Restart
        }
        Some(Setup::Ready { .. }) | None => Indicator::Waiting,
        Some(Setup::Cs2NotFound) => Indicator::Unavailable,
        Some(Setup::Error) => Indicator::Error,
    }
}

#[cfg(test)]
mod tests;
