//! The user's settings as the app holds them, credentials in plain (07 S11). How they are
//! stored, and encrypted, is the adapters' business.

use crate::credential::Secret;
use crate::steam_id::SteamId64;

/// A language of the app (07 I1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// English.
    En,
    /// Russian.
    Ru,
}

impl Language {
    /// Reads `en` or `ru`. Any other value is none, and the app then speaks English
    /// (07 I1).
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::En),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }

    /// The language's code, as stored.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }
}

/// The user's settings (07 S11).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one saved check box or mark, read on its own"
)]
pub struct Settings {
    /// The account the app works for, written by a friends load that worked (02 LD-6).
    pub steam_id: Option<SteamId64>,
    /// The token or key the app runs on (02 §7).
    pub auth: Option<Secret>,
    /// The confirmed friends at the last load, in Steam's order (02 §7).
    pub friends_ids: Vec<SteamId64>,
    /// The friends the user added by hand, in the order added: they count as friends
    /// everywhere (02 §15, CF-4, CF-5).
    pub custom_friends_ids: Vec<SteamId64>,
    /// The key the Maps tab reads friends lists with (04 §9.1).
    pub fof_api_key: Option<Secret>,
    /// "Prime only" in the Maps tab turned off; on by default (04 §8.4; owner, 2026-12-16).
    pub maps_prime_only_off: bool,
    /// The lobby's maps, as codes, in the order chosen (09 LB-1).
    pub lobby_maps: Vec<String>,
    /// The lobby's "Wait on another server" turned off; on by default (09 LB-1).
    pub lobby_wait_elsewhere_off: bool,
    /// The lobby's "Pause in the menu" turned off; on by default (09 LB-8; owner,
    /// 2026-12-16, off by default from 2026-11-29).
    pub lobby_pause_in_menu_off: bool,
    /// The language the user picked; none until they switch it (07 I3).
    pub language: Option<Language>,
    /// The tutorial was finished or skipped (07 T2; owner's decision of 2026-11-07).
    pub tutorial_done: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 07 I1
    #[test]
    fn only_english_and_russian_are_languages() {
        assert_eq!(Language::parse("en"), Some(Language::En));
        assert_eq!(Language::parse("ru"), Some(Language::Ru));
        for code in ["", "EN", "uk", "de", "ru-RU"] {
            assert_eq!(Language::parse(code), None, "{code:?}");
        }
        assert_eq!(Language::Ru.code(), "ru");
    }
}
