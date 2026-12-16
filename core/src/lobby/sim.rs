//! Several apps' lobbies on one made-up Steam (09 LB-2, "Swaps"): every app runs the real
//! lobby server rule and `Lobby::wants`, while the engine, the servers and Steam's presence
//! are modelled with the timings of the owner's journal and Steam's game log, read on
//! 2026-11-29 (`join-journal.log`, 2026-10-25 to 11-28, 188 attempts; `gameprocess_log.txt`):
//!
//! - an app reads its members' presence in the friends round, every `FRIENDS_ROUND_MS`;
//! - a running attempt asks Steam about its candidates every 500 ms (the journal's smallest
//!   gaps between records inside an attempt were 0.44 to 0.50 s);
//! - a connect moves the player once a slot is free at its arrival; else it is refused, and
//!   the player stays where they were (03 §16, seen in game on 2026-11-08);
//! - a player who leaves a server frees a slot there;
//! - Steam's presence shows the new server some time after the move;
//! - a full server opens a slot now and then, and someone else takes it after a while.
//!
//! What the model assumes without a measure: a slot freed by a leaving player shows at once
//! in the presence of whoever Steam still shows on that server, and a player's connect
//! frees their old slot on arrival. What it leaves out: CS2's own load, the engine's token
//! rule and holds, the map finder's players other than as "the slot is seen"
//! (`finder_sees`), and matches ending. An evening counts as together once everyone has
//! stayed on one server past every app's stale look: the presence delay's longest, a
//! friends round and an attempt's look.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    reason = "a test's sampling over small numbers of milliseconds"
)]

use super::{Lobby, Member, User, Want, lobby_server};
use crate::planner::FRIENDS_ROUND_MS;
use crate::steam::presence::GameServerId;
use crate::steam_id::SteamId64;

const STEP_MS: i64 = 100;
/// An attempt's look at Steam, as the journal shows it.
const POLL_MS: i64 = 500;
const MAP: &str = "de_dust2";
/// A long evening: a run that has not come together by then has failed.
const HORIZON_MS: i64 = 4 * 60 * 60 * 1000;
/// Two opposite moves this close are a swap.
const SWAP_MS: i64 = 15_000;

/// A measured spread in ms: min, median, p90, max; sampled piecewise linearly.
#[derive(Debug, Clone, Copy)]
struct Spread([i64; 4]);

impl Spread {
    const fn fixed(ms: i64) -> Self {
        Self([ms, ms, ms, ms])
    }
}

/// Connect sent to Steam's log line of the server change (n=118).
const SWITCH: Spread = Spread([0, 300, 2_500, 3_900]);
/// Steam's log line to the first presence showing the new server (n=86).
const PRESENCE: Spread = Spread([0, 1_100, 2_500, 5_700]);
/// An attempt on a full server: its start to the first slot (n=23).
const SLOT_WAIT: Spread = Spread([5_100, 36_300, 153_500, 219_400]);
/// A link shown, then gone (n=31).
const SLOT_LIFE: Spread = Spread([1_000, 15_400, 51_400, 64_300]);

/// How an app on a server tied with others picks where to go: today's rule and the guards
/// against swaps weighed on 2026-12-16 (09 LB-2, "Swaps"). Servers are ordered by their
/// `SteamID`, which every app sees alike. Outside a tie every guard goes for the one server
/// with the most of the lobby, as today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Guard {
    /// Today: every tied server but one's own, whichever shows a slot first.
    FirstSlot,
    /// Only the tied server with the lowest id; the one on it stays.
    Lowest,
    /// Any tied server with a lower id than one's own, whichever shows a slot first: moves
    /// only go down, so no two can cross.
    Lower,
    /// The first slot, as today, until an app moves in a tie a second time, a sign the first
    /// move missed; from then on, `Lower`.
    FirstThenLower,
    /// The first slot, as today, but held while one's own server shows a slot: the others
    /// may come (the signal measured on 2026-11-29).
    OwnSlot,
}

const GUARDS: [Guard; 5] = [
    Guard::FirstSlot,
    Guard::Lowest,
    Guard::Lower,
    Guard::FirstThenLower,
    Guard::OwnSlot,
];

#[derive(Debug, Clone, Copy)]
struct Config {
    guard: Guard,
    switch: Spread,
    presence: Spread,
    slot_wait: Spread,
    slot_life: Spread,
    /// The map finder knows players on every server, so a free slot is seen there whoever
    /// shows it; else only through a member Steam shows on it.
    finder_sees: bool,
}

const MEASURED: Config = Config {
    guard: Guard::FirstSlot,
    switch: SWITCH,
    presence: PRESENCE,
    slot_wait: SLOT_WAIT,
    slot_life: SLOT_LIFE,
    finder_sees: true,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn below(&mut self, n: i64) -> i64 {
        (self.next() % n as u64) as i64
    }

    fn sample(&mut self, spread: Spread) -> i64 {
        let [min, median, p90, max] = spread.0.map(|ms| ms as f64);
        let u = self.unit();
        let ms = if u < 0.5 {
            min + (median - min) * u / 0.5
        } else if u < 0.9 {
            median + (p90 - median) * (u - 0.5) / 0.4
        } else {
            p90 + (max - p90) * (u - 0.9) / 0.1
        };
        ms as i64
    }
}

struct Server {
    /// When each free slot is taken by someone else.
    slots: Vec<i64>,
    next_open: i64,
}

struct Agent {
    id: SteamId64,
    lobby: Lobby,
    /// The server the player is on.
    on: usize,
    /// What Steam's presence shows: from a moment on, a server.
    shown: Vec<(i64, usize)>,
    /// A connect out: its arrival, and the server.
    connecting: Option<(i64, usize)>,
    round_at: i64,
    poll_at: i64,
    /// The members as the last friends round read them.
    view: Vec<Member>,
    /// Moved once in a tie (`Guard::FirstThenLower`).
    tie_moved: bool,
    /// Moved in a tie again: from now on, only down.
    missed: bool,
}

impl Agent {
    fn shown_at(&self, at: i64) -> usize {
        self.shown
            .iter()
            .rev()
            .find(|(from, _)| *from <= at)
            .map_or(self.on, |(_, server)| *server)
    }
}

#[derive(Debug, Default)]
struct Outcome {
    /// When every player was on one server, no connect out.
    together_at: Option<i64>,
    moves: usize,
    swaps: usize,
    refused: usize,
}

fn server_id(index: usize) -> GameServerId {
    GameServerId::parse(&(90_071_992_547_409_921_u64 + index as u64).to_string()).unwrap()
}

fn player(n: usize) -> SteamId64 {
    SteamId64::parse(&(76_561_198_000_000_001_u64 + n as u64).to_string()).unwrap()
}

/// `apps` players, each on a full server of their own, each with the others in the lobby.
#[allow(
    clippy::too_many_lines,
    reason = "one evening's loop, read top to bottom as the model's steps"
)]
fn run(config: Config, apps: usize, seed: u64, setup: impl Fn(&mut [Server])) -> Outcome {
    let mut rng = Rng(seed);
    let maps = vec![MAP.to_owned()];
    let mut servers: Vec<Server> = (0..apps)
        .map(|_| Server {
            slots: Vec::new(),
            next_open: rng.sample(config.slot_wait),
        })
        .collect();
    setup(&mut servers);
    let mut agents: Vec<Agent> = (0..apps)
        .map(|n| {
            let mut lobby = Lobby::new(maps.clone(), true, false);
            lobby.start();
            Agent {
                id: player(n),
                lobby,
                on: n,
                shown: Vec::new(),
                connecting: None,
                round_at: rng.below(FRIENDS_ROUND_MS),
                poll_at: rng.below(POLL_MS),
                view: Vec::new(),
                tie_moved: false,
                missed: false,
            }
        })
        .collect();
    let mut outcome = Outcome::default();
    let mut moves: Vec<(i64, usize, usize, usize)> = Vec::new();
    let mut together_since: Option<i64> = None;
    let settle = config.presence.0[3] + FRIENDS_ROUND_MS + POLL_MS;
    let mut now = 0;
    while now < HORIZON_MS {
        // Someone else leaves a full server now and then, and takes a free slot after a while.
        for server in &mut servers {
            server.slots.retain(|taken| *taken > now);
            if now >= server.next_open {
                server.slots.push(now + rng.sample(config.slot_life));
                server.next_open = now + rng.sample(config.slot_wait);
            }
        }
        // Connects arrive: a free slot takes the player, whose old server frees one.
        for agent in &mut agents {
            let Some((arrival, target)) = agent.connecting else {
                continue;
            };
            if arrival > now {
                continue;
            }
            agent.connecting = None;
            let slots = &mut servers[target].slots;
            if slots.is_empty() {
                outcome.refused += 1;
                continue;
            }
            slots.sort_unstable();
            slots.remove(0);
            let from = agent.on;
            servers[from].slots.push(now + rng.sample(config.slot_life));
            agent.on = target;
            agent
                .shown
                .push((now + rng.sample(config.presence), target));
            moves.push((now, agent.id.get() as usize, from, target));
        }
        // Together only once it lasts past every app's stale look at the others: the
        // presence delay's longest and a friends round. A move away starts it over.
        let together = agents
            .iter()
            .all(|agent| agent.on == agents[0].on && agent.connecting.is_none());
        match (together, together_since) {
            (true, None) => together_since = Some(now),
            (true, Some(since)) if now - since >= settle => {
                outcome.together_at = Some(since);
                break;
            }
            (false, _) => together_since = None,
            _ => {}
        }
        // Each app: its friends round, then its attempt's look at Steam.
        let shown: Vec<usize> = agents.iter().map(|agent| agent.shown_at(now)).collect();
        let free: Vec<bool> = servers
            .iter()
            .map(|server| !server.slots.is_empty())
            .collect();
        for (me, agent) in agents.iter_mut().enumerate() {
            if now >= agent.round_at {
                agent.round_at += FRIENDS_ROUND_MS;
                agent.view = (0..apps)
                    .filter(|other| *other != me)
                    .map(|other| Member {
                        id: player(other),
                        casual: true,
                        server: Some(server_id(shown[other])),
                        map: Some(MAP.to_owned()),
                        over: false,
                        connect: free[shown[other]],
                        official: true,
                    })
                    .collect();
            }
            if now < agent.poll_at || agent.connecting.is_some() {
                continue;
            }
            agent.poll_at += POLL_MS;
            let user = User {
                server: Some(server_id(agent.on)),
                casual_map: Some(MAP),
            };
            let found = lobby_server(&maps, user, &agent.view);
            if !agent
                .lobby
                .wants(found.as_ref(), user, &maps, false)
                .contains(&Want::Server)
            {
                continue;
            }
            let Some(found) = found else { continue };
            // A slot shows through a member Steam shows there now or through the finder's
            // players.
            let shows_slot = |index: usize| {
                free[index]
                    && (config.finder_sees
                        || (0..apps).any(|other| other != me && shown[other] == index))
            };
            let targets: Vec<usize> = found
                .targets()
                .filter_map(|target| (0..apps).find(|index| server_id(*index) == target.server))
                .collect();
            let here = 1 + agent
                .view
                .iter()
                .filter(|member| member.server == Some(server_id(agent.on)))
                .count();
            let tied = found.members.len() == here;
            if tied && agent.tie_moved && config.guard == Guard::FirstThenLower {
                agent.missed = true;
            }
            let first = |only_lower: bool| {
                targets
                    .iter()
                    .copied()
                    .filter(|index| !only_lower || *index < agent.on)
                    .find(|index| shows_slot(*index))
            };
            let pick = if tied {
                match config.guard {
                    Guard::FirstSlot => first(false),
                    Guard::Lowest => targets
                        .iter()
                        .copied()
                        .min()
                        .filter(|lowest| *lowest < agent.on && shows_slot(*lowest)),
                    Guard::Lower => first(true),
                    Guard::FirstThenLower => first(agent.missed),
                    Guard::OwnSlot => (!free[agent.on]).then(|| first(false)).flatten(),
                }
            } else {
                first(false)
            };
            if let Some(index) = pick {
                agent.tie_moved |= tied;
                agent.connecting = Some((now + rng.sample(config.switch), index));
            }
        }
        now += STEP_MS;
    }
    outcome.moves = moves.len();
    outcome.swaps = moves
        .iter()
        .enumerate()
        .map(|(n, (at, who, from, to))| {
            moves[n + 1..]
                .iter()
                .filter(|(then, other, back_from, back_to)| {
                    then - at <= SWAP_MS && other != who && back_from == to && back_to == from
                })
                .count()
        })
        .sum();
    outcome
}

/// Runs `seeds` evenings and gathers them.
fn evenings(config: Config, apps: usize, seeds: u64) -> Vec<Outcome> {
    (0..seeds)
        .map(|seed| run(config, apps, seed * 7919 + apps as u64, |_| {}))
        .collect()
}

fn percentile(sorted: &[i64], p: f64) -> i64 {
    if sorted.is_empty() {
        return 0;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

// spec: 09 LB-2
#[test]
fn apps_on_full_servers_come_together_with_the_journals_timings() {
    for apps in 2..=4 {
        for finder_sees in [true, false] {
            let config = Config {
                finder_sees,
                ..MEASURED
            };
            let runs = evenings(config, apps, 60);
            let apart = runs.iter().filter(|run| run.together_at.is_none()).count();
            assert_eq!(
                apart, 0,
                "{apps} apps, finder_sees {finder_sees}: {apart} of 60 evenings never came together"
            );
        }
    }
}

// spec: 09 LB-2
#[test]
fn two_apps_whose_servers_open_a_slot_at_once_swap_and_with_even_timings_never_settle() {
    // Both full servers open a slot at the same moment, and Steam is slow to show a move:
    // each app goes for the other's server, as 09 LB-2's "Swaps" says. With timings this
    // even, each move frees the slot the other app then takes, and the two swap all
    // evening: the risk the owner chose to measure before guarding against it.
    let config = Config {
        guard: Guard::FirstSlot,
        switch: Spread::fixed(300),
        presence: Spread::fixed(2_500),
        slot_wait: Spread::fixed(60_000),
        slot_life: Spread::fixed(15_000),
        finder_sees: true,
    };
    let outcome = run(config, 2, 1, |servers| {
        for server in servers {
            server.next_open = 10_000;
        }
    });
    assert!(outcome.swaps >= 100, "{outcome:?}");
    assert_eq!(outcome.together_at, None, "{outcome:?}");
}

/// The numbers for the owner: `cargo test -p casual-core lobby::sim::report -- --ignored
/// --nocapture`.
#[test]
#[ignore = "a report, not a check"]
fn report() {
    println!(
        "guard           apps finder  together  median_s  p90_s  max_s  moves  swaps/evening  evenings_with_swaps  refused"
    );
    for (guard, apps, finder_sees) in GUARDS.iter().flat_map(|guard| {
        (2..=4).flat_map(move |apps| [true, false].map(move |finder| (*guard, apps, finder)))
    }) {
        {
            let config = Config {
                guard,
                finder_sees,
                ..MEASURED
            };
            let seeds = 500;
            let runs = evenings(config, apps, seeds);
            let mut times: Vec<i64> = runs.iter().filter_map(|run| run.together_at).collect();
            times.sort_unstable();
            let total = |pick: fn(&Outcome) -> usize| runs.iter().map(pick).sum::<usize>();
            println!(
                "{:<15} {apps}    {finder_sees:<5}  {}/{seeds}  {}  {}  {}  {:.2}  {:.3}  {}  {:.2}",
                format!("{guard:?}"),
                times.len(),
                percentile(&times, 0.5) / 1000,
                percentile(&times, 0.9) / 1000,
                times.last().copied().unwrap_or(0) / 1000,
                total(|run| run.moves) as f64 / seeds as f64,
                total(|run| run.swaps) as f64 / seeds as f64,
                runs.iter().filter(|run| run.swaps > 0).count(),
                total(|run| run.refused) as f64 / seeds as f64,
            );
        }
    }
}

/// Every guard on the even timings of the test above, where today's rule never settles:
/// `cargo test -p casual-core lobby::sim::report_even -- --ignored --nocapture`.
#[test]
#[ignore = "a report, not a check"]
fn report_even() {
    println!("guard           together_s  moves  swaps");
    for guard in GUARDS {
        let config = Config {
            guard,
            switch: Spread::fixed(300),
            presence: Spread::fixed(2_500),
            slot_wait: Spread::fixed(60_000),
            slot_life: Spread::fixed(15_000),
            finder_sees: true,
        };
        let outcome = run(config, 2, 1, |servers| {
            for server in servers {
                server.next_open = 10_000;
            }
        });
        println!(
            "{:<15} {:<10}  {}  {}",
            format!("{guard:?}"),
            outcome
                .together_at
                .map_or_else(|| "never".to_owned(), |at| (at / 1000).to_string()),
            outcome.moves,
            outcome.swaps
        );
    }
}
