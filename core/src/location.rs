//! Where the user is, merged from CS2's own state, Steam's game log and the user's Steam
//! presence (05 §9), and the question "is the user in CS2", in its two strengths (05 §10.1).

use crate::gsi_state::UserState;
use crate::steam::presence::{Account, GameServerId, Presence, is_match_over};
use crate::steam_log::SteamLog;

/// The user's own match, as CS2 alone tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnMatch {
    /// The map.
    pub map: String,
    /// Phase `gameover`: the server moves on to another map under the same id.
    pub over: bool,
}

/// Where the user is. Rows the user cannot join are shown but blocked from it (05 §9).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Location {
    /// The server the user is on.
    pub server: Option<GameServerId>,
    /// Whether CS2 runs.
    pub in_cs2: bool,
    /// The user's own match, from CS2 alone.
    pub own_match: Option<OwnMatch>,
    /// The map whose join is blocked: the one the user plays in a casual match not over.
    pub map_to_block: Option<String>,
}

/// Where the user is (05 §9). CS2's own state wins while fresh, because Steam's copy lags:
/// it keeps showing a server for a while after the user leaves it, and the old map after the
/// server has moved on.
///
/// - **Server:** none while CS2 shows the user out of a match, whatever Steam still shows;
///   otherwise the server Steam shows while it shows the user in CS2. GSI carries no server.
/// - **CS2 runs:** the log's answer; when it cannot tell, a state from CS2 means yes; else
///   Steam's copy.
/// - **Own match:** from CS2's state alone.
/// - **Map to block:** with CS2's state, the own match's map while it is casual and not
///   over; without it, the map Steam shows while the user is on an official casual server
///   and no side has won.
#[must_use]
pub fn locate(
    user_state: Option<&UserState>,
    log: &SteamLog,
    presence: Option<&Presence>,
) -> Location {
    let in_menu = user_state.is_some_and(|state| !state.in_match());
    let server = presence
        .filter(|presence| presence.in_cs2 && !in_menu)
        .and_then(|presence| presence.server_id);
    let in_cs2 = log
        .cs2_open()
        .unwrap_or_else(|| user_state.is_some() || presence.is_some_and(|p| p.in_cs2));
    let own_match = user_state
        .and_then(|state| state.map.as_ref())
        .map(|map| OwnMatch {
            map: map.name.clone(),
            over: map.phase.as_deref() == Some("gameover"),
        });
    let map_to_block = match user_state {
        Some(state) => own_match
            .as_ref()
            .filter(|own| state.mode() == Some("casual") && !own.over)
            .map(|own| own.map.clone()),
        None => presence
            .filter(|presence| {
                presence.official && !presence.score.as_deref().is_some_and(is_match_over)
            })
            .and_then(|presence| presence.map.clone()),
    };
    Location {
        server,
        in_cs2,
        own_match,
        map_to_block,
    }
}

/// The question, in its two strengths (05 §10.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InCs2 {
    /// Is the user in CS2? Asked before a join and by the footer's offer.
    Running,
    /// Is the user in CS2's menu? Asked while a launch waits.
    InItsMenu,
}

/// How far the question got without Steam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Answered; none when it cannot tell, which is never a no.
    Answered(Option<bool>),
    /// Only Steam's Web API can tell: ask it about the user.
    AskSteam,
}

/// Answers what the log, read just now, and CS2's state can (05 §10.1):
///
/// 1. the log says closed: no, and Steam is not asked;
/// 2. a state from CS2: yes, and for the menu, whether it is out of a match;
/// 3. the log says open: yes, with no request; only the menu is left to Steam;
/// 4. no account id or credential entered: no;
/// 5. otherwise Steam is asked.
#[must_use]
pub fn in_cs2(
    question: InCs2,
    log: &SteamLog,
    user_state: Option<&UserState>,
    can_ask_steam: bool,
) -> Step {
    let open = log.cs2_open();
    if open == Some(false) {
        return Step::Answered(Some(false));
    }
    if let Some(state) = user_state {
        return Step::Answered(Some(match question {
            InCs2::Running => true,
            InCs2::InItsMenu => !state.in_match(),
        }));
    }
    if open == Some(true) && question == InCs2::Running {
        return Step::Answered(Some(true));
    }
    if !can_ask_steam {
        return Step::Answered(Some(false));
    }
    Step::AskSteam
}

/// Steam's answer about the user's account (05 §10.1): in CS2 when its game id is 730, in
/// its menu when rich presence `game:state` is also `lobby`. None when Steam could not be
/// asked: callers decide what an unknown means. An account Steam has no record of is not in
/// CS2.
#[must_use]
pub fn steam_says(question: InCs2, answer: Option<Option<&Account>>) -> Option<bool> {
    let account = answer?;
    let in_cs2 = account.is_some_and(|account| account.game_id.as_deref() == Some("730"));
    Some(match question {
        InCs2::Running => in_cs2,
        InCs2::InItsMenu => {
            in_cs2
                && account
                    .is_some_and(|account| account.rich_presence.game_state() == Some("lobby"))
        }
    })
}

#[cfg(test)]
mod tests;
