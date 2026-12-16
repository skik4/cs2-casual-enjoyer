//! The current and the last server (04 §7.7): where the user plays now, and where they
//! played last this run, for "Exclude server" and "Not Prime".

use serde::Serialize;

use super::{App, Effect};
use crate::steam::presence::{GameServerId, Presence};
use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// A server the user plays or played on (04 §7.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The server.
    pub server: GameServerId,
    /// Its map, as CS2 shows it.
    pub map: String,
    /// Its score as CS2 shows it, CT first, while known.
    pub score: Option<[u32; 2]>,
    /// The pool players seen on it without a sign of Prime while the user was there
    /// (04 §7.7, §8.6).
    pub without_prime: Vec<SteamId64>,
}

/// The current server and the last one of the run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places {
    /// While CS2 shows the user in a casual match on a server.
    pub current: Option<Place>,
    /// The latest current server, once the user is on no server or another one.
    pub last: Option<Place>,
}

impl Places {
    /// The user is on `place`'s server, or on none: the current server becomes the last
    /// one when the user leaves it or moves to another. Back on the last server, the user is
    /// on it again with what it kept, so the players seen add up over every stay.
    pub fn track(&mut self, place: Option<Place>) {
        let Some(seen) = place else {
            if let Some(left) = self.current.take() {
                self.last = Some(left);
            }
            return;
        };
        if let Some(current) = self.current.as_mut().filter(|c| c.server == seen.server) {
            current.absorb(seen);
            return;
        }
        let next = match self.last.take() {
            Some(mut last) if last.server == seen.server => {
                last.absorb(seen);
                last
            }
            other => {
                self.last = other;
                seen
            }
        };
        if let Some(left) = self.current.replace(next) {
            self.last = Some(left);
        }
    }

    /// The place of `server` among the current and the last.
    #[must_use]
    pub fn of(&self, server: GameServerId) -> Option<&Place> {
        [self.current.as_ref(), self.last.as_ref()]
            .into_iter()
            .flatten()
            .find(|place| place.server == server)
    }
}

impl Place {
    /// A later look at the same server: its map and score as CS2 shows them now, a score
    /// it does not know kept while the map stays, and the players seen added.
    fn absorb(&mut self, seen: Self) {
        if seen.score.is_some() || seen.map != self.map {
            self.score = seen.score;
        }
        self.map = seen.map;
        for id in seen.without_prime {
            if !self.without_prime.contains(&id) {
                self.without_prime.push(id);
            }
        }
    }
}

/// The line under the steps (04 §7.7): the current server, else the last one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceView {
    /// "current" or "last".
    pub kind: &'static str,
    /// The server's id.
    pub server: String,
    /// The map's name.
    pub label: String,
    /// The two sides' rounds, while known.
    pub score: Option<[u32; 2]>,
    /// Excluded from map joins for the run (04 §7.7).
    pub excluded: bool,
    /// Marked not Prime (04 §8.6).
    pub not_prime: bool,
    /// After "Exclude", the line asks "Start a new search?" (04 §7.7): the user plays on
    /// this server, on a lobby map, with no lobby server once it is excluded, and the lobby's
    /// search may start or runs.
    pub may_leave: bool,
}

impl App {
    /// Follows the current and the last server after every input (04 §7.7). CS2 says
    /// whether the user is in a casual match, and its map and score, as the lobby's block
    /// takes them; Steam says which server it is. Steam's copy of the user lags behind CS2
    /// (05 §9), so while Steam shows another map than CS2, or no server, the server is not
    /// known yet, and nothing changes until Steam catches up.
    pub(super) fn track_places(&mut self, now: UnixMs) {
        let state = self.user_state(now);
        let Some(map) = state
            .as_ref()
            .and_then(|state| state.map.as_ref())
            .filter(|map| map.mode.as_deref() == Some("casual"))
        else {
            self.places.track(None);
            return;
        };
        let location = self.location(now);
        let steam_map = self.me.as_ref().map(Presence::of).and_then(|me| me.map);
        let Some(server) = location
            .server
            .filter(|_| steam_map.as_deref() == Some(map.name.as_str()))
        else {
            return;
        };
        let place = Place {
            server,
            map: map.name.clone(),
            score: map.score.map(|score| [score.ct, score.t]),
            without_prime: self.finder.players_without_prime(server, &location),
        };
        self.places.track(Some(place));
    }

    /// "Exclude server" or "Return" (04 §7.7).
    pub(super) fn exclude_server(&mut self, server: GameServerId, on: bool, out: &mut Vec<Effect>) {
        // Return: the search no longer leaves the server (04 §7.7).
        if !on && self.lobby.leave() == Some(server) {
            self.lobby.set_leave(None);
        }
        let commands = self.finder.exclude(server, on);
        self.map_commands(commands, out);
    }

    /// The check box "Not Prime" (04 §8.6): the server, and the pool players seen on it
    /// without Prime who still count for nothing as Prime.
    pub(super) fn mark_not_prime(
        &mut self,
        now: UnixMs,
        server: GameServerId,
        on: bool,
        out: &mut Vec<Effect>,
    ) {
        let mut players = self
            .finder
            .players_without_prime(server, &self.location(now));
        for id in self
            .places
            .of(server)
            .into_iter()
            .flat_map(|place| &place.without_prime)
        {
            if !players.contains(id) {
                players.push(*id);
            }
        }
        // A sign of Prime seen since leaves the player alone (04 §8.6).
        players.retain(|id| !self.finder.store.prime.contains_key(id));
        let commands = self.finder.mark_not_prime(server, &players, on, now);
        self.map_commands(commands, out);
    }

    /// The line under the steps, current server first (04 §7.7).
    pub(super) fn place_view(&self, now: UnixMs) -> Option<PlaceView> {
        let (kind, place) = match (&self.places.current, &self.places.last) {
            (Some(current), _) => ("current", current),
            (None, Some(last)) => ("last", last),
            (None, None) => return None,
        };
        Some(PlaceView {
            kind,
            server: place.server.to_string(),
            label: self.casual.names().label(&place.map),
            score: place.score,
            excluded: self.finder.is_excluded(place.server),
            not_prime: self.finder.marked_not_prime(place.server),
            may_leave: kind == "current" && self.may_leave(now, place.server),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(n: u64) -> GameServerId {
        GameServerId::parse(&n.to_string()).unwrap()
    }

    fn id(n: u64) -> SteamId64 {
        SteamId64::parse(&(76_561_198_000_000_000 + n).to_string()).unwrap()
    }

    fn place(n: u64, score: Option<[u32; 2]>, without_prime: &[u64]) -> Place {
        Place {
            server: server(n),
            map: "de_dust2".to_owned(),
            score,
            without_prime: without_prime.iter().copied().map(id).collect(),
        }
    }

    // spec: 04 §7.7
    #[test]
    fn the_current_server_becomes_the_last_when_the_user_leaves_or_moves() {
        let mut places = Places::default();
        places.track(Some(place(1, Some([1, 2]), &[1])));
        places.track(Some(place(1, None, &[2])));
        let current = places.current.as_ref().unwrap();
        assert_eq!(
            current.score,
            Some([1, 2]),
            "a look without the score keeps it"
        );
        assert_eq!(
            current.without_prime,
            vec![id(1), id(2)],
            "the players add up"
        );
        places.track(None);
        assert_eq!(places.current, None);
        assert_eq!(places.last.as_ref().unwrap().server, server(1));
        places.track(Some(place(2, None, &[])));
        places.track(Some(place(3, None, &[])));
        assert_eq!(places.current.as_ref().unwrap().server, server(3));
        assert_eq!(places.last.as_ref().unwrap().server, server(2));
        assert_eq!(places.of(server(2)).unwrap().server, server(2));
        assert_eq!(places.of(server(1)), None);
    }

    // spec: 04 §7.7
    #[test]
    fn back_on_the_last_server_the_user_is_on_it_again_with_what_it_kept() {
        let mut places = Places::default();
        places.track(Some(place(1, Some([8, 7]), &[1])));
        places.track(None);
        places.track(Some(Place {
            map: "de_mirage".to_owned(),
            ..place(1, None, &[2])
        }));
        assert_eq!(places.last, None, "one server is never both");
        let current = places.current.as_ref().unwrap();
        assert_eq!(current.map, "de_mirage");
        assert_eq!(current.score, None, "another map drops the old map's score");
        assert_eq!(current.without_prime, vec![id(1), id(2)]);
    }
}
