//! Reading the registry directly, with no `reg.exe` that a program beside the app could
//! stand in for (05 §3).

#![allow(unsafe_code)]

use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::core::HSTRING;

/// A root of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    /// `HKCU`.
    CurrentUser,
    /// `HKLM`.
    LocalMachine,
}

/// A string value of the registry; none when the key or the value is not there, or holds
/// something else.
#[must_use]
pub fn read_string(hive: Hive, key: &str, name: &str) -> Option<String> {
    let root = match hive {
        Hive::CurrentUser => HKEY_CURRENT_USER,
        Hive::LocalMachine => HKEY_LOCAL_MACHINE,
    };
    let key = HSTRING::from(key);
    let name = HSTRING::from(name);
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    let mut bytes = 0_u32;
    // SAFETY: the strings outlive the call, and only the size is written, into a local.
    let asked = unsafe { RegGetValueW(root, &key, &name, flags, None, None, Some(&raw mut bytes)) };
    if asked.is_err() || bytes == 0 {
        return None;
    }
    let mut buffer = vec![0_u16; usize::try_from(bytes).ok()?.div_ceil(2)];
    // SAFETY: the buffer holds `bytes` bytes, as the call is told, and outlives it.
    let read = unsafe {
        RegGetValueW(
            root,
            &key,
            &name,
            flags,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&raw mut bytes),
        )
    };
    if read.is_err() {
        return None;
    }
    let end = buffer
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(buffer.len());
    String::from_utf16(&buffer[..end]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURRENT_VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

    // spec: 05 §3
    #[test]
    fn reads_a_value_every_windows_has_and_nothing_for_one_that_is_missing() {
        let product = read_string(Hive::LocalMachine, CURRENT_VERSION, "ProductName");
        assert!(product.is_some_and(|name| name.contains("Windows")));
        assert_eq!(
            read_string(Hive::CurrentUser, r"Software\No Such Key Here", "Nothing"),
            None
        );
        assert_eq!(
            read_string(Hive::LocalMachine, CURRENT_VERSION, "No Such Value"),
            None
        );
    }
}
