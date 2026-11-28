//! Where a player is, as `GetPlayerLinkDetails` tells it, read into the facts the join
//! loop, the map finder and the friends list act on (06 §10).

use std::collections::BTreeMap;

use serde_json::Value;

use super::avatar::Avatar;
use super::rich_presence::{Connect, RichPresence};
use crate::steam_id::SteamId64;

/// Rounds a side needs to win a casual match: the journal saw matches end at 8:2 and
/// after round 15, and the server then loads its next map (04 §3.3, decided 2026-11-03).
pub const CASUAL_ROUNDS_TO_WIN: u32 = 8;

/// The account type of an anonymous game server, as Valve's run; community servers that
/// log on with a token are type 3 (04 §3.2).
const ANON_GAME_SERVER_ACCOUNT_TYPE: u64 = 4;

/// Modes a join may pull the user out of. Any other running match is left alone, unless it
/// is offline training (03 §4.5).
const INTERRUPTIBLE_MODES: [&str; 2] = ["casual", "deathmatch"];

/// A game server's Steam id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GameServerId(u64);

impl GameServerId {
    /// Reads a decimal id.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        text.parse().ok().map(Self)
    }

    /// Whether the server logs on anonymously, as Valve's do: account type 4 in bits 52
    /// to 55 (04 §3.2).
    #[must_use]
    pub const fn is_anonymous(self) -> bool {
        (self.0 >> 52) & 0xF == ANON_GAME_SERVER_ACCOUNT_TYPE
    }

    /// The id as a number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for GameServerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Both sides of a score such as `[ 3 : 1 ]`, wherever it stands in the text (04 §3.3).
/// The text is a friend's Steam's, so any letters may stand around it; the search starts
/// only at a character's first byte.
#[must_use]
pub fn score_sides(score: &str) -> Option<(u32, u32)> {
    let bytes = score.as_bytes();
    score.char_indices().find_map(|(start, _)| {
        let (first, rest) = digits(&score[start..])?;
        if start > 0 && bytes[start - 1].is_ascii_digit() {
            return None;
        }
        let rest = rest.trim_start().strip_prefix(':')?.trim_start();
        let (second, _) = digits(rest)?;
        Some((first, second))
    })
}

/// The number at the start of `text`, and what follows it.
fn digits(text: &str) -> Option<(u32, &str)> {
    let end = text
        .bytes()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(text.len());
    Some((text[..end].parse().ok()?, &text[end..]))
}

/// Rounds played: both sides together (04 §3.3).
#[must_use]
pub fn rounds_played(score: &str) -> Option<u32> {
    score_sides(score).map(|(a, b)| a + b)
}

/// Whether a side has the rounds a casual match needs (04 §3.3).
#[must_use]
pub fn is_match_over(score: &str) -> bool {
    score_sides(score).is_some_and(|(a, b)| a.max(b) >= CASUAL_ROUNDS_TO_WIN)
}

/// One account of an answer, as Steam gave it (06 §10.1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    /// `public_data.persona_name`, empty when missing.
    pub persona_name: String,
    /// `public_data.sha_digest_avatar`: the picture, none when Steam gave no readable digest.
    pub avatar: Option<Avatar>,
    /// `private_data.game_id`.
    pub game_id: Option<String>,
    /// `private_data.rich_presence_kv`.
    pub rich_presence: RichPresence,
    /// `private_data.game_server_steam_id`: the server, when rich presence leaves it out,
    /// as it seldom carries it (02 UL-3).
    pub server_id: Option<String>,
}

impl Account {
    /// Reads an account object of the answer.
    #[must_use]
    pub fn from_json(account: &Value) -> Self {
        let public = &account["public_data"];
        let private = &account["private_data"];
        let text = |value: &Value| value.as_str().map(str::to_owned);
        Self {
            persona_name: text(&public["persona_name"]).unwrap_or_default(),
            avatar: public["sha_digest_avatar"].as_str().and_then(Avatar::parse),
            game_id: text(&private["game_id"]),
            rich_presence: RichPresence::parse(
                private["rich_presence_kv"].as_str().unwrap_or_default(),
            ),
            server_id: text(&private["game_server_steam_id"]).filter(|id| !id.is_empty()),
        }
    }
}

/// An offline game: training or a workshop map against bots (03 §4.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineGame {
    /// The map.
    pub map: Option<String>,
    /// The mode picked for it.
    pub mode: Option<String>,
}

/// What the app knows of a player from one answer (06 §10.4, §10.7). An account Steam has no
/// record of reads as not in CS2.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is one fact of 06 §10.7, read on its own"
)]
pub struct Presence {
    /// The persona name, empty when unknown.
    pub persona_name: String,
    /// The picture, when Steam gave one.
    pub avatar: Option<Avatar>,
    /// In CS2: the game id is 730.
    pub in_cs2: bool,
    /// In a running casual match: something there to join.
    pub in_supported_mode: bool,
    /// In a running match a join must never pull the user out of.
    pub in_protected_match: bool,
    /// The offline game being played, if any.
    pub offline_game: Option<OfflineGame>,
    /// The checked connect, only in a supported mode.
    pub connect: Option<Connect>,
    /// A connect that failed the check, for a warning once per value.
    pub rejected_connect: Option<String>,
    /// The server: from rich presence, else from the account.
    pub server_id: Option<GameServerId>,
    /// `game:mode`, `game:map` and `game:score`, while in CS2.
    pub mode: Option<String>,
    /// See `mode`.
    pub map: Option<String>,
    /// See `mode`.
    pub score: Option<String>,
    /// On one of Valve's official casual servers (04 §3.2).
    pub official: bool,
    /// Showing a sign of Prime (04 §8.1).
    pub prime_sign: bool,
    /// The server and the whole rich presence, the join token aside (06 §10.8).
    pub status_key: String,
}

impl Presence {
    /// The facts of `account`.
    #[must_use]
    pub fn of(account: &Account) -> Self {
        let rp = &account.rich_presence;
        let in_cs2 = account.game_id.as_deref() == Some("730");
        let running = rp.game_state().is_some_and(|state| state != "lobby");
        let offline = rp.game_server() == Some("offline");
        let in_supported_mode = in_cs2 && running && rp.game_mode() == Some("casual");
        let in_protected_match = in_cs2
            && running
            && !offline
            && !rp
                .game_mode()
                .is_some_and(|mode| INTERRUPTIBLE_MODES.contains(&mode));
        let raw_connect = rp.connect().filter(|_| in_supported_mode);
        let connect = raw_connect.and_then(Connect::parse);
        let server_text = rp.game_server_steam_id().or(account.server_id.as_deref());
        let server_id = server_text.and_then(GameServerId::parse);
        let official = in_supported_mode
            && rp.game_server() == Some("kv")
            && rp
                .steam_display()
                .is_some_and(|display| display.starts_with("#display_GameKnownMap"))
            && rp.addon().is_none()
            && server_id.is_some_and(GameServerId::is_anonymous);
        let in_game = |value: Option<&str>| value.filter(|_| in_cs2).map(str::to_owned);
        Self {
            persona_name: account.persona_name.clone(),
            avatar: account.avatar,
            in_cs2,
            in_supported_mode,
            in_protected_match,
            offline_game: (in_cs2 && offline).then(|| OfflineGame {
                map: rp.game_map().map(str::to_owned),
                mode: rp.game_mode().map(str::to_owned),
            }),
            rejected_connect: raw_connect.filter(|_| connect.is_none()).map(str::to_owned),
            connect,
            server_id,
            mode: in_game(rp.game_mode()),
            map: in_game(rp.game_map()),
            score: in_game(rp.game_score()),
            official,
            prime_sign: in_cs2 && has_prime_sign(rp),
            status_key: format!("{}\n{}", server_text.unwrap_or_default(), rp.key()),
        }
    }
}

/// A sign of Prime: an XP trail of 1 or more, or a Premier match, which is competitive with
/// `game:qmmflags` 1. No sign proves nothing (04 §8.1).
fn has_prime_sign(rp: &RichPresence) -> bool {
    rp.xptrail()
        .and_then(|trail| trail.trim().parse::<f64>().ok())
        .is_some_and(|trail| trail >= 1.0)
        || (rp.game_mode() == Some("competitive") && rp.qmmflags() == Some("1"))
}

/// What one `GetPlayerLinkDetails` answer says of each id asked: an account, or `None` for
/// no account, which reads as not in CS2 (06 §5.1).
///
/// An answer with no `accounts` at all is no answer: Steam gives one to 101 to 200 ids
/// (06 §4), so it proves nothing. 0.9.7 read it as "no account" for every id (06 §12).
#[must_use]
pub fn read_answer(
    body: &Value,
    asked: &[SteamId64],
) -> Option<BTreeMap<SteamId64, Option<Account>>> {
    let accounts = body["response"]["accounts"].as_array()?;
    let mut answer: BTreeMap<SteamId64, Option<Account>> =
        asked.iter().map(|&id| (id, None)).collect();
    for account in accounts {
        let Some(id) = account["public_data"]["steamid"]
            .as_str()
            .and_then(SteamId64::parse)
        else {
            continue;
        };
        if let Some(slot) = answer.get_mut(&id) {
            *slot = Some(Account::from_json(account));
        }
    }
    Some(answer)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const CONNECT: &str = "+gcconnect0A1B2C3D4E5F60718293A4B5";
    const OFFICIAL_SERVER: &str = "90071992547409921";

    fn official_casual() -> String {
        format!(
            r##""status" "Casual Dust II [ 3 : 1 ]" "game:state" "game" "steam_display" "#display_GameKnownMapScore" "game:mode" "casual" "game:map" "de_dust2" "game:score" "[ 3 : 1 ]" "game:server" "kv" "connect" "{CONNECT}" "game_server_steam_id" "{OFFICIAL_SERVER}""##
        )
    }

    const COMMUNITY_CASUAL: &str = r##""status" "Community Casual Dust II" "game:state" "game" "steam_display" "#display_GameKnownMap" "game:mode" "casual" "game:map" "de_dust2" "game:server" "community" "game:act" "community" "Addon" "3329709053" "game_server_steam_id" "85568392920039425""##;
    const RELAYED_COMMUNITY: &str = r##""status" "Casual de_mirage | RETAKE #271" "game:state" "game" "steam_display" "#display_GameWkshpMapScore" "game:mode" "casual" "game:map" "de_mirage | RETAKE #271" "game:server" "kv""##;

    fn in_cs2(kv: &str) -> Presence {
        Presence::of(&Account {
            game_id: Some("730".to_owned()),
            rich_presence: RichPresence::parse(kv),
            ..Account::default()
        })
    }

    // spec: 04 §3.2, 06 §10.5
    #[test]
    fn official_casual_servers_are_told_from_community_ones() {
        let official = official_casual();
        let with_addon = format!(r#"{official} "Addon" "3329709053""#);
        let token_listed = official.replace(OFFICIAL_SERVER, "85568392931758174");
        for (name, kv, expected) in [
            ("an official casual match", official.as_str(), true),
            ("a community server", COMMUNITY_CASUAL, false),
            (
                "a community server on Valve's relays",
                RELAYED_COMMUNITY,
                false,
            ),
            ("a workshop add-on on a known map", &with_addon, false),
            (
                "a community server listed with a login token",
                &token_listed,
                false,
            ),
            (
                "the main menu",
                r#""game:state" "lobby" "game:mode" "casual""#,
                false,
            ),
        ] {
            assert_eq!(in_cs2(kv).official, expected, "{name}");
        }
    }

    // spec: 04 §3.2
    #[test]
    fn the_account_type_comes_from_the_server_id() {
        assert!(
            GameServerId::parse("90295736594079769")
                .unwrap()
                .is_anonymous()
        );
        assert!(
            !GameServerId::parse("85568392931758174")
                .unwrap()
                .is_anonymous()
        );
        assert_eq!(GameServerId::parse("not a number"), None);
    }

    // spec: 02 UL-3, 06 §10.4
    #[test]
    fn the_server_id_can_come_from_outside_rich_presence() {
        let without = official_casual().replace(
            &format!(r#" "game_server_steam_id" "{OFFICIAL_SERVER}""#),
            "",
        );
        let presence = Presence::of(&Account {
            game_id: Some("730".to_owned()),
            rich_presence: RichPresence::parse(&without),
            server_id: Some(OFFICIAL_SERVER.to_owned()),
            ..Account::default()
        });
        assert_eq!(presence.server_id, GameServerId::parse(OFFICIAL_SERVER));
        assert!(presence.official);
    }

    // spec: 06 §10.8
    #[test]
    fn the_status_key_covers_the_whole_rich_presence_and_the_server() {
        let base = in_cs2(&official_casual()).status_key;
        assert_eq!(in_cs2(&official_casual()).status_key, base);
        assert_ne!(
            in_cs2(&official_casual().replace("[ 3 : 1 ]", "[ 4 : 1 ]")).status_key,
            base
        );
        let without = official_casual().replace(
            &format!(r#" "game_server_steam_id" "{OFFICIAL_SERVER}""#),
            "",
        );
        let on = |server: &str| {
            Presence::of(&Account {
                game_id: Some("730".to_owned()),
                rich_presence: RichPresence::parse(&without),
                server_id: Some(server.to_owned()),
                ..Account::default()
            })
            .status_key
        };
        assert_ne!(on("90071992547409921"), on("90071992547409922"));
    }

    // spec: 04 §3.3
    #[test]
    fn rounds_played_add_both_sides_of_the_score() {
        assert_eq!(rounds_played("[ 3 : 1 ]"), Some(4));
        assert_eq!(rounds_played("[ 12 : 10 ]"), Some(22));
        assert_eq!(rounds_played(""), None);
        assert_eq!(rounds_played("no score"), None);
    }

    // spec: 04 §3.3
    #[test]
    fn a_score_is_found_among_any_letters_and_none_breaks_the_reading() {
        assert_eq!(score_sides("é [ 3 : 1 ]"), Some((3, 1)));
        assert_eq!(score_sides("Обычный Dust II [ 12 : 10 ]"), Some((12, 10)));
        assert_eq!(score_sides("[ 3 : 1 ] счёт"), Some((3, 1)));
        assert_eq!(score_sides("[ ٣ : ١ ]"), None);
        assert_eq!(score_sides("[ 3 : é ]"), None);
        assert_eq!(score_sides("счёт"), None);
        assert!(!is_match_over("Матч [ 7 : 7 ]"));
    }

    // spec: 04 §3.3, 03 §7
    #[test]
    fn a_match_is_over_once_a_side_has_8_rounds() {
        assert!(is_match_over("[ 8 : 2 ]"));
        assert!(is_match_over("[ 7 : 8 ]"));
        assert!(!is_match_over("[ 7 : 7 ]"));
        assert!(!is_match_over(""));
    }

    // spec: 04 §8.1, 06 §10.6
    #[test]
    fn an_xp_trail_or_premier_is_a_sign_of_prime_and_nothing_else_is() {
        assert!(in_cs2(r#""game:mode" "casual" "game:xptrail" "1""#).prime_sign);
        assert!(in_cs2(r#""game:mode" "casual" "game:xptrail" "8""#).prime_sign);
        assert!(
            in_cs2(r#""game:mode" "competitive" "game:qmmflags" "1" "game:xptrail" "0""#)
                .prime_sign
        );
        for kv in [
            r#""game:mode" "casual" "game:xptrail" "0""#,
            r#""game:mode" "casual""#,
            r#""game:mode" "competitive" "game:state" "game""#,
            r#""game:mode" "casual" "game:qmmflags" "1""#,
            r#""game:xptrail" "lots""#,
        ] {
            assert!(!in_cs2(kv).prime_sign, "{kv}");
        }
    }

    // spec: 03 §4.1, 06 §10.4
    #[test]
    fn only_a_running_casual_match_is_a_supported_mode() {
        assert!(in_cs2(r#""game:mode" "casual" "game:state" "game""#).in_supported_mode);
        for kv in [
            r#""game:mode" "casual" "game:state" "lobby""#,
            r#""game:mode" "casual""#,
            r#""game:mode" "deathmatch" "game:state" "game""#,
            r#""game:mode" "competitive" "game:state" "game""#,
        ] {
            assert!(!in_cs2(kv).in_supported_mode, "{kv}");
        }
    }

    // spec: 03 §4.1, 06 §10.4
    #[test]
    fn a_join_needs_a_supported_mode_and_a_checked_connect() {
        let joinable =
            in_cs2(r#""game:mode" "casual" "game:state" "game" "connect" "+gcconnectG1A2B3C4D""#);
        assert!(joinable.connect.is_some());
        assert!(
            in_cs2(r#""game:mode" "casual" "game:state" "game""#)
                .connect
                .is_none()
        );
        let menu =
            in_cs2(r#""game:mode" "casual" "game:state" "lobby" "connect" "+gcconnectG1A2B3C4D""#);
        assert!(menu.connect.is_none());
    }

    // spec: 03 §12, 06 §10.4
    #[test]
    fn a_malformed_connect_is_dropped_and_kept_aside_for_one_warning() {
        let presence = in_cs2(
            r#""game:mode" "casual" "game:state" "game" "connect" "+gcconnectG1 +exec autoexec""#,
        );
        assert!(presence.in_supported_mode);
        assert_eq!(presence.connect, None);
        assert_eq!(
            presence.rejected_connect.as_deref(),
            Some("+gcconnectG1 +exec autoexec")
        );
    }

    // spec: 03 §4.5, 06 §10.4
    #[test]
    fn a_running_match_in_any_mode_but_casual_and_deathmatch_is_protected() {
        for (mode, state, expected) in [
            ("competitive", Some("lobby"), false),
            ("premier", Some("lobby"), false),
            ("competitive", None, false),
            ("competitive", Some("game"), true),
            ("premier", Some("game"), true),
            ("scrimcomp2v2", Some("game"), true),
            ("rush", Some("game"), true),
            ("custom", Some("game"), true),
            ("casual", Some("game"), false),
            ("deathmatch", Some("game"), false),
        ] {
            let kv = format!(r#""game:mode" "{mode}""#)
                + &state.map_or(String::new(), |state| format!(r#" "game:state" "{state}""#));
            assert_eq!(in_cs2(&kv).in_protected_match, expected, "{mode} {state:?}");
        }
        assert!(
            in_cs2(r#""game:state" "game""#).in_protected_match,
            "a mode not seen yet"
        );
    }

    // spec: 03 §4.5, 06 §10.4
    #[test]
    fn an_offline_game_is_training_which_a_join_may_interrupt() {
        for mode in ["competitive", "custom"] {
            let presence = in_cs2(&format!(
                r#""game:mode" "{mode}" "game:state" "game" "game:map" "de_mirage" "game:server" "offline""#
            ));
            assert!(!presence.in_protected_match, "{mode}");
            assert_eq!(
                presence.offline_game,
                Some(OfflineGame {
                    map: Some("de_mirage".to_owned()),
                    mode: Some(mode.to_owned()),
                })
            );
        }
    }

    // spec: 06 §10.4
    #[test]
    fn out_of_cs2_nothing_of_the_game_counts() {
        let presence = Presence::of(&Account {
            game_id: Some("570".to_owned()),
            rich_presence: RichPresence::parse(&official_casual()),
            ..Account::default()
        });
        assert!(!presence.in_cs2 && !presence.in_supported_mode && !presence.official);
        assert_eq!(
            (presence.mode, presence.map, presence.score),
            (None, None, None)
        );
        assert_eq!(
            Presence::of(&Account::default()),
            Presence {
                status_key: "\n".to_owned(),
                ..Presence::default()
            }
        );
    }

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    // spec: 06 §5.1
    #[test]
    fn every_id_of_an_answer_is_an_account_or_no_account() {
        let body = json!({ "response": { "accounts": [
            { "public_data": { "steamid": id(1).to_string(), "persona_name": "one" },
              "private_data": { "game_id": "730", "rich_presence_kv": official_casual() } },
            { "public_data": { "steamid": id(9).to_string() } },
        ] } });
        let answer = read_answer(&body, &[id(1), id(2)]).unwrap();
        assert_eq!(answer.len(), 2);
        assert_eq!(answer[&id(1)].as_ref().unwrap().persona_name, "one");
        assert_eq!(answer[&id(2)], None);
    }

    // spec: 06 §9, 06 §10.1
    #[test]
    fn the_name_and_the_picture_come_with_the_account() {
        use super::super::avatar::AvatarSize;
        let digest = "AQIDBAUGBwgJCgsMDQ4PEBESExQ=";
        let body = json!({ "response": { "accounts": [
            { "public_data": { "steamid": id(1).to_string(), "persona_name": "one",
                               "sha_digest_avatar": digest } },
            { "public_data": { "steamid": id(2).to_string(), "sha_digest_avatar": "broken" } },
        ] } });
        let answer = read_answer(&body, &[id(1), id(2)]).unwrap();
        let one = Presence::of(answer[&id(1)].as_ref().unwrap());
        assert_eq!(one.persona_name, "one");
        assert_eq!(
            one.avatar.unwrap().url(AvatarSize::Medium),
            "https://avatars.steamstatic.com/0102030405060708090a0b0c0d0e0f1011121314_medium.jpg"
        );
        assert_eq!(answer[&id(2)].as_ref().unwrap().avatar, None);
    }

    // spec: 06 §5.1, 06 §12
    #[test]
    fn an_answer_without_accounts_is_no_answer() {
        assert_eq!(read_answer(&json!({ "response": {} }), &[id(1)]), None);
        assert_eq!(read_answer(&json!({}), &[id(1)]), None);
        assert!(read_answer(&json!({ "response": { "accounts": [] } }), &[id(1)]).is_some());
    }
}
