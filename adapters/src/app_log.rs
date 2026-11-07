//! The app's own log file, `app.log` in the data folder (07 G6; owner's decision of
//! 2026-11-07): lines of info and above, moved to `app.log.old` past [`MAX_BYTES`], with
//! nothing in them that identifies the user. Tokens, keys, `SteamID`s, IP addresses and
//! e-mail addresses are masked before a line is written, so a line that names one by
//! mistake still keeps it out of the file.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// The file's name in the data folder.
pub const FILE_NAME: &str = "app.log";

/// The previous file, replaced at each move.
pub const OLD_FILE_NAME: &str = "app.log.old";

/// Past this size the file moves to [`OLD_FILE_NAME`] and a new one starts. Two files of a
/// mebibyte keep days of info lines and cost nothing worth counting on disk.
pub const MAX_BYTES: u64 = 1024 * 1024;

/// The logger behind the `log` macros.
pub struct AppLog {
    path: PathBuf,
    old_path: PathBuf,
    file: Mutex<Option<File>>,
}

impl AppLog {
    /// A log writing into `data_dir`.
    #[must_use]
    pub fn new(data_dir: &Path) -> Self {
        Self {
            path: data_dir.join(FILE_NAME),
            old_path: data_dir.join(OLD_FILE_NAME),
            file: Mutex::new(None),
        }
    }

    /// Makes this the logger of the `log` macros, for info and above.
    ///
    /// # Errors
    ///
    /// When a logger is set already.
    pub fn install(self) -> Result<(), log::SetLoggerError> {
        log::set_boxed_logger(Box::new(self))?;
        log::set_max_level(log::LevelFilter::Info);
        Ok(())
    }

    /// Appends one line, moving the file aside first when it has grown past [`MAX_BYTES`].
    ///
    /// # Errors
    ///
    /// When the file cannot be opened or written; the next line tries again.
    pub fn write_line(&self, line: &str) -> io::Result<()> {
        let mut slot = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(open(&self.path)?);
        }
        let too_big = slot
            .as_ref()
            .and_then(|file| file.metadata().ok())
            .is_some_and(|metadata| metadata.len() >= MAX_BYTES);
        if too_big {
            *slot = None;
            fs::rename(&self.path, &self.old_path)?;
            *slot = Some(open(&self.path)?);
        }
        let Some(file) = slot.as_mut() else {
            return Ok(());
        };
        let result = writeln!(file, "{}", redact(line));
        if result.is_err() {
            *slot = None;
        }
        result
    }
}

impl log::Log for AppLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
            });
        let line = format!(
            "{} {} {}: {}",
            utc(now),
            record.level(),
            record.target(),
            record.args()
        );
        // A log that cannot write has nowhere to say so.
        let _ = self.write_line(&line);
    }

    fn flush(&self) {
        let mut slot = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(file) = slot.as_mut() {
            let _ = file.flush();
        }
    }
}

fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// A moment as `2026-11-07T21:05:03.123Z`.
#[must_use]
pub fn utc(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let of_day = ms.rem_euclid(86_400_000);
    let (year, month, day) = civil(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        of_day / 3_600_000,
        of_day / 60_000 % 60,
        of_day / 1000 % 60,
        of_day % 1000
    )
}

/// The date of a day since the epoch: Howard Hinnant's `civil_from_days`.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The line with everything that identifies the user masked (07 G6):
///
/// - a token, three dot-separated runs of at least 8 characters each: `<token>`;
/// - a key, a run of exactly 32 letters and digits: `<key>`;
/// - a `SteamID64`, 17 digits from `7656119`: `<steamid>`;
/// - an IPv4 address other than a loopback one: `<ip>`;
/// - an e-mail address: `<email>`.
#[must_use]
pub fn redact(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut run = String::new();
    for character in line.chars() {
        if is_run_char(character) {
            run.push(character);
        } else {
            out.push_str(&redact_run(&run));
            run.clear();
            out.push(character);
        }
    }
    out.push_str(&redact_run(&run));
    out
}

const fn is_run_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | '+' | '%' | '@')
}

fn redact_run(run: &str) -> String {
    if run.is_empty() {
        return String::new();
    }
    if is_email(run) {
        return "<email>".to_owned();
    }
    let parts: Vec<&str> = run.split('.').collect();
    if parts.len() == 3 && parts.iter().all(|part| is_token_part(part)) {
        return "<token>".to_owned();
    }
    if let Some(loopback) = ipv4(&parts) {
        return if loopback {
            run.to_owned()
        } else {
            "<ip>".to_owned()
        };
    }
    let mut out = String::with_capacity(run.len());
    let mut word = String::new();
    for character in run.chars() {
        if character.is_ascii_alphanumeric() {
            word.push(character);
        } else {
            out.push_str(&redact_word(&word));
            word.clear();
            out.push(character);
        }
    }
    out.push_str(&redact_word(&word));
    out
}

fn redact_word(word: &str) -> String {
    if word.len() == 17 && word.starts_with("7656119") && word.bytes().all(|b| b.is_ascii_digit()) {
        return "<steamid>".to_owned();
    }
    if word.len() == 32 {
        return "<key>".to_owned();
    }
    word.to_owned()
}

fn is_token_part(part: &str) -> bool {
    part.len() >= 8
        && part
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

/// Whether the parts make an IPv4 address, and if so whether it is a loopback one.
fn ipv4(parts: &[&str]) -> Option<bool> {
    let numbers = parts
        .iter()
        .map(|part| {
            (!part.is_empty() && part.len() <= 3 && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse::<u16>().ok())
                .flatten()
                .filter(|number| *number <= 255)
        })
        .collect::<Option<Vec<u16>>>()?;
    (numbers.len() == 4).then(|| numbers[0] == 127)
}

fn is_email(run: &str) -> bool {
    let Some((local, domain)) = run.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain
            .rsplit_once('.')
            .is_some_and(|(name, tld)| !name.is_empty() && tld.len() >= 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    // spec: 07 G6
    #[test]
    fn tokens_keys_steam_ids_addresses_and_e_mails_never_reach_the_file() {
        let token = "eyAidHlwIjogIkpXVCJ9.eyAiaXNzIjogInN0ZWFtIn0.c2lnbmF0dXJlLXBhcnQ";
        let line = format!(
            "GET /IPlayerService/GetPlayerLinkDetails/v1/?access_token={token}\
             &steamids%5B0%5D=76561198000000001 key=ABCDEF0123456789ABCDEF0123456789 \
             from 203.0.113.7:27015 to someone@example.com"
        );
        assert_eq!(
            redact(&line),
            "GET /IPlayerService/GetPlayerLinkDetails/v1/?access_token=<token>\
             &steamids%5B0%5D=<steamid> key=<key> from <ip>:27015 to <email>"
        );
    }

    // spec: 07 G6
    #[test]
    fn what_identifies_nobody_stays_as_it_is() {
        for line in [
            "GSI listens on 127.0.0.1:47731",
            "joined srv-90071992547409921 on de_dust2 in 1.0.0",
            "+gcconnect0A1B2C3D4E5F60718293A4B5 refused",
            "HTTP 429, 3 requests of the batch not sent",
        ] {
            assert_eq!(redact(line), line);
        }
    }

    // spec: 07 G6
    #[test]
    fn past_its_size_the_file_moves_aside_and_a_new_one_starts() {
        let dir = TestDir::new();
        let log = AppLog::new(dir.path());
        let line = "x".repeat(1023);
        for _ in 0..1024 {
            log.write_line(&line).unwrap();
        }
        assert_eq!(
            fs::metadata(dir.path().join(FILE_NAME)).unwrap().len(),
            MAX_BYTES
        );
        log.write_line("the next one").unwrap();
        assert_eq!(
            fs::metadata(dir.path().join(OLD_FILE_NAME)).unwrap().len(),
            MAX_BYTES
        );
        assert_eq!(
            fs::read_to_string(dir.path().join(FILE_NAME)).unwrap(),
            "the next one\n"
        );
    }

    #[test]
    fn times_are_written_in_utc_to_the_millisecond() {
        assert_eq!(utc(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(utc(1_762_549_503_123), "2025-11-07T21:05:03.123Z");
        assert_eq!(utc(951_782_400_000), "2000-02-29T00:00:00.000Z");
    }
}
