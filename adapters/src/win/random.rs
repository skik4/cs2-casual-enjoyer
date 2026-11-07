//! Random bytes from Windows' own cryptographic source, for the GSI token (05 §4.1).

#![allow(unsafe_code)]

use std::io;

use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};

/// `N` random bytes.
///
/// # Errors
///
/// Windows' error when its source fails.
pub fn random_bytes<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    // SAFETY: the call writes only into the buffer it is given, whose length it is told.
    unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }
        .ok()
        .map_err(io::Error::from)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 05 §4.1
    #[test]
    fn gives_bytes_that_differ_from_call_to_call() {
        let first = random_bytes::<16>().unwrap();
        let second = random_bytes::<16>().unwrap();
        assert_ne!(first, second);
        assert_ne!(first, [0; 16]);
    }
}
