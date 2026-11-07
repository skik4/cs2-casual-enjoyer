//! Rich presence: the `"key" "value"` pairs a player's Steam client publishes, written by the
//! other player's client and therefore untrusted (06 §10.2, §10.3).

/// The pairs, in the order Steam lists them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RichPresence {
    pairs: Vec<(String, String)>,
}

impl RichPresence {
    /// Reads `rich_presence_kv`, Valve's `KeyValues` text: Steam sends the pairs inside one
    /// block, `"rp" { "status" "..." "game:state" "game" ... }` (06 §10.2). A block's name
    /// is no key. Keys and values alternate, so a value that happens to equal a key's name
    /// is still a value; 0.9.7 had two parsers, and one of them misread that (06 §12). A
    /// quote inside a string comes escaped, `\"`, and never ends it. Steam leaves the
    /// string out for a player not in a game: that is empty rich presence.
    #[must_use]
    pub fn parse(kv: &str) -> Self {
        let mut pairs = Vec::new();
        let mut key: Option<String> = None;
        for token in tokens(kv) {
            match (token, key.take()) {
                (Token::Text(value), Some(name)) => pairs.push((name, value)),
                (Token::Text(name), None) => key = Some(name),
                // A brace opens the block named by the string before it, or closes one.
                (Token::Open | Token::Close, _) => {}
            }
        }
        Self { pairs }
    }

    /// The first value of `key` that is not empty.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(name, value)| name == key && !value.is_empty())
            .map(|(_, value)| value.as_str())
    }

    /// Steam's own text for the player, such as "Casual Dust II [ 3 : 1 ]".
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.get("status")
    }

    /// `game` in a match, `lobby` in the menu.
    #[must_use]
    pub fn game_state(&self) -> Option<&str> {
        self.get("game:state")
    }

    /// casual, competitive (Premier too), scrimcomp2v2, rush, custom, deathmatch,
    /// gungameprogressive (06 §10.3).
    #[must_use]
    pub fn game_mode(&self) -> Option<&str> {
        self.get("game:mode")
    }

    /// A map code such as `de_dust2`.
    #[must_use]
    pub fn game_map(&self) -> Option<&str> {
        self.get("game:map")
    }

    /// `[ a : b ]`.
    #[must_use]
    pub fn game_score(&self) -> Option<&str> {
        self.get("game:score")
    }

    /// The join string, unchecked; [`Connect::parse`] checks it.
    #[must_use]
    pub fn connect(&self) -> Option<&str> {
        self.get("connect")
    }

    /// The server's id, seldom present.
    #[must_use]
    pub fn game_server_steam_id(&self) -> Option<&str> {
        self.get("game_server_steam_id")
    }

    /// `kv`, `community` or `offline`.
    #[must_use]
    pub fn game_server(&self) -> Option<&str> {
        self.get("game:server")
    }

    /// Such as `#display_GameKnownMapScore`.
    #[must_use]
    pub fn steam_display(&self) -> Option<&str> {
        self.get("steam_display")
    }

    /// A workshop add-on's id, on community servers.
    #[must_use]
    pub fn addon(&self) -> Option<&str> {
        self.get("Addon")
    }

    /// The XP trail level.
    #[must_use]
    pub fn xptrail(&self) -> Option<&str> {
        self.get("game:xptrail")
    }

    /// `1` in Premier.
    #[must_use]
    pub fn qmmflags(&self) -> Option<&str> {
        self.get("game:qmmflags")
    }

    /// Every pair as `key=value`, sorted, one per line, the connect cut to its kind. It
    /// changes with any value, whatever order Steam lists them in, but not with a renewed
    /// join token alone (06 §10.8).
    #[must_use]
    pub fn key(&self) -> String {
        let mut lines: Vec<String> = self
            .pairs
            .iter()
            .map(|(name, value)| {
                let value = if name == "connect" {
                    connect_kind(value)
                } else {
                    value
                };
                format!("{name}={value}")
            })
            .collect();
        lines.sort();
        lines.join("\n")
    }
}

/// A token of `KeyValues` text.
enum Token {
    Text(String),
    Open,
    Close,
}

/// Splits `KeyValues` text into its strings and braces. Anything else outside quotes is
/// skipped; a string that never closes ends the text.
fn tokens(kv: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = kv.chars();
    while let Some(c) = chars.next() {
        match c {
            '{' => tokens.push(Token::Open),
            '}' => tokens.push(Token::Close),
            '"' => match quoted(&mut chars) {
                Some(text) => tokens.push(Token::Text(text)),
                None => break,
            },
            _ => {}
        }
    }
    tokens
}

/// The rest of a quoted string, up to its closing quote, which it takes. `\"` and `\\`
/// stand for a quote and a backslash; any other backslash stands for itself.
fn quoted(chars: &mut std::str::Chars<'_>) -> Option<String> {
    let mut text = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(text),
            '\\' => match chars.next()? {
                escaped @ ('"' | '\\') => text.push(escaped),
                other => {
                    text.push('\\');
                    text.push(other);
                }
            },
            _ => text.push(c),
        }
    }
    None
}

const GC_CONNECT: &str = "+gcconnect";

/// A connect string without its join token: what it joins, a server (`+gcconnect`), a lobby
/// (`+gcconnectG`) or a local server (`+gcconnectL`). Anything else stays as it is.
#[must_use]
pub fn connect_kind(connect: &str) -> &str {
    let Some(rest) = strip_gc_connect(connect) else {
        return connect;
    };
    if is_hex(rest) {
        return &connect[..GC_CONNECT.len()];
    }
    match rest.as_bytes().first() {
        Some(b'G' | b'g' | b'L' | b'l') if is_hex(&rest[1..]) => &connect[..=GC_CONNECT.len()],
        _ => connect,
    }
}

/// A connect string that passed the check of [`Connect::parse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Connect(String);

impl Connect {
    /// Takes a connect string only when it is one bare `+gcconnect` value: `+gcconnect` and
    /// 1 to 64 letters, digits, `:`, `_` or `-`. It becomes CS2's launch arguments, so
    /// spaces, escapes, quotes or more `+` commands must never get through (03 §12, 06 §10.4).
    #[must_use]
    pub fn parse(connect: &str) -> Option<Self> {
        let rest = connect.strip_prefix(GC_CONNECT)?;
        let valid = (1..=64).contains(&rest.len())
            && rest
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'-'));
        valid.then(|| Self(connect.to_owned()))
    }

    /// Whether it carries a server's join token: hex digits only after `+gcconnect`. Lobby
    /// and local connects carry none (03 §1).
    #[must_use]
    pub fn is_join_token(&self) -> bool {
        strip_gc_connect(&self.0).is_some_and(is_hex)
    }

    /// The string itself.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn strip_gc_connect(connect: &str) -> Option<&str> {
    let head = connect.get(..GC_CONNECT.len())?;
    head.eq_ignore_ascii_case(GC_CONNECT)
        .then(|| &connect[GC_CONNECT.len()..])
}

fn is_hex(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shape Steam sent for a pool player on 2026-11-08: one `"rp"` block, a key and
    /// its value on each line with two tabs between them. The values are made up.
    const STEAM_SHAPE: &str = "\"rp\"\n{\n\t\"status\"\t\t\"Casual Dust II [ 3 : 1 ]\"\n\t\"version\"\t\t\"14110\"\n\t\"game:xptrail\"\t\t\"4\"\n\t\"game:state\"\t\t\"game\"\n\t\"game:map\"\t\t\"de_dust2\"\n\t\"steam_display\"\t\t\"#display_GameKnownMapScore\"\n\t\"game:server\"\t\t\"kv\"\n\t\"game:score\"\t\t\"[ 3 : 1 ]\"\n\t\"connect\"\t\t\"+gcconnectG1A2B3C4D\"\n\t\"game:mode\"\t\t\"casual\"\n\t\"game_server_steam_id\"\t\t\"9001\"\n}\n";

    // spec: 06 §10.2, 06 §10.3
    #[test]
    fn reads_the_keys_the_app_uses() {
        let rp = RichPresence::parse(STEAM_SHAPE);
        assert_eq!(rp.status(), Some("Casual Dust II [ 3 : 1 ]"));
        assert_eq!(rp.game_state(), Some("game"));
        assert_eq!(rp.game_mode(), Some("casual"));
        assert_eq!(rp.game_map(), Some("de_dust2"));
        assert_eq!(rp.game_score(), Some("[ 3 : 1 ]"));
        assert_eq!(rp.connect(), Some("+gcconnectG1A2B3C4D"));
        assert_eq!(rp.game_server_steam_id(), Some("9001"));
        assert_eq!(rp.game_server(), Some("kv"));
        assert_eq!(rp.steam_display(), Some("#display_GameKnownMapScore"));
        assert_eq!(rp.addon(), None);
        assert_eq!(rp.xptrail(), Some("4"));
        assert_eq!(rp.qmmflags(), None);
    }

    // spec: 06 §10.2
    #[test]
    fn the_blocks_name_is_no_key_and_pairs_read_the_same_without_the_block() {
        let rp = RichPresence::parse(STEAM_SHAPE);
        assert_eq!(rp.get("rp"), None);
        let flat = RichPresence::parse(
            r##""status" "Casual Dust II [ 3 : 1 ]" "version" "14110" "game:xptrail" "4" "game:state" "game" "game:map" "de_dust2" "steam_display" "#display_GameKnownMapScore" "game:server" "kv" "game:score" "[ 3 : 1 ]" "connect" "+gcconnectG1A2B3C4D" "game:mode" "casual" "game_server_steam_id" "9001""##,
        );
        assert_eq!(rp, flat);
        assert!(
            rp.key()
                .starts_with("connect=+gcconnectG\ngame:map=de_dust2\n")
        );
    }

    // spec: 06 §10.2, 06 §10.4
    #[test]
    fn an_escaped_quote_stays_inside_its_value() {
        let rp = RichPresence::parse(
            r#""rp" { "status" "say \"hi\" \"connect\" \"+gcconnect0A1B2C3D\"" "game:mode" "casual" "game:map" "C:\maps\\" }"#,
        );
        assert_eq!(
            rp.status(),
            Some(r#"say "hi" "connect" "+gcconnect0A1B2C3D""#)
        );
        assert_eq!(rp.connect(), None);
        assert_eq!(rp.game_mode(), Some("casual"));
        assert_eq!(rp.game_map(), Some(r"C:\maps\"));
    }

    // spec: 06 §10.2
    #[test]
    fn a_string_that_never_closes_ends_the_text() {
        let rp = RichPresence::parse(r#""rp" { "game:mode" "casual" "game:map" "de_du"#);
        assert_eq!(rp.game_mode(), Some("casual"));
        assert_eq!(rp.game_map(), None);
    }

    // spec: 06 §10.2
    #[test]
    fn a_missing_string_is_empty_rich_presence() {
        assert_eq!(RichPresence::parse(""), RichPresence::default());
        assert_eq!(RichPresence::parse("").game_mode(), None);
    }

    // spec: 06 §10.2
    #[test]
    fn a_value_that_equals_a_key_name_stays_a_value() {
        let rp = RichPresence::parse(r#""status" "game:mode" "game:mode" "casual""#);
        assert_eq!(rp.status(), Some("game:mode"));
        assert_eq!(rp.game_mode(), Some("casual"));
    }

    // spec: 06 §10.2
    #[test]
    fn an_empty_value_counts_as_absent_and_the_next_one_counts() {
        let rp = RichPresence::parse(r#""game:map" "" "game:map" "de_dust2""#);
        assert_eq!(rp.game_map(), Some("de_dust2"));
    }

    // spec: 06 §10.8, 04 §3.4
    #[test]
    fn the_key_changes_with_any_value_and_ignores_the_order_steam_lists_them_in() {
        let key = |kv: &str| RichPresence::parse(kv).key();
        assert_eq!(key(r#""a" "1" "b" "2""#), key(r#""b" "2" "a" "1""#));
        assert_ne!(key(r#""a" "1" "b" "2""#), key(r#""a" "1" "b" "3""#));
        assert_eq!(key(""), "");
    }

    // spec: 06 §10.8, 04 §3.4
    #[test]
    fn a_new_join_token_alone_is_no_change_and_a_connect_showing_up_or_going_away_is() {
        let key = |kv: &str| RichPresence::parse(kv).key();
        let before = r#""connect" "+gcconnect62805B3F4B1347F135DF8FBE" "game:map" "de_dust2""#;
        let after = r#""connect" "+gcconnect0FB32A434B1347F1A291CB89" "game:map" "de_dust2""#;
        assert_eq!(key(after), key(before));
        assert_ne!(key(r#""game:map" "de_dust2""#), key(before));
        assert_ne!(
            key(r#""connect" "+gcconnectG4B1347F1" "game:map" "de_dust2""#),
            key(before)
        );
    }

    // spec: 06 §10.4
    #[test]
    fn connect_kind_keeps_what_a_connect_joins_and_drops_its_token() {
        assert_eq!(
            connect_kind("+gcconnect62805B3F4B1347F135DF8FBE"),
            "+gcconnect"
        );
        assert_eq!(connect_kind("+gcconnectG4B1347F1"), "+gcconnectG");
        assert_eq!(
            connect_kind("+gcconnectL0A0B0C0D0E0F0A0B0C0D0E0F"),
            "+gcconnectL"
        );
        assert_eq!(connect_kind("+gcconnect:other"), "+gcconnect:other");
        assert_eq!(connect_kind(""), "");
    }

    // spec: 03 §1, 06 §10.4
    #[test]
    fn a_join_token_is_hex_digits_only_and_lobby_and_local_connects_carry_none() {
        let token = |connect: &str| Connect::parse(connect).is_some_and(|c| c.is_join_token());
        assert!(token("+gcconnect62805B3F4B1347F135DF8FBE"));
        assert!(token("+gcconnect62805b3f4b1347f135df8fbe"));
        assert!(!token("+gcconnectG4B1347F1"));
        assert!(!token("+gcconnectL0A0B0C0D0E0F0A0B0C0D0E0F"));
        assert!(!token("+gcconnect"));
    }

    // spec: 03 §12, 06 §10.4
    #[test]
    fn accepts_a_bare_gcconnect_value() {
        assert!(Connect::parse("+gcconnect0A1B2C3D4E5F60718293A4B5").is_some());
        assert!(Connect::parse("+gcconnectG1A2B3C4D").is_some());
        assert!(Connect::parse(&format!("+gcconnect{}", "A".repeat(64))).is_some());
    }

    // spec: 03 §12, 06 §10.4
    #[test]
    fn rejects_anything_that_could_ride_into_the_launch_arguments() {
        for connect in [
            "+gcconnectG1A2B3C4D +exec autoexec",
            "+gcconnectG1A2B3C4D%20+exec",
            "+gcconnectG1A2B3C4D+exec",
            "+exec autoexec.cfg",
            "+gcconnect\"G1A2B3C4D",
            "+gcconnect'G1A2B3C4D'",
            "G1A2B3C4D",
            "gcconnectG1A2B3C4D",
            "+gcconnect",
            "",
            "+GCCONNECTG1A2B3C4D",
            &format!("+gcconnect{}", "A".repeat(65)),
        ] {
            assert_eq!(Connect::parse(connect), None, "{connect:?}");
        }
    }
}
