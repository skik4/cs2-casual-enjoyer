//! Windows' data protection (DPAPI): what it seals, only the same Windows user on the same
//! PC can open (01, "Credentials stay local and encrypted"; 07 S4).

#![allow(unsafe_code)]

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::PCWSTR;

/// Ties sealed values to this app: another program of the same user needs these bytes too.
const ENTROPY: &[u8] = b"cs2-casual-enjoyer credentials";

/// Seals `plain` for the current Windows user.
///
/// # Errors
///
/// Windows' error when it cannot seal.
pub fn seal(plain: &[u8]) -> windows::core::Result<Vec<u8>> {
    seal_with(plain, Some(ENTROPY))
}

/// Opens what [`seal`] sealed.
///
/// # Errors
///
/// Windows' error when the value was sealed for another user or PC, with other entropy,
/// or was changed since.
pub fn open(sealed: &[u8]) -> windows::core::Result<Vec<u8>> {
    open_with(sealed, Some(ENTROPY))
}

fn seal_with(plain: &[u8], entropy: Option<&[u8]>) -> windows::core::Result<Vec<u8>> {
    let input = blob(plain);
    let entropy = entropy.map(blob);
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: the input blobs point at live byte slices for the call's duration, the prompt
    // is forbidden, and `output` receives a buffer that `take` frees.
    unsafe {
        CryptProtectData(
            &raw const input,
            PCWSTR::null(),
            entropy.as_ref().map(|entropy| &raw const *entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        )?;
        Ok(take(output))
    }
}

fn open_with(sealed: &[u8], entropy: Option<&[u8]>) -> windows::core::Result<Vec<u8>> {
    let input = blob(sealed);
    let entropy = entropy.map(blob);
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: as in `seal_with`.
    unsafe {
        CryptUnprotectData(
            &raw const input,
            None,
            entropy.as_ref().map(|entropy| &raw const *entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut output,
        )?;
        Ok(take(output))
    }
}

/// A blob over `bytes`. DPAPI only reads input blobs, so the pointer's mutability is
/// never used.
fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(bytes.len()).expect("a credential is far below 4 GiB"),
        pbData: bytes.as_ptr().cast_mut(),
    }
}

/// Copies DPAPI's output and frees its buffer.
///
/// # Safety
///
/// `output` must be what a successful DPAPI call wrote, freed by nothing else.
unsafe fn take(output: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    // SAFETY: the caller hands over a buffer of `cbData` bytes that DPAPI allocated.
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    // SAFETY: DPAPI allocates its output with LocalAlloc; it is freed once, here.
    unsafe { LocalFree(Some(HLOCAL(output.pbData.cast()))) };
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 07 S4
    #[test]
    fn what_is_sealed_opens_again_and_is_not_on_view() {
        let plain = b"ABCDEF0123456789ABCDEF0123456789";
        let sealed = seal(plain).unwrap();
        assert!(!sealed.windows(plain.len()).any(|window| window == plain));
        assert_eq!(open(&sealed).unwrap(), plain);
    }

    // spec: 07 S7
    #[test]
    fn a_changed_or_foreign_value_does_not_open() {
        let mut sealed = seal(b"secret").unwrap();
        let last = sealed.len() - 1;
        sealed[last] ^= 0xFF;
        assert!(open(&sealed).is_err());
        assert!(open(b"never sealed").is_err());
    }

    // spec: 07 S4
    #[test]
    fn a_value_sealed_without_the_apps_entropy_does_not_open() {
        let foreign = seal_with(b"another program's", None).unwrap();
        assert!(open(&foreign).is_err());
    }
}
