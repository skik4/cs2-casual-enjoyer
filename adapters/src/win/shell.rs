//! Hands a URL to Windows, which passes `steam:` to the Steam client and `https:` to the
//! default browser, without waiting for either (03 §12).

#![allow(unsafe_code)]

use std::io;

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// Opens `url` with its registered handler.
///
/// # Errors
///
/// When Windows reports that it could not.
pub fn shell_open(url: &str) -> io::Result<()> {
    let url = HSTRING::from(url);
    // SAFETY: the strings are NUL-terminated and live through the call, which keeps none.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &url,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecute's old contract: a value above 32 is success.
    let code = result.0.addr();
    if code > 32 {
        Ok(())
    } else {
        Err(io::Error::other(format!("ShellExecute answered {code}")))
    }
}
