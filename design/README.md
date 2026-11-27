# The design of 1.0: variant 1

The window's look and the lobby, as the owner chose them on 2026-11-26 and corrected them on 2026-11-27. The design was drawn in a static stand, rendered by headless Edge, and is the reference for the UI work in [plan.md](plan.md). Nothing in the app follows it yet.

| File                               | What it holds                                                           |
| ---------------------------------- | ----------------------------------------------------------------------- |
| [screens/](screens)                | 17 renders, 850 px wide at scale 2: every screen and state (list below) |
| [style.css](style.css)             | The stand's style: every colour, size and shape the renders use         |
| [tokens.json](tokens.json)         | The same values as named tokens                                         |
| [components.md](components.md)     | Each part of the window: anatomy, sizes, states                         |
| [texts.md](texts.md)               | Every text of the design in English and Russian, with proposed keys     |
| [plan.md](plan.md)                 | The stages that bring the app to this design                            |
| [spec-changes.md](spec-changes.md) | What changes in `docs/spec/`, rule by rule, and the new lobby rules     |
| [stand/](stand)                    | The generator of the renders                                            |

## Decisions behind it

Made by the owner during the design rounds of 2026-11-25 to 11-27:

- **One surface.** The whole window is one colour, `#25282e`: title bar, content and footer. No cards, bands or boxes inside it, and no horizontal lines between zones or rows. Space separates them.
- **Real buttons.** Join is Steam's blue gradient button; the other buttons are Steam's grey. A row that cannot be joined keeps a disabled Join and says why.
- **Status lives in the state block.** Under the title bar, the state block says what the app does now. A running row keeps its Cancel button, with no status word, light or badge in the row.
- **One set of steps** for the lobby and for a plain join: Ожидание, Подключение, На сервере (Waiting, Connecting, On the server). For the user, "searching" and "waiting" were the same thing: waiting for a slot. Done steps are grey. The current step's line is red while waiting, yellow while connecting and green on the server, and the text stays plain.
- **The lobby** is a set of maps plus friends marked "в лобби". The lobby server is the server on a lobby map with the most lobby members.
  - **"Ждать на другом сервере"** is a check box under the lobby's button, on by default. While the lobby server is full, the user plays on another server of a lobby map, and the attempts to reach the lobby server go on. Off, the user waits in the menu or on the current server.
  - **After a match** the search starts again. If the server itself changes to a lobby map, the search stops.
  - **A plain Join** while the lobby runs stops the lobby, and its settings stay.
  - **A lobby without friends** replaces the pins of 0.9.
- **Friends outside casual are not listed.** As before, friends in the menu, another mode or out of CS2 are not shown.
- **Casual's maps come from CS2's own files** (decided on 2026-11-27): `gamemodes.txt` for the rotation and `resource/csgo_english.txt` for the names, both inside `game/csgo/pak01_dir.vpk`. The list follows CS2's updates. Without CS2, the maps seen on casual servers are used. CS2 1.42.0.1 of 2026-11-23 lists 13: Cobblestone; Inferno, Mirage, Dust II; Anubis, Nuke, Cache, Vertigo; Ancient, Train, Overpass; Office, Italy.
- **"Steam is not answering"** is not shown.
- **The app icon** stays as it is.
- **Plain, impersonal copy.** In Russian: no "мы", "ты" or "вы", no imperative in hints or the tutorial. The lobby's server is "сервер лобби". The words "сбор" and "точка сбора" are not used.
- **Steam's styles** bind: colours from Steam's `steamui/css/sp.css` (`stand/check-colors.mjs` checks every value), Motiva Sans with Russian in Arial, no emoji, drawn signs.

The design's open questions were answered on 2026-11-27, each as recommended (see [spec-changes.md](spec-changes.md), "Open questions"): a lobby member who leaves casual stays listed; the state block shows the attempt started last; the lobby's maps and check box are kept across restarts, its members for the run only.

Also decided on 2026-11-27: the whole of [plan.md](plan.md), the lobby included, comes before the 1.0 release, so 0.9's users move once, to this design, and the pins never ship.

## Screens

| Render                                           | Shows                                                                 |
| ------------------------------------------------ | --------------------------------------------------------------------- |
| [01-idle](screens/01-idle.png)                   | The lobby set up, before the search; a row blocked as "тот же сервер" |
| [02-wait](screens/02-wait.png)                   | Waiting for a slot, check box off: waiting in the menu                |
| [03-any](screens/03-any.png)                     | Waiting for a slot, check box on: playing on another server meanwhile |
| [04-together](screens/04-together.png)           | Everyone on one server                                                |
| [05-lobby-states](screens/05-lobby-states.png)   | Every state of the lobby's block                                      |
| [06-join](screens/06-join.png)                   | A plain join to a friend, waiting                                     |
| [07-join-states](screens/07-join-states.png)     | Every state of a join, with its row; rows that cannot be joined       |
| [08-servers](screens/08-servers.png)             | The Servers tab: maps and their servers                               |
| [09-sources](screens/09-sources.png)             | The Servers tab, further down: player sources and the API key         |
| [10-account](screens/10-account.png)             | The Account tab                                                       |
| [11-first-start](screens/11-first-start.png)     | First start: no token yet                                             |
| [12-empty](screens/12-empty.png)                 | No friends in casual                                                  |
| [13-notices](screens/13-notices.png)             | Notices: errors, warnings, info                                       |
| [14-launch](screens/14-launch.png)               | CS2 not running when a join starts                                    |
| [15-launch-footer](screens/15-launch-footer.png) | Every phase of the CS2 launch; the footer's CS2 and update states     |
| [16-tutorial](screens/16-tutorial.png)           | A tutorial step                                                       |
| [17-icons](screens/17-icons.png)                 | The drawn icons                                                       |

People, avatars and scores in the renders are invented.

## Drawing it again

```
node design/stand/screens.mjs
node design/stand/check-colors.mjs
node design/stand/render.mjs
```

- `screens.mjs` writes the pages into a temporary folder, with Motiva Sans from `ui/public/assets/fonts`.
- `check-colors.mjs` compares every value with Steam's `sp.css` at its default path.
- `render.mjs` draws them with headless Edge at its default path: a temporary profile, every host name unresolvable, no window. It writes `screens/*.png`. An id prefix as its argument renders only the matching screens.

## Rendering the app's page

The design's renders are drawn from the stand's own pages. The app's page is drawn by [stand/app](stand/app), kept in the repository at the owner's word of 2026-11-28 so each stage is checked against the design without building a harness first:

```
node design/stand/app/render.mjs [scene prefix] [--out <folder>]
```

- Vite serves `ui/` as it is, on 127.0.0.1 only, with the Tauri shell swapped for `fake-shell.mjs`: no core, nothing sent, no link opened.
- [scenes.mjs](stand/app/scenes.mjs) holds the scenes, each the core's snapshot built with the page's test fixtures, named after the design's screen it is compared with.
- Headless Edge draws each scene 850 wide at scale 2, at least the window's 900 high, on a temporary profile, every host name but 127.0.0.1 unresolvable. The PNGs go to `casual-enjoyer-stand` in the temp folder, never into the repository.
- The real app window is never opened.

The same screens are on two private claude.ai pages of the owner's: the design system and the canvas the design session kept.
