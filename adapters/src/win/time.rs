//! Steam's local stamps as moments, by the time zone Windows has (05 §7.1).

#![allow(unsafe_code)]

use casual_core::steam_log::LocalStamp;
use casual_core::time::UnixMs;
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::Time::{SystemTimeToFileTime, TzSpecificLocalTimeToSystemTime};

/// 100-ns intervals from 1601-01-01, where Windows counts from, to the Unix epoch.
const UNIX_EPOCH_IN_TICKS: i64 = 116_444_736_000_000_000;

/// 100-ns ticks in a millisecond.
const TICKS_PER_MS: i64 = 10_000;

/// The moment a local stamp names, by the time zone Windows has now, its daylight saving
/// rules included; none for a stamp no calendar holds, such as 31 February. Around a change
/// of the clocks an hour stays ambiguous, as in 0.9.7 (05 Q8).
#[must_use]
pub fn local_to_unix(stamp: LocalStamp) -> Option<UnixMs> {
    let local = SYSTEMTIME {
        wYear: stamp.year,
        wMonth: u16::from(stamp.month),
        wDayOfWeek: 0,
        wDay: u16::from(stamp.day),
        wHour: u16::from(stamp.hour),
        wMinute: u16::from(stamp.minute),
        wSecond: u16::from(stamp.second),
        wMilliseconds: 0,
    };
    let mut utc = SYSTEMTIME::default();
    let mut ticks = FILETIME::default();
    // SAFETY: both calls only read and write the three structs, which live on this stack.
    unsafe {
        TzSpecificLocalTimeToSystemTime(None, &raw const local, &raw mut utc).ok()?;
        SystemTimeToFileTime(&raw const utc, &raw mut ticks).ok()?;
    }
    let ticks = (i64::from(ticks.dwHighDateTime) << 32) | i64::from(ticks.dwLowDateTime);
    Some(UnixMs((ticks - UNIX_EPOCH_IN_TICKS) / TICKS_PER_MS))
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use windows::Win32::System::SystemInformation::GetLocalTime;

    use super::*;

    // spec: 05 §7.1
    #[test]
    fn a_stamp_of_this_second_is_this_moment() {
        // SAFETY: GetLocalTime only returns a struct.
        let now = unsafe { GetLocalTime() };
        let clock = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let stamp = LocalStamp {
            year: now.wYear,
            month: u8::try_from(now.wMonth).unwrap(),
            day: u8::try_from(now.wDay).unwrap(),
            hour: u8::try_from(now.wHour).unwrap(),
            minute: u8::try_from(now.wMinute).unwrap(),
            second: u8::try_from(now.wSecond).unwrap(),
        };
        let moment = local_to_unix(stamp).unwrap();
        let clock_ms = i64::try_from(clock.as_millis()).unwrap();
        assert!((clock_ms - moment.0).abs() < 2_000, "{clock_ms} {moment:?}");
    }

    // spec: 05 §7.1
    #[test]
    fn a_stamp_no_calendar_holds_is_no_moment() {
        let stamp = LocalStamp {
            year: 2026,
            month: 2,
            day: 31,
            hour: 12,
            minute: 0,
            second: 0,
        };
        assert_eq!(local_to_unix(stamp), None);
    }
}
