# Changes to the specification

What variant 1 changes in `docs/spec/`, file by file, and the new lobby rules. Each change goes into the spec with the stage of [plan.md](plan.md) that builds it, together with its tests, so the spec never describes a behaviour that has none. Rule IDs are today's.

## 01 Overview: decisions log

Add the owner's decisions of 2026-11-26 and 11-27, as [README.md](README.md), "Decisions behind it", lists them:

- variant 1 and the one-surface rule;
- real buttons;
- status in the state block;
- one set of steps;
- the lobby, its check box, the match-end rule, and a plain Join stopping it;
- friends outside casual not listed;
- casual's maps from CS2's files;
- no "Steam is not answering";
- the icon kept;
- impersonal copy.

## 02 Account and friends

- **§12, the Friends tab (FL-1 to FL-6).**
  - Listed: friends in casual; friends whose attempt runs (as today, FL-3); and, new, lobby members outside casual. The last is the design's assumption, see "Open questions".
  - The count counts the listed rows.
  - The empty text becomes the line and sentence of `views.friendsEmpty` / `views.friendsEmptySub`, with a drawn icon.
- **§13, friend rows (RW-1 to RW-9).**
  - The parts: avatar 34 with no status frame; name; second line; the in-lobby square; one long button.
  - RW-6 goes: no "free slot" / "no free slot" words, and no frame colours.
  - The second line ends with at most one word: "сервер лобби", "тот же сервер" or "вне casual".
  - RW-7 (show but block) stays: the user's server, and a lobby member outside casual, keep Join off with the reason.
- **§14, Join and Cancel on a row.**
  - A row whose attempt runs shows Cancel in place of Join, with no status word.
  - A row whose attempt has joined shows Join off with "тот же сервер".
- **§16, the account panel and bar (AP-1 to AP-8).**
  - Both become the Account tab:
    - the profile (avatar 56, name, token status line with its dot, "Обновить друзей");
    - the token row with "Новый токен";
    - SteamID;
    - "Ключ Steam Web API вместо токена" with "Ввести ключ".
  - Setup keeps its three steps and rules, with the impersonal texts of [texts.md](texts.md).
  - The states setup, working and editing (AP-1) map to: Account tab open with setup; Account tab with the profile; Account tab with setup and Close.
  - The first start opens the Account tab.
- **§17, notifications.**
  - Each card becomes a notice on the window's ground: a drawn icon, a line, a sentence, its action, a square close.
  - The privacy notice's "Update Friend List" goes (smell 27).

## 03 Joining

- **§2, starting an attempt.**
  - A friend's, map's or server's Join stops a running lobby. The lobby's maps, members and check box stay (owner, 2026-11-26).
  - This replaces the side effect on pins: pins go with the lobby, see 04.
- **§3, the launch offer.** It is drawn in the state block (05 §10.4), not as an overlay.
- **§11, the join bar and the status labels.** Replaced:
  - The state block shows the attempt.
    - Capital line: "Подключение".
    - Title: the target's name.
    - Sentence: by status, as `joinState.*` in [texts.md](texts.md).
    - Steps: Ожидание, Подключение, На сервере.
    - Button: Cancel; none once joined.
  - Status to step:

    | Status     | Current step | Its line |
    | ---------- | ------------ | -------- |
    | waiting    | Ожидание     | red      |
    | missing    | Ожидание     | red      |
    | connecting | Подключение  | yellow   |
    | joined     | На сервере   | green    |

    "Missing" differs from "waiting" only in the sentence.

  - The joined state stays shown as long as today's joined line (`JOIN_SUCCESS_DISPLAY_MS`, 1.5 s, 03 §4.3), then the block shows the lobby again.
  - Row labels and buttons: the table becomes the one in [components.md](components.md), "Friend row".
    - "Wait for a slot" goes. Join waits for a slot by itself, as the "Wait for a slot" button already did.
    - The label colours of V7 go.
  - Several running attempts: see "Open questions".
- **§16, smells.**
  - "Friend-worded texts on map joins" closes: `joinState.*` names the target.
  - "Why an attempt ended is shown nowhere" stays as it is.

## 04 Maps

- **§10, the Maps view.**
  - It becomes the Servers tab.
  - §10.1: the status line on top, the map and server rows, then "Источники игроков" and "Ключ Steam Web API" as headed sections.
  - §10.2: the empty texts stay.
  - §10.3: the sources' actions become long buttons. Clearing the pool asks in a row with "Всех", "Без Prime: N" and "Отмена".
  - The friends-list clears keep their two clicks.
- **§10.4, map rows.**
  - The pin goes.
  - Join is off on the user's map, with "текущая карта".
  - The labels "N with a free slot", "free slot" and "no free slot" go.
  - **Map names come from CS2's files** (new rule; owner, 2026-11-27): `SFUI_Map_<code>` in `resource/csgo_english.txt`.
  - The fixed table of 13 goes. The tidy rule (prefix dropped, capitalised) stays for a code with no name there, and for every map when CS2 is not found.
- **§10.5, server rows.**
  - The user's server keeps Join off with "текущий сервер".
  - A finished match keeps Join off with "матч завершён".
  - "No score yet" gets "новый матч" as its second line.
- **§10.6, labels and buttons.** As in [components.md](components.md). "Wait for a slot" goes.
- **§12, pinned maps and the keeper.** Replaced by the lobby without friends; see "The lobby" below. Pins, the pinned row, "Unpin all" and the keeper's rules go, and their tests are rewritten for the lobby.

## 05 CS2, GSI and local Steam

- **§2, files read and written.** Add a row:

  | What                    | Where                                                   | Access    | Section |
  | ----------------------- | ------------------------------------------------------- | --------- | ------- |
  | Casual's maps and names | `<CS2>\game\csgo\pak01_dir.vpk` and its `pak01_NNN.vpk` | read only | new     |

- **New section: casual's maps.**
  - The package's tree gives `gamemodes.txt` and `resource/csgo_english.txt`.
  - The maps of casual: `gameTypes` → `classic` → `gameModes` → `casual` → `mapgroupsMP`, through its `template#include` (`sddhcasual` in CS2 1.42.0.1 of 2026-11-23), then each listed group's `maps`, in the template's order.
    - Commented-out groups are not maps (`mg_casualcharlie` on 2026-11-23).
    - `de_ancient_night` is named "Ancient".
  - Read once per start, after CS2's folder is found (§3).
  - A failed read leaves the list to the maps seen on casual servers.
  - Read on the owner's install on 2026-11-27: 13 maps.
    - Cobblestone (`mg_de_cbble`);
    - Inferno, Mirage, Dust II (`mg_casualalpha`);
    - Anubis, Nuke, Cache, Vertigo (`mg_casualdelta`);
    - Ancient, Train, Overpass (`mg_casualsigma`);
    - Office, Italy (`mg_hostage`).
  - Russian names are the same in `csgo_russian.txt`, so the English file alone is read.
- **§6, the footer's GSI status.** "Ожидание CS2" is a label followed by the link "Запустить CS2", where today the label itself is the button.
- **§10.4, the launch overlay.**
  - The overlay goes, and its phases are drawn in the state block, with the texts of [texts.md](texts.md). The hints go.
  - Keyboard: the first enabled button takes the focus when the block switches to a launch phase.

## 07 UI shell

- **§2, page layout (L1 to L12).** Replaced by the window of [components.md](components.md):
  - title bar;
  - column of 720 with notice, state block, lobby maps, tabs and the tab's content;
  - footer.
  - L3's wider columns at wider windows stay, scaled from 720.
  - The tab is not stored; the Friends tab opens at every start, except the first start's Account tab.
- **§3, visual rules.**
  - V1, tokens: replaced by [tokens.json](tokens.json). Every value is in `sp.css`; the "no" rows of today's table go.
  - V2, corners: 2 for controls, 14 for chips, 4 for the tutorial card. Rows and bars have no box.
  - V3 and V4: kept, long 144 x 32 and square 32 x 32. The window's Tutorial button becomes a square.
  - V5 to V8:
    - blue means Join, a link, the active tab, a check box on;
    - status colours live only in the steps: red, yellow, green;
    - "online" marks the user's own place: тот же сервер, текущий сервер, сервер лобби.
    - Fields: outlined in `hair` (in place of 25% black), blue when focused. Valid, invalid and expired keep green, red and yellow.
  - V12 and V13 (drawn signs, no emoji): kept, with the icon set of the stand.
  - V16, motion: the spinner and the tutorial's target outline stay; the update bar stays.
  - V19, the icon: kept as it is (owner, 2026-11-26).
- **§5, tutorial (T1 to T9).**
  - The card: 504 wide, the window's own colour, Steam's menu shadow, no scrim.
  - The target gets a 2 blue outline (`chip-on`).
  - Eleven steps, as [texts.md](texts.md) lists them; the step texts that name "free slot" go.
  - The keys stay.
- **§6, notifications in general.**
  - One notice at a time above the state block.
  - Channels: the notice, the state block (joins, the lobby, the CS2 launch), the footer, in place (fields, the token line, counts, empty texts) and tooltips.
  - The launch overlay and the join bar leave the list.

## The lobby (new section)

Draft rules for a new spec file, `09-lobby.md`. IDs are proposals.

- **LB-1, what a lobby is.**
  - A set of maps, chosen from casual's maps (05, new section).
  - A set of friends: the in-lobby square on their rows.
  - The check box "Ждать на другом сервере", on by default.
  - A lobby has at least one map before its search can start.
- **LB-2, the lobby server.**
  - Among the casual servers on a lobby map, not over, where the user or a member plays, the one with the most of them.
  - Ties go to the lowest SteamID64 among their members.
  - None, when no member and not the user is on a lobby map.
- **LB-3, the states.** Each with its step and its texts in [texts.md](texts.md).

  | State                      | When                                                               | Step, line          |
  | -------------------------- | ------------------------------------------------------------------ | ------------------- |
  | set up                     | the search has not started                                         | none                |
  | waiting, no lobby server   | no member on a lobby map                                           | Ожидание, red       |
  | waiting, lobby server full | the lobby server shows no free slot                                | Ожидание, red       |
  | connecting                 | a connect toward the lobby server, or any server of LB-4, was sent | Подключение, yellow |
  | on the lobby server        | the user is on the lobby server                                    | На сервере, green   |
  | everyone on one server     | the user and every member in casual are on the lobby server        | На сервере, green   |
  | match over                 | GSI: `gameover` on the user's server                               | Ожидание, red       |

- **LB-4, waiting with no lobby server.** Any server of a lobby map with a free slot is joined, as a map join of 04 §11 over the lobby's maps.
- **LB-5, "Ждать на другом сервере".** While the lobby server is full:
  - **On.** If the user is not in a casual match on a lobby map, any server of a lobby map with a free slot is joined. The attempt toward the lobby server goes on: when it shows a free slot, the user is moved there.
  - **Off.** The user stays where they are, in the menu or on the current server, and the attempt waits for a slot.
- **LB-6, after a match.**
  - At `gameover` the search starts again.
  - If the user's server then loads a lobby map by itself, with no server change of the user's in Steam's log, the search stops and the state follows LB-3 (owner, 2026-11-26).
  - Telling the server's own map change from the user's is unverified in game.
- **LB-7, a plain Join.** Any Join outside the lobby stops it. The maps, members and check box stay (owner, 2026-11-26).
- **LB-8, members outside casual.** A lobby member who leaves casual stays listed with "вне casual" and Join off, so they can be taken out. This is the design's assumption.
- **LB-9, a lobby without friends.**
  - With maps and no members, LB-4 and LB-6 apply to the user alone.
  - This replaces the pins and the keeper of 04 §12. Like the keeper, it acts only on GSI in casual: at `gameover`, or on a casual match on a map that is not a lobby map.
- **LB-10, the engine.**
  - The lobby starts and ends attempts through the join engine of 03, and never sends a connect itself.
  - Every rule of 03 holds for its attempts: the token rule, the user's own arrival, protected matches, the budgets.
- **LB-11, maps that left the rotation.** A lobby map no longer in casual's maps stays shown, off, with "нет в casual", and is not searched.

## Open questions

1. **Lobby members outside casual (LB-8).** The owner decided that friends outside casual are not listed. Keeping lobby members listed is the design's assumption, so that they can be taken out of the lobby. Recommended: keep them.
2. **Several running attempts.** 03 §10 allows several, and the join bar listed each (decided 2026-11-07). The state block shows one. Recommended: the one started last; every running row keeps its Cancel.
3. **Is the lobby kept across restarts?** Pins last the run (decided 2026-11-07). Recommended: keep the lobby's maps and the check box in the settings, and keep the members for the run only.
