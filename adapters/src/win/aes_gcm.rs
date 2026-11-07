//! AES-256-GCM through Windows' own cryptography (CNG), to read the credentials 0.9 sealed
//! with Electron's safeStorage (docs/migration.md). No crypto library is built with the app.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::io;

use windows::Win32::Security::Cryptography::{
    BCRYPT_AES_ALGORITHM, BCRYPT_ALG_HANDLE, BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    BCRYPT_CHAIN_MODE_GCM, BCRYPT_CHAINING_MODE, BCRYPT_FLAGS, BCRYPT_KEY_HANDLE,
    BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS, BCryptCloseAlgorithmProvider, BCryptDecrypt,
    BCryptDestroyKey, BCryptEncrypt, BCryptGenerateSymmetricKey, BCryptOpenAlgorithmProvider,
    BCryptSetProperty,
};
use windows::core::PCWSTR;

/// The nonce's length, as safeStorage writes it.
pub const NONCE_LEN: usize = 12;

/// The tag's length, as safeStorage writes it after the ciphertext.
pub const TAG_LEN: usize = 16;

/// The version of the authenticated cipher info, as CNG names it.
const AUTH_INFO_VERSION: u32 = 1;

/// An AES key in GCM mode, freed when dropped.
struct Gcm {
    algorithm: BCRYPT_ALG_HANDLE,
    key: BCRYPT_KEY_HANDLE,
}

impl Drop for Gcm {
    fn drop(&mut self) {
        // SAFETY: both handles were opened by `Gcm::new` and are freed once, here.
        unsafe {
            let _ = BCryptDestroyKey(self.key);
            let _ = BCryptCloseAlgorithmProvider(self.algorithm, 0);
        }
    }
}

impl Gcm {
    fn new(key: &[u8; 32]) -> io::Result<Self> {
        let mut algorithm = BCRYPT_ALG_HANDLE::default();
        // SAFETY: the handle is written by the call; the names are static wide strings.
        unsafe {
            BCryptOpenAlgorithmProvider(
                &raw mut algorithm,
                BCRYPT_AES_ALGORITHM,
                PCWSTR::null(),
                BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
            )
        }
        .ok()
        .map_err(io::Error::from)?;
        let mut gcm = Self {
            algorithm,
            key: BCRYPT_KEY_HANDLE::default(),
        };
        // The property's value is the mode's wide name with its NUL, as bytes.
        // SAFETY: a static wide string, read up to its NUL.
        let mode = unsafe { BCRYPT_CHAIN_MODE_GCM.as_wide() };
        let value: Vec<u8> = mode
            .iter()
            .chain(std::iter::once(&0))
            .flat_map(|unit| unit.to_le_bytes())
            .collect();
        // SAFETY: the provider is open; the value lives through the call.
        unsafe { BCryptSetProperty(gcm.algorithm.into(), BCRYPT_CHAINING_MODE, &value, 0) }
            .ok()
            .map_err(io::Error::from)?;
        // SAFETY: the key handle is written by the call; CNG keeps its own copy of the key.
        unsafe { BCryptGenerateSymmetricKey(gcm.algorithm, &raw mut gcm.key, None, key, 0) }
            .ok()
            .map_err(io::Error::from)?;
        Ok(gcm)
    }
}

/// The plain text of `sealed`, the ciphertext followed by its tag.
///
/// # Errors
///
/// When the tag does not match: a wrong key, or a value changed since it was sealed.
pub fn decrypt(key: &[u8; 32], nonce: &[u8; NONCE_LEN], sealed: &[u8]) -> io::Result<Vec<u8>> {
    let Some(split) = sealed.len().checked_sub(TAG_LEN) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "shorter than a tag",
        ));
    };
    let (ciphertext, tag) = sealed.split_at(split);
    let gcm = Gcm::new(key)?;
    let mut nonce = *nonce;
    let mut tag = tag.to_vec();
    let info = auth_info(&mut nonce, &mut tag);
    let mut plain = vec![0; ciphertext.len()];
    let mut written = 0_u32;
    // SAFETY: every buffer lives through the call, and the info points into them.
    unsafe {
        BCryptDecrypt(
            gcm.key,
            Some(ciphertext),
            Some((&raw const info).cast::<c_void>()),
            None,
            Some(&mut plain),
            &raw mut written,
            BCRYPT_FLAGS(0),
        )
    }
    .ok()
    .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "the tag does not match"))?;
    plain.truncate(written as usize);
    Ok(plain)
}

/// `plain` sealed: the ciphertext followed by its tag. For tests, which make the values 0.9
/// would have written.
///
/// # Errors
///
/// When Windows' cryptography fails.
pub fn encrypt(key: &[u8; 32], nonce: &[u8; NONCE_LEN], plain: &[u8]) -> io::Result<Vec<u8>> {
    let gcm = Gcm::new(key)?;
    let mut nonce = *nonce;
    let mut tag = vec![0; TAG_LEN];
    let info = auth_info(&mut nonce, &mut tag);
    let mut sealed = vec![0; plain.len()];
    let mut written = 0_u32;
    // SAFETY: every buffer lives through the call, and the info points into them.
    unsafe {
        BCryptEncrypt(
            gcm.key,
            Some(plain),
            Some((&raw const info).cast::<c_void>()),
            None,
            Some(&mut sealed),
            &raw mut written,
            BCRYPT_FLAGS(0),
        )
    }
    .ok()
    .map_err(io::Error::from)?;
    sealed.truncate(written as usize);
    sealed.extend_from_slice(&tag);
    Ok(sealed)
}

/// The authenticated cipher info for one call: the nonce and the tag, no extra data.
fn auth_info(nonce: &mut [u8; NONCE_LEN], tag: &mut [u8]) -> BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
    BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
        cbSize: u32::try_from(size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>()).unwrap_or(0),
        dwInfoVersion: AUTH_INFO_VERSION,
        pbNonce: nonce.as_mut_ptr(),
        cbNonce: u32::try_from(NONCE_LEN).unwrap_or(0),
        pbTag: tag.as_mut_ptr(),
        cbTag: u32::try_from(tag.len()).unwrap_or(0),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [7; 32];
    const NONCE: [u8; NONCE_LEN] = [3; NONCE_LEN];

    #[test]
    fn what_is_sealed_opens_with_the_same_key_and_nonce_only() {
        let sealed = encrypt(&KEY, &NONCE, b"a token").unwrap();
        assert_eq!(sealed.len(), 7 + TAG_LEN);
        assert_eq!(decrypt(&KEY, &NONCE, &sealed).unwrap(), b"a token");
        assert!(decrypt(&[8; 32], &NONCE, &sealed).is_err(), "another key");
        let mut changed = sealed.clone();
        changed[0] ^= 1;
        assert!(decrypt(&KEY, &NONCE, &changed).is_err(), "a changed value");
        assert!(decrypt(&KEY, &NONCE, &[0; 3]).is_err(), "too short");
    }

    #[test]
    fn matches_a_known_aes_gcm_vector() {
        // NIST SP 800-38D, test case 13: a zero key, a zero nonce, an empty text; the tag.
        let sealed = encrypt(&[0; 32], &[0; NONCE_LEN], b"").unwrap();
        assert_eq!(
            sealed,
            [
                0x53, 0x0f, 0x8a, 0xfb, 0xc7, 0x45, 0x36, 0xb9, 0xa9, 0x63, 0xb4, 0xf1, 0xc4, 0xcb,
                0x73, 0x8b
            ]
        );
    }
}
