use super::*;
use crate::gsi_state::MapBlock;

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn player(index: u32, steam_id: u64, game: u64, seconds: i32) -> Vec<u8> {
    let mut bytes = vec![0x00];
    bytes.extend(index.to_string().as_bytes());
    bytes.push(0);
    bytes.push(0x07);
    bytes.extend(b"SteamID\0");
    bytes.extend(steam_id.to_le_bytes());
    bytes.push(0x07);
    bytes.extend(b"gameid\0");
    bytes.extend(game.to_le_bytes());
    bytes.push(0x02);
    bytes.extend(b"Playtime\0");
    bytes.extend(seconds.to_le_bytes());
    bytes.push(0x08);
    bytes
}

/// A file as Steam writes it, from synthetic players.
fn file(players: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = vec![0x00];
    bytes.extend(b"coplay\0");
    for player in players {
        bytes.extend(player);
    }
    bytes.extend([0x08, 0x08]);
    bytes
}

const T: i32 = 1_762_500_000;

// spec: 08 B1
#[test]
fn reads_each_players_id_game_and_time() {
    let one = 76_561_198_000_000_101;
    let two = 76_561_198_000_000_102;
    let entries = parse(&file(&[player(0, one, 730, T), player(1, two, 570, T + 5)])).unwrap();
    assert_eq!(
        entries,
        vec![
            Entry {
                player: id(101),
                game_id: 730,
                played_at: UnixMs::from_secs(i64::from(T))
            },
            Entry {
                player: id(102),
                game_id: 570,
                played_at: UnixMs::from_secs(i64::from(T) + 5)
            },
        ]
    );
}

// spec: 08 B1
#[test]
fn bytes_that_are_no_coplay_file_read_as_none_and_bad_entries_are_left_out() {
    assert_eq!(parse(b"not a file"), None);
    assert_eq!(parse(&[0x00, b'c', 0]), None, "cut short");
    let entries = parse(&file(&[player(0, 42, 730, T)])).unwrap();
    assert_eq!(entries, vec![], "an id that is no account id");
}

fn casual(map: &str) -> UserState {
    UserState {
        map: Some(MapBlock {
            name: map.to_owned(),
            mode: Some("casual".to_owned()),
            phase: Some("live".to_owned()),
            score: None,
            round: None,
        }),
        activity: Some("playing".to_owned()),
        map_loaded_at: None,
    }
}

// spec: 08 B2
#[test]
fn a_casual_match_ends_on_the_menu_another_map_or_silence_and_other_modes_are_no_matches() {
    let mut matches = Matches::default();
    let at = |s: i64| UnixMs::from_secs(i64::from(T) + s);
    matches.on_state(at(0), Some(&casual("de_dust2")));
    matches.on_state(at(10), Some(&casual("de_dust2")));
    matches.on_state(at(20), Some(&casual("de_mirage")));
    matches.on_state(at(30), None);
    let mut competitive = casual("de_nuke");
    competitive.map.as_mut().unwrap().mode = Some("competitive".to_owned());
    matches.on_state(at(40), Some(&competitive));
    matches.on_state(at(50), None);
    assert_eq!(matches.ends(), [at(20), at(30)]);
}

// spec: 08 B2, 08 B5
#[test]
fn entries_are_tied_to_a_match_end_within_the_tolerance_and_the_journal_says_how_far() {
    let mut matches = Matches::default();
    let end = UnixMs::from_secs(i64::from(T));
    matches.on_state(UnixMs(end.0 - 600_000), Some(&casual("de_dust2")));
    matches.on_state(end, None);
    let near = Entry {
        player: id(101),
        game_id: 730,
        played_at: UnixMs(end.0 + 2_000),
    };
    let far = Entry {
        player: id(102),
        game_id: 730,
        played_at: UnixMs(end.0 + 600_000),
    };
    let friend = Entry {
        player: id(103),
        game_id: 730,
        played_at: end,
    };
    let other_game = Entry {
        player: id(104),
        game_id: 570,
        played_at: end,
    };
    let entries = [near, far, friend, other_game];
    assert_eq!(
        tie(&entries, &matches, 5_000, Some(id(1)), &[id(103)]),
        vec![id(101)]
    );
    let record = record(end, &entries, &entries[..2], &matches);
    assert_eq!(record.event, "coplay");
    assert_eq!(record.get("cs2"), Some(&serde_json::json!(3)));
    assert_eq!(
        record.get("fromMatchEnd"),
        Some(&serde_json::json!([2, 600]))
    );
    assert_eq!(TIE_TOLERANCE_MS, None, "set from measurements, not guessed");
}
