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

/// The cfg's file name in CS2's `game\csgo\cfg` folder (05 §4.3).
pub const CFG_FILE_NAME: &str = "gamestate_integration_casualenjoyer.cfg";

/// The loopback address the endpoint binds to and the cfg names (05 §4.2).
pub const HOST: [u8; 4] = [127, 0, 0, 1];

/// The cfg that points CS2 at the endpoint, exactly as 0.9.7 writes it, so that the cfg a
/// 0.9 install left in CS2 stays as it is and asks for no restart (05 §4.3; migration).
///
/// - The service is `"Casual Enjoyer"`. A heartbeat of 5 s is what freshness rests on: three
///   heartbeats make `FRESH` (05 §5.3). `timeout`, `buffer` and `throttle` carry no
///   recorded reason (05 S18).
/// - `allplayers_id` is asked for the seeds; nothing reads `player_state` (05 S10), yet it
///   stays, since any change to the text rewrites the cfg.
/// - Tabs between keys and values, two after `"uri"` and after `"map"`; CR LF after every
///   line, the last one too.
#[must_use]
pub fn cfg_text(port: u16, token: &GsiToken) -> String {
    let [a, b, c, d] = HOST;
    [
        "\"Casual Enjoyer\"",
        "{",
        &format!("\t\"uri\"\t\t\"http://{a}.{b}.{c}.{d}:{port}\""),
        "\t\"timeout\"\t\"5.0\"",
        "\t\"buffer\"\t\"0.1\"",
        "\t\"throttle\"\t\"0.5\"",
        "\t\"heartbeat\"\t\"5.0\"",
        "\t\"auth\"",
        "\t{",
        &format!("\t\t\"token\"\t\"{}\"", token.expose()),
        "\t}",
        "\t\"data\"",
        "\t{",
        "\t\t\"provider\"\t\"1\"",
        "\t\t\"map\"\t\t\"1\"",
        "\t\t\"player_id\"\t\"1\"",
        "\t\t\"player_state\"\t\"1\"",
        "\t\t\"allplayers_id\"\t\"1\"",
        "\t}",
        "}",
        "",
    ]
    .join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 05 §4.3
    #[test]
    fn the_cfg_is_byte_for_byte_the_one_0_9_7_writes() {
        let token = GsiToken::from_random([0x5a; 16]);
        let expected = "\"Casual Enjoyer\"\r\n{\r\n\t\"uri\"\t\t\"http://127.0.0.1:47731\"\r\n\
            \t\"timeout\"\t\"5.0\"\r\n\t\"buffer\"\t\"0.1\"\r\n\t\"throttle\"\t\"0.5\"\r\n\
            \t\"heartbeat\"\t\"5.0\"\r\n\t\"auth\"\r\n\t{\r\n\
            \t\t\"token\"\t\"5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a\"\r\n\t}\r\n\t\"data\"\r\n\t{\r\n\
            \t\t\"provider\"\t\"1\"\r\n\t\t\"map\"\t\t\"1\"\r\n\t\t\"player_id\"\t\"1\"\r\n\
            \t\t\"player_state\"\t\"1\"\r\n\t\t\"allplayers_id\"\t\"1\"\r\n\t}\r\n}\r\n";
        assert_eq!(cfg_text(47731, &token), expected);
    }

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
