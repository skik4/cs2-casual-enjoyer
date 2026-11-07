//! A player's picture, from the digest `GetPlayerLinkDetails` gives with every account, so
//! no summaries request is needed for it (06 §9).
//!
//! Measured 2026-11-07 over 100 accounts: for 96, the summaries' `avatar`, `avatarmedium`
//! and `avatarfull` were the digest in hex on Valve's avatar host, with no suffix, `_medium`
//! and `_full`. The other 4 had a digest of zero bytes, and their summaries named Steam's
//! default picture.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// Where Steam's summaries put every avatar measured (2026-11-07).
const AVATAR_HOST: &str = "https://avatars.steamstatic.com";

/// The picture of an account that has not set one, as its summaries named it (2026-11-07).
const DEFAULT_PICTURE: &str = "fef49e7fa7e1997310d705b2a6158ff8dc1cdfeb";

/// The size of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarSize {
    /// 32 pixels, the summaries' `avatar`.
    Small,
    /// 64 pixels, the summaries' `avatarmedium`.
    Medium,
    /// The largest, the summaries' `avatarfull`.
    Full,
}

/// An account's picture: the SHA-1 digest Steam names its files by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Avatar([u8; 20]);

impl Avatar {
    /// Reads `public_data.sha_digest_avatar`: 20 bytes in base64.
    #[must_use]
    pub fn parse(digest: &str) -> Option<Self> {
        STANDARD.decode(digest).ok()?.try_into().ok().map(Self)
    }

    /// The picture's address. A digest of zero bytes is Steam's default picture.
    #[must_use]
    pub fn url(&self, size: AvatarSize) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let name: String = if self.0 == [0; 20] {
            DEFAULT_PICTURE.to_owned()
        } else {
            self.0
                .iter()
                .flat_map(|byte| [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0xF)]])
                .map(char::from)
                .collect()
        };
        let suffix = match size {
            AvatarSize::Small => "",
            AvatarSize::Medium => "_medium",
            AvatarSize::Full => "_full",
        };
        format!("{AVATAR_HOST}/{name}{suffix}.jpg")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 06 §9
    #[test]
    fn a_digest_names_the_picture_in_each_size() {
        let digest = STANDARD.encode((1..=20).collect::<Vec<u8>>());
        let avatar = Avatar::parse(&digest).unwrap();
        let hex = "0102030405060708090a0b0c0d0e0f1011121314";
        assert_eq!(
            avatar.url(AvatarSize::Small),
            format!("https://avatars.steamstatic.com/{hex}.jpg")
        );
        assert_eq!(
            avatar.url(AvatarSize::Medium),
            format!("https://avatars.steamstatic.com/{hex}_medium.jpg")
        );
        assert_eq!(
            avatar.url(AvatarSize::Full),
            format!("https://avatars.steamstatic.com/{hex}_full.jpg")
        );
    }

    // spec: 06 §9
    #[test]
    fn a_digest_of_zero_bytes_is_steams_default_picture() {
        let avatar = Avatar::parse(&STANDARD.encode([0; 20])).unwrap();
        assert_eq!(
            avatar.url(AvatarSize::Full),
            "https://avatars.steamstatic.com/fef49e7fa7e1997310d705b2a6158ff8dc1cdfeb_full.jpg"
        );
    }

    // spec: 06 §9
    #[test]
    fn anything_but_20_bytes_of_base64_is_no_picture() {
        for digest in [
            "",
            "not base64!",
            &STANDARD.encode([1; 19]),
            &STANDARD.encode([1; 21]),
        ] {
            assert_eq!(Avatar::parse(digest), None, "{digest:?}");
        }
    }
}
