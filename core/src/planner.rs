//! The polling planner: the one place that decides when the friends refresh asks Steam,
//! and that the user's own presence rides with it (02 §10, §11; architecture, "Polling
//! planner").
//!
//! The map finder's needs, joins and the launch wait join this module in their steps.

use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// How often a friends round comes while the refresh runs: 0.9.7's 3 s, with no recorded
/// reason (02 AR-3).
pub const FRIENDS_ROUND_MS: i64 = 3_000;

/// What the planner needs to know of the app at a tick (02 AR-4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one check of 02 AR-4, read on its own"
)]
pub struct Conditions {
    /// The tutorial runs.
    pub tutorial: bool,
    /// The window is minimized, as the window system tells it, not the page (02 AR-7).
    pub minimized: bool,
    /// The lobby's search runs and is not quiet: its members are asked about while the
    /// window is minimized too (09 LB-15).
    pub lobby: bool,
    /// Steam has turned down the credential in the field (02 §6).
    pub credential_turned_down: bool,
    /// The saved friends list belongs to the account and credential in use (02 LD-4).
    pub list_in_use: bool,
    /// The friends.
    pub friends: Vec<SteamId64>,
    /// The user's own account, when one is entered.
    pub user: Option<SteamId64>,
}

/// A round to send: one presence call (02 AR-5, UL-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    /// The user first, so that a batch Steam stops early still says where the user is;
    /// then the friends, each once.
    pub ids: Vec<SteamId64>,
}

/// The friends refresh: stopped, or running with a round every [`FRIENDS_ROUND_MS`]; and
/// whether a round is still out (02 §10).
#[derive(Debug, Clone, Default)]
pub struct FriendsRefresh {
    next_round_at: Option<UnixMs>,
    round_out: bool,
}

impl FriendsRefresh {
    /// Whether the refresh runs.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.next_round_at.is_some()
    }

    /// Starts the refresh (02 AR-1): refused while the tutorial runs or with no friend to
    /// ask about. A start sends a round at once, outside the checks of AR-4, and a round of
    /// an earlier start that never ends does not hold up this one.
    ///
    /// 0.9.7 waited 500 ms before the first round of a run and after the tutorial, with no
    /// recorded reason; 1.0 waits for nothing (`CLAUDE.md`, no magic-number waits).
    pub fn start(&mut self, now: UnixMs, conditions: &Conditions) -> Option<Round> {
        if conditions.tutorial || conditions.friends.is_empty() {
            return None;
        }
        self.next_round_at = Some(UnixMs(now.0 + FRIENDS_ROUND_MS));
        self.round_out = true;
        Some(round(conditions))
    }

    /// Stops the refresh: only when the tutorial starts (02 AR-2, AR-9).
    pub fn stop(&mut self) {
        self.next_round_at = None;
        self.round_out = false;
    }

    /// The moment the planner wants to be asked again, if the refresh runs.
    #[must_use]
    pub const fn next_tick(&self) -> Option<UnixMs> {
        self.next_round_at
    }

    /// A tick: once the round's moment has come, a round when the checks of AR-4 let it
    /// go, and the moment of the next one, kept on the 3-s beat from the start.
    pub fn tick(&mut self, now: UnixMs, conditions: &Conditions) -> Option<Round> {
        let due = self.next_round_at.filter(|due| *due <= now)?;
        let mut next = due;
        while next <= now {
            next = UnixMs(next.0 + FRIENDS_ROUND_MS);
        }
        self.next_round_at = Some(next);
        self.checked_round(conditions)
    }

    /// The window came back from a minimize: one round at once if the refresh runs, then the
    /// beat as before; a restore while it is stopped asks nothing (02 AR-7).
    pub fn restored(&mut self, conditions: &Conditions) -> Option<Round> {
        if !self.is_running() {
            return None;
        }
        self.checked_round(conditions)
    }

    /// The round out has ended, answered or not (02 AR-6, AR-8).
    pub fn round_ended(&mut self) {
        self.round_out = false;
    }

    /// The checks before a round, in order (02 AR-4, AR-8): the tutorial, a minimized
    /// window, a round still out, a credential Steam turned down; then a round when the
    /// list is in use and has ids.
    fn checked_round(&mut self, conditions: &Conditions) -> Option<Round> {
        if conditions.tutorial
            || (conditions.minimized && !conditions.lobby)
            || self.round_out
            || conditions.credential_turned_down
            || !conditions.list_in_use
            || conditions.friends.is_empty()
        {
            return None;
        }
        self.round_out = true;
        Some(round(conditions))
    }
}

/// The ids of a round: the user first, then the friends, each once.
fn round(conditions: &Conditions) -> Round {
    let mut seen = std::collections::HashSet::new();
    let ids = conditions
        .user
        .into_iter()
        .chain(conditions.friends.iter().copied())
        .filter(|id| seen.insert(*id))
        .collect();
    Round { ids }
}

#[cfg(test)]
mod tests;
