# 08. Coplay players as seeds (new in 1.0)

A pool source decided on 2026-11-07, built in 1.0 only. It takes players of the user's own casual matches from Steam's "recently played with" list. Before it, the pool got them only from GSI, which seldom shows more than one.

**Decision (owner, 2026-11-08):** the players whose entries change while CS2 shows the user in a casual match become seeds, each checked once, as GSI's seeds are ([04](04-maps.md), 4.3). This replaced the plan of 2026-11-07, which tied entries to the end of a match by their time, within a tolerance still to be measured, and polled each one as a candidate for a day. The owner asked whether the file could feed the pool directly; it cannot without a check, since most players hide their game details, and without CS2's own state it cannot tell casual from other modes.

## Why

- The pool holds only players of the user's own casual matches (the rule of 2026-11-07, see [04](04-maps.md)). Before 1.0 its only source was GSI's seeds: the player the user spectates, or everyone, when CS2 lists them.
- CS2 listed everyone rarely. In the tests of 2026-10-25 to 10-30 the full list came only in warmup and in free spectating: 19 players for about 3 s on 10-25, and 12 to 16 and 10 players in warmups on 10-29 and 10-30. While the user spectated teammates after death, it never came.
- Steam itself keeps the players the user has just played with, in a file it writes with no setup. After one 12.5-minute casual match on 2026-11-08 it held 35 of them, against the 8 that GSI's spectating gave in the same match.

## Steam's coplay file

- **Path**: `<Steam>\config\coplay_<the user's SteamID64>.vdf`, where `<Steam>` is the Steam folder found as in [05](05-cs2-gsi-and-local-steam.md).
- **Format**: binary KeyValues, read 2026-11-07 from the owner's file of 5200 bytes:

  - type `0x00` opens a subsection and type `0x08` ends one;
  - type `0x07` is a uint64 (8 bytes little-endian), type `0x02` an int32 (4 bytes little-endian);
  - each type byte is followed by a NUL-terminated key, then the value.

  ```
  0x00 "coplay"
    0x00 "0" .. "99"                  one subsection per player, 100 at most
      0x07 "SteamID"   uint64         the player's SteamID64
      0x07 "gameid"    uint64         730 for CS2
      0x02 "Playtime"  int32          Unix seconds: when the user last played with them
    0x08
  0x08
  ```

  The tree fills the whole file. Expect other games' entries (another `gameid`) and fewer than 100 entries.

- **Content**: only the SteamID, the game and a time. There is no mode, map or server. Steam keeps the latest time per player.
- **When Steam writes it** (**measured 2026-11-08**, one casual match of 12.5 minutes, 1.0's journal): during play, 10 times, 60 to 117 s apart, the first 61 s after the user's arrival. The 10 writes changed 131 entries for the match's 35 players, so a write stamps the players still there anew. On 2026-11-06 the file was also written 38 s after CS2's exit.
- **What the times mark**, read from the file after that match: the last moment the user and the player shared the server. Players leaving during the match keep their own times, one or two each. The 12 still there when the user left by hand got the second after it, and 5 more came 3 to 7 s later. The journal of 2026-11-05/06 showed the same batches at the moment the user left a server, and 1 to 2 s after a connect sent while the user played.
- **Hidden game details**: of the 8 spectated players asked about during that match, Steam showed 6 as not in a game while they played with the user; 2 went into the pool. In October it was 16 of 19 listed players.
- 25 of the 100 players were already in the pool on 2026-11-06, under the old pool rule; 4 of the 35 of 2026-11-08.

## Behaviour

1. **Notice changes.** Look at the file's size and time as the Steam game log reader looks at its log: Windows sends no events for files Steam keeps open, and the look costs one stat. Read the file when it changes.
2. **Take the entries that change during a casual match.** An entry the last read did not have is a change: a player new to the file, or one Steam stamped anew.
   - The changes become seeds only when CS2's own fresh state, from the user's account, shows a casual match at the read. In the menu, in another mode, or with CS2 silent, a change takes nobody. That leaves out the batch Steam writes as the user leaves a server; its players were in the match's earlier writes.
   - A run's first read is only the baseline: its entries are from before, and none is a change.
   - Other games' entries, the user and friends are left out. Friends are polled in every round anyway.
   - No entry is tied to a match by its time, so no tolerance has to be guessed or measured.
3. **Seeds, checked once.** They follow the seed rules of [04](04-maps.md), 4.3: a player already a seed, in the pool, or answered about this run is not taken again, and at most 3000 wait. New seeds are asked about at once, from any tab, 100 ids a request. Steam showing one on an official casual server puts them in the pool; any other answer drops them for the run; a player Steam did not answer about stays a seed and rides in the next round, before the pool.
4. **Journal** each read as `coplay`: how many entries, how many of CS2, how many changed (`new`), and how many players became seeds (`seeds`). The `seeds` record of their check says how many joined the pool.

## Open checks

- How many coplay players Steam shows, over more matches than the one of 2026-11-08; the `seeds` records give it.
  - **Read on 1.0's journal, 2026-11-08 to 11-24:** 1631 players became seeds through the coplay file in about 97 casual matches (counted by GSI's map changes), about 17 a match.
  - The `seeds` records of those days count the coplay seeds and GSI's together: 1817 asked, all answered. 696 (38%) joined the pool, 1073 (59%) were not in a game, and 48 (3%) counted as `other`.
- Whether a party's members, who leave together with the user, should be treated differently. Unknown; measure first.
- Players who join in the last minute or so before the user leaves, after Steam's last write during the match, are missed. One match showed it as a minor loss; whether it matters is unmeasured.

## In 1.0

- Built (`core/src/maps/coplay.rs`, `adapters/src/coplay_file.rs`, the app's coplay input): the file is parsed and read whenever its size, time or identity changes; a read during a casual match turns its changed players into seeds through the finder, as GSI's seeds go (`MapFinder::add_seeds`); each read goes to the journal.
- Checked read-only on 2026-11-07 against the owner's file: 5200 bytes, 100 entries, all CS2, spanning 42 hours; and on 2026-11-08 after one casual match, as above.
- The day of candidates of 2026-11-07 was never live: its tolerance stayed unset, so no candidate was ever stored in `map-finder.json`.
