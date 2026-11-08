//! Whether a process still runs, by its id: the look at CS2's process right before a
//! connect, by the id Steam's game log names (03 §4.6). Steam notes a process's end about
//! 2 s after it (measured 2026-11-08); Windows knows at once.

#![allow(unsafe_code)]

use windows::Win32::Foundation::{
    CloseHandle, ERROR_INVALID_PARAMETER, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::core::PWSTR;

/// Whether process `pid` runs a program named `image`, such as `cs2.exe`, case aside.
/// `Some(false)` when no process has the id, it has ended, or the id now belongs to another
/// program; `None` when Windows would not say.
#[must_use]
pub fn process_runs(pid: u32, image: &str) -> Option<bool> {
    // SAFETY: a plain call; the handle it gives is closed below.
    let handle = match unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            false,
            pid,
        )
    } {
        Ok(handle) => handle,
        // Windows' answer for an id no process has.
        Err(error) if error.code() == ERROR_INVALID_PARAMETER.to_hresult() => return Some(false),
        Err(_) => return None,
    };
    let answer = runs(handle, image);
    // SAFETY: the handle was opened above and is closed once.
    let _ = unsafe { CloseHandle(handle) };
    answer
}

fn runs(handle: HANDLE, image: &str) -> Option<bool> {
    // SAFETY: the handle is open; a zero wait only reads whether the process has ended.
    match unsafe { WaitForSingleObject(handle, 0) } {
        WAIT_OBJECT_0 => return Some(false),
        WAIT_TIMEOUT => {}
        _ => return None,
    }
    let mut buffer = [0_u16; 1024];
    let mut size: u32 = 1024;
    // SAFETY: the buffer holds `size` characters and outlives the call.
    unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &raw mut size,
        )
    }
    .ok()?;
    let path = String::from_utf16_lossy(buffer.get(..usize::try_from(size).ok()?)?);
    let name = path.rsplit('\\').next().unwrap_or(&path);
    Some(name.eq_ignore_ascii_case(image))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 03 §4.6
    #[test]
    fn a_process_runs_under_its_own_name_only_and_an_ended_one_runs_no_more() {
        let own = std::env::current_exe().unwrap();
        let name = own.file_name().unwrap().to_str().unwrap();
        assert_eq!(process_runs(std::process::id(), name), Some(true));
        assert_eq!(
            process_runs(std::process::id(), &name.to_uppercase()),
            Some(true),
            "names are compared case aside"
        );
        assert_eq!(
            process_runs(std::process::id(), "cs2.exe"),
            Some(false),
            "an id that another program has"
        );
        let mut child = std::process::Command::new("cmd")
            .args(["/C", "exit"])
            .spawn()
            .unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert_eq!(process_runs(pid, "cmd.exe"), Some(false), "ended");
        drop(child);
        assert_eq!(process_runs(0, "cs2.exe"), Some(false), "no such process");
    }
}
