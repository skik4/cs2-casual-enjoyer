//! Launching CS2 and waiting for its menu (05 §10.2; 03 §3).
//!
//! The launch hands `steam://run/730/` to Steam and waits for CS2's main menu: GSI posting
//! the menu ends the wait at once; while GSI does not deliver, "is the user in CS2's menu"
//! is asked every [`LOBBY_POLL_MS`], until [`LAUNCH_TIMEOUT_MS`].

use crate::gsi_state::UserState;
use crate::time::UnixMs;

/// How often "is the user in CS2's menu" is asked while GSI does not deliver: 0.9.7's
/// fallback, the first time this long after the launch (05 §10.2).
pub const LOBBY_POLL_MS: i64 = 3_000;

/// The launch's deadline: without one, a CS2 that never starts would be polled forever.
/// 0.9.7's value, with no recorded reason (03 §15).
pub const LAUNCH_TIMEOUT_MS: i64 = 180_000;

/// The URL that launches CS2 (05 §11).
pub const LAUNCH_URL: &str = "steam://run/730/";

/// How a wait ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// CS2 reached its menu.
    Ready,
    /// The deadline passed.
    TimedOut,
}

/// What the wait asks of the shell at a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    /// Nothing yet.
    Wait,
    /// Ask whether the user is in CS2's menu, and hand the answer to [`LaunchWait::answer`]
    /// with this number.
    Ask(u64),
    /// The wait has ended.
    Ended(Ended),
}

/// One launch's wait for CS2's menu.
#[derive(Debug, Clone)]
pub struct LaunchWait {
    started: UnixMs,
    next_poll: UnixMs,
    asked: Option<u64>,
    asks: u64,
    ended: Option<Ended>,
}

impl LaunchWait {
    /// A wait that starts as the launch URL goes to Steam.
    #[must_use]
    pub const fn start(now: UnixMs) -> Self {
        Self {
            started: now,
            next_poll: UnixMs(now.0 + LOBBY_POLL_MS),
            asked: None,
            asks: 0,
            ended: None,
        }
    }

    /// How the wait ended, once it has.
    #[must_use]
    pub const fn ended(&self) -> Option<Ended> {
        self.ended
    }

    /// The moment the wait wants to be asked again.
    #[must_use]
    pub const fn next_wake(&self) -> Option<UnixMs> {
        if self.ended.is_some() {
            return None;
        }
        let deadline = UnixMs(self.started.0 + LAUNCH_TIMEOUT_MS);
        if self.asked.is_some() || self.next_poll.0 > deadline.0 {
            Some(deadline)
        } else {
            Some(self.next_poll)
        }
    }

    /// CS2's state changed: the menu ends the wait at once; a match does not (05 §10.2).
    pub fn on_gsi(&mut self, state: Option<&UserState>) -> Option<Ended> {
        if self.ended.is_none() && state.is_some_and(|state| !state.in_match()) {
            self.ended = Some(Ended::Ready);
        }
        self.ended
    }

    /// A tick: the deadline, or the next question. One question is out at a time.
    pub fn tick(&mut self, now: UnixMs) -> Tick {
        if let Some(ended) = self.ended {
            return Tick::Ended(ended);
        }
        if now.0 - self.started.0 >= LAUNCH_TIMEOUT_MS {
            self.ended = Some(Ended::TimedOut);
            return Tick::Ended(Ended::TimedOut);
        }
        if self.asked.is_some() || now < self.next_poll {
            return Tick::Wait;
        }
        self.asks += 1;
        self.asked = Some(self.asks);
        Tick::Ask(self.asks)
    }

    /// The answer to question `number`: yes ends the wait; no, or "cannot tell", waits for
    /// the next poll. An answer to an older question changes nothing (05 §10.2).
    pub fn answer(&mut self, now: UnixMs, number: u64, in_menu: Option<bool>) -> Option<Ended> {
        if self.ended.is_some() || self.asked != Some(number) {
            return self.ended;
        }
        self.asked = None;
        if in_menu == Some(true) {
            self.ended = Some(Ended::Ready);
        } else {
            self.next_poll = UnixMs(now.0 + LOBBY_POLL_MS);
        }
        self.ended
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gsi_state::MapBlock;

    fn at(ms: i64) -> UnixMs {
        UnixMs(1_762_500_000_000 + ms)
    }

    fn menu() -> UserState {
        UserState {
            map: None,
            activity: Some("menu".to_owned()),
            map_loaded_at: None,
        }
    }

    fn in_match() -> UserState {
        UserState {
            map: Some(MapBlock {
                name: "de_dust2".to_owned(),
                mode: Some("casual".to_owned()),
                phase: Some("live".to_owned()),
                score: None,
                round: None,
            }),
            activity: Some("playing".to_owned()),
            map_loaded_at: None,
        }
    }

    // spec: 05 §10.2, 03 §3
    #[test]
    fn the_wait_ends_the_moment_cs2_reports_its_menu_and_not_on_a_match() {
        let mut wait = LaunchWait::start(at(0));
        assert_eq!(wait.on_gsi(Some(&in_match())), None);
        assert_eq!(wait.on_gsi(None), None);
        assert_eq!(wait.on_gsi(Some(&menu())), Some(Ended::Ready));
        assert_eq!(wait.next_wake(), None);
    }

    // spec: 05 §10.2, 03 §3
    #[test]
    fn steam_is_asked_every_3_s_and_cannot_tell_is_not_a_yes() {
        let mut wait = LaunchWait::start(at(0));
        assert_eq!(wait.tick(at(2_999)), Tick::Wait);
        assert_eq!(wait.next_wake(), Some(at(LOBBY_POLL_MS)));
        let Tick::Ask(first) = wait.tick(at(3_000)) else {
            panic!("a question 3 s after the launch");
        };
        assert_eq!(wait.tick(at(3_100)), Tick::Wait, "one question at a time");
        assert_eq!(wait.answer(at(3_300), first, None), None);
        assert_eq!(wait.tick(at(6_000)), Tick::Wait);
        let Tick::Ask(second) = wait.tick(at(6_300)) else {
            panic!("the next question");
        };
        assert_eq!(wait.answer(at(6_500), second, Some(false)), None);
        let Tick::Ask(third) = wait.tick(at(9_500)) else {
            panic!("and the next");
        };
        assert_eq!(
            wait.answer(at(9_600), third, Some(true)),
            Some(Ended::Ready)
        );
    }

    // spec: 05 §10.2, 03 §3
    #[test]
    fn the_deadline_ends_the_wait_and_an_older_answer_settles_nothing() {
        let mut wait = LaunchWait::start(at(0));
        let Tick::Ask(old) = wait.tick(at(3_000)) else {
            panic!("a question");
        };
        assert_eq!(
            wait.answer(at(3_100), old + 1, Some(true)),
            None,
            "not the question out"
        );
        assert_eq!(
            wait.tick(at(LAUNCH_TIMEOUT_MS)),
            Tick::Ended(Ended::TimedOut)
        );
        assert_eq!(
            wait.answer(at(LAUNCH_TIMEOUT_MS + 1), old, Some(true)),
            Some(Ended::TimedOut)
        );
        let mut newer = LaunchWait::start(at(LAUNCH_TIMEOUT_MS));
        assert_eq!(
            newer.answer(at(LAUNCH_TIMEOUT_MS + 2), old, Some(true)),
            None
        );
    }
}
