//! Game State Integration: what the app and CS2 share (05 §4).

use std::fmt;

/// The token CS2 sends with every post, so no other program can feed the app a game state
/// (05 §4.2): 32 lowercase hex digits. It is kept only in `gsi.json` and the cfg, and never
/// shows in `Debug` output.
#[derive(Clone, PartialEq, Eq)]
pub struct GsiToken(String);

impl GsiToken {
    /// Reads a stored token: exactly 32 lowercase hex digits (05 §4.1).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (text.len() == 32
            && text
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
        .then(|| Self(text.to_owned()))
    }

    /// A new token from 16 random bytes, which the caller draws from a cryptographic source
    /// (05 §4.1).
    #[must_use]
    pub fn from_random(bytes: [u8; 16]) -> Self {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        Self(
            bytes
                .iter()
                .flat_map(|byte| [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0xF)]])
                .map(char::from)
                .collect(),
        )
    }

    /// The token, for the cfg and the endpoint's check.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for GsiToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GsiToken(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 05 §4.1
    #[test]
    fn a_stored_token_is_32_lowercase_hex_digits() {
        assert!(GsiToken::parse("0123456789abcdef0123456789abcdef").is_some());
        for text in [
            "0123456789ABCDEF0123456789ABCDEF",
            "0123456789abcdef0123456789abcde",
            "0123456789abcdef0123456789abcdef0",
            "0123456789abcdef0123456789abcdeg",
            "",
        ] {
            assert!(GsiToken::parse(text).is_none(), "{text:?}");
        }
    }

    // spec: 05 §4.1
    #[test]
    fn a_new_token_is_the_hex_of_its_random_bytes() {
        let token = GsiToken::from_random([0xab; 16]);
        assert_eq!(token.expose(), "ab".repeat(16));
        assert_eq!(GsiToken::parse(token.expose()), Some(token));
    }

    // spec: 05 §4.1
    #[test]
    fn the_token_never_shows_in_debug_output() {
        let token = GsiToken::from_random([0xab; 16]);
        assert!(!format!("{token:?}").contains("abab"));
    }
}
