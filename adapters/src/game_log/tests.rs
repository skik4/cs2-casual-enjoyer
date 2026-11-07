use std::fs::{self, OpenOptions};
use std::io::Write;

use casual_core::steam_log::LineKind;

use super::*;
use crate::test_dir::TestDir;

/// A Steam folder of a test's own, with a game log holding `text`.
fn steam_with_log(text: &str) -> TestDir {
    let dir = TestDir::new();
    fs::create_dir_all(dir.path().join("logs")).unwrap();
    fs::write(log_path(&dir), text).unwrap();
    dir
}

fn log_path(dir: &TestDir) -> PathBuf {
    dir.path().join("logs").join("gameprocess_log.txt")
}

fn append(dir: &TestDir, text: &str) {
    OpenOptions::new()
        .append(true)
        .open(log_path(dir))
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
}

const START: &str =
    "[2026-11-07 17:50:00] AppID 730 adding PID 100 as a tracked process \"C:\\cs2.exe\" -steam\n";
const END: &str = "[2026-11-07 17:56:49] AppID 730 no longer tracking PID 100, exit code 0\n";
const GONE: &str = "[2026-11-07 17:56:49] Remove 730 from running list\n";
const CHANGE: &str = "[2026-11-07 17:55:15] SSGL: Game server change [730]\n";
const OTHER: &str = "[2026-11-07 17:55:15] SSGL: persona state flags\n";

fn kinds(lines: &[LogLine]) -> Vec<LineKind> {
    lines.iter().map(|line| line.kind).collect()
}

// spec: 05 §7.2
#[test]
fn reads_back_the_lines_steam_logged_before_the_apps_start() {
    let dir = steam_with_log(&format!("{START}{OTHER}{CHANGE}"));
    let (_, lines) = GameLogFile::open(dir.path()).unwrap();
    assert_eq!(
        kinds(&lines),
        vec![LineKind::Cs2Started { pid: 100 }, LineKind::ServerChange]
    );
    assert_eq!(lines[1].at.0 - lines[0].at.0, 315_000, "5 min 15 s apart");
}

// spec: 05 §7.2
#[test]
fn keeps_reading_from_where_the_last_read_stopped() {
    let dir = steam_with_log(START);
    let (mut log, _) = GameLogFile::open(dir.path()).unwrap();
    assert_eq!(log.read_new().unwrap(), vec![]);
    append(&dir, &format!("{CHANGE}{END}"));
    assert_eq!(
        kinds(&log.read_new().unwrap()),
        vec![LineKind::ServerChange, LineKind::Cs2Ended { pid: 100 }]
    );
    append(&dir, GONE);
    assert_eq!(kinds(&log.read_new().unwrap()), vec![LineKind::NoCs2Left]);
}

// spec: 05 §7.2
#[test]
fn a_line_steam_has_not_finished_writing_counts_once_it_has() {
    let dir = steam_with_log("");
    let (mut log, _) = GameLogFile::open(dir.path()).unwrap();
    append(&dir, &END[..30]);
    assert_eq!(log.read_new().unwrap(), vec![]);
    append(&dir, &END[30..]);
    assert_eq!(
        kinds(&log.read_new().unwrap()),
        vec![LineKind::Cs2Ended { pid: 100 }]
    );
}

// spec: 05 §7.2
#[test]
fn a_start_line_steam_is_still_writing_at_the_apps_start_is_read_once_it_is_whole() {
    let dir = steam_with_log(&format!("{CHANGE}{}", &START[..40]));
    let (mut log, lines) = GameLogFile::open(dir.path()).unwrap();
    assert_eq!(kinds(&lines), vec![LineKind::ServerChange]);
    append(&dir, &START[40..]);
    assert_eq!(
        kinds(&log.read_new().unwrap()),
        vec![LineKind::Cs2Started { pid: 100 }]
    );
}

// spec: 05 §7.2
#[test]
fn steams_line_ends_may_be_windows_ones() {
    let crlf = format!("{START}{END}").replace('\n', "\r\n");
    let dir = steam_with_log(&crlf);
    let (_, lines) = GameLogFile::open(dir.path()).unwrap();
    assert_eq!(
        kinds(&lines),
        vec![
            LineKind::Cs2Started { pid: 100 },
            LineKind::Cs2Ended { pid: 100 }
        ]
    );
}

// spec: 05 §7.2, 05 §7.7
#[test]
fn a_file_steam_starts_anew_is_read_from_its_beginning() {
    let dir = steam_with_log(&format!("{START}{OTHER}{OTHER}{OTHER}"));
    let (mut log, _) = GameLogFile::open(dir.path()).unwrap();
    fs::write(log_path(&dir), GONE).unwrap();
    assert_eq!(kinds(&log.read_new().unwrap()), vec![LineKind::NoCs2Left]);
}

// spec: 05 §7.2, 05 §7.7
#[test]
fn another_file_under_the_same_name_is_read_from_its_beginning() {
    let dir = steam_with_log(START);
    let (mut log, _) = GameLogFile::open(dir.path()).unwrap();
    fs::remove_file(log_path(&dir)).unwrap();
    fs::write(log_path(&dir), format!("{CHANGE}{OTHER}{OTHER}{GONE}")).unwrap();
    assert_eq!(
        kinds(&log.read_new().unwrap()),
        vec![LineKind::ServerChange, LineKind::NoCs2Left]
    );
}

// spec: 05 §7.2
#[test]
fn only_the_last_mib_is_read_back_from_its_first_whole_line() {
    let filler = OTHER.repeat(usize::try_from(TAIL_BYTES).unwrap() / OTHER.len() + 10);
    let dir = steam_with_log(&format!("{START}{filler}{END}"));
    let (_, lines) = GameLogFile::open(dir.path()).unwrap();
    assert_eq!(kinds(&lines), vec![LineKind::Cs2Ended { pid: 100 }]);
}

// spec: 05 §7.4
#[test]
fn a_look_reads_only_when_the_file_changed() {
    let dir = steam_with_log(START);
    let (mut log, _) = GameLogFile::open(dir.path()).unwrap();
    assert_eq!(log.look().unwrap(), Some(vec![]), "the first look reads");
    assert_eq!(log.look().unwrap(), None);
    append(&dir, END);
    assert_eq!(
        log.look().unwrap().map(|lines| kinds(&lines)),
        Some(vec![LineKind::Cs2Ended { pid: 100 }])
    );
    assert_eq!(log.look().unwrap(), None);
}

// spec: 05 §7.2, 05 §7.7
#[test]
fn without_the_file_the_log_cannot_be_opened() {
    let dir = TestDir::new();
    assert!(GameLogFile::open(dir.path()).is_err());
    let dir = steam_with_log(START);
    let (mut log, _) = GameLogFile::open(dir.path()).unwrap();
    fs::remove_file(log_path(&dir)).unwrap();
    assert!(log.look().is_err(), "a look that fails is skipped");
    fs::write(log_path(&dir), START).unwrap();
    assert!(log.look().is_ok(), "and the next one tries again");
}
