//! One iteration of an attempt's loop, in the order of 03 §4.2. The order is a
//! requirement: tests depend on it.

use serde_json::Value;

use super::target::{self, TargetView};
use super::{
    Arrival, AttemptRef, CONNECT_PAUSE_MS, Command, EndReason, GSI_CONFIRM_MS, JOINED_DISPLAY_MS,
    JoinId, Joins, LOAD_WINDOW_MS, LOOP_PAUSE_MS, MISSING_TIMEOUT_MS, Pending, Phase, Previous,
    Record, SnapshotFacts, Status, USED_TOKENS_MAX, Used, Watch, World,
};
use crate::gsi_state::UserState;
use crate::steam::presence::{GameServerId, Presence};
use crate::steam::rich_presence::Connect;
use crate::steam_log::{ArrivalLog, SteamLog};
use crate::time::UnixMs;

impl Joins {
    /// Steam's answer to an attempt's request (03 §4.2, steps 1 to 12). An answer for an
    /// attempt that has ended, or been replaced, is dropped.
    pub fn on_presence(
        &mut self,
        world: &mut World<'_>,
        attempt: &AttemptRef,
        answer: &target::Answer,
    ) -> Vec<Command> {
        let mut out = Vec::new();
        let Some(current) = self.alive(attempt) else {
            return out;
        };
        let Phase::Asking(candidates) = &current.phase else {
            return out;
        };
        let candidates = candidates.clone();
        let user = current.credentials.user;
        let join = attempt.join.clone();
        let resolved = match &join {
            JoinId::Friend(friend) => {
                target::friend(answer, user, *friend, current.maps.as_deref())
            }
            _ => target::maps(
                answer,
                user,
                &candidates,
                &join,
                world.maps,
                world.user_state,
            ),
        };
        match resolved {
            Some((user, view)) => self.iterate(world, &join, &user, &view, &mut out),
            None => self.failed(world.now, &join, &mut out),
        }
        out
    }

    /// Steam's game log has been read again, right before a connect (03 §4.2, steps 13 to
    /// 17).
    pub fn on_log_read(&mut self, world: &mut World<'_>, attempt: &AttemptRef) -> Vec<Command> {
        let mut out = Vec::new();
        let now = world.now;
        let Some(current) = self.alive(attempt) else {
            return out;
        };
        let Phase::Reading(pending) = &current.phase else {
            return out;
        };
        let pending = pending.clone();
        let seen = current.watched.get(&pending.join_as).cloned();
        let join = attempt.join.clone();

        // 13. A connect sent to a CS2 that has just closed would start it again.
        if world.log.cs2_open() == Some(false) {
            self.cancel_into(now, &join, EndReason::Cs2Closed, &mut out);
            return out;
        }
        // 14. A new token may be the user's own arrival, renewing every token on the server.
        let arrival = self.own_arrival(
            seen.as_ref(),
            world.log,
            world.user_state,
            pending.user_server,
            now,
            &mut out,
        );
        // 15. Another attempt may have used it meanwhile.
        if self.used(&join, &pending.connect).is_some() {
            self.pause(&join, now, LOOP_PAUSE_MS);
            return out;
        }
        // 16. The user's own arrival: no connect.
        if arrival == Arrival::Own {
            self.mark_used(&join, &pending.connect, now, false);
            out.push(Command::Journal(
                Record::new(now, "skip")
                    .with("join", join.to_string())
                    .with("joinAs", pending.join_as.to_string())
                    .with("connect", pending.connect.as_str())
                    .with("why", "own-arrival"),
            ));
            self.update(&join, Status::Connecting, pending.name, &mut out);
            self.pause(&join, now, LOOP_PAUSE_MS);
            return out;
        }
        // 17. Connect.
        self.update(&join, Status::Connecting, pending.name.clone(), &mut out);
        let Some(attempt) = self.attempt_mut(&join) else {
            return out;
        };
        let why = connect_reason(seen.as_ref(), attempt.first_connect_at);
        attempt.first_connect_at.get_or_insert(now);
        self.mark_used(&join, &pending.connect, now, true);
        self.last_sent_in_match = world.user_state.is_some_and(UserState::in_match);
        let mut record = Record::new(now, "connect")
            .with("join", join.to_string())
            .with("joinAs", pending.join_as.to_string())
            .with("connect", pending.connect.as_str())
            .with("why", why);
        if let Arrival::Moved(change) = arrival {
            record = record.with("change", change);
        }
        if let Some(prime) = pending.prime {
            record = record.with("prime", prime);
        }
        out.push(Command::Journal(record));
        out.push(Command::Open(format!(
            "steam://rungame/730/{}/{}",
            pending.join_as,
            pending.connect.as_str()
        )));
        self.pause(&join, now, CONNECT_PAUSE_MS);
        out
    }

    /// Steps 3 to 12, on a real answer.
    fn iterate(
        &mut self,
        world: &World<'_>,
        join: &JoinId,
        user: &Presence,
        view: &TargetView,
        out: &mut Vec<Command>,
    ) {
        let now = world.now;
        let state = world.user_state;
        self.note_answer(now, join, user, view, out);
        // 4 and 5. In CS2 by the log's answer; where it cannot tell, while GSI is fresh, and
        // otherwise by Steam's copy.
        let open = world.log.cs2_open();
        if !open.unwrap_or(state.is_some() || user.in_cs2) {
            let reason = if open == Some(false) {
                EndReason::Cs2Closed
            } else {
                EndReason::LeftCs2
            };
            self.cancel_into(now, join, reason, out);
            return;
        }
        // 6. A match a join must never pull the user out of.
        if in_protected_match(user, state) {
            self.cancel_into(now, join, EndReason::ProtectedMatch, out);
            return;
        }
        // 7. The server just left: Steam keeps showing it for seconds.
        let Some(on_left_server) = self.on_left_server(join, user, state) else {
            return;
        };
        let Some(attempt) = self.attempt(join) else {
            return;
        };
        let name = view.name.clone().or_else(|| attempt.name.clone());
        let first_connect_at = attempt.first_connect_at;
        let waits_for_map = attempt.maps.is_some();
        // 8. Joined: checked before anything that could connect.
        if !on_left_server && view.is_joined(user, state) {
            self.joined(now, join, out);
            return;
        }
        // 9. Nothing to join. A join on the lobby maps waits for a map with no time limit,
        // asking once a friends round (02 JC-4).
        if !view.supported && waits_for_map {
            self.update(join, Status::WaitingMap, name, out);
            self.pause(join, now, crate::planner::FRIENDS_ROUND_MS);
            return;
        }
        if !view.supported {
            let Some(attempt) = self.attempt_mut(join) else {
                return;
            };
            let since = *attempt.missing_since.get_or_insert(now);
            self.update(join, Status::Missing, name, out);
            if now.0 - since.0 > MISSING_TIMEOUT_MS {
                self.cancel_into(now, join, EndReason::Missing, out);
            } else {
                self.pause(join, now, LOOP_PAUSE_MS);
            }
            return;
        }
        if let Some(attempt) = self.attempt_mut(join) {
            attempt.missing_since = None;
        }
        // 10. CS2 loaded a map since the first connect: hold.
        if awaiting_confirmation(state, first_connect_at, now) {
            self.update(join, Status::Connecting, name, out);
            self.pause(join, now, LOOP_PAUSE_MS);
            return;
        }
        // 11. No connect offered.
        let Some(connect) = view.connect.clone() else {
            self.update(join, Status::Waiting, name, out);
            self.pause(join, now, LOOP_PAUSE_MS);
            return;
        };
        // 12. Used already, sent or skipped: no connect; the label says whether CS2 has had
        // the time to load a map for it.
        if let Some(used) = self.used(join, &connect) {
            let map_loaded_since = state.is_some_and(|state| {
                state.in_match() && state.map_loaded_at.is_some_and(|loaded| loaded >= used.at)
            });
            let turned_away = !map_loaded_since && now.0 - used.at.0 >= LOAD_WINDOW_MS;
            let status = if turned_away {
                Status::Waiting
            } else {
                Status::Connecting
            };
            self.update(join, status, name, out);
            self.pause(join, now, LOOP_PAUSE_MS);
            return;
        }
        // 13. A connect is coming: Steam's game log is read once more first.
        let (Some(join_as), Some(attempt)) = (view.join_as, self.attempt_mut(join)) else {
            return;
        };
        attempt.phase = Phase::Reading(Pending {
            connect,
            join_as,
            name,
            prime: view.prime.clone(),
            user_server: user.server_id,
        });
        out.push(Command::ReadSteamLog {
            attempt: AttemptRef {
                join: join.clone(),
                number: attempt.number,
            },
        });
    }

    /// Step 3, on a real answer: the failure streak ends, the journal notes what changed, and
    /// the player's connect is followed (03 §5.4).
    fn note_answer(
        &mut self,
        now: UnixMs,
        join: &JoinId,
        user: &Presence,
        view: &TargetView,
        out: &mut Vec<Command>,
    ) {
        let Some(attempt) = self.attempt_mut(join) else {
            return;
        };
        attempt.failing_since = None;
        let facts = snapshot_facts(user, view);
        if let Some(record) = snapshot_record(now, join, &facts, attempt.journaled.as_ref()) {
            out.push(Command::Journal(record));
        }
        attempt.journaled = Some(facts);
        let Some(join_as) = view.join_as else {
            return;
        };
        let connect = view
            .connect
            .as_ref()
            .map(|connect| connect.as_str().to_owned());
        let last = attempt.watched.get(&join_as);
        if last.is_some_and(|last| last.connect == connect) {
            return;
        }
        let watch = Watch {
            connect,
            since: now,
            before: last.map_or(attempt.started_at, |last| last.since),
            previous: match last {
                None => Previous::FirstSeen,
                Some(Watch { connect: None, .. }) => Previous::Nothing,
                Some(Watch {
                    connect: Some(_), ..
                }) => Previous::Connect,
            },
        };
        attempt.watched.insert(join_as, watch);
    }

    /// Step 7: whether Steam shows the server the user just left (03 §4.4). While CS2 shows
    /// the menu and nothing has been sent, the server Steam shows is the one just left; once
    /// Steam shows another, or none, it has caught up.
    fn on_left_server(
        &mut self,
        join: &JoinId,
        user: &Presence,
        state: Option<&UserState>,
    ) -> Option<bool> {
        let attempt = self.attempt_mut(join)?;
        if state.is_some_and(|state| !state.in_match()) && attempt.first_connect_at.is_none() {
            attempt.left_server = user.server_id;
        } else if user.server_id != attempt.left_server {
            attempt.left_server = None;
        }
        Some(
            attempt.left_server.is_some()
                && user.server_id == attempt.left_server
                && !state.is_some_and(UserState::in_match),
        )
    }

    /// Steam could not be asked (03 §4.8): unknown, never a reason to cancel or to act,
    /// until a minute of failures in a row spends the budget.
    fn failed(&mut self, now: UnixMs, join: &JoinId, out: &mut Vec<Command>) {
        let Some(attempt) = self.attempt_mut(join) else {
            return;
        };
        let first = attempt.failing_since.is_none();
        let since = *attempt.failing_since.get_or_insert(now);
        if first {
            out.push(Command::Journal(
                Record::new(now, "no-answer").with("join", join.to_string()),
            ));
        }
        // A join on the lobby maps keeps its round's pace through a silence too (02 JC-4).
        let pace = if attempt.maps.is_some() {
            crate::planner::FRIENDS_ROUND_MS
        } else {
            LOOP_PAUSE_MS
        };
        if now.0 - since.0 > MISSING_TIMEOUT_MS {
            self.cancel_into(now, join, EndReason::NoAnswer, out);
        } else {
            self.pause(join, now, pace);
        }
    }

    /// The user is where the attempt wanted (03 §4.4): JOINED for a moment, every other
    /// attempt cancelled, and the join left for the log's self-check.
    fn joined(&mut self, now: UnixMs, join: &JoinId, out: &mut Vec<Command>) {
        let name = self.attempt(join).and_then(|attempt| attempt.name.clone());
        self.update(join, Status::Joined, name, out);
        let Some(attempt) = self.attempt_mut(join) else {
            return;
        };
        let first_end = attempt.ended.is_none();
        attempt.ended.get_or_insert(EndReason::Joined);
        attempt.phase = Phase::ShowingJoined(UnixMs(now.0 + JOINED_DISPLAY_MS));
        if let Some(first_connect) = attempt.first_connect_at {
            self.join_to_check = Some((first_connect, now));
        }
        if first_end {
            out.push(Command::Journal(super::end_record(
                now,
                join,
                EndReason::Joined,
            )));
            self.note_gsi_trail(now);
        }
        let others: Vec<JoinId> = self
            .attempts
            .iter()
            .map(|(id, _)| id.clone())
            .filter(|id| id != join)
            .collect();
        for other in others {
            self.cancel_into(now, &other, EndReason::OtherJoined, out);
        }
    }

    /// Whether a new token is the user's own arrival (03 §5.2, §5.3): the player's first
    /// change of connect since the last connect of any attempt, with a server change in
    /// Steam's log from that connect's second on, no later than the token first showed.
    ///
    /// The change is the user's own move instead (owner's decision of 2026-11-25), and the
    /// token gets its connect, when:
    /// - CS2 showed the user in a match when that connect went out, and Steam's answer now
    ///   has them on no server: they have left it, and the change was the leaving;
    /// - CS2 has loaded a map since that connect: the connect has played out.
    ///
    /// While CS2 loads a server it reports the menu (05 §5.2), and Steam keeps showing the
    /// server just left for seconds, so neither alone tells a leave from an arrival.
    fn own_arrival(
        &mut self,
        seen: Option<&Watch>,
        log: &mut SteamLog,
        cs2: Option<&UserState>,
        user_server: Option<GameServerId>,
        now: UnixMs,
        out: &mut Vec<Command>,
    ) -> Arrival {
        let (Some(sent_at), Some(seen)) = (self.last_sent_at, seen) else {
            return Arrival::Other;
        };
        if seen.before > sent_at {
            return Arrival::Other;
        }
        if let Some((from, to)) = self.join_to_check.take() {
            log.check_join(from, to);
        }
        let state = log.arrival_state();
        if self.log_noted != Some(state) {
            self.log_noted = Some(state);
            out.push(Command::Journal(
                Record::new(now, "steam-log").with("state", state.as_str()),
            ));
        }
        let changed = state == ArrivalLog::Usable
            && log
                .server_changes_since(sent_at)
                .is_some_and(|changes| changes.iter().any(|at| *at <= seen.since));
        if !changed {
            Arrival::Other
        } else if self.last_sent_in_match && user_server.is_none() {
            Arrival::Moved("left")
        } else if cs2.is_some_and(|cs2| cs2.map_loaded_at.is_some_and(|loaded| loaded > sent_at)) {
            Arrival::Moved("map-loaded")
        } else {
            Arrival::Own
        }
    }

    /// When a connect went out or was skipped: a join token by any attempt, another connect
    /// by this attempt only (03 §5.1).
    fn used(&self, join: &JoinId, connect: &Connect) -> Option<Used> {
        if connect.is_join_token() {
            self.used_tokens
                .iter()
                .find(|(token, _)| token == connect.as_str())
                .map(|(_, used)| *used)
        } else {
            self.attempt(join)?.sent_here.get(connect.as_str()).copied()
        }
    }

    fn mark_used(&mut self, join: &JoinId, connect: &Connect, now: UnixMs, sent: bool) {
        if sent {
            self.last_sent_at = Some(now);
        }
        let used = Used { at: now };
        if connect.is_join_token() {
            self.used_tokens.push((connect.as_str().to_owned(), used));
            if self.used_tokens.len() > USED_TOKENS_MAX {
                self.used_tokens.remove(0);
            }
        } else if let Some(attempt) = self.attempt_mut(join) {
            attempt.sent_here.insert(connect.as_str().to_owned(), used);
        }
    }
}

/// In a match a join must never pull the user out of (03 §4.5). With CS2's state, its mode
/// wins, unless Steam shows an offline game on the same map and mode: training, which a
/// join may interrupt. Without it, Steam's copy decides.
fn in_protected_match(user: &Presence, state: Option<&UserState>) -> bool {
    let Some(state) = state else {
        return user.in_protected_match;
    };
    if !state.in_protected_match() {
        return false;
    }
    let training = user.offline_game.as_ref().is_some_and(|offline| {
        offline.map.as_deref() == state.map.as_ref().map(|map| map.name.as_str())
            && offline.mode.as_deref() == state.mode()
    });
    !training
}

/// CS2 has loaded a map since the attempt's first connect, less than [`GSI_CONFIRM_MS`] ago
/// (03 §6.1).
fn awaiting_confirmation(
    state: Option<&UserState>,
    first_connect: Option<UnixMs>,
    now: UnixMs,
) -> bool {
    let (Some(state), Some(first_connect)) = (state, first_connect) else {
        return false;
    };
    state.in_match()
        && state
            .map_loaded_at
            .is_some_and(|loaded| loaded >= first_connect && now.0 - loaded.0 < GSI_CONFIRM_MS)
}

/// Why a connect went out (03 §5.4).
fn connect_reason(seen: Option<&Watch>, first_connect: Option<UnixMs>) -> &'static str {
    match seen.map_or(&Previous::FirstSeen, |seen| &seen.previous) {
        Previous::FirstSeen if first_connect.is_none() => "start",
        Previous::FirstSeen => "player",
        Previous::Nothing => "link",
        Previous::Connect => "token",
    }
}

fn snapshot_facts(user: &Presence, view: &TargetView) -> SnapshotFacts {
    let text = |value: Option<String>| value.map_or(Value::Null, Value::from);
    SnapshotFacts([
        ("userInCS2", Value::from(user.in_cs2)),
        ("userServer", text(user.server_id.map(|id| id.to_string()))),
        ("targetSupported", Value::from(view.supported)),
        ("joinAs", text(view.join_as.map(|id| id.to_string()))),
        (
            "connect",
            text(
                view.connect
                    .as_ref()
                    .map(|connect| connect.as_str().to_owned()),
            ),
        ),
        ("status", text(view.status_key.clone())),
    ])
}

/// The journal's `snapshot`: all six facts the first time, then those that changed.
fn snapshot_record(
    now: UnixMs,
    join: &JoinId,
    facts: &SnapshotFacts,
    previous: Option<&SnapshotFacts>,
) -> Option<Record> {
    let changed: Vec<&(&'static str, Value)> = facts
        .0
        .iter()
        .enumerate()
        .filter(|(index, fact)| previous.is_none_or(|previous| previous.0[*index].1 != fact.1))
        .map(|(_, fact)| fact)
        .collect();
    if changed.is_empty() {
        return None;
    }
    let mut record = Record::new(now, "snapshot").with("join", join.to_string());
    for (key, value) in changed {
        record = record.with(key, value.clone());
    }
    Some(record)
}
