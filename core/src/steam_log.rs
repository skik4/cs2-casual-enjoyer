//! Steam's game log, `<Steam>\logs\gameprocess_log.txt`: the one answer to whether CS2 runs,
//! and when CS2 changed game server (05 §7, §8).
//!
//! The adapter reads the file and turns each line's local stamp into a moment. This module
//! reads what the lines say, keeps the facts, and owns both rules for when to trust them,
//! which 0.9.7 kept in two modules that knew nothing of each other (05 S6).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::time::UnixMs;

/// Server changes kept, the newest: an attempt asks only about the seconds since its first
/// connect, and 0.9.7 kept as many (05 §8).
pub const MAX_SERVER_CHANGES: usize = 200;

/// A stamp as Steam writes it, `[YYYY-MM-DD HH:MM:SS] `: local time to the second (05 §7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalStamp {
    /// The year.
    pub year: u16,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day, 1 to 31.
    pub day: u8,
    /// The hour, 0 to 23.
    pub hour: u8,
    /// The minute, 0 to 59.
    pub minute: u8,
    /// The second, 0 to 59.
    pub second: u8,
}

/// What a line says, of the lines that matter (05 §7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// `AppID 730 adding PID <pid> as a tracked process`: a CS2 process started.
    Cs2Started {
        /// Its process id.
        pid: u32,
    },
    /// `AppID 730 no longer tracking PID <pid>`: that process ended.
    Cs2Ended {
        /// Its process id.
        pid: u32,
    },
    /// `Remove 730 from running list`: no CS2 is left. Steam writes it right after a
    /// process's own end.
    NoCs2Left,
    /// `Client version: `: Steam itself started, so nothing it tracked before runs under it.
    SteamStarted,
    /// `SSGL: Game server change [730]`: CS2 joined or left a game server (05 §8).
    ServerChange,
}

/// A line read: the moment of its second, and what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogLine {
    /// The line's second, as the adapter turned the local stamp into a moment.
    pub at: UnixMs,
    /// What it says.
    pub kind: LineKind,
}

/// Reads one line of the log: its stamp and what it says, or none for any other line, of
/// another game or about anything else (05 §7.1).
#[must_use]
pub fn parse_line(line: &str) -> Option<(LocalStamp, LineKind)> {
    let (stamp, text) = parse_stamp(line)?;
    let kind = if let Some(rest) = text.strip_prefix("AppID 730 adding PID ") {
        let (pid, after) = leading_number(rest)?;
        after
            .starts_with(" as a tracked process")
            .then_some(LineKind::Cs2Started { pid })?
    } else if let Some(rest) = text.strip_prefix("AppID 730 no longer tracking PID ") {
        LineKind::Cs2Ended {
            pid: leading_number(rest)?.0,
        }
    } else if text.starts_with("Remove 730 from running list") {
        LineKind::NoCs2Left
    } else if text.starts_with("Client version: ") {
        LineKind::SteamStarted
    } else if text.starts_with("SSGL: Game server change [730]") {
        LineKind::ServerChange
    } else {
        return None;
    };
    Some((stamp, kind))
}

/// `[YYYY-MM-DD HH:MM:SS] ` at the start of a line, and the text after it.
fn parse_stamp(line: &str) -> Option<(LocalStamp, &str)> {
    let head = line.as_bytes().get(..22)?;
    let shape_holds = head[0] == b'['
        && head[5] == b'-'
        && head[8] == b'-'
        && head[11] == b' '
        && head[14] == b':'
        && head[17] == b':'
        && head[20] == b']'
        && head[21] == b' ';
    if !shape_holds {
        return None;
    }
    let number = |from: usize, to: usize| -> Option<u16> {
        let digits = &head[from..to];
        digits.iter().all(u8::is_ascii_digit).then(|| {
            digits
                .iter()
                .fold(0, |value, digit| value * 10 + u16::from(digit - b'0'))
        })
    };
    let small = |from: usize, to: usize| number(from, to).and_then(|n| u8::try_from(n).ok());
    let stamp = LocalStamp {
        year: number(1, 5)?,
        month: small(6, 8).filter(|month| (1..=12).contains(month))?,
        day: small(9, 11).filter(|day| (1..=31).contains(day))?,
        hour: small(12, 14).filter(|hour| *hour < 24)?,
        minute: small(15, 17).filter(|minute| *minute < 60)?,
        second: small(18, 20).filter(|second| *second < 60)?,
    };
    Some((stamp, &line[22..]))
}

/// The process id at the start of `text`, and what follows it.
fn leading_number(text: &str) -> Option<(u32, &str)> {
    let end = text
        .bytes()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(text.len());
    Some((text[..end].parse().ok()?, &text[end..]))
}

/// The start of the second `at` falls in: Steam's stamps carry whole seconds.
#[must_use]
pub const fn second_of(at: UnixMs) -> UnixMs {
    UnixMs(at.0 - at.0.rem_euclid(1000))
}

/// What the log says of CS2's processes, as the rest of the app reads it (05 §7.3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one field of the state 05 §7.3 names"
)]
pub struct ProcessState {
    /// The log could be read.
    pub usable: bool,
    /// The log has shown CS2 starting or ending, in the read-back or since.
    pub seen: bool,
    /// At least one CS2 process runs.
    pub running: bool,
    /// A process that ran at the app's start still runs.
    pub from_app_start: bool,
    /// The start of the newest running process.
    pub started_at: Option<UnixMs>,
    /// The last exit seen.
    pub exited_at: Option<UnixMs>,
}

/// Whether the file can be read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum FileState {
    /// Not found, or not readable, at the app's start: no read is tried this run.
    #[default]
    Missing,
    /// The last read failed; the next one tries again.
    Unreadable,
    /// The last read worked.
    Readable,
}

/// What the log is good for in judging the user's own arrival (03 §5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrivalLog {
    /// Readable and believed: its server changes judge own arrivals.
    Usable,
    /// Readable, but a join it should hold was missing from it, or it missed a CS2 start.
    Untrusted,
    /// Not readable now, or not at all this run.
    Missing,
}

impl ArrivalLog {
    /// The journal's word for it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Usable => "usable",
            Self::Untrusted => "untrusted",
            Self::Missing => "missing",
        }
    }
}

/// Why the log is no longer believed, for the journal and the log file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distrust {
    /// CS2 posted to GSI while the log had it closed since before: the log missed a start
    /// (05 §7.5).
    MissedStart,
}

/// The owner of everything Steam's game log tells, and of when to believe it.
///
/// - Its process lines answer whether CS2 runs, only once it has shown CS2 at all: until
///   then its silence says nothing (05 §7.5).
/// - A GSI post while the log has CS2 closed since before means the log missed a start. It
///   is then believed in nothing for the rest of the run, its server changes included: a
///   file that misses a CS2 start is not following this CS2 (1.0; 05 S6).
/// - Its server changes judge the user's own arrival while a joined attempt's change was
///   found in it. One that is missing stops that use, until a later join is found or every
///   attempt is reset (03; 05 §8).
#[derive(Debug, Clone, Default)]
pub struct SteamLog {
    file: FileState,
    running: BTreeMap<u32, UnixMs>,
    at_app_start: BTreeSet<u32>,
    exited_at: Option<UnixMs>,
    seen: bool,
    changes: VecDeque<UnixMs>,
    distrust: Option<Distrust>,
    arrivals_missed_a_join: bool,
}

impl SteamLog {
    /// No log this run: Steam's folder or the file could not be found or read at the app's
    /// start (05 §7.2, §7.7).
    #[must_use]
    pub fn unusable() -> Self {
        Self::default()
    }

    /// The log read back at the app's start: what runs then is "from the app's start". Only
    /// process lines count; a server change before the app's start can follow no connect of
    /// this run (05 §7.2).
    #[must_use]
    pub fn read_back(lines: impl IntoIterator<Item = LogLine>) -> Self {
        let mut log = Self {
            file: FileState::Readable,
            ..Self::default()
        };
        for line in lines {
            log.take_process_line(line);
        }
        log.at_app_start = log.running.keys().copied().collect();
        log
    }

    /// Lines read since the last read (05 §7.2): server changes are kept, the newest
    /// [`MAX_SERVER_CHANGES`], and process lines are followed.
    pub fn take(&mut self, lines: impl IntoIterator<Item = LogLine>) {
        if self.file == FileState::Missing {
            return;
        }
        self.file = FileState::Readable;
        for line in lines {
            if line.kind == LineKind::ServerChange {
                self.changes.push_back(line.at);
                if self.changes.len() > MAX_SERVER_CHANGES {
                    self.changes.pop_front();
                }
            } else {
                self.take_process_line(line);
            }
        }
    }

    /// A read that failed: the log cannot tell until a read works again (05 §7.7).
    pub fn read_failed(&mut self) {
        if self.file == FileState::Readable {
            self.file = FileState::Unreadable;
        }
    }

    fn usable(&self) -> bool {
        self.file == FileState::Readable
    }

    fn take_process_line(&mut self, line: LogLine) {
        match line.kind {
            LineKind::Cs2Started { pid } => {
                self.seen = true;
                self.running.insert(pid, line.at);
            }
            LineKind::Cs2Ended { pid } => {
                self.seen = true;
                self.running.remove(&pid);
                // A later process may get the same id.
                self.at_app_start.remove(&pid);
                self.note_exit(line.at);
            }
            LineKind::NoCs2Left => {
                self.seen = true;
                if !self.running.is_empty() {
                    self.note_exit(line.at);
                }
                self.running.clear();
                self.at_app_start.clear();
            }
            LineKind::SteamStarted => {
                // No exit is noted: nothing says the old processes ended.
                self.running.clear();
                self.at_app_start.clear();
            }
            LineKind::ServerChange => {}
        }
    }

    fn note_exit(&mut self, at: UnixMs) {
        self.exited_at = Some(self.exited_at.map_or(at, |last| last.max(at)));
    }

    /// The CS2 processes the log has running, by the ids its lines name, for the app to ask
    /// Windows whether they still run right before a connect (03 §4.6). None while the log
    /// does not answer: then it names nothing to go by.
    #[must_use]
    pub fn running_pids(&self) -> Vec<u32> {
        if self.answers() {
            self.running.keys().copied().collect()
        } else {
            Vec::new()
        }
    }

    /// Processes of `pids` that Windows says no longer run, at `at`: each ends then, as if its
    /// line had come. Steam notes an end about 2 s after the process is gone (measured
    /// 2026-11-08, 03 §4.6), and a connect in those seconds would start CS2 again. The log
    /// stays the one answer to whether CS2 runs; this only brings an end forward. Steam's own
    /// line for it, when it comes, moves the noted exit to its second and changes no answer.
    pub fn processes_gone(&mut self, pids: &[u32], at: UnixMs) {
        for pid in pids {
            if self.running.remove(pid).is_some() {
                self.at_app_start.remove(pid);
                self.note_exit(at);
            }
        }
    }

    /// The state the log gives, whether or not it is believed (05 §7.3).
    #[must_use]
    pub fn process_state(&self) -> ProcessState {
        ProcessState {
            usable: self.usable(),
            seen: self.seen,
            running: !self.running.is_empty(),
            from_app_start: !self.at_app_start.is_empty(),
            started_at: self.running.values().max().copied(),
            exited_at: self.exited_at,
        }
    }

    /// Whether the log answers at all: readable, has shown CS2, and believed (05 §7.5).
    #[must_use]
    pub fn answers(&self) -> bool {
        self.usable() && self.seen && self.distrust.is_none()
    }

    /// Why the log is not believed, if it is not.
    #[must_use]
    pub const fn distrust(&self) -> Option<Distrust> {
        self.distrust
    }

    /// Is CS2 open? None when the log cannot tell (05 §7.5).
    #[must_use]
    pub fn cs2_open(&self) -> Option<bool> {
        self.answers().then_some(!self.running.is_empty())
    }

    /// Has CS2 closed in or after the second of `at`, and not opened again (05 §7.5)?
    #[must_use]
    pub fn closed_since(&self, at: UnixMs) -> bool {
        self.answers()
            && self.running.is_empty()
            && self.exited_at.is_some_and(|exited| exited >= second_of(at))
    }

    /// Does a CS2 that ran at the app's start still run? None when the log cannot tell
    /// (05 §6, §7.5).
    #[must_use]
    pub fn open_since_app_start(&self) -> Option<bool> {
        self.answers().then_some(!self.at_app_start.is_empty())
    }

    /// Whether a GSI post now needs the log read again before it is judged: only while the
    /// log says CS2 is closed (05 §7.5, step 1).
    #[must_use]
    pub fn needs_read_for_post(&self) -> bool {
        self.cs2_open() == Some(false)
    }

    /// Judges a GSI post that came at `posted_at`, once the log has been read again: while
    /// it still says closed, and its last exit is before the post's second, the log missed a
    /// start and is not believed again this run (05 §7.5, steps 2 to 4). Says whether that
    /// happened now.
    pub fn judge_post(&mut self, posted_at: UnixMs) -> bool {
        if self.cs2_open() != Some(false) {
            return false;
        }
        if self
            .exited_at
            .is_some_and(|exited| exited >= second_of(posted_at))
        {
            return false;
        }
        self.distrust = Some(Distrust::MissedStart);
        true
    }

    /// The server changes in or after the second of `since`, oldest first; none when the log
    /// cannot be used for them (05 §8).
    #[must_use]
    pub fn server_changes_since(&self, since: UnixMs) -> Option<Vec<UnixMs>> {
        (self.usable() && self.distrust.is_none()).then(|| {
            let from = second_of(since);
            self.changes
                .iter()
                .copied()
                .filter(|at| *at >= from)
                .collect()
        })
    }

    /// Whether the server changes may judge the user's own arrival (03; 05 §8).
    #[must_use]
    pub fn judges_arrivals(&self) -> bool {
        self.arrival_state() == ArrivalLog::Usable
    }

    /// What the log is good for in judging own arrivals, as the journal's `steam-log`
    /// record names it (03 §5.3).
    #[must_use]
    pub fn arrival_state(&self) -> ArrivalLog {
        if !self.usable() {
            ArrivalLog::Missing
        } else if self.distrust.is_some() || self.arrivals_missed_a_join {
            ArrivalLog::Untrusted
        } else {
            ArrivalLog::Usable
        }
    }

    /// Takes in the self-check of an attempt that joined: whether the log holds a server
    /// change between its first connect and its join. A missing one stops the log judging
    /// own arrivals; a later join found in it starts that again. A log that cannot be read
    /// now changes nothing (03 §5.3; 05 §8). Says whether a change was found.
    pub fn check_join(&mut self, first_connect: UnixMs, joined: UnixMs) -> bool {
        let Some(changes) = self.server_changes_since(first_connect) else {
            return false;
        };
        let found = changes.iter().any(|at| *at <= joined);
        self.arrivals_missed_a_join = !found;
        found
    }

    /// Every attempt was reset: own arrivals are judged by the log again (05 §8).
    pub fn reset_arrivals(&mut self) {
        self.arrivals_missed_a_join = false;
    }
}

#[cfg(test)]
mod tests;
