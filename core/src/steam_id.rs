//! Steam account ids.

use std::fmt;

/// A Steam account id as the user and Steam's answers write it: exactly 17 decimal digits
/// (02 SI-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SteamId64(u64);

impl SteamId64 {
    /// Reads exactly 17 ASCII digits; anything else, signs and spaces included, is none.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if text.len() == 17 && text.bytes().all(|byte| byte.is_ascii_digit()) {
            text.parse().ok().map(Self)
        } else {
            None
        }
    }

    /// The id as a number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for SteamId64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:017}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "76561198000000001";

    // spec: 02 SI-2
    #[test]
    fn accepts_17_digits_only() {
        assert!(SteamId64::parse(ID).is_some());
        assert!(SteamId64::parse("7656119800000000").is_none());
        assert!(SteamId64::parse("765611980000000010").is_none());
        assert!(SteamId64::parse(" 76561198000000001").is_none());
        assert!(SteamId64::parse("+7656119800000001").is_none());
        assert!(SteamId64::parse("").is_none());
    }

    #[test]
    fn writes_itself_back_as_it_was_read() {
        assert_eq!(SteamId64::parse(ID).unwrap().to_string(), ID);
        let leading_zero = "00000000000000042";
        assert_eq!(
            SteamId64::parse(leading_zero).unwrap().to_string(),
            leading_zero
        );
    }
}
