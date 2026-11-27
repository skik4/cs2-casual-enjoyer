//! Pinned maps and the keeper (04 §12): a pinned-maps join started by itself when the
//! user's casual match ends or lands on a map not pinned, and the finder's "keep" need.

use super::labels::MapNames;
use crate::gsi_state::UserState;
use crate::steam::presence::CASUAL_ROUNDS_TO_WIN;

/// What a change of the pins asks of the rest of the core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinsChanged {
    /// Nothing more.
    Nothing,
    /// Nothing is pinned any more: a running pinned-maps join ends, reason `unpinned`.
    CancelPinnedJoin,
}

/// The pins, in the order pinned, for the run only (04 §12.1).
#[derive(Debug, Clone, Default)]
pub struct Keeper {
    pins: Vec<String>,
    /// CS2's last map and match state seen in a casual match.
    last_seen: Option<(String, bool)>,
}

impl Keeper {
    /// The pinned maps, in the order pinned.
    #[must_use]
    pub fn pins(&self) -> &[String] {
        &self.pins
    }

    /// Whether `map` is pinned.
    #[must_use]
    pub fn is_pinned(&self, map: &str) -> bool {
        self.pins.iter().any(|pinned| pinned == map)
    }

    /// The pinned row's name: the maps' names joined by " / " (04 §12.2).
    #[must_use]
    pub fn label(&self, names: &MapNames) -> String {
        self.pins
            .iter()
            .map(|map| names.label(map))
            .collect::<Vec<_>>()
            .join(" / ")
    }

    /// Pins or unpins a map. Pinning or unpinning clears the memory of the last state, so a
    /// pin set on another casual map, or at gameover, starts the join at once (04 §12.3).
    pub fn toggle(&mut self, map: &str) -> PinsChanged {
        if self.is_pinned(map) {
            self.pins.retain(|pinned| pinned != map);
        } else {
            self.pins.push(map.to_owned());
        }
        self.changed()
    }

    /// "Unpin all", or the pins let go (04 §12.4).
    pub fn clear(&mut self) -> PinsChanged {
        if self.pins.is_empty() {
            return PinsChanged::Nothing;
        }
        self.pins.clear();
        self.changed()
    }

    /// The user started a join (04 §12.4): a friend's, or a map's or server's on a map not
    /// pinned, lets every pin go.
    pub fn user_joined(&mut self, map: Option<&str>) -> PinsChanged {
        if !self.pins.is_empty() && map.is_none_or(|map| !self.is_pinned(map)) {
            return self.clear();
        }
        PinsChanged::Nothing
    }

    fn changed(&mut self) -> PinsChanged {
        self.last_seen = None;
        if self.pins.is_empty() {
            PinsChanged::CancelPinnedJoin
        } else {
            PinsChanged::Nothing
        }
    }

    /// CS2's state changed (04 §12.3): whether to start the pinned-maps join. Only in a
    /// casual match, when it is over (on any map) or on a map not pinned; each pair of map
    /// and over-or-not starts at most one join; the menu, loading, another mode or a silent
    /// CS2 start nothing and clear the memory; nothing starts while the join runs.
    pub fn on_gsi(&mut self, state: Option<&UserState>, pinned_join_running: bool) -> bool {
        if self.pins.is_empty() {
            return false;
        }
        let Some(map) = state
            .filter(|state| state.mode() == Some("casual"))
            .and_then(|state| state.map.as_ref())
        else {
            self.last_seen = None;
            return false;
        };
        let over = map.phase.as_deref() == Some("gameover");
        let seen = (map.name.clone(), over);
        if self.last_seen.as_ref() == Some(&seen) {
            return false;
        }
        self.last_seen = Some(seen);
        if self.is_pinned(&map.name) && !over {
            return false;
        }
        !pinned_join_running
    }

    /// Whether the pins need the finder polling (04 §12.5): only while a pinned-maps join may
    /// start soon. CS2's fresh state is required; in its menu yes; in a match that is not
    /// casual no; in a casual match at gameover, without a score from CS2, or from match
    /// point on, when a side has 7 rounds.
    #[must_use]
    pub fn keeps_polling(&self, state: Option<&UserState>) -> bool {
        if self.pins.is_empty() {
            return false;
        }
        let Some(state) = state else {
            return false;
        };
        let Some(map) = &state.map else {
            return true;
        };
        if map.mode.as_deref() != Some("casual") {
            return false;
        }
        if map.phase.as_deref() == Some("gameover") {
            return true;
        }
        map.score
            .is_none_or(|score| score.ct.max(score.t) >= CASUAL_ROUNDS_TO_WIN - 1)
    }
}

#[cfg(test)]
mod tests;
