//! A Steam profile link pasted into the account id field (02 SI-4).

use crate::steam_id::SteamId64;

/// What a pasted `steamcommunity.com` link names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileLink {
    /// `/profiles/<SteamID64>`: the id itself.
    Profile(SteamId64),
    /// `/id/<name>`: a custom name, which Steam resolves to an id.
    Vanity(String),
    /// Any other link on, or naming, `steamcommunity.com`.
    Unrecognized,
}

/// Reads a pasted profile link. Text that does not mention `steamcommunity.com` is not a
/// link at all, and the paste goes on as usual (02 SI-4).
///
/// Unlike 0.9.7, the id must be exactly 17 digits, and a custom name ends where the path,
/// a query or a fragment does (02, smell 19).
#[must_use]
pub fn parse(text: &str) -> Option<ProfileLink> {
    let text = text.trim();
    if !text.to_ascii_lowercase().contains("steamcommunity.com") {
        return None;
    }
    let rest = strip_prefix_ignore_case(text, "https://")
        .or_else(|| strip_prefix_ignore_case(text, "http://"))
        .unwrap_or(text);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_ascii_lowercase();
    if host != "steamcommunity.com" && host != "www.steamcommunity.com" {
        return Some(ProfileLink::Unrecognized);
    }
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let mut segments = path.split('/').filter(|segment| !segment.is_empty());
    Some(match (segments.next(), segments.next()) {
        (Some("profiles"), Some(id)) => {
            SteamId64::parse(id).map_or(ProfileLink::Unrecognized, ProfileLink::Profile)
        }
        (Some("id"), Some(name)) => ProfileLink::Vanity(name.to_owned()),
        _ => ProfileLink::Unrecognized,
    })
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "76561198000000001";

    fn id() -> SteamId64 {
        SteamId64::parse(ID).unwrap()
    }

    // spec: 02 SI-4
    #[test]
    fn reads_a_steamid64_profile_link() {
        for link in [
            format!("https://steamcommunity.com/profiles/{ID}/"),
            format!("https://steamcommunity.com/profiles/{ID}"),
            format!("http://www.steamcommunity.com/profiles/{ID}/?l=russian"),
            format!("steamcommunity.com/profiles/{ID}"),
            format!("  HTTPS://SteamCommunity.com/profiles/{ID}/  "),
        ] {
            assert_eq!(parse(&link), Some(ProfileLink::Profile(id())), "{link}");
        }
    }

    // spec: 02 SI-4
    #[test]
    fn reads_a_vanity_profile_link_up_to_its_end() {
        for link in [
            "https://steamcommunity.com/id/someone/",
            "https://steamcommunity.com/id/someone",
            "https://steamcommunity.com/id/someone?l=russian",
            "https://steamcommunity.com/id/someone#top",
            "https://steamcommunity.com/id/someone/games/",
        ] {
            assert_eq!(
                parse(link),
                Some(ProfileLink::Vanity("someone".to_owned())),
                "{link}"
            );
        }
    }

    // spec: 02 SI-4
    #[test]
    fn other_links_on_steamcommunity_are_unrecognized() {
        for link in [
            "https://steamcommunity.com/market",
            "https://steamcommunity.com/",
            "https://steamcommunity.com/id/",
            &format!("https://steamcommunity.com/profiles/{ID}0"),
            "https://steamcommunity.com.example.org/profiles/76561198000000001",
            "https://example.org/?steamcommunity.com/id/someone",
        ] {
            assert_eq!(parse(link), Some(ProfileLink::Unrecognized), "{link}");
        }
    }

    // spec: 02 SI-4
    #[test]
    fn text_without_steamcommunity_is_no_link() {
        assert_eq!(parse("https://example.com/id/someone"), None);
        assert_eq!(parse(ID), None);
        assert_eq!(parse(""), None);
    }
}
