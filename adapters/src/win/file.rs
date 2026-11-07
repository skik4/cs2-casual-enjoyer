//! Which file a path names now, so that a file Steam started anew is told from the one
//! read so far (05 §7.2).

#![allow(unsafe_code)]

use std::fs::File;
use std::io;
use std::os::windows::io::AsRawHandle;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};

/// The volume and the index Windows gives an open file. Another file under the same name
/// gets another, even when Windows hands the new one the old one's creation time.
///
/// # Errors
///
/// Windows' error when it cannot tell.
pub fn file_id(file: &File) -> io::Result<u128> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle belongs to `file`, which outlives the call; the struct is ours.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &raw mut info) }?;
    Ok((u128::from(info.dwVolumeSerialNumber) << 64)
        | (u128::from(info.nFileIndexHigh) << 32)
        | u128::from(info.nFileIndexLow))
}
