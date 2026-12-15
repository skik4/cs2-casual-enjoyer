use super::*;

fn server(n: u64) -> GameServerId {
    GameServerId::parse(&n.to_string()).unwrap()
}

const A: u64 = 90_001;
const B: u64 = 90_002;
const C: u64 = 90_003;

fn id(n: u64) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
}

fn maps(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|code| (*code).to_owned()).collect()
}

fn on(n: u64, server: GameServerId, map: &str) -> Member {
    Member {
        id: id(n),
        casual: true,
        server: Some(server),
        map: Some(map.to_owned()),
        over: false,
        connect: false,
        official: true,
    }
}

fn running(lobby_maps: &[&str]) -> Lobby {
    let mut lobby = Lobby::new(maps(lobby_maps), true, false);
    lobby.start();
    lobby
}

/// A running search with "Pause in the menu" on (09 LB-8).
fn pausing(lobby_maps: &[&str]) -> Lobby {
    let mut lobby = Lobby::new(maps(lobby_maps), true, true);
    lobby.start();
    lobby
}

// spec: 09 LB-2
#[test]
fn the_lobby_server_has_the_most_members_and_the_user_counts_with_them() {
    let lobby = maps(&["de_dust2", "de_mirage"]);
    let members = [
        on(3, server(A), "de_dust2"),
        on(4, server(B), "de_mirage"),
        on(5, server(B), "de_mirage"),
        on(6, server(C), "de_inferno"),
    ];
    let found = lobby_server(&lobby, User::default(), &members).unwrap();
    assert_eq!(
        (found.server, found.members.clone()),
        (server(B), vec![id(4), id(5)])
    );
    assert!(!found.user && found.ties.is_empty());

    // The user on B makes it three: nowhere to go.
    let on_b = User {
        server: Some(server(B)),
        casual_map: Some("de_mirage"),
    };
    let found = lobby_server(&lobby, on_b, &members).unwrap();
    assert_eq!(found.server, server(B));
    assert!(found.user);

    // The user on A makes it two against two: B is the target, the user's own A is none.
    let user = User {
        server: Some(server(A)),
        casual_map: Some("de_dust2"),
    };
    let found = lobby_server(&lobby, user, &members).unwrap();
    assert_eq!(found.server, server(B), "the tie goes for the other server");
    assert!(!found.user && found.ties.is_empty());
}

// spec: 09 LB-2
#[test]
fn a_tie_goes_for_every_tied_server_and_the_first_slot_on_any_counts() {
    let lobby = maps(&["de_dust2"]);
    let mut kolya = on(4, server(B), "de_dust2");
    let misha = on(3, server(C), "de_dust2");
    // From the menu: both servers, the lowest member id named first.
    let found = lobby_server(&lobby, User::default(), &[kolya.clone(), misha.clone()]).unwrap();
    assert_eq!(found.server, server(C), "member 3 below 4");
    assert_eq!(
        found
            .targets()
            .map(|entry| entry.server)
            .collect::<Vec<_>>(),
        [server(C), server(B)]
    );
    assert!(!found.free_slot);
    // A slot on either one is a slot for the attempt.
    kolya.connect = true;
    let found = lobby_server(&lobby, User::default(), &[kolya, misha]).unwrap();
    assert!(found.free_slot);
}

// spec: 09 LB-2
#[test]
fn a_tie_with_the_users_own_server_targets_the_others_and_a_slot_there_counts_for_nothing() {
    let lobby = maps(&["de_dust2"]);
    let user = User {
        server: Some(server(A)),
        casual_map: Some("de_dust2"),
    };
    // One each on A (the user), B and C: B and C are the targets.
    let mut here = on(9, server(A), "de_dust2");
    here.connect = true;
    let members = [on(4, server(B), "de_dust2"), on(3, server(C), "de_dust2")];
    let found = lobby_server(&lobby, user, &members).unwrap();
    assert!(!found.user);
    assert_eq!(
        found
            .targets()
            .map(|entry| entry.server)
            .collect::<Vec<_>>(),
        [server(C), server(B)]
    );
    assert!(!found.free_slot);
    // A member beside the user on A makes A two: nowhere to go, whatever A shows.
    let found = lobby_server(&lobby, user, &[here.clone(), members[0].clone()]).unwrap();
    assert!(found.user && found.ties.is_empty());
    // A slot on the user's own server is no slot for the attempt; one on B names B first.
    let mut b_free = members[0].clone();
    b_free.connect = true;
    let lone = User {
        server: Some(server(A)),
        casual_map: Some("de_dust2"),
    };
    let found = lobby_server(&lobby, lone, &[b_free, members[1].clone()]).unwrap();
    assert_eq!(
        found.server,
        server(B),
        "the one with a slot is named first"
    );
    assert!(found.free_slot);
}

// spec: 09 LB-2
#[test]
fn the_user_counts_as_any_member_and_none_is_found_off_the_lobby_maps() {
    let lobby = maps(&["de_dust2"]);
    let user = User {
        server: Some(server(A)),
        casual_map: Some("de_dust2"),
    };
    // One against one: the user goes for the member's server, as the member, running the
    // app too, goes for the user's (the swap of 09 LB-2, checked in sim.rs).
    let members = [on(3, server(B), "de_dust2")];
    let found = lobby_server(&lobby, user, &members).unwrap();
    assert_eq!(found.server, server(B));
    assert!(!found.user);
    let theirs = lobby_server(
        &lobby,
        User {
            server: Some(server(B)),
            casual_map: Some("de_dust2"),
        },
        &[Member {
            id: id(1),
            ..on(1, server(A), "de_dust2")
        }],
    )
    .unwrap();
    assert_eq!(
        theirs.server,
        server(A),
        "the same rule from the member's side"
    );
    assert_eq!(
        lobby_server(&lobby, user, &[]).unwrap().server,
        server(A),
        "alone"
    );

    let mut over = on(3, server(B), "de_dust2");
    over.over = true;
    let mut not_casual = on(4, server(C), "de_dust2");
    not_casual.casual = false;
    let elsewhere = on(5, server(C), "de_nuke");
    let away = User {
        server: Some(server(A)),
        casual_map: None,
    };
    assert_eq!(
        lobby_server(&lobby, away, &[over, not_casual, elsewhere]),
        None
    );
}

// spec: 09 LB-4, 09 LB-11
#[test]
fn with_no_lobby_server_any_lobby_map_is_searched_until_the_user_plays_one() {
    let mut lobby = running(&["de_dust2"]);
    let active = maps(&["de_dust2"]);
    assert_eq!(
        lobby.wants(None, User::default(), &active, false),
        [Want::Maps]
    );
    let elsewhere = User {
        server: Some(server(A)),
        casual_map: Some("de_nuke"),
    };
    assert_eq!(
        lobby.wants(None, elsewhere, &active, false),
        [Want::Maps],
        "a casual match on another map"
    );
    let playing = User {
        server: Some(server(A)),
        casual_map: Some("de_dust2"),
    };
    let own = lobby_server(&active, playing, &[]);
    assert!(own.as_ref().is_some_and(|server| server.user));
    assert_eq!(lobby.wants(own.as_ref(), playing, &active, false), []);
}

// spec: 09 LB-5, 09 LB-6
#[test]
fn a_full_lobby_server_is_waited_for_from_another_server_with_the_check_box_on() {
    let active = maps(&["de_dust2", "de_mirage"]);
    let full = lobby_server(&active, User::default(), &[on(3, server(B), "de_dust2")]);
    let mut lobby = running(&["de_dust2", "de_mirage"]);
    let menu = User::default();
    assert_eq!(
        lobby.wants(full.as_ref(), menu, &active, false),
        [Want::Server, Want::Maps]
    );
    let on_mirage = User {
        server: Some(server(A)),
        casual_map: Some("de_mirage"),
    };
    assert_eq!(
        lobby.wants(full.as_ref(), on_mirage, &active, false),
        [Want::Server],
        "already playing a lobby map meanwhile"
    );
    lobby.set_wait_elsewhere(false);
    assert_eq!(
        lobby.wants(full.as_ref(), menu, &active, false),
        [Want::Server]
    );

    let mut free = on(3, server(B), "de_dust2");
    free.connect = true;
    let open = lobby_server(&active, User::default(), &[free]);
    lobby.set_wait_elsewhere(true);
    assert_eq!(
        lobby.wants(open.as_ref(), menu, &active, false),
        [Want::Server],
        "a free slot: straight there"
    );
}

// spec: 09 LB-7
#[test]
fn at_gameover_the_search_starts_again_and_a_lobby_map_loaded_by_itself_stops_it() {
    let active = maps(&["de_dust2", "de_mirage"]);
    let mut lobby = running(&["de_dust2", "de_mirage"]);
    // gameover: the user's map is no casual match not over, and the member's is over.
    let mut member = on(3, server(A), "de_dust2");
    member.over = true;
    let at_gameover = User {
        server: Some(server(A)),
        casual_map: None,
    };
    let found = lobby_server(&active, at_gameover, std::slice::from_ref(&member));
    assert_eq!(found, None);
    assert_eq!(lobby.wants(None, at_gameover, &active, false), [Want::Maps]);
    // The server loads Mirage by itself: the user plays a lobby map again.
    let next = User {
        server: Some(server(A)),
        casual_map: Some("de_mirage"),
    };
    let member = on(3, server(A), "de_mirage");
    let found = lobby_server(&active, next, &[member]);
    assert_eq!(lobby.wants(found.as_ref(), next, &active, false), []);
}

// spec: 09 LB-8
#[test]
fn by_default_leaving_a_match_for_the_menu_leaves_the_search_going() {
    let active = maps(&["de_dust2"]);
    let mut lobby = running(&["de_dust2"]);
    lobby.on_cs2(Some(true), true, false);
    lobby.on_cs2(Some(false), false, false);
    assert!(!lobby.quiet());
    assert_eq!(
        lobby.wants(None, User::default(), &active, false),
        [Want::Maps]
    );
}

// spec: 09 LB-8
#[test]
fn turning_pause_in_the_menu_off_wakes_a_quiet_search() {
    let mut lobby = pausing(&["de_dust2"]);
    lobby.on_cs2(Some(true), true, false);
    lobby.on_cs2(Some(false), false, false);
    assert!(lobby.quiet());
    assert!(!lobby.set_pause_in_menu(true), "no change");
    assert!(lobby.set_pause_in_menu(false));
    assert!(!lobby.quiet());
}

// spec: 09 LB-8
#[test]
fn with_pause_in_the_menu_leaving_a_match_makes_the_search_quiet_until_a_casual_match() {
    let active = maps(&["de_dust2"]);
    let mut lobby = pausing(&["de_dust2"]);
    lobby.on_cs2(Some(true), true, false);
    lobby.on_cs2(Some(false), false, false);
    assert!(lobby.quiet());
    assert_eq!(lobby.wants(None, User::default(), &active, false), []);
    lobby.on_cs2(Some(true), true, false);
    assert!(!lobby.quiet(), "a casual match wakes it");

    // A search that runs when the user leaves goes on; the menu from the start is no leave.
    lobby.on_cs2(Some(false), false, true);
    assert!(!lobby.quiet());
    let mut fresh = pausing(&["de_dust2"]);
    fresh.on_cs2(None, false, false);
    fresh.on_cs2(Some(false), false, false);
    assert!(!fresh.quiet());
    // Start search wakes a quiet search too.
    lobby.on_cs2(Some(true), false, false);
    lobby.on_cs2(Some(false), false, false);
    assert!(lobby.quiet());
    lobby.start();
    assert!(!lobby.quiet());
}

// spec: 09 LB-13
#[test]
fn nothing_to_join_keeps_waiting_and_other_ends_stop_the_search() {
    let active = maps(&["de_dust2"]);
    let mut lobby = running(&["de_dust2"]);
    assert_eq!(
        lobby.attempt_ended(Want::Maps, EndReason::Missing, None),
        AfterEnd::GoesOn
    );
    assert!(lobby.running());
    assert_eq!(
        lobby.wants(None, User::default(), &active, false),
        [],
        "no new attempt while nothing shows"
    );
    assert_eq!(
        lobby.wants(None, User::default(), &active, true),
        [Want::Maps],
        "a joinable server with a free slot shows"
    );
    for reason in [EndReason::Joined, EndReason::OtherJoined, EndReason::Lobby] {
        assert_eq!(
            lobby.attempt_ended(Want::Server, reason, None),
            AfterEnd::GoesOn
        );
    }
    for reason in [
        EndReason::ProtectedMatch,
        EndReason::Cs2Closed,
        EndReason::LeftCs2,
        EndReason::NoAnswer,
        EndReason::CredentialRejected,
        EndReason::Reset,
        EndReason::Error,
        EndReason::Cancelled,
    ] {
        lobby.start();
        assert_eq!(
            lobby.attempt_ended(Want::Maps, reason, None),
            AfterEnd::Stops(reason)
        );
        assert!(!lobby.running());
        assert_eq!(lobby.maps(), ["de_dust2"], "the settings stay");
    }
}

// spec: 09 LB-1, 09 LB-14
#[test]
fn maps_and_members_go_in_and_out_and_maps_off_the_rotation_are_not_searched() {
    let mut lobby = Lobby::new(maps(&["de_mirage", "de_dust2", "de_thera"]), true, false);
    let casual = maps(&["de_dust2", "de_mirage"]);
    assert_eq!(
        lobby.active_maps(Some(&casual)),
        ["de_dust2", "de_mirage"],
        "casual's order; de_thera left the rotation"
    );
    assert_eq!(lobby.active_maps(None).len(), 3, "no list from CS2");
    assert!(lobby.toggle_map("de_thera"));
    assert!(lobby.toggle_map("de_nuke"));
    assert_eq!(lobby.maps(), ["de_mirage", "de_dust2", "de_nuke"]);
    lobby.toggle_member(id(3));
    lobby.toggle_member(id(4));
    lobby.toggle_member(id(3));
    assert_eq!(lobby.members(), [id(4)]);
    lobby.keep_members(&[id(5)]);
    assert!(lobby.members().is_empty(), "left the friends list");
    let mut empty = running(&[]);
    assert_eq!(empty.wants(None, User::default(), &[], true), []);
}

// spec: 09 LB-2
#[test]
fn a_member_on_a_community_server_makes_no_lobby_server() {
    let mut community = on(3, server(A), "de_dust2");
    community.official = false;
    assert_eq!(
        lobby_server(&maps(&["de_dust2"]), User::default(), &[community]),
        None,
        "the engine joins official servers only"
    );
}

// spec: 09 LB-13
#[test]
fn nothing_to_join_waits_for_something_new_not_for_the_same_state_again() {
    let active = maps(&["de_dust2"]);
    let mut lobby = running(&["de_dust2"]);
    let full = lobby_server(&active, User::default(), &[on(3, server(A), "de_dust2")]);
    assert_eq!(
        lobby.wants(full.as_ref(), User::default(), &active, true),
        [Want::Server, Want::Maps]
    );
    // Both end with nothing to join while the same server stays full.
    lobby.attempt_ended(Want::Maps, EndReason::Missing, Some(server(A)));
    lobby.attempt_ended(Want::Server, EndReason::Missing, Some(server(A)));
    assert_eq!(
        lobby.wants(full.as_ref(), User::default(), &active, true),
        [],
        "the same server, the finder's slot still shown: nothing new"
    );
    assert_eq!(
        lobby.wants(full.as_ref(), User::default(), &active, false),
        []
    );
    assert_eq!(
        lobby.wants(full.as_ref(), User::default(), &active, true),
        [Want::Maps],
        "a free slot shows again"
    );
    let other = lobby_server(&active, User::default(), &[on(4, server(B), "de_dust2")]);
    assert_eq!(
        lobby.wants(other.as_ref(), User::default(), &active, true),
        [Want::Server, Want::Maps],
        "another lobby server"
    );
}

// spec: 09 LB-12
#[test]
fn an_attempt_whose_target_is_reached_is_left_to_the_engine() {
    let active = maps(&["de_dust2"]);
    let here = User {
        server: Some(server(A)),
        casual_map: Some("de_dust2"),
    };
    let own = lobby_server(&active, here, &[]);
    assert_eq!(
        landed(own.as_ref(), here, &active),
        [Want::Server, Want::Maps]
    );
    let elsewhere = User {
        server: Some(server(B)),
        casual_map: Some("de_nuke"),
    };
    assert_eq!(landed(None, elsewhere, &active), []);
}
