//! Joins recorded in the join journal, replayed through the real presence reading and the
//! engine (03 §13). Player, server and token ids are made up; maps, scores, rich presence
//! fields and timings are as recorded. Steam's copy of the user's own rich presence is not
//! in the journal: here it names the map of the server the user is on.
//!
//! The recordings are older than the app reading Steam's game log, so the log is modelled on
//! the joins of 2026-11-05: Steam logged CS2's change of server 0 to 3 s after each connect
//! CS2 accepted, before the target's token changed, and nothing after one it turned away.

use std::collections::HashSet;

use serde_json::Value;

use super::*;

const FIXTURE: &str = include_str!("../../../../fixtures/join-journal-replays.json");

/// How long a replay runs past the recorded end: the engine polls on its own beat, so it
/// may notice the arrival a poll later than the recorded loop.
const SETTLE_MS: i64 = 2_000;

/// When Steam logs an accepted connect's change of server, in the model.
const STEAM_LOG_DELAY_MS: i64 = 1_000;

const USER_ID: &str = "76561198000000001";

/// Milliseconds since the epoch of an ISO time in UTC, `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn iso_ms(text: &str) -> i64 {
    let number = |range: std::ops::Range<usize>| text[range].parse::<i64>().unwrap();
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    // Days from the civil date, Howard Hinnant's algorithm.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let seconds = days * 86_400 + number(11..13) * 3_600 + number(14..16) * 60 + number(17..19);
    seconds * 1_000 + number(20..23)
}

/// What Steam and CS2 showed at a moment: the latest step at or before it wins, player by
/// player.
#[derive(Default, Clone)]
struct Moment {
    gsi: Option<Value>,
    user: Option<Value>,
    players: serde_json::Map<String, Value>,
}

/// A recording played as Steam, CS2 and Steam's game log.
struct Recording {
    base: UnixMs,
    steps: Vec<Value>,
    with_gsi: bool,
    /// The user's account as the recording gives it; else built from the server they are on.
    user_kv_given: bool,
    /// Join URLs CS2 accepts; none when there is no Steam log to model.
    accepted: HashSet<String>,
    logged: Vec<UnixMs>,
    log_given: usize,
    last_map: Option<String>,
    map_loaded_at: Option<UnixMs>,
}

impl Recording {
    fn moment(&self, now: UnixMs) -> Moment {
        let elapsed = now.0 - self.base.0;
        let mut moment = Moment::default();
        for step in self
            .steps
            .iter()
            .filter(|step| step["at"].as_i64().unwrap() <= elapsed)
        {
            if !step["gsi"].is_null() {
                moment.gsi = Some(step["gsi"].clone());
            }
            if !step["user"].is_null() {
                moment.user = Some(step["user"].clone());
            }
            for (id, player) in step["players"].as_object().into_iter().flatten() {
                moment.players.insert(id.clone(), player.clone());
            }
        }
        moment
    }
}

/// An account in CS2 with this rich presence on this server, or out of CS2.
fn account(kv: &str, on: Option<&str>, in_game: bool) -> Option<Account> {
    if !in_game {
        return out_of_cs2();
    }
    in_cs2(kv, on)
}

/// The map in a rich presence string.
fn map_of(kv: &str) -> Option<String> {
    let parsed = RichPresence::parse(kv);
    parsed.game_map().map(str::to_owned)
}

impl Model for Recording {
    fn presence(&mut self, now: UnixMs, ids: &[SteamId64]) -> Answer {
        let moment = self.moment(now);
        let mut answer = Answer::new();
        for id in ids {
            let text = id.to_string();
            if text == USER_ID {
                answer.insert(*id, self.user_account(&moment));
            } else if let Some(player) =
                moment.players.get(&text).filter(|player| !player.is_null())
            {
                let on = player["server"].as_str();
                answer.insert(*id, account(player["kv"].as_str().unwrap_or(""), on, true));
            }
        }
        answer
    }

    fn gsi(&mut self, now: UnixMs) -> Option<UserState> {
        if !self.with_gsi {
            return None;
        }
        let gsi = self.moment(now).gsi?;
        let map = gsi["map"]
            .as_object()
            .and_then(|map| Some((map, map.get("name")?.as_str()?)))
            .filter(|(_, name)| !name.is_empty())
            .map(|(map, name)| MapBlock {
                name: name.to_owned(),
                mode: map.get("mode").and_then(Value::as_str).map(str::to_owned),
                phase: map.get("phase").and_then(Value::as_str).map(str::to_owned),
                score: None,
                round: map.get("round").and_then(Value::as_i64),
            });
        let name = map.as_ref().map(|map| map.name.clone());
        if name != self.last_map {
            if name.is_some() {
                self.map_loaded_at = Some(now);
            }
            self.last_map = name;
        }
        Some(UserState {
            map,
            activity: gsi["activity"].as_str().map(str::to_owned),
            map_loaded_at: self.map_loaded_at,
        })
    }

    fn opened(&mut self, now: UnixMs, url: &str) {
        if self.accepted.contains(url) {
            self.logged.push(UnixMs(now.0 + STEAM_LOG_DELAY_MS));
        }
    }

    fn log_lines(&mut self, now: UnixMs) -> Vec<LogLine> {
        let mut lines = Vec::new();
        while let Some(at) = self.logged.get(self.log_given).filter(|at| **at <= now) {
            lines.push(LogLine {
                at: crate::steam_log::second_of(*at),
                kind: LineKind::ServerChange,
            });
            self.log_given += 1;
        }
        lines
    }
}

impl Recording {
    /// Steam's copy of the user: given in the recording, or on the recorded server playing
    /// its map.
    fn user_account(&self, moment: &Moment) -> Option<Account> {
        let user = moment.user.clone().unwrap_or(Value::Null);
        let server = user["server"].as_str();
        if self.user_kv_given {
            return account(user["kv"].as_str().unwrap_or(""), server, true);
        }
        let there = moment
            .players
            .values()
            .find(|player| server.is_some() && player["server"].as_str() == server);
        let map = there
            .and_then(|player| map_of(player["kv"].as_str().unwrap_or("")))
            .or_else(|| {
                moment
                    .gsi
                    .as_ref()
                    .and_then(|gsi| gsi["map"]["name"].as_str().map(str::to_owned))
            });
        let kv = match (server, map) {
            (Some(_), Some(map)) => format!(
                r##""game:map" "{map}" "game:mode" "casual" "game:server" "kv" "game:state" "game" "steam_display" "#display_GameKnownMap""##
            ),
            _ => String::new(),
        };
        account(&kv, server, user["inCS2"].as_bool() != Some(false))
    }
}

fn join_id_of(target: &Value) -> JoinId {
    match target["kind"].as_str().unwrap() {
        "friend" => JoinId::Friend(SteamId64::parse(target["friend"].as_str().unwrap()).unwrap()),
        "server" => JoinId::Server(server(target["serverId"].as_str().unwrap())),
        _ => JoinId::Map(target["map"].as_str().unwrap().to_owned()),
    }
}

fn url_of(connect: &Value) -> String {
    format!(
        "steam://rungame/730/{}/{}",
        connect["player"].as_str().unwrap(),
        connect["connect"].as_str().unwrap()
    )
}

/// Starts the recording's attempts at their recorded moments and runs them to its end.
fn replay(recording: &Value) -> Sim<Recording> {
    let base = UnixMs(iso_ms(recording["start"].as_str().unwrap()));
    let accepted = recording["connects"]
        .as_array()
        .unwrap()
        .iter()
        .map(url_of)
        .collect();
    let model = Recording {
        base,
        steps: recording["steps"].as_array().unwrap().clone(),
        with_gsi: true,
        user_kv_given: false,
        accepted,
        logged: Vec::new(),
        log_given: 0,
        last_map: None,
        map_loaded_at: None,
    };
    let mut sim = Sim::starting_at(model, base);
    sim.joins = Joins::default();
    let attempts = recording["attempts"].as_array().unwrap();
    for attempt in attempts {
        let join = join_id_of(&attempt["target"]);
        if join.is_map_kind() {
            let candidates = attempt["candidates"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|id| SteamId64::parse(id.as_str().unwrap()).unwrap())
                .collect();
            let map = attempt["target"]["map"].as_str().map(str::to_owned);
            sim.maps.by_join.insert(
                join.clone(),
                (candidates, map.iter().cloned().collect(), map),
            );
        }
        sim.run_until(attempt["startAt"].as_i64().unwrap());
        sim.start(join);
    }
    let end = attempts
        .iter()
        .map(|attempt| attempt["endedAt"].as_i64().unwrap())
        .max()
        .unwrap();
    sim.run_until(end + SETTLE_MS);
    sim
}

// spec: 03 §13, 03 §5.1, 03 §5.2, 03 §10
#[test]
fn every_recorded_join_lands_as_it_did_with_the_same_connects() {
    let recordings: Vec<Value> = serde_json::from_str(FIXTURE).unwrap();
    assert_eq!(recordings.len(), 6);
    for recording in &recordings {
        let name = recording["name"].as_str().unwrap();
        let sim = replay(recording);
        for attempt in recording["attempts"].as_array().unwrap() {
            let join = join_id_of(&attempt["target"]);
            let joined = sim.statuses(&join).contains(&Status::Joined);
            assert_eq!(
                joined,
                attempt["outcome"] == "joined",
                "{name}: {join} {:?}",
                sim.statuses(&join)
            );
        }
        // Every connect of that day was needed: one less never joins, one more can find the
        // user's own slot taken.
        let expected: Vec<String> = recording["connects"]
            .as_array()
            .unwrap()
            .iter()
            .map(url_of)
            .collect();
        assert_eq!(sim.urls(), expected, "{name}");
    }
}

const PICK: u64 = 11;
const USER_SERVER: &str = "90296145700000001";
const PICK_SERVER: &str = "90295772100000002";

/// Rich presence of a player in a casual Dust II match, as Steam lists it.
fn dust(score: &str, connect: Option<&str>, xptrail: &str) -> String {
    let connect = connect.map_or(String::new(), |connect| {
        format!(r#""connect" "{connect}" "#)
    });
    format!(
        r##"{connect}"game:map" "de_dust2" "game:mode" "casual" "game:score" "{score}" "game:server" "kv" "game:state" "game" "game:xptrail" "{xptrail}" "status" "Casual Dust II {score}" "steam_display" "#display_GameKnownMapScore" "version" "14193""##
    )
}

/// One of the two inline recordings: a Dust II map join through one player.
fn inline(
    start: &str,
    steps: Vec<Value>,
    accepted: &[String],
    with_gsi: bool,
    until: i64,
) -> Sim<Recording> {
    let base = UnixMs(iso_ms(start));
    let model = Recording {
        base,
        steps,
        with_gsi,
        user_kv_given: true,
        accepted: accepted.iter().cloned().collect(),
        logged: Vec::new(),
        log_given: 0,
        last_map: None,
        map_loaded_at: None,
    };
    let mut sim = Sim::starting_at(model, base);
    if accepted.is_empty() {
        sim.log = SteamLog::unusable();
    }
    sim.maps.candidates = vec![id(PICK)];
    sim.maps.maps = vec!["de_dust2".to_owned()];
    sim.maps.label = Some("Dust II".to_owned());
    sim.start(JoinId::Map("de_dust2".to_owned()));
    sim.run_until(until);
    sim
}

fn pick(kv: &str) -> Value {
    serde_json::json!({ id(PICK).to_string(): { "kv": kv, "server": PICK_SERVER } })
}

/// 2026-10-25 20:53: the user's own arrival renewed the join token. The loop of that day
/// connected again 2 s later, on the new token alone, and CS2 answered "Game is full".
fn own_arrival_steps() -> (Vec<Value>, String, String) {
    let first = "+gcconnect7F8619FB1C0000AA56F804EE";
    let renewed = "+gcconnect297784E91C0000AA139423A2";
    let steps = vec![
        serde_json::json!({ "at": 0, "gsi": { "activity": "menu" }, "user": { "kv": "" },
                            "players": pick(&dust("[ 7 : 3 ]", None, "3")) }),
        serde_json::json!({ "at": 9003, "players": pick(&dust("[ 7 : 3 ]", Some(first), "3")) }),
        serde_json::json!({ "at": 10976, "players": pick(&dust("[ 7 : 3 ]", Some(renewed), "3")) }),
        serde_json::json!({ "at": 13001, "user": { "kv": dust("[ 7 : 3 ]", None, "3"), "server": PICK_SERVER } }),
        serde_json::json!({ "at": 13022, "gsi": { "map": { "name": "de_dust2", "mode": "casual",
                            "phase": "live", "round": 10 }, "activity": "playing" } }),
    ];
    (steps, url(PICK, first), url(PICK, renewed))
}

// spec: 03 §5.2, 03 §13
#[test]
fn replay_2026_10_25_steam_logs_the_change_of_server_and_no_second_connect_goes_out() {
    let (steps, first, _) = own_arrival_steps();
    let sim = inline(
        "2026-10-25T20:53:55.379Z",
        steps,
        std::slice::from_ref(&first),
        true,
        14_000,
    );
    assert_eq!(sim.urls(), vec![first.as_str()]);
    assert!(
        sim.statuses(&JoinId::Map("de_dust2".to_owned()))
            .contains(&Status::Joined)
    );
}

// spec: 03 §5.2, 03 §13
#[test]
fn replay_2026_10_25_without_steams_log_the_renewed_token_gets_a_connect_and_the_join_lands() {
    let (steps, first, renewed) = own_arrival_steps();
    let sim = inline("2026-10-25T20:53:55.379Z", steps, &[], true, 14_000);
    assert_eq!(sim.urls(), vec![first.as_str(), renewed.as_str()]);
    assert!(
        sim.statuses(&JoinId::Map("de_dust2".to_owned()))
            .contains(&Status::Joined)
    );
}

/// 2026-10-30 20:26: the user's Dust II match was over, CS2 showed gameover and Steam still
/// showed them on Dust II, so the loop of that day ended as joined at once.
fn match_over_steps() -> (Vec<Value>, String) {
    let offer = "+gcconnect30317BC60300000046CBA681";
    let gameover = serde_json::json!({ "map": { "name": "de_dust2", "mode": "casual",
                                       "phase": "gameover", "round": 10 }, "activity": "playing" });
    let steps = vec![
        serde_json::json!({ "at": 0, "gsi": gameover,
                            "user": { "kv": dust("[ 8 : 2 ]", None, "3"), "server": USER_SERVER },
                            "players": pick(&dust("[ 7 : 2 ]", Some(offer), "0")) }),
        serde_json::json!({ "at": 9403, "gsi": { "activity": "menu" } }),
        serde_json::json!({ "at": 18322, "gsi": { "map": { "name": "de_mirage", "mode": "casual",
                            "phase": "warmup", "round": 0 }, "activity": "playing" } }),
    ];
    (steps, url(PICK, offer))
}

// spec: 03 §4.4, 03 §7, 03 §13
#[test]
fn replay_2026_10_30_the_finished_map_is_not_taken_as_joined_and_another_server_is() {
    let (steps, offer) = match_over_steps();
    let sim = inline(
        "2026-10-30T20:26:10.001Z",
        steps,
        std::slice::from_ref(&offer),
        true,
        1_000,
    );
    assert!(
        !sim.statuses(&JoinId::Map("de_dust2".to_owned()))
            .contains(&Status::Joined)
    );
    assert_eq!(sim.urls(), vec![offer.as_str()]);
}

// spec: 03 §4.4, 03 §7, 03 §13
#[test]
fn replay_2026_10_30_without_cs2s_states_steams_final_score_says_the_match_is_over() {
    let (steps, offer) = match_over_steps();
    let sim = inline(
        "2026-10-30T20:26:10.001Z",
        steps,
        std::slice::from_ref(&offer),
        false,
        1_000,
    );
    assert!(
        !sim.statuses(&JoinId::Map("de_dust2".to_owned()))
            .contains(&Status::Joined)
    );
    assert_eq!(sim.urls(), vec![offer.as_str()]);
}
