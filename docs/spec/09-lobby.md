# 09. The lobby

New in 1.0: a set of maps and friends the app keeps the user together with. It replaces the pinned maps and the keeper of 0.9.7 ([04](04-maps.md) §12). The design is variant 1 of 2026-11-26 and 11-27 ([design/README.md](../../design/README.md)); its draft rules are in [design/spec-changes.md](../../design/spec-changes.md), "The lobby". The owner answered its open questions on 2026-11-27 and 11-28, as dated below.

How to read this document:

- Rules have IDs, `LB-1` and on. A test names the rule it checks (`// spec: 09 LB-2`).
- Neighbours: the join engine in [03](03-joining.md), the map finder in [04](04-maps.md), casual's maps and GSI in [05](05-cs2-gsi-and-local-steam.md), the window in [07](07-ui-shell-security-and-updates.md).
- Nothing here has been seen in game yet. Section "Unverified in game" lists what the owner checks when they play.

## Rules

- **LB-1 What a lobby is.**
  - A set of maps, chosen from casual's maps ([05](05-cs2-gsi-and-local-steam.md) §2.1), shown in casual's order whatever order they were chosen in.
  - A set of members: friends marked with the in-lobby square on their rows.
  - The check box "Wait on another server" ("Ждать на другом сервере"), on by default, and "Pause in the menu" ("Пауза в меню"), off by default (LB-8), both in the Account tab's settings ([02](02-account-and-friends.md) AP-8; owner, 2026-11-29).
  - The maps and the check boxes are kept in the settings (`lobby_maps`, `lobby_wait_elsewhere: false` while it is off, `lobby_pause_in_menu: true` while it is on); the members last the run only (owner, 2026-11-27). A member who leaves the friends list leaves the lobby.
  - The search starts with "Start search" ("Начать поиск") and needs at least one map in casual; without one, the button is off and a start does nothing. Taking out the last map, or casual's maps losing the last one, stops a running search.
- **LB-2 The lobby server.**
  - Among the official casual servers on a lobby map whose match is not over, where the user or a member plays, the one with the most of them, the user counted as any member (owner, 2026-11-29). Official only, since the join engine joins nothing else (03 §7): a member on a community server makes no lobby server (review of 2026-11-28).
  - **A tie goes to the first free slot** (owner, 2026-11-29): `lobby-server` goes for every tied server but the user's own, and joins whichever first shows a connect, a member's or one of the finder's players there. A user on one of the tied servers moves too. Once anyone arrives, that server has one more and the tie is gone, as the others see it once Steam's presence and their friends round catch up. The page names a tied server that shows a slot, else the one with the lowest member SteamID64.
  - Replaced (owner, 2026-11-29): "a server with a member beats one with the user alone, then the lowest SteamID64 among their members wins". Read on 2026-11-29, it made two members on two servers, each running the app, go for each other's server, since each counted themselves apart.
  - None, when neither the user nor a member is on such a server.
  - **Swaps.** Two members on two tied servers may move toward each other at once and end apart again. Two causes: both servers show a slot within the delay of Steam's presence; or, likelier, a move frees a slot on the server it leaves, which the other app, still seeing the old tie, takes. No guard is built: the owner chose to measure it first. A simulation of several apps with the presence delay and connect times of the owner's journal checks how often it happens and that the lobby still comes together (`core/src/lobby/sim.rs`). Unverified: how fast a freed slot shows in Steam's presence of the players still on that server; the simulation takes it as at once.
  - Facts: the members' Steam presence, the user's place ([05](05-cs2-gsi-and-local-steam.md) §9: the server, and the map of the user's casual match not over). While CS2 shows `gameover` on the user's server, the members on that server count as over too: Steam's copy of their score lags by seconds (one answer per fact, CLAUDE.md).
- **LB-3 The states.** While the search runs, the state block shows the lobby's state, with the steps of [03](03-joining.md) §11 and the texts of [design/texts.md](../../design/texts.md), "State block: the lobby":

  | State                      | When                                                            | Step, line          |
  | -------------------------- | --------------------------------------------------------------- | ------------------- |
  | set up                     | the search has not started                                      | none                |
  | waiting, no lobby server   | there is no lobby server                                        | Ожидание, red       |
  | waiting, lobby server full | the lobby server is elsewhere, and its attempt waits for a slot | Ожидание, red       |
  | connecting                 | a lobby attempt is connecting                                   | Подключение, yellow |
  | on the lobby server        | the user is on the lobby server                                 | На сервере, green   |
  | everyone on one server     | the user and every member in casual are on the lobby server     | На сервере, green   |
  | match over                 | CS2 shows `gameover` on the user's server                       | Ожидание, red       |
  | alone                      | no members, the user in a casual match not over on a lobby map  | На сервере, green   |
  - "Waiting, lobby server full" names where the user waits: in the menu, on the current server with the check box off, or on another server with it on.

- **LB-4 Waiting with no lobby server.** The attempt `lobby-maps` runs: a map join of [04](04-maps.md) §11 over the lobby's maps, its candidates the players of the finder's joinable shown servers of those maps, best server first. "Prime only" counts as for a map join. So do excluded servers and the marks "not Prime" ([04](04-maps.md) 7.7, 8.6; owner, 2026-12-15), which `lobby-server` ignores. It is joined once the user is in a casual match, not over, on a lobby map; that server then is the lobby server (LB-2).
- **LB-5 Toward the lobby server.** While the lobby server is not the user's, the attempt `lobby-server` runs: its candidates are the members on the lobby server, and it is joined once the user is on that server. A member's connect is no sign of a free slot by itself: the link appears when a place frees, hangs on stale once it is taken, and a new token replaces it whenever someone arrives or leaves ([03](03-joining.md) §5.5, the owner's model of 2026-11-06; [04](04-maps.md) 4.1). The attempt connects on every new token (03 §5.1), and a full lobby server keeps it waiting for one (03 §4.2, step 11). Corrected on 2026-11-29: this rule said until then that Steam shows a connect only while the server has a free slot, which 06 §10 never said. Its target follows the lobby server as it changes.
- **LB-6 Wait on another server.** While the lobby server is full:
  - **on**: unless the user is in a casual match, not over, on a lobby map, `lobby-maps` runs beside `lobby-server`, so the user plays meanwhile. `lobby-server` goes on, and moves the user once a slot opens;
  - **off**: only `lobby-server` runs. The user stays in the menu or on the current server.
- **LB-7 After a match.** At `gameover` the user's server no longer counts (LB-2), so the search starts again by LB-4 to LB-6. If the server then loads a lobby map by itself, the user is in a casual match on a lobby map again, and the search stops by the same rules, with no need to tell the server's map change from the user's own (owner, 2026-11-26).
- **LB-8 Leaving a match for the menu.** By default the search goes on in the menu as anywhere else, and only Stop or an end of LB-13 stops it (owner, 2026-11-29). With the setting "Pause in the menu" ("Пауза в меню") on, off by default and saved, the rule of 2026-11-28 holds (as the keeper did, 04 §12.3): when CS2 goes from a match to its menu while no lobby attempt runs, the lobby falls quiet and starts no attempt from the menu. It acts again at the next casual match CS2 shows, or at "Start search". An attempt that runs when the user leaves for the menu goes on (04 §12.3, owner, 2026-11-08). The setting turned off wakes a quiet search.
- **LB-9 A plain Join and the search exclude each other** (owner, 2026-11-29, "попробуем так", replacing the rule of 2026-11-26 that a plain Join stopped the search). While the search runs, quiet or not, every row's Join is off, with the button's tooltip "Joins from the lists are off while the lobby searches" ("Подключение из списков недоступно, пока идёт поиск лобби"); a row whose own join runs keeps its Cancel. While a plain join runs, Start search is off, and the core refuses either start that comes anyway. The lobby's own attempts are not rows.
- **LB-10 Members outside casual.** A member who leaves casual stays listed, with "not in casual" ("вне casual") and Join off, so they can be taken out (owner, 2026-11-27). Friends outside casual who are not members are not listed, as before.
- **LB-11 A lobby without friends.** With maps and no members, LB-4, LB-7 and LB-8 apply to the user alone. It replaces the pinned maps, their row and the keeper of [04](04-maps.md) §12, which go.
- **LB-12 The engine.** The lobby starts and cancels attempts through the join engine of [03](03-joining.md) and never sends a connect itself. Every rule of 03 holds for its attempts: the token rule, the user's own arrival, protected matches, the budgets. A start with CS2 closed is offered CS2's launch as a Join is (03 §3).
  - An attempt whose target the user has reached, a lobby map for `lobby-maps` or the lobby server for `lobby-server`, is left to the engine to end as joined, never cancelled by the lobby: the journal then says `joined`, and the engine's check of Steam's game log after a join (03 §5.2) sees it (review of 2026-11-28).
- **LB-13 How a lobby attempt's end counts.**
  - Joined: the lobby goes on by LB-2 to LB-6.
  - Missing, nothing to join for a minute (03 §4.2): the lobby keeps waiting with no attempt (owner, 2026-11-28), and starts one again only once something new shows: for `lobby-maps`, a joinable server with a free slot on a lobby map where the finder showed none, or another lobby server; for `lobby-server`, another lobby server. The same state seen again starts nothing, so the minute's budget holds (review of 2026-11-28).
  - A protected match, CS2 closed, CS2 left, Steam not answering, the token turned down, a reset (which takes every attempt away, 03 §9) or an error: the search stops, its settings kept, and the journal has the reason (owner, 2026-11-28).
  - Cancel by the user, Stop in the state block: the search stops.
- **LB-14 Maps that left the rotation.** A lobby map no longer in casual's maps stays shown, off, with "not in casual" ("нет в casual"), and is not searched. A click takes it out.
  - **1.0, the lobby maps window (2026-12-15; design/components.md, "Lobby maps window"):** it shows after the rotation's maps, its box checked, since it is still among the lobby's maps, its name in `text-2` with "not in casual" after it. It is not searched. A click unchecks it, which takes it out. _Test_: `ui/src/tests/lobby.test.ts` "puts a map that left the rotation after the others, checked, with not in casual, and a click takes it out".
- **LB-15 Polling.** The finder polls ([04](04-maps.md) §6.1) while the search runs and is not quiet, in place of the keeper's need.
- **LB-16 The page.** As [design/components.md](../../design/components.md) draws it:
  - the state block: "Lobby" with the lobby's maps, then the state's line and sentence, Start search or Stop; the check box "Wait on another server" moved to the Account tab's settings ([02](02-account-and-friends.md) AP-8; owner, 2026-11-29), with the sentence "While the lobby server is full, the search plays on another server of a lobby map and moves over once a slot opens.";
  - "Lobby maps": a chip per casual map, on or off, then the maps that left the rotation;
    - **1.0, the side rail (owner, 2026-12-15; design/components.md, "State block" and "Lobby maps window"):** the chips row goes. In the lobby's states the capital line is followed by the link "Change maps" ("Изменить карты"); none before the key, during a join or during the CS2 launch, and none before any map is known to choose from (no rotation, no finder's map, no lobby map), as the chips' row was hidden then (_Inferred_ by the main session, 2026-12-15, from 0.9.7's row and the review of part C). When the link goes while the window is open, the window closes with it. It opens the lobby maps window over the dimmed window: the title "Lobby maps", one check box per casual map in casual's order in three columns, the maps that left the rotation (LB-14), the hint "Only servers of the checked maps are searched. With no map checked, the search does not start." (LB-1), the link "Uncheck all" and the long button "Done". Each tick goes to the core at once; "Uncheck all" takes out every map of the lobby, as one input (`lobbyClearMaps`), not a toggle per map, so a second click before the next snapshot checks nothing again. Done, Esc and a click on the dimmed window close it, and the keyboard goes back to the link. While it is open, the keyboard starts on its first map and Tab goes round its own controls, as the page behind is dimmed. _Tests_: `ui/src/tests/lobby.test.ts` "opens the lobby maps window from Change maps, saves each tick at once, and closes back to the link", "unchecks every map of the lobby with Uncheck all, the gone ones too", "has Change maps only in the lobby's states, and no chips row", "closes with its link when a join, the CS2 launch or the setup takes the block"; `core/src/app/tests.rs` "uncheck all takes out every lobby map once and stops a running search".
    - The sentence while the user waits on another server no longer names that server, which the footer shows ([04](04-maps.md) 7.7): "Lobby server: {place}, full. Moving once a slot opens." ("Сервер лобби: {place}, мест нет. Переход, когда освободится место."). _Test_: `ui/src/tests/lobby.test.ts` "draws each state of the search with its step, its sentence and Stop".
  - a friend row's square adds or removes the member; its second line ends with "lobby server" on the lobby server;
  - a server row of the Servers tab says "lobby server" on the lobby server.
- **LB-17 Updates.** A running search holds no update's install: the lobby's attempts do not count among the joins an install waits for (07 U10; owner, 2026-11-29). The restart stops the search; the maps and the check box stay, the members go, as they last the run only.

## Unverified in game

- Whether the official rotation matches `gamemodes.txt` ([05](05-cs2-gsi-and-local-steam.md) §2.1).
- A connect from inside a casual match to the lobby server when a slot opens.
- The lobby server rule with friends who do not run the app.
- How a member's presence shows a server's free slot while the user waits in another match.

## Smells and open questions

- **Two lobby attempts at once.** LB-6 on runs `lobby-maps` beside `lobby-server`. 03 §10 allows several attempts; whether CS2 takes the second connect well while the first loads is guarded by 03's own rules (the load window), not by the lobby.
- **Steam's load over hours, not measured.** With the check box on and the lobby server full, `lobby-server` waits for a slot with no budget beside `lobby-maps`, each asking Steam at the engine's pace, with the friends rounds and the finder on top. A plain join waiting for a slot has no budget either, but nobody runs one for hours. Read the journal's request counts after the owner's first long evening with a lobby.
- **Does a running search hold an update's install?** Asked on 2026-11-28; **the owner, 2026-11-29: it does not** (LB-17).
- **Start search while a plain join runs.** Asked on 2026-11-28, when both ran. **The owner, 2026-11-29:** they exclude each other, to be tried in game and changed if it does not suit (LB-9).
