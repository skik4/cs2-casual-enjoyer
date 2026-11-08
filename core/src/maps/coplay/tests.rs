use super::*;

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

fn entry(player: u64, game_id: u64, seconds: i32) -> Entry {
    Entry {
        player: id(player),
        game_id,
        played_at: UnixMs::from_secs(i64::from(seconds)),
    }
}

// spec: 08 B2
#[test]
fn a_change_is_a_player_new_to_the_file_or_stamped_anew_and_a_first_read_is_only_the_baseline() {
    let before = [entry(101, 730, T), entry(102, 730, T)];
    let after = [
        entry(101, 730, T),
        entry(102, 730, T + 75),
        entry(103, 730, T + 75),
    ];
    assert_eq!(changed(&after, None), vec![], "the baseline");
    assert_eq!(
        changed(&after, Some(&before)),
        vec![entry(102, 730, T + 75), entry(103, 730, T + 75)]
    );
    assert_eq!(changed(&before, Some(&before)), vec![]);
}

// spec: 08 B2, 08 B4
#[test]
fn seeds_are_cs2_players_but_the_user_and_friends_each_once_and_the_journal_counts_them() {
    let changes = [
        entry(101, 730, T),
        entry(1, 730, T),
        entry(103, 730, T),
        entry(104, 570, T),
        entry(105, 730, T),
        entry(101, 730, T + 1),
    ];
    assert_eq!(
        players(&changes, Some(id(1)), &[id(103)]),
        vec![id(101), id(105)]
    );
    let record = record(UnixMs::from_secs(i64::from(T)), &changes, 6, 2);
    assert_eq!(record.event, "coplay");
    assert_eq!(record.get("cs2"), Some(&serde_json::json!(5)));
    assert_eq!(record.get("new"), Some(&serde_json::json!(6)));
    assert_eq!(record.get("seeds"), Some(&serde_json::json!(2)));
}
