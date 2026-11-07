//! Updates (07 §10): when the app looks for a newer version, what the footer says, and when
//! it installs. The shell asks Tauri's updater; this decides.
//!
//! Nothing downloads without the user (U7), and the app never restarts on its own (U10). A
//! Yes while a join runs waits for the joins to end, and the footer says so (owner's
//! decision of 2026-11-08).

use crate::time::UnixMs;

/// How often an installed app looks for a newer version, after its start: 0.9.7's 4 hours
/// (07 U3).
pub const CHECK_INTERVAL_MS: i64 = 4 * 60 * 60 * 1000;

/// Where the update stands (07 U11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// A development run: nothing is looked for (U1).
    Off,
    /// Nothing on offer.
    Idle,
    /// A check is out; `by_user` when the version was clicked (U16).
    Checking {
        /// The user asked.
        by_user: bool,
    },
    /// A version is on offer; `failed` after a download broke off (U13).
    Available {
        /// The version.
        version: String,
        /// The last download broke off.
        failed: bool,
    },
    /// The version downloads (U12).
    Downloading {
        /// The version.
        version: String,
        /// Bytes in.
        transferred: u64,
        /// Bytes in all, once known.
        total: Option<u64>,
    },
    /// Downloaded, and the user said Yes, but a join runs: it installs once they end.
    WaitingForJoins {
        /// The version.
        version: String,
    },
    /// Downloaded, but the install did not start: on offer again, with Install (U13).
    Ready {
        /// The version.
        version: String,
    },
    /// Installing, and the app restarts (U8).
    Installing {
        /// The version.
        version: String,
    },
}

/// The answer to a check the user asked for, shown for a moment (07 U16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAnswer {
    /// Nothing newer.
    Latest,
    /// No answer.
    Failed,
}

/// What the updater asks of the shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCommand {
    /// Ask for a newer version, and bring the answer back.
    Check,
    /// Download the version on offer, with its progress.
    Download,
    /// Install the downloaded version; `restart` after the user's Yes, none at a quit (U9).
    Install {
        /// Start the app again after.
        restart: bool,
    },
}

/// The updater's state.
#[derive(Debug, Clone)]
pub struct Updater {
    phase: Phase,
    next_check: Option<UnixMs>,
    answer: Option<(u64, UserAnswer)>,
    answers: u64,
}

impl Updater {
    /// The updater at the app's start: off for a development run; else a check at once and
    /// one every [`CHECK_INTERVAL_MS`] (U1, U3).
    #[must_use]
    pub fn new(installed: bool, now: UnixMs) -> (Self, Vec<UpdateCommand>) {
        let mut updater = Self {
            phase: Phase::Off,
            next_check: None,
            answer: None,
            answers: 0,
        };
        if !installed {
            return (updater, Vec::new());
        }
        updater.phase = Phase::Checking { by_user: false };
        updater.next_check = Some(UnixMs(now.0 + CHECK_INTERVAL_MS));
        (updater, vec![UpdateCommand::Check])
    }

    /// Where the update stands.
    #[must_use]
    pub const fn phase(&self) -> &Phase {
        &self.phase
    }

    /// The last answer to the user's own check, with a serial to tell a new one (U16).
    #[must_use]
    pub const fn answer(&self) -> Option<(u64, UserAnswer)> {
        self.answer
    }

    /// When the next automatic check is due.
    #[must_use]
    pub const fn next_wake(&self) -> Option<UnixMs> {
        self.next_check
    }

    /// The automatic check, when due (U3). None while a version is on offer, downloading
    /// or ready (U4), or while a check is out (U5).
    pub fn wake(&mut self, now: UnixMs) -> Vec<UpdateCommand> {
        let Some(due) = self.next_check.filter(|due| *due <= now) else {
            return Vec::new();
        };
        let mut next = due;
        while next <= now {
            next = UnixMs(next.0 + CHECK_INTERVAL_MS);
        }
        self.next_check = Some(next);
        if self.phase == Phase::Idle {
            self.phase = Phase::Checking { by_user: false };
            return vec![UpdateCommand::Check];
        }
        Vec::new()
    }

    /// A click on the version (U16): a check, unless one is out, or a version is on offer,
    /// which then shows as it is (U4).
    pub fn user_check(&mut self) -> Vec<UpdateCommand> {
        match self.phase {
            Phase::Idle => {
                self.phase = Phase::Checking { by_user: true };
                vec![UpdateCommand::Check]
            }
            Phase::Checking { .. } => {
                self.phase = Phase::Checking { by_user: true };
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// The check's answer (U6, U13): a version to offer, nothing newer, or no answer; the
    /// user hears the last two only of a check they asked for.
    pub fn checked(&mut self, answer: Result<Option<String>, ()>) {
        let Phase::Checking { by_user } = self.phase else {
            return;
        };
        self.phase = match answer {
            Ok(Some(version)) => Phase::Available {
                version,
                failed: false,
            },
            Ok(None) => {
                self.note_answer(by_user, UserAnswer::Latest);
                Phase::Idle
            }
            Err(()) => {
                self.note_answer(by_user, UserAnswer::Failed);
                Phase::Idle
            }
        };
    }

    fn note_answer(&mut self, by_user: bool, answer: UserAnswer) {
        if by_user {
            self.answers += 1;
            self.answer = Some((self.answers, answer));
        }
    }

    /// The user's Yes, or Retry (U7): the download, or, for a version already in, the
    /// install; while `joins_running` it waits for them (owner's decision of 2026-11-08).
    pub fn install(&mut self, joins_running: bool) -> Vec<UpdateCommand> {
        if let Phase::Ready { version } = &self.phase {
            let version = version.clone();
            return self.restart(version, joins_running);
        }
        let Phase::Available { version, .. } = &self.phase else {
            return Vec::new();
        };
        let version = version.clone();
        self.phase = Phase::Downloading {
            version,
            transferred: 0,
            total: None,
        };
        vec![UpdateCommand::Download]
    }

    /// The download's progress (U12).
    pub fn progress(&mut self, transferred: u64, total: Option<u64>) {
        if let Phase::Downloading {
            transferred: done,
            total: all,
            ..
        } = &mut self.phase
        {
            *done = transferred;
            *all = total.filter(|total| *total > 0);
        }
    }

    /// The version is in: it installs and the app restarts at once, as the user said Yes;
    /// with a join running, once the joins end (U7, U10).
    pub fn downloaded(&mut self, joins_running: bool) -> Vec<UpdateCommand> {
        let Phase::Downloading { version, .. } = &self.phase else {
            return Vec::new();
        };
        let version = version.clone();
        self.restart(version, joins_running)
    }

    /// The install did not start: the version stays on offer, downloaded (U13).
    pub fn install_failed(&mut self) {
        if let Phase::Installing { version } = &self.phase {
            self.phase = Phase::Ready {
                version: version.clone(),
            };
        }
    }

    /// The download broke off: the version is on offer again, with Retry (U13).
    pub fn download_failed(&mut self) {
        if let Phase::Downloading { version, .. } = &self.phase {
            self.phase = Phase::Available {
                version: version.clone(),
                failed: true,
            };
        }
    }

    /// The joins may have ended: a version waiting for them installs now.
    pub fn joins_changed(&mut self, joins_running: bool) -> Vec<UpdateCommand> {
        match &self.phase {
            Phase::WaitingForJoins { version } if !joins_running => {
                let version = version.clone();
                self.restart(version, false)
            }
            _ => Vec::new(),
        }
    }

    /// The app quits: a version downloaded but not installed goes in, silently and with no
    /// restart (U9, W7).
    #[must_use]
    pub fn quitting(&self) -> Vec<UpdateCommand> {
        match self.phase {
            Phase::WaitingForJoins { .. } | Phase::Ready { .. } => {
                vec![UpdateCommand::Install { restart: false }]
            }
            _ => Vec::new(),
        }
    }

    fn restart(&mut self, version: String, joins_running: bool) -> Vec<UpdateCommand> {
        if joins_running {
            self.phase = Phase::WaitingForJoins { version };
            return Vec::new();
        }
        self.phase = Phase::Installing { version };
        vec![UpdateCommand::Install { restart: true }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: i64) -> UnixMs {
        UnixMs(1_762_500_000_000 + ms)
    }

    fn offered() -> Updater {
        let (mut updater, _) = Updater::new(true, at(0));
        updater.checked(Ok(Some("1.0.1".to_owned())));
        updater
    }

    // spec: 07 U1, 07 U3
    #[test]
    fn an_installed_app_checks_at_start_and_every_four_hours_a_development_run_never() {
        let (off, commands) = Updater::new(false, at(0));
        assert_eq!((off.phase(), commands.len()), (&Phase::Off, 0));
        let (mut updater, commands) = Updater::new(true, at(0));
        assert_eq!(commands, vec![UpdateCommand::Check]);
        updater.checked(Ok(None));
        assert_eq!(updater.wake(at(CHECK_INTERVAL_MS - 1)), vec![]);
        assert_eq!(
            updater.wake(at(CHECK_INTERVAL_MS)),
            vec![UpdateCommand::Check]
        );
        assert_eq!(updater.answer(), None, "an automatic check says nothing");
    }

    // spec: 07 U4, 07 U5, 07 U16
    #[test]
    fn a_click_checks_unless_one_is_out_or_a_version_is_on_offer() {
        let (mut updater, _) = Updater::new(true, at(0));
        assert_eq!(
            updater.user_check(),
            vec![],
            "a check is out: no second request"
        );
        updater.checked(Ok(None));
        assert_eq!(
            updater.answer().map(|(_, answer)| answer),
            Some(UserAnswer::Latest)
        );
        assert_eq!(updater.user_check(), vec![UpdateCommand::Check]);
        updater.checked(Err(()));
        assert_eq!(
            updater.answer().map(|(_, answer)| answer),
            Some(UserAnswer::Failed)
        );
        let mut offered = offered();
        assert_eq!(offered.user_check(), vec![]);
        assert_eq!(
            offered.wake(at(CHECK_INTERVAL_MS)),
            vec![],
            "no check while on offer"
        );
    }

    // spec: 07 U7, 07 U8, 07 U12
    #[test]
    fn yes_downloads_and_restarts_into_the_version_once_it_is_in() {
        let mut updater = offered();
        assert_eq!(updater.install(false), vec![UpdateCommand::Download]);
        updater.progress(512, Some(0));
        assert!(matches!(
            updater.phase(),
            Phase::Downloading {
                transferred: 512,
                total: None,
                ..
            }
        ));
        updater.progress(1024, Some(4096));
        assert_eq!(
            updater.downloaded(false),
            vec![UpdateCommand::Install { restart: true }]
        );
        assert!(matches!(updater.phase(), Phase::Installing { .. }));
    }

    // spec: 07 U10, 07 U9
    #[test]
    fn with_a_join_running_the_restart_waits_for_the_joins_and_a_quit_installs_silently() {
        let mut updater = offered();
        updater.install(true);
        assert_eq!(updater.downloaded(true), vec![], "no restart mid-join");
        assert!(matches!(updater.phase(), Phase::WaitingForJoins { .. }));
        assert_eq!(updater.joins_changed(true), vec![]);
        assert_eq!(
            updater.quitting(),
            vec![UpdateCommand::Install { restart: false }]
        );
        assert_eq!(
            updater.joins_changed(false),
            vec![UpdateCommand::Install { restart: true }]
        );
    }

    // spec: 07 U13
    #[test]
    fn a_broken_download_offers_the_version_again_with_retry() {
        let mut updater = offered();
        updater.install(false);
        updater.download_failed();
        assert_eq!(
            updater.phase(),
            &Phase::Available {
                version: "1.0.1".to_owned(),
                failed: true
            }
        );
        assert_eq!(
            updater.install(false),
            vec![UpdateCommand::Download],
            "Retry"
        );
    }

    // spec: 07 U13, 07 U9
    #[test]
    fn an_install_that_does_not_start_stays_on_offer_downloaded() {
        let mut updater = offered();
        updater.install(false);
        updater.downloaded(false);
        updater.install_failed();
        assert_eq!(
            updater.phase(),
            &Phase::Ready {
                version: "1.0.1".to_owned()
            }
        );
        assert_eq!(
            updater.quitting(),
            vec![UpdateCommand::Install { restart: false }]
        );
        assert_eq!(
            updater.install(false),
            vec![UpdateCommand::Install { restart: true }]
        );
    }
}
