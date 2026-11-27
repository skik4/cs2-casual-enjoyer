use super::*;
use crate::gsi_state::{MapBlock, Score};

fn names() -> MapNames {
    MapNames::read(
        r#""lang" { "Tokens" { "SFUI_Map_de_dust2" "Dust II" "SFUI_Map_de_mirage" "Mirage" } }"#,
    )
}

fn casual(map: &str, phase: &str, score: Option<(u32, u32)>) -> UserState {
    UserState {
        map: Some(MapBlock {
            name: map.to_owned(),
            mode: Some("casual".to_owned()),
            phase: Some(phase.to_owned()),
            score: score.map(|(ct, t)| Score { ct, t }),
            round: None,
        }),
        activity: Some("playing".to_owned()),
        map_loaded_at: None,
    }
}

fn menu() -> UserState {
    UserState {
        map: None,
        activity: Some("menu".to_owned()),
        map_loaded_at: None,
    }
}

fn pinned(pins: &[&str]) -> Keeper {
    let mut keeper = Keeper::default();
    for pin in pins {
        keeper.toggle(pin);
    }
    keeper
}

// spec: 04 §12.1, 04 §12.2
#[test]
fn pins_keep_their_order_and_name_the_pinned_row() {
    let mut keeper = pinned(&["de_dust2", "de_mirage"]);
    assert_eq!(keeper.pins(), ["de_dust2", "de_mirage"]);
    assert_eq!(keeper.label(&names()), "Dust II / Mirage");
    keeper.toggle("de_dust2");
    assert_eq!(keeper.label(&names()), "Mirage");
}

// spec: 04 §12.3
#[test]
fn joins_once_the_match_on_a_pin_ends_or_lands_on_a_map_not_pinned() {
    let mut keeper = pinned(&["de_dust2"]);
    assert!(!keeper.on_gsi(Some(&casual("de_dust2", "live", None)), false));
    assert!(keeper.on_gsi(Some(&casual("de_dust2", "gameover", None)), false));
    assert!(
        !keeper.on_gsi(Some(&casual("de_dust2", "gameover", None)), false),
        "seen"
    );
    assert!(keeper.on_gsi(Some(&casual("de_mirage", "warmup", None)), false));
}

// spec: 04 §12.3
#[test]
fn stays_quiet_in_the_menu_in_another_mode_and_while_the_pinned_join_runs() {
    let mut keeper = pinned(&["de_dust2"]);
    assert!(!keeper.on_gsi(Some(&menu()), false));
    let mut other = casual("de_mirage", "live", None);
    other.map.as_mut().unwrap().mode = Some("competitive".to_owned());
    assert!(!keeper.on_gsi(Some(&other), false));
    assert!(!keeper.on_gsi(None, false));
    assert!(!keeper.on_gsi(Some(&casual("de_mirage", "live", None)), true));
    assert!(!Keeper::default().on_gsi(Some(&casual("de_mirage", "live", None)), false));
}

// spec: 04 §12.3
#[test]
fn a_pin_set_on_another_casual_map_starts_the_join_at_once() {
    let mut keeper = pinned(&["de_dust2"]);
    assert!(keeper.on_gsi(Some(&casual("de_mirage", "live", None)), false));
    assert!(!keeper.on_gsi(Some(&casual("de_mirage", "live", None)), false));
    keeper.toggle("de_inferno");
    assert!(keeper.on_gsi(Some(&casual("de_mirage", "live", None)), false));
}

// spec: 04 §12.4
#[test]
fn the_pins_go_on_a_friend_join_a_map_join_not_pinned_and_unpinning_the_last_ends_the_join() {
    let mut keeper = pinned(&["de_dust2"]);
    assert_eq!(keeper.user_joined(Some("de_dust2")), PinsChanged::Nothing);
    assert_eq!(keeper.pins().len(), 1);
    assert_eq!(
        keeper.user_joined(Some("de_mirage")),
        PinsChanged::CancelPinnedJoin
    );
    assert_eq!(keeper.pins().len(), 0);
    let mut keeper = pinned(&["de_dust2"]);
    assert_eq!(keeper.user_joined(None), PinsChanged::CancelPinnedJoin);
    let mut keeper = pinned(&["de_dust2"]);
    assert_eq!(keeper.toggle("de_dust2"), PinsChanged::CancelPinnedJoin);
}

// spec: 04 §12.5
#[test]
fn pins_need_polling_in_the_menu_and_from_match_point_on_only_with_cs2s_state() {
    let keeper = pinned(&["de_dust2"]);
    assert!(!keeper.keeps_polling(None), "CS2 closed or silent");
    assert!(keeper.keeps_polling(Some(&menu())));
    assert!(!keeper.keeps_polling(Some(&casual("de_mirage", "live", Some((3, 2))))));
    assert!(keeper.keeps_polling(Some(&casual("de_mirage", "live", Some((7, 2))))));
    assert!(keeper.keeps_polling(Some(&casual("de_mirage", "gameover", Some((8, 2))))));
    assert!(
        keeper.keeps_polling(Some(&casual("de_mirage", "live", None))),
        "no score: as before"
    );
    let mut other = casual("de_mirage", "live", None);
    other.map.as_mut().unwrap().mode = Some("competitive".to_owned());
    assert!(!keeper.keeps_polling(Some(&other)));
    assert!(!Keeper::default().keeps_polling(Some(&menu())));
}
