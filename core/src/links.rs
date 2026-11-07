//! Which URLs may leave the window (07 C6, C7): one allow-list for every way out.

use crate::steam_id::SteamId64;

/// Whether `url` may be handed to the OS (07 C6): `https:` to any host, and the `steam:`
/// commands of C7. Anything else is refused.
#[must_use]
pub fn allowed(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once(':') else {
        return false;
    };
    if scheme.eq_ignore_ascii_case("https") {
        return https_host(url).is_some();
    }
    if !scheme.eq_ignore_ascii_case("steam") {
        return false;
    }
    let Some(rest) = rest.strip_prefix("//") else {
        return false;
    };
    let (command, args) = rest.split_once('/').unwrap_or((rest, ""));
    match command.to_ascii_lowercase().as_str() {
        "run" => args == "730" || args == "730/",
        "rungame" => rungame(args),
        "openurl" => https_host(args).is_some_and(|host| {
            ["steamcommunity.com", "steampowered.com"]
                .iter()
                .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
        }),
        "url" => {
            !args.is_empty()
                && args.split('/').all(|name| {
                    !name.is_empty()
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                })
        }
        _ => false,
    }
}

/// `730/<SteamID64>/+gcconnect<1 to 64 of A-Z a-z 0-9 : _ ->`, nothing after (07 C7).
fn rungame(args: &str) -> bool {
    let mut parts = args.split('/');
    let (Some("730"), Some(id), Some(connect), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let Some(token) = connect.strip_prefix("+gcconnect") else {
        return false;
    };
    SteamId64::parse(id).is_some()
        && (1..=64).contains(&token.len())
        && token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '_' | '-'))
}

/// The host of an `https:` URL, lower-cased; none for anything else.
fn https_host(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = host.split(':').next()?.to_ascii_lowercase();
    (!host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'))
    .then_some(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "76561198000000001";

    // spec: 07 C6
    #[test]
    fn https_opens_and_every_other_scheme_but_steam_is_refused() {
        assert!(allowed(
            "https://github.com/skik4/cs2-casual-enjoyer/releases"
        ));
        for url in [
            "http://example.com",
            "file:///C:/Windows",
            "ms-settings:privacy",
            "javascript:alert(1)",
            "\\\\server\\share",
            "not a url",
            "https://",
        ] {
            assert!(!allowed(url), "{url}");
        }
    }

    // spec: 07 C7
    #[test]
    fn only_the_apps_own_steam_commands_open() {
        for url in [
            "steam://run/730",
            "STEAM://Run/730/",
            &format!("steam://rungame/730/{ID}/+gcconnect0A1B2C3D:_-"),
            "steam://openurl/https://store.steampowered.com/pointssummary/ajaxgetasyncconfig",
            &format!("steam://openurl/https://steamcommunity.com/profiles/{ID}/edit/settings/"),
            "steam://openurl/https://steamcommunity.com/dev/apikey",
            "steam://url/SteamIDMyProfile",
        ] {
            assert!(allowed(url), "{url}");
        }
        for url in [
            "steam://run/570",
            "steam://run/730/-novid",
            &format!("steam://rungame/730/{ID}/+gcconnect0A1B +exec evil"),
            &format!("steam://rungame/730/{ID}/+connect 1.2.3.4"),
            &format!("steam://rungame/730/{ID}/+gcconnect"),
            &format!("steam://rungame/730/{ID}/+gcconnect{}", "A".repeat(65)),
            &format!("steam://rungame/730/{ID}/+gcconnectAB/more"),
            "steam://rungame/730/123/+gcconnectAB",
            "steam://openurl/https://steamcommunity.com.evil.example/",
            "steam://openurl/http://steamcommunity.com/",
            "steam://openurl/https://evilsteampowered.com/",
            "steam://url/SteamIDMyProfile?x=1",
            "steam://url/",
            "steam://install/730",
        ] {
            assert!(!allowed(url), "{url}");
        }
    }
}
