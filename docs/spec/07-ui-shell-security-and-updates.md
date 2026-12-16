# 07. UI shell, security and updates

Specification for the 1.0.0 rewrite of Casual Enjoyer: the window, the page around the views, the look, the languages, the tutorial, notifications, settings and credential storage, security, logging, updates and the installer. It states behaviour as requirements. The current Electron mechanism is named only as evidence, so the text holds for a Tauri 2 build (Rust core, web UI) as well as for an Electron build in TypeScript.

Written 2026-11-07 from the code at 0.9.7 (commit 4f1b311), its Jest tests, CHANGELOG 0.9.0 to 0.9.7 and the project's dated notes (steam-ui-style, auto-update, live-app-checks, no-extra-setup, v1-rewrite-plan, plus two facts from pending-game-check and casual-map-finder-research).

## 0. Reading this document

- Terms:
  - **core**: the trusted side. It owns the files, the OS, the updater and every network access outside the page. Today it is Electron's main process (`src/main/`).
  - **page**: the web UI. Today it is the renderer (`index.html`, `css/`, `src/core`, `src/ui`, `src/game`, `src/steam`, `src/i18n`).
  - **bridge**: the fixed set of calls the page may make to the core. Today it is `window.electronAPI`, built in `src/main/preload.cjs`.
- Each part gives what the user sees and can do, the rules (numbered, for tests to cite), edge cases, what is stored, why, and the current code.
- Evidence labels:
  - _Code_: a `path:line` reference at 0.9.7.
  - _Test_: a test file and test name.
  - _Measured_: an observation, with its date.
  - _User decision_: a decision of the user's, with its date and, where the notes keep them, the user's words.
  - _Inferred_: read from the code, not run.
  - _Not verified_: unchecked.
- Where a dated note and the code disagree, this document describes the code and names the difference.
- Placeholders: `<owner>` is the author's account name, which is the GitHub owner in `package.json` `build.publish` and appears in the footer's two profile links. `<SteamID64>` and `<version>` are also placeholders.
- Joining, the Maps tab, GSI, Steam's game log, credential parsing in the account panel, the CS2 launch overlay's flow and the join journal have specs of their own (`02-account-and-friends.md` to `06-steam-web-api.md` in this folder). They appear here only where the shell touches them.

## 1. Window

**What the user sees and can do**

- There is one window. It starts at 850 by 900, can never be smaller than 850 by 800, and resizes from its edges.
- The OS frame is gone, and the app draws its own 38 px title bar:
  - the language button at the left;
  - "Casual Enjoyer" in the middle;
  - Tutorial, Minimize and Close at the right.
  - **1.0, the side rail (owner, 2026-12-15; design/components.md, "Title bar"):** 40 px, over the page only, with no name: Minimize and Close at the right. The language and the tutorial move to the side rail's foot (L4).
- Dragging the bar moves the window.
- There is no maximize button. The OS can still maximize the window: Win+Up, snapping to the screen edge, and probably a double-click on the bar (_Not verified_).
- Close quits the app at once. There is no question and no tray icon, even while a join is running.

**Rules**

- W1. The window opens at 850 x 900, with a minimum of 850 x 800. It can be resized and maximized. Its size, position and maximized state are not remembered: every start opens at the start size, wherever the OS places it.
- W2. The window appears only once the page has loaded. The user never sees an empty or white window.
- W3. The whole title bar drags the window, except its buttons. The title text takes no clicks. Neither the bar nor the footer allows text selection. **1.0, the side rail (owner, 2026-12-15):** the rail's top 40 px drags the window too; the bar has no title text. _Test_: `ui/src/tests/style.test.ts` "holds minimise and close, each a square window button, and drags the window with the rail's top".
- W4. The app never shows a menu bar.
- W5. The window title, as the taskbar shows it, is "Casual Enjoyer" in both languages.
- W6. Minimize minimizes the window. Close closes the only window, which quits the app.
  - On quit the core stops its background work: the local GSI listener, the update timer and the watch on Steam's game log.
- W7. A version that was downloaded but not installed by the user's click installs silently when the app quits normally (exit code 0).
  - The app does not start again afterwards.
  - A quit with any other exit code installs nothing.
- W8. Timing-critical work never slows down while CS2 covers the window, or while the window is unfocused or minimized.
  - Today all of this work runs in the page, with background throttling turned off.
  - If the page can be throttled in the new design, the work must run in the core.
- W9. The core tells the page when the window is minimized and when it is restored. The page can also ask whether the window is minimized now; it does this once, for a page loaded into a window that is already minimized.
  - An event that arrives before the answer wins over the answer, because the answer may be older.
  - Only "minimized" counts as out of sight. An unfocused window may stand on a second screen beside CS2.
  - The page learns of focus and blur by itself.
- W10. Nothing enforces a single instance. A second copy can start (see Part 12).
  - **Decision (owner, 2026-11-07), 1.0:** one instance. A second start brings the running window forward, restored if minimized, and quits; it never opens a second window, listener or store writer.

**Edge cases**

- If the core cannot say whether the window is minimized, the page takes "not minimized".
- Nothing is flushed when the window closes. The Maps store is saved 2 s after its last change, and the join journal buffers lines for 1 s, so up to that much is lost on quit. _Inferred_: there is no unload handler anywhere in `src/`.
- A crashed or hung page has no handler (_Inferred_).
- The app never replaces Electron's default application menu; it only hides it. So the menu's shortcuts (reload, developer tools, zoom) may still work in the shipped build.
  - The code does expect reloads: W9's question exists because of a reload while the window is minimized.
  - _Not verified_ in a packaged build.

**Stored**

- Nothing.

**Why**

- W8:
  - _Measured_ (the code comment gives no date): "a covered window counts as hidden: Electron then ran the join loop's 200 ms pauses at 1000 ms (measured). Joining happens exactly then."
  - CHANGELOG 0.9.0: "Timers keep full speed while CS2 covers the window".
  - v1-rewrite-plan (2026-11-07): Tauri's backgroundThrottling option is unsupported on Windows, per a mirror of its docs. This was one reason given for putting the logic in a Rust core.
- W9: with throttling off, the page's own visibility state stays "visible" even when the window is minimized, so the page cannot tell by itself.
  - Its users are the friends refresh and the Maps polling ("Fewer requests to Steam", 0.9.7). Both have their own specs.
- W2: "Show window after content is loaded to prevent flash".
- The frameless bar is part of the Steam-dialog look (Part 3).

**Code**

- Size: `src/shared/constants.js:121-126`, `src/main/main.js:90-98`.
- No OS frame and no menu bar: `main.js:95`, `main.js:118`. Shown after load: `main.js:98`, `main.js:144-146`.
- Throttling: `main.js:106-109`.
- Minimize and close: `main.js:156-166`, `src/main/preload.cjs:12-13`, `src/core/app.js:93-103`.
- Minimized signal: `main.js:168-182`, `preload.cjs:14-35`, `src/core/window-state.js:4-47`.
- Quit: `main.js:349-358`.
- Drag area: `css/window-bar.css:14`, `css/window-bar.css:50`, `css/window-bar.css:57`. Title: `css/window-bar.css:32-40`.
- _Test_ `__tests__/window-minimized-bridge.test.js`:
  - "the page gets the window state next to the window controls";
  - "isMinimized asks the main process";
  - "isMinimized says not minimized when the main process cannot answer";
  - "onMinimized passes on each minimize and restore, until unsubscribed";
  - "the main process sends and answers on the preload's channels".

## 2. Page layout

**What the user sees and can do**, from top to bottom:

1. The title bar (Part 1), fixed at the top.
2. A centred content column that scrolls between the two bars:
   1. A card area. It holds at most one card: an error, the private-list warning, or one of the two help texts (Part 6). **1.0, variant 1:** the notice, above the state block, taking no room while there is none (Part 6, N1).
   2. The account bar or the account panel.
      - The bar shows the avatar, the name, the token status, a square refresh button and "Account". It is shown while the credentials work.
      - The panel, "Connect to Steam", has three steps and is shown otherwise, or while the user is editing.
      - **1.0, variant 1 (stage 6 of design/plan.md):** both leave the column for the Account tab (item 4; [02](02-account-and-friends.md) 16).
   3. The join bar. It shows the running join attempt from any tab, with Cancel, and is hidden when no attempt runs. **1.0, variant 1:** the state block, under the notices and above the tabs ([03](03-joining.md) 11). While the account cannot work yet it says "Steam token needed" ([02](02-account-and-friends.md) AP-1).
      - **1.0, variant 1 (the design session's review of stage 6, 2026-11-27):** until stage 8 of design/plan.md brings the lobby, under the capital line "Account" ("Аккаунт"), over "Joins work once the friends list has loaded.", with no steps ([02](02-account-and-friends.md) AP-1).
   4. The tabs, in this order: **Friends, Maps, Fake Friends**. Each tab has a count badge.
      - The active tab's tool sits at the right of the tabs: the nickname filter for Friends, the search status for Maps. Fake Friends has no tool.
      - **1.0:** two tabs, Friends and Maps. There is no Fake Friends tab ([02](02-account-and-friends.md), 15).
      - **1.0, variant 1:** Friends and Servers, the Maps tab renamed in its place; the Servers tab's tool is the "Prime only" check box, and its search status moves into the tab, over its rows (L4, L6).
      - **1.0, variant 1, stage 6:** the Account tab ("Аккаунт") follows, with no count and no tool; it holds the profile or the setup ([02](02-account-and-friends.md) 16).
   5. The view of the active tab. The CS2 launch overlay covers the page whenever it asks a question. **1.0, variant 1:** no overlay covers the page: the launch's phases are drawn in the state block ([05](05-cs2-gsi-and-local-steam.md) 10.4).
3. The footer, fixed at the bottom and 36 px tall:
   - the GSI indicator at the left;
   - at the right, the update notice, then a dimmed group with the version and the author's Steam and GitHub links.

**1.0, the side rail (owner, 2026-12-15; design/components.md, "Window" to "Footer"):**

- Left to right: the side rail, 56 px wide and the window's full height, then the page. The rail holds one item per page, Friends, Servers and Settings, then at its foot the tutorial, the language, Steam's and GitHub's logo links and the version (L4, L9 to L11).
- The page, top to bottom: the title bar (Part 1); the notice; the state block, on Friends and Servers only; the page's head, with its name, its count and its tool; the page's list or sections; the footer.
- The footer holds the CS2 state at the left, then the current or last server ([04](04-maps.md) 7.7). The update's text takes the CS2 state's place while the user's own steps of an update run (Part 10). Nothing sits at its right.

**Rules**

- L1. The title bar and the footer stay fixed, and the page between them scrolls. The page is padded at the top and bottom by the bars' heights, so nothing hides behind them. **1.0, the side rail (owner, 2026-12-15):** the rail, the title bar and the footer stay; on Friends and Servers the page's list scrolls under the notice, the state block and the page's head, and Settings scrolls whole. _Test_: `ui/src/tests/page.test.ts` "puts each page's head over its list, which scrolls alone; Settings scrolls whole".
- L2. The bars and the page share one background, fixed to the window, so they meet without a seam. **1.0, variant 1 (owner, 2026-11-26):** one ground, `#25282e`, for the title bar, the page and the footer, with no gradient; no band, card or line separates them (design/README.md).
- L3. Column width:
  - at most 800 px, centred;
  - 1000 px once the window is at least 1200 px wide;
  - 1200 px, with wider padding, at 1600 px.
  - **1.0, variant 1:** 720 px, centred, 14 px below the title bar; 900 px from a 1200 px window and 1080 px from 1600 px, 0.9's widths scaled to 720. Its parts are 26 px apart, separated by space only.
  - **1.0, the side rail (owner, 2026-12-15):** no column: the content runs from 20 px after the rail to 64 px before the window's right edge at any width, 710 px at 850, 8 px below the title bar. Its parts are 22 px apart, separated by space only. _Test_: `ui/src/tests/style.test.ts` "puts the content 20 after the rail and 64 before the edge at any width, its parts 22 apart".
- L4. The tab order is Friends, Maps, Fake Friends. **1.0:** Friends, Maps; the fake friends are gone (owner, 2026-11-08). **1.0, variant 1:** Friends, Servers ("Друзья", "Серверы"): the Maps tab is named Servers, in the same place (design/components.md, "Tabs"). The page and the core still call its view `maps` ([04](04-maps.md) 6.1). _Test_: `ui/src/tests/page.test.ts` "has two tabs, Friends and Servers, and no fake friends anywhere"; `ui/src/tests/servers.test.ts` "is named Servers, counts its maps, and has no tool beside the tabs and the status line over its rows".
  - Friends is open at every start; the choice of tab is not stored.
    - **1.0, variant 1, stage 6 (design/spec-changes.md, "07 UI shell" §2):** Friends, Servers, Account ("Друзья", "Серверы", "Аккаунт"). The core's views are `friends`, `maps` and `account`; the Account tab asks Steam for nothing of its own.
    - The tab is still not stored. A start whose account cannot work yet opens the Account tab with its setup ([02](02-account-and-friends.md) AP-1): the first start, with no token, and a start with yesterday's expired token, the daily flow of [02](02-account-and-friends.md) ST-3, where 0.9 forced its panel open. Every other start opens Friends. The tab is never switched under the user during the run: an account that stops working says so by a notice ([02](02-account-and-friends.md) NT-2).
    - The design names "the first start" alone. A start with an expired token opens the Account tab too, so the daily paste needs no click on the tab; this reading of the design was confirmed in the design session's review of stage 6 (2026-11-27).
    - _Test_: `ui/src/tests/page.test.ts` "has three tabs, Friends, Servers and Account, and no fake friends anywhere"; `ui/src/tests/account.test.ts` "opens at a start whose account cannot work yet, the first start and yesterday's token; Friends at every other start"; `app/src/ipc.rs` "the page names its three tabs"; `core/src/app/tests.rs` "the account tab asks steam for nothing of its own".
  - **1.0, the side rail (owner, 2026-12-15):** the tabs become the rail's items, top to bottom: Friends (two people), Servers (the folded map), Settings (a cog), each a drawn icon 20 px square in a 40 px square; the open page's icon is white, with Steam's blue bar at the window's edge. Settings is the Account tab renamed; it took the player sources from Servers ([02](02-account-and-friends.md) 16, [04](04-maps.md) 10.3). The core's views keep their names, `friends`, `maps` and `account`. The tutorial and the language move from the title bar to the rail's foot, as 32 px square window buttons, with Steam's and GitHub's logo links and the version under them (L9 to L11). _Test_: `ui/src/tests/page.test.ts` "has three pages on the rail, Friends, Servers and Settings, and no fake friends anywhere".
  - Exactly one view is visible.
  - Switching notifies listeners with the new view and the previous one. The Maps view polls only while it is shown.
- L5. A tab's count badge shows how many entries the tab holds, and nothing at zero. **1.0, variant 1:** the count follows the name in the third grey, the active tab's in the second; the Servers tab counts the maps listed, as the Maps tab did. **1.0, the side rail (owner, 2026-12-15):** the count sits at the rail item's top right, 10.5 px bold, and again after the page's name in its head; Settings has none.
- L6. Each tab tool is visible only with its own tab. The Maps status is cut short with an ellipsis rather than pushing the tabs aside. **1.0, variant 1:** the tools are the nickname filter for Friends and the "Prime only" check box for Servers ([04](04-maps.md) 8.4). The status leaves the tab bar for the Servers tab's first line, where a narrow window still cuts it with an ellipsis ([04](04-maps.md) 10.2). The Account tab has no tool (stage 6). _Test_: `ui/src/tests/page.test.ts` "tells the core which tab is open, and shows each tab's tool with it alone", the Account tab's included. **Owner, 2026-11-29:** "Prime only" moves to the Account tab's settings ([02](02-account-and-friends.md) AP-8); the nickname filter is the one tool left. **1.0, the side rail (owner, 2026-12-15):** each page's head holds its tool at the right: the nickname filter on Friends, the status line on Servers, nothing on Settings. _Test_: `ui/src/tests/page.test.ts` "tells the core which page is open, with each page's tool in its own head".
- L7. The tab strip is announced as a tab list, and each tab as a tab with its selected state. The join bar and the update notice are live status regions. **1.0, the side rail (owner, 2026-12-15):** the rail's items are the tab list, each a tab with its selected state and its name as its accessible name. Each item of the rail names itself in a tooltip on hover and on keyboard focus (design/components.md, "Tooltip"): Friends, Servers, Settings, Show Tutorial, Switch Language, the logos' titles of today, and the version's by phase (Part 10). **1.0 (owner, 2026-12-16):** a click on any item of the rail hides its tooltip until the mouse leaves it, as the version's did. _Test_: `ui/src/tests/page.test.ts` "names each rail item in a tooltip on hover and on focus, and by its accessible name, and hides it at a click".
  - **1.0, variant 1:** the state block takes the join bar's place as a polite live status region (_Test_: `ui/src/tests/state.test.ts` "is a live status region, hidden with no join, that keeps its elements and goes after the joined display").
  - **New (owner, 2026-12-15):** the state block shows on Friends and Servers, not on Settings, so Settings fits the window. While a CS2 launch phase shows, it shows on Settings too: the footer's Launch CS2 opens it from any page (_Inferred_ by the main session, 2026-12-15; the design does not say). _Test_: `ui/src/tests/state.test.ts` "is not on Settings, but for the CS2 launch".
- L8. Every word in the footer is 13 px (**1.0, variant 1:** 12.5 px, in the secondary grey, with no dimmed group). The GSI indicator is a coloured dot and a label:

  | State         | Dot    | Label (en)             | Label (ru)             |
  | ------------- | ------ | ---------------------- | ---------------------- |
  | active        | green  | CS2 connected          | CS2 на связи           |
  | waiting       | grey   | Waiting for CS2        | Ждём CS2               |
  | restart       | yellow | Restart CS2            | Перезапусти CS2        |
  | other-account | yellow | CS2 on another account | CS2 на другом аккаунте |
  | unavailable   | red    | GSI off                | GSI выключен           |
  | error         | red    | GSI error              | Ошибка GSI             |
  - Its tooltip explains the state. In "waiting", the tooltip adds "Click to launch CS2."
  - Only "waiting" is a button. Click, Enter (on key down, not on a repeat) or Space (on key up) opens the offer to launch CS2.
  - Neither key reaches the page. In every other state the indicator is plain text and not in the Tab order.
  - Before the first render it reads "GSI" in the waiting style. An unknown state shows the "unavailable" texts.
  - **1.0, the side rail (owner, 2026-12-15):** after the CS2 state, behind a hairline, the current or last server ([04](04-maps.md) 7.7) with its label, the map and score, the check box "Not Prime" and the link Exclude or Return; nothing at the right.
  - **1.0, variant 1 (design/components.md, "Footer"):** the label is plain text in every state, and "Waiting for CS2" ("Ожидание CS2") is followed by the link "Launch CS2" ("Запустить CS2"), which opens the offer with the same keys, neither reaching the page; "Restart CS2" reads "Нужен перезапуск CS2" in Russian. The tooltip no longer adds "Click to launch CS2." ([05](05-cs2-gsi-and-local-steam.md) 6). _Test_: `ui/src/tests/launch.test.ts` "follows Waiting for CS2 with the link Launch CS2, which offers the launch by click or key; no key reaches the page", "keeps every other state plain text, with no link to press".

- L9. The version reads "v" followed by the version number.
  - It is a button that checks for updates (Part 10).
  - Under the mouse it is underlined and brighter.
  - In a development run, or when the core gives no update status, it is a disabled label with no tooltip.
  - **1.0, the side rail (owner, 2026-12-15):** the version sits at the rail's foot, under the logo links, 11 px in the third grey, brighter under the mouse. While a version is on offer it turns green and bold, the only sign of the offer, and a click on it asks the install's question (Part 10). **Since 2026-12-16 (owner):** the tooltip says the offer and asks, and a click updates at once, with no question in the footer.
  - **1.0 (owner, 2026-12-15):** the version's tooltip sits on the footer's line, where the question shows. A click on the version hides it, and it stays away until the mouse leaves the version; while the question shows, the version has no tooltip at all. Before, the tooltip covered the question while the mouse stayed on the version. Since 2026-12-16 every rail item's tooltip hides at a click (L7), and there is no question (Part 10). The version's tooltip comes back, under the mouse, once its phase changes: a check from a click that finds a version shows the offer and its question before a second click can update (review, 2026-12-16). A tooltip hidden by a click from the keyboard comes back when the focus does. _Test_: `ui/src/tests/update.test.ts` "updates at a click on the green version, with no question, its tooltip gone; a double click updates once".
- L10. The update notice sits to the left of the version, outside the dimmed group. It is hidden while there is nothing to say. **1.0, the side rail (owner, 2026-12-15):** the update's text shows in the footer in the CS2 state's place, dot and all, while the user's own steps run, and the current or last server drops its label meanwhile (Part 10). Measured in Edge at 850 px: with the label, the question lacked 146 px and the wait for a join 163 px in Russian.
- L11. The author's links:
  - Steam profile: `steam://openurl/https://steamcommunity.com/id/<owner>`, opened in the Steam client.
  - GitHub profile: `https://github.com/<owner>`, opened in the default browser.
  - Their icons are grey, turn white on hover and rise by 1 px.
  - **1.0, the side rail (owner, 2026-12-15):** both move to the rail's foot as 32 px square window buttons, the logo 18 px, grey and white on hover. Their titles of today are their tooltips (L7). Measured in Edge at 850 px: with the version and the logos in the footer, the footer lacked 5 to 25 px in Russian while CS2 is not running, before any update.
- L12. A hidden `h1` reading "Casual Enjoyer" gives the page its heading.

**Edge cases**

- If the core cannot give the version, the footer reads "vunknown" (see Part 12).
- If GSI never reports, the indicator still renders from the setup status: "waiting" when there is a bridge, "unavailable" without one.

**Stored**

- Nothing. The active tab is not stored.

**Why**

- Tab order: CHANGELOG 0.9.0, "The Maps tab comes before Fake Friends."
- The update notice is kept apart from the dimmed group "so it is not missed".
- All footer words are 13 px: from the font audit of 2026-11-07 and CHANGELOG 0.9.6. Before that, the version was 15.5 px and letter-spaced.
- Only "waiting" is clickable: "The others report something a launch would not fix".
- No key reaches the page from the GSI button: "Space would scroll it, and Enter would go on to press the Launch button the offer moves focus to".

**Code**

- Markup: title bar `index.html:21-70`; content `index.html:71-274`; tabs `index.html:177-202`; footer `index.html:275-321`.
- Layout: `css/layout.css:3-39`, `css/layout.css:49-186`, `css/responsive.css:4-19`, `css/views.css:3-72`.
- Tabs: `src/ui/view-tabs.js:7-73`. Maps polling on tab change: `src/core/app.js:266-269`.
- GSI indicator: `src/ui/gsi-status-indicator.js:11-111`, `css/gsi-status.css:3-69`, texts `src/i18n/locales/en.js:318-340`.
- Version: `src/core/app.js:351-359`, `src/ui/update-notice.js:165-171`, `css/layout.css:80-99`.
- _Test_:
  - `__tests__/gsi-status-indicator.test.js`: "is a button whose tooltip says it launches CS2", "%s opens the offer from the keyboard", "%s stays plain text: no click or key offers a launch".
  - `__tests__/update-notice.test.js`: "a development run, with no updates, shows the version as a label only".

## 3. Visual rules

**What the user sees**

- The app looks like Steam's own dialogs. The user's reference was Steam's "Game Info" window, in the compact variant that resembles the friends list.
- It is dark and flat, with nearly square corners. Steam blue marks the main action, and every other button is grey.
- Text is in Motiva Sans, Steam's typeface, with Russian in Arial, as in Steam.
- There is no emoji and no sign that a font would have to supply from elsewhere.

**Rules**

- V1. Every colour comes from Steam's own stylesheet, `<Steam>\steamui\css\sp.css`, and is never sampled from screenshots. A new colour uses an existing token rather than a new hex value. The current tokens:

  | Token                                                                               | Value                                                                          | Used for                                                                                                    | In sp.css (2026-11-07)   |
  | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------- | ------------------------ |
  | `--bg-dialog`                                                                       | radial glow from the top left, `rgba(74,81,92,.4)` to 0 at 60%, over `#25282e` | page, title bar, footer, overlay and tutorial cards                                                         | yes, the same expression |
  | `--bg-dark`                                                                         | `#25282e`                                                                      | base background                                                                                             | yes                      |
  | `--bg-item`                                                                         | `#1d1f24`                                                                      | rows, cards, account bar and panel                                                                          | yes                      |
  | `--bg-panel`                                                                        | `#23262e`                                                                      | row hover                                                                                                   | yes                      |
  | `--text-primary` / `--text-secondary`                                               | `#dcdedf` / `#8b929a`                                                          | text                                                                                                        | yes                      |
  | `--blue-primary`                                                                    | `#1a9fff`                                                                      | links, focus frame, active tab, bars                                                                        | yes                      |
  | `--button-primary-gradient`                                                         | `linear-gradient(to right, #47bfff 0%, #1a44c2 60%)`                           | main action                                                                                                 | yes, the same expression |
  | `--button-secondary` / `-hover`                                                     | `#3d4450` / `#464d58`                                                          | other buttons, tab counts                                                                                   | yes                      |
  | `--button-text`                                                                     | `#dfe3e6`                                                                      | button text                                                                                                 | yes                      |
  | `--button-disabled`                                                                 | `#2e3136`, text 50% white                                                      | buttons that cannot be pressed                                                                              | yes                      |
  | `--red-primary`                                                                     | `#de3618`                                                                      | Close on hover, invalid field, error line                                                                   | yes                      |
  | `--steam-in-game` (= `--green-primary`)                                             | `#59bf40`                                                                      | free slot, on the server, GSI active                                                                        | yes                      |
  | `--steam-online`                                                                    | `#6dcff6`                                                                      | joining, "you're here"                                                                                      | yes                      |
  | `--steam-gold`                                                                      | `#d2b76a`                                                                      | Prime tags                                                                                                  | yes                      |
  | `--border-color`                                                                    | `#32353c`                                                                      | rules between parts                                                                                         | yes                      |
  | `--red-light`, `--red-dark`, `--green-dark`, `--yellow-primary`, `--purple-primary` | `#ff4444`, `#c0392b`, `#1e8e2e`, `#f1c40f`, `#a259f7`                          | error titles and expired token; invalid and valid field focus; warnings and GSI restart; the "missing" join | **no**                   |
  | hex values outside the tokens                                                       | `#c9a3ff` (the "missing" label), `#cfe3ff` and `#8ff09c` (step numbers)        |                                                                                                             | **no**                   |

  The "in sp.css" column comes from a search of the file on this PC (5,255,274 bytes, dated 2026-10-14), made on 2026-11-07 for this spec. The code comment says the palette was "read from the Steam client's steamui/css/sp.css". That holds for most tokens, but not for the rows marked "no".

  **1.0, variant 1 (owner, 2026-11-26):** the table above is 0.9.7's. 1.0's colour tokens are exactly those of `design/tokens.json`: `--ground` `#25282e`, `--hair` 10% white, `--edge` 20% white, `--text` `#dcdedf`, `--text-2` `#8b929a`, `--text-3` `#67707b`, `--button` `#3d4450`, `--button-off` `#2e3136`, `--join` (the gradient above), `--blue` `#1a9fff`, `--in-lobby`, `--chip-on`, `--online` `#6dcff6`, `--red` `#de3618`, `--yellow` `#ffc82c`, `--green` `#59bf40`, `--red-text` `#ef806c`, `--gold` `#d2b76a`. Beside them only the button texts `#dfe3e6` and 50% white, Steam's grey-button hover `#464d58`, white, and Steam's menu shadow. Every colour the styles write occurs in sp.css, and no colour is mixed in the page (`color-mix()` is refused).
  - 0.9.7's states without a token took the nearest: the "missing" join's purple and the warnings' `#f1c40f` became `--yellow`, the error red `#ff4444` became `--red-text`, the fields' darker focus colours became `--red` and `--green`.
  - _Test_: `scripts/colors.test.mjs` "every colour of the page's styles is one of Steam's own" (against Steam's sp.css on this PC, skipped without it), "the page mixes no colours of its own"; `ui/src/tests/style.test.ts` "names the design's colours as its tokens, and no others".

- V2. Rows and cards are flat `--bg-item` boxes on the dialog background, one step darker than the dialog "so a long list stays apart".
  - Corner radius is 2 px for buttons and fields, 3 px for rows and bars, and 4 px for panels and cards.
  - Nothing has a shadow except the overlay and tutorial cards.
  - **1.0, variant 1:** rows, bars, panels and cards have no box at all: no background, border or shadow, on the one ground (L2). List rows are 52 px high and 4 px apart. Corners are 2 px for controls (buttons, fields, avatars, check boxes) and 4 px for the tutorial's card, which alone is lifted, with Steam's menu shadow and no scrim; dots and spinners are circles. The launch offer's card went in stage 3 of design/plan.md: its phases are in the state block ([05](05-cs2-gsi-and-local-steam.md) 10.4). Map chips will take 14 px with the lobby.
  - **1.0, the side rail (owner, 2026-12-15):** the lobby's chips go, and their 14 px with them. The lobby maps window is the second lifted card: radius 4, Steam's menu shadow, over the whole window dimmed by `shade` rgba(0, 0, 0, 0.5) ([09](09-lobby.md) LB-16). List rows are one line, 40 px high, 4 px apart; the player sources' rows and the key's keep two lines, 52 px ([02](02-account-and-friends.md) 13). _Test_: `ui/src/tests/style.test.ts` "rounds controls by 2 and the lifted cards by 4, and nothing else", "draws every list row on one line, 40 high, the name cut past 230 and the line after it"; `ui/src/tests/servers.test.ts` "keeps the player sources' rows and the key's on two lines, the pool's question on one".
- V3. Buttons have no lift and are 13.5 px medium weight.
  - The primary button is Steam's gradient: 330% wide at position 25%, sliding to 0% on hover, solid `#1a9fff` while pressed.
  - Secondary buttons are grey and a shade lighter on hover. Waiting, Cancel and the rest are grey, so blue means "join now".
  - A disabled button is `#2e3136` with half-white text, "as Steam's unavailable Play button".
- V4. One size for every long button: 144 x 32 (`--button-width` 9rem, `--button-height` 2rem). One size for every square button: 32 x 32 (`--icon-button-size`).
  - The width fits the longest label, "Загрузить друзей" (124 px in Arial).
  - A label that does not fit widens the token for all long buttons; no single button grows.
  - Text fields are 32 px tall, so a field and its button line up.
  - Long: action, ghost and tutorial buttons, and the title bar's Tutorial. Square: icon buttons, the window buttons, the language button, and the fake friend's remove button. When the remove button asks "Remove?", it takes the long size.
  - Not buttons in this sense: text links, tabs, the Prime-only check box, the footer version and the GSI badge.
  - **1.0, the side rail (owner, 2026-12-15):** the rail's page items are tabs, not buttons, so they keep no button size; the tutorial, the language and the logo links at its foot are square window buttons.
- V5. The title bar's buttons are transparent with grey icons. On hover they turn white with an 8% white shade, and Close turns Steam red.
  - **1.0, variant 1:** the bar is 40 px high: the name at the left, 13 px regular in the secondary grey; at the right four square window buttons in the secondary grey: the language, the tutorial (the drawn question mark, its name read out but not drawn), minimise, close. The hover shade is `--hair`.
  - **1.0, the side rail (owner, 2026-12-15):** the bar keeps minimise and close; the language and the tutorial keep their look at the rail's foot. The rail's tooltip is Steam's button grey `#3d4450` with 12.5 px text, lifted by a shadow in `rgba(0, 0, 0, 0.5)` (`--shade`), both in `sp.css`.
- V6. Links have one look, for `<a>` and for link buttons alike: Steam blue, 13 px, no underline until hovered.
  - A disabled link is at 50% opacity (**1.0, variant 1:** in `--text-3`, since no colour is mixed).
  - Links that throw data away ("Clear") are grey, tinted red on hover, and bold red once armed.
- V7. Status words use the colours of Steam's friends list:
  - green for a free slot and "on the server";
  - blue for joining and for wherever the user already is;
  - grey for full;
  - dimmed for a finished match.
  - The avatar frame repeats the row's colour.
  - **1.0, variant 1 (design/spec-changes.md, 07 §3):** status colours live only in the state block's steps: red waiting, yellow connecting, green on the server. Rows carry no status word and no frame. Steam's online blue marks the user's own place: "same server", "current server", "current map". Steam blue (`--blue`) marks Join, links, the active tab, a check box that is on, and a spinner's arc. A finished match is in the line's grey (_Test_: `ui/src/tests/style.test.ts` "draws the steps' tracks: not reached on hair, done grey, the current one red, yellow or green", "turns nothing else a status colour: not the title, the names, the avatars or the rows").
- V8. Text fields are a 25% black shade with no border, and take a Steam-blue border on focus.
  - Valid, invalid and expired-token fields get green, red and yellow borders.
  - **1.0, variant 1:** fields are outlined, 1 px in `--hair` on the ground, blue on focus; valid, invalid and expired keep green, red and yellow outlines with no tint.
  - Password fields are letter-spaced.
- V9. Typography: the page has one font stack, `"Motiva Sans", Arial, Helvetica, sans-serif`. It is one of Steam's own stacks (sp.css uses it 76 times; its most common stack is the same without Arial).
  - Only `body` names the stack, and everything else inherits it.
  - Buttons and form controls do not inherit by default, so they must be told to (`font: inherit` or `font-family: inherit`).
- V10. Motiva Sans ships with the app in four faces: 400, 400 italic, 500 and 700.
  - There is no 600 face, so weight 600 takes the Bold.
  - The styles may ask only for weights 400, 500, 600 and 700.
  - The files load locally and block until loaded, so no fallback text flashes and no network is used.
- V11. Motiva Sans has no Cyrillic. Russian text draws in Arial, while Latin letters and digits stay in Motiva Sans, exactly as Steam does.
  - Arial has only two weights: 500 renders regular and 600 renders bold.
- V12. Every character the app shows must exist in all shipped Motiva faces, Cyrillic aside. A sign the fonts lack is drawn instead of typed:
  - the check for a step done and for "on the server" is the Material "check" icon, used as a mask in the current text colour;
  - the map list's triangles are CSS borders, rotated when a map is open;
  - the status dots (account bar, GSI) are CSS circles;
  - the Prime-only tick is a CSS border shape.
  - Icon alt texts are exempt, since they show only if an icon fails to load.
- V13. No emoji anywhere. This covers:
  - every locale string;
  - every tutorial step: its title and content, no icon field, and no picture in the modal;
  - every file under `src/` and `css/`, and the page.
- V14. The keyboard focus frame: every button, every link with an address, and every element acting as a button shows a 1.5 px Steam-blue outline, 1 px outside it.
  - The frame appears only when the element is reached by keyboard (`:focus-visible`), never after a mouse click.
  - Text fields show their blue border on any focus.
- V15. Sizes in px:

  | Text                 | Size |
  | -------------------- | ---- |
  | row names            | 14.5 |
  | row details          | 12.5 |
  | tabs                 | 15   |
  | card title           | 14.5 |
  | card text and links  | 13   |
  | card lists and notes | 12.5 |
  | footer, all of it    | 13   |

  The title bar's title is bold, secondary grey, about 17 px, and letter-spaced by 1 px.

  **1.0, variant 1:** the title bar's name is 13 px regular; the footer is 12.5 px; tabs stay 15 px regular, 24 px apart, with only the active tab underlined (2 px blue) and its count after the name. The card's sizes give way to the notice's: its line 14 px medium, its sentence, a help's sections and their links 13.5 px (N1, N4).

- V16. Motion:
  - colour changes take 0.18 s;
  - spinners turn once a second;
  - the tutorial's highlight glows on a 3 s cycle;
  - the update bar's width eases over 0.3 s.
- V17. Scrollbars are hidden, and the page scrolls by wheel and keyboard (_Inferred_ from the CSS, not looked at).
- V18. Tooltips are the platform's native ones, from `title` attributes. Windows draws them in its own font and style, outside these rules (_Measured_ 2026-11-07).
- V19. The app icon is greyscale, "so the app is not taken for the game" (CHANGELOG 0.9.0).

**Assets**

| Folder or file      | Contents                                                                                                                                                                                                                                                       |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets/fonts/`     | `MotivaSans-Regular.ttf` (400), `MotivaSans-RegularItalic.ttf` (400 italic), `MotivaSans-Medium.ttf` (500), `MotivaSans-Bold.ttf` (700). Plau's 2012/2017/2020 set: 520 characters, no Cyrillic. Only these four ship; the folder holds no other file.         |
| `assets/icons-svg/` | Material Symbols, outline 24 dp, black: `check`, `close`, `help`, `minimize`, `refresh`. Also `keep.svg`, a 24 x 24 pin with its own path. They are tinted by CSS filter chains (on the bars and buttons) or used as a mask in the current colour (the check). |
| `assets/logo-svg/`  | `github-mark-white.svg` and `steam-white.svg`, for the footer links.                                                                                                                                                                                           |
| `assets/icon.ico`   | Nine 32-bit images: 16, 24, 32, 48, 64, 72, 96, 128 and 256 px.                                                                                                                                                                                                |

- **1.0, variant 1 (2026-11-28):** `assets/icons-svg/` holds the design's drawn icons (`check.svg`, `chevron-down.svg`, `chevron-right.svg`, `info.svg`, `offline.svg`, `search.svg`, `warning.svg`, `keep.svg`) beside Material's `close`, `help` and `minimize`. Material's `check` and `refresh` went once nothing drew them.

**Edge cases**

- The 2026-11-07 font audit (_Measured_) had Chromium report the fonts behind each text in a hidden window, over 15 screens in both languages. Four signs had gone to other Windows fonts:
  - the check mark (U+2713) to Segoe UI Symbol;
  - the triangles (U+25B8, U+25BE) to Cambria Math;
  - the no-break hyphen (U+2011) in the Russian help's "e-mail" to Times New Roman;
  - the account bar's dot (U+25CF) to Arial.
  - All four were fixed in 0.9.6 (commit d421caf). The Russian help now says «по почте» instead.
- The same audit found that a `<button>` takes the page's font only when told to.

**Stored**

- Nothing.

**Why**

- _User decisions_, from steam-ui-style:
  - 2026-11-03: the compact, friends-list-like variant («вариант В»).
  - Not separately dated in the same note: colours from Steam itself, and one fixed size for long buttons and one for square ones: «кнопки прямоугольные должны быть фиксированного размера, как и квадратные своего фиксированного размера».
  - 2026-11-05: Steam's standard fonts, no emoji anywhere (the tutorial included), and help cards in the app's one style.
  - 2026-11-06: ship Motiva Sans, asked after the user had been told the licence terms. Decision: «как у Steam», Latin in Motiva Sans and Cyrillic in Arial. Other fonts are not to be offered again unless the user asks (free Cyrillic fonts were compared that day).
- The reason recorded: the user felt the earlier design had lost its coherence, and matching Steam exactly with uniform sizes restores it.
- _Measured_ 2026-11-06 on the Steam store (`?l=russian`, letters only): `'Motiva Sans', monospace` measured exactly like `monospace`, and the store's `'Motiva Sans', sans-serif` exactly like Arial. So Steam itself draws Cyrillic in Arial.
  - An earlier claim that Steam draws Cyrillic in Motiva Sans was wrong: that test's samples contained spaces, which Motiva Sans does have.
- Licence (steam-ui-style): Motiva Sans is a commercial typeface (Rodrigo Saiani for Plau), and Valve uses it under its own licence. Shipping it in the installer or the public repository would need an app or embedding licence. Steam's own font files are not to be fetched for the app. See Part 12.
- Difference from the notes: steam-ui-style first says the app ships no italic. The code now ships a 400 italic face, used by the launch overlay's hint, and the code wins.

**Code**

- Tokens: `css/variables.css:26-35`, `css/variables.css:112-115`, `css/variables.css:151-200`, `css/variables.css:207-217`.
- Buttons, sizes, links and the focus frame: `css/unified-buttons.css:30-133`, `css/unified-buttons.css:135-185`, `css/unified-buttons.css:187-195`.
- Fonts: `css/fonts.css:1-38`, `css/styles.css:3-4`, `css/base.css:17-33`.
- Drawn signs: `css/status.css:16-28`, `css/account.css:57-72`, `css/account.css:160-168`, `css/views.css:113-129`, `css/views.css:176-196`. Hex values outside the tokens: `css/status.css:42`, `css/account.css:152`, `css/account.css:157`.
- Fields: `css/forms.css:4-79`.
- _Test_:
  - `__tests__/fonts.test.js`: "every face is Motiva Sans in a TrueType file that ships with the app", "the font files are all used, and packed into the build", "the stylesheet loads the fonts before anything uses them", "the weights the styles ask for are 400, 500, 600 or 700, which the faces cover".
  - `__tests__/font-coverage.test.js`: "the fonts are read: Motiva Sans has Latin, digits and signs, no Cyrillic", "every character of the %s locale is in the app's fonts", "no other file the app ships shows a character outside its fonts".
  - `__tests__/no-emoji.test.js`: "no %s locale string carries an emoji", "the %s tutorial names and explains every step in words only", "no file the app ships carries an emoji".

## 4. Languages

**What the user sees and can do**

- The app speaks English and Russian.
- A square button at the left of the title bar shows the current language, "EN" or "RU". Its tooltip is "Switch Language" or «Сменить язык». **1.0, the side rail (owner, 2026-12-15):** the button moves to the rail's foot, under the tutorial, and its tooltip is the rail's (Part 2, L7).
- A click switches to the other language at once, without a restart. Everything on screen re-renders in the new language, including an open card, the tutorial, the update notice and the launch overlay.

**Rules**

- I1. There are two languages, `en` and `ru`. Any other value means `en`.
- I2. The language at start is the first of:
  1. `language` in settings.json;
  2. `app_language` in the page's local storage;
  3. the system language: `ru` if it starts with "ru", otherwise `en`.
- I3. A switch saves the new language to settings.json (`language`) and to local storage (`app_language`).
  - Local storage is also written whenever the language changes at start, as from the built-in English to Russian.
  - settings.json is written only by the user's switch.
- I4. `t(key, params)` resolves a dotted key and replaces each `{name}` with its parameter.
  - A parameter that is not given becomes empty.
  - A missing key, or a key that holds no string, gives an empty text, silently.
- I5. `tPlural(key, count, params)`: the key holds one form per plural category of the language, chosen by the platform's plural rules.
  - English has `one` and `other`. Russian has `one`, `few`, `many` and `other`.
  - A missing category falls back to `other`, then to an empty text.
  - `{count}` is filled in. A key without forms gives an empty text.
  - The two plural keys today: `mapFinder.servers` and `mapFinder.searchingAmong`. The Russian forms after «среди» are genitive: «ищем среди 1 игрока», «ищем среди 3 игроков».
- I6. Texts reach the DOM in two ways:
  - Static markup. An element names its key in `data-i18n` and its target in `data-i18n-attr`: `text` (the default), `title`, `placeholder` or `html`.
    - It may name a second key and target (`data-i18n-second`, `data-i18n-attr-second`) and JSON parameters (`data-i18n-params`).
    - One pass applies them all at start and on every switch, and sets the document title.
  - Code-built UI. Each module calls `t()` or `tPlural()` as it renders, and re-renders itself on the language change. This covers rows, cards, the tutorial, the update notice, the GSI indicator, the launch overlay and the Maps view.
- I7. A locale string may contain markup: 11 of the 281 English strings do (`<br>`, `<strong>`, the launch spinner). Those are inserted as HTML. Text from Steam users (names, statuses, scores) is always escaped.
- I8. Number and date formats:
  - counts use the language's thousands separator: "19 510" in Russian, "19,510" in English;
  - dates are dd.mm and times are 24-hour, in both languages.
- I9. Every text the user sees comes from both locale files (CONTRIBUTING).
- I10. The Russian texts address the user with «ты». This is an observation of the 0.9.7 texts.
  - **1.0, variant 1 (owner, 2026-11-25 to 11-27; design/README.md, "Plain, impersonal copy"):** the Russian texts are impersonal: no «мы», «ты» or «вы», and no imperative in hints or the tutorial. The tutorial follows from stage 9 of design/plan.md; until then its old texts keep «ты».
- I11. Both locales hold the same 279 keys, in 15 groups. The string counts are 281 in English and 285 in Russian, because the plural keys hold 2 forms in English and 4 in Russian:

  | Group         | Keys | What                                                         |
  | ------------- | ---- | ------------------------------------------------------------ |
  | common        | 13   | title, window buttons, tutorial buttons, language switch     |
  | index         | 11   | static page texts                                            |
  | notifications | 26   | close, the private-list warning, the launch overlay's phases |
  | help          | 29   | the SteamID and token/key help cards                         |
  | friends       | 9    | fake friend form and removal                                 |
  | views         | 5    | tab names, empty views                                       |
  | account       | 20   | account bar and panel                                        |
  | join          | 13   | row status labels                                            |
  | joinBar       | 5    | the join bar                                                 |
  | mapFinder     | 70   | the Maps view (2 plural keys)                                |
  | update        | 17   | the footer's update texts                                    |
  | gsi           | 13   | GSI labels and tooltips                                      |
  | errors        | 9    | Steam and network errors                                     |
  | validation    | 9    | field and profile-link messages                              |
  | tutorial      | 30   | the ten steps                                                |

  This was counted on 2026-11-07 for this spec. No test guards that the two locales match.

**Edge cases**

- A switch while friends are loading puts the button's "Load friends" label back over "Loading..." (the markup's second key).
- A switch with the tutorial open re-shows the current step in the new language, without replaying the step's transitions (Part 5).
- A switch with an error card open tells the same error again in the new language.
- A switch with the launch overlay up re-renders the overlay. **1.0, variant 1:** a switch draws the launch's phase in the state block again (_Test_: `ui/src/tests/launch.test.ts` "says the same in Russian, as the design words it, and redraws at a language switch").
- A system language of Ukrainian, Belarusian or Kazakh gives English.

**Stored**

- `language` in settings.json: `"en"` or `"ru"`, present only after a switch.
- `app_language` in local storage.

**Why**

- Russian arrived in 0.5.2, with switching "without a restart".
- The user's decision of 2026-11-07 (v1-rewrite-plan): the PR #16 checklist becomes 1.0 tests. One of its items is "a language switch with the overlay up".
- Plural forms per category: `i18n-manager.js:68-75`.

**Code**

- Module: `src/i18n/i18n-manager.js:7-128` (start `97-108`, switch `86-95` and `117-120`, saving `49-53` and `110-115`).
- DOM pass: `src/i18n/dom-i18n.js:7-85`.
- Wiring: `src/core/app.js:89-91`, `src/core/app.js:154-162`, `src/core/app.js:255-264`.
- Locales: `src/i18n/locales/en.js`, `src/i18n/locales/ru.js`, `src/i18n/locales/index.js:7-10`.
- Formats: `src/ui/map-finder-view.js:47-51`, `src/ui/map-finder-view.js:596-600`, `src/ui/map-finder-view.js:814-818`, `src/ui/account-view.js:22-27`.
- Escaping: `src/utils/dom-utils.js:40-59`.
- _Test_:
  - `__tests__/i18n-plural.test.js`: "ru: %i servers is «%s»", "ru: after «среди» the noun takes the genitive", "en: one and other", "a key without forms gives no text".
  - `__tests__/core-utils.test.js`: "every error code has a text of its own in both languages".
  - `__tests__/update-notice.test.js`: "a language switch keeps the notice, in the other language".

## 5. Tutorial

**What the user sees and can do**

- The tutorial opens by itself on a first start, and from the Tutorial button at any time.
- A floating card walks through ten steps. It shows the step's title, "N of 10" with a progress bar, the text, and three buttons: Skip Tutorial, Previous and Next (Finish on the last step).
- The control a step talks about glows blue.
- Keys: Enter goes on, Backspace goes back and Esc skips, except while the user is typing in a field.
  - **1.0, the side rail (owner, 2026-12-15; design/components.md, "Tutorial card"):** the right arrow goes on, finishing on the last step, the left arrow goes back, and Esc skips, still except while typing in a field. Enter and Backspace are no longer taken: Enter presses the focused button, and the keyboard stays on the same button of the next step's card, or on Next where Back is off. A held arrow walks one step, and an arrow with Alt, Ctrl or the Windows key is left to the browser. The keys line draws each key as a cap, at least 22 x 20 with a 1 px `edge` outline, radius 2, 11 px bold `text-2`: the arrows drawn 12 px square, named "Left arrow" and "Right arrow" for screen readers, and Esc in letters, each followed by its word, "back", "next", "skip" ("назад", "дальше", "пропустить"), 12 px `text-3`; no typed arrow signs (V12). _Test_: `ui/src/tests/tutorial.test.ts` "walks with the arrows, leaves Enter and Backspace to the page, stops with Esc, and a second start does nothing", "walks the fourteen steps on their tabs, outlining each target, and leaves Friends at its end", "keeps the keyboard on the card's button from step to step"; `ui/src/tests/style.test.ts` "draws the tutorial's key caps: 22 x 20, an edge outline, 11 bold, the arrows drawn 12".

| #   | Step (index)     | Title (en)                | Points at                                   | What happens                                                 |
| --- | ---------------- | ------------------------- | ------------------------------------------- | ------------------------------------------------------------ |
| 1   | WELCOME (0)      | Welcome to Casual Enjoyer | nothing: centred                            | The key hint                                                 |
| 2   | CREDENTIAL (1)   | Steam token               | the "Token or API key: how to get one" link | A click on the link opens the token help and goes to step 3  |
| 3   | TOKEN_PAGE (2)   | Get Steam Web API Token   | the token link inside the help card         | The tutorial opens the help card; leaving the step closes it |
| 4   | PASTE_TOKEN (3)  | Paste Token               | the token field                             |                                                              |
| 5   | LOAD_FRIENDS (4) | Load friends              | Load friends                                | A click loads the real list                                  |
| 6   | FILTER (5)       | Filter Friends            | the nickname filter                         |                                                              |
| 7   | FRIENDS_LIST (6) | Friends List Display      | the friends list, card above it             | A made-up friend heads the list from here on                 |
| 8   | JOIN (7)         | Join to Friend Game       | the first row's Join, the made-up friend's  | A click goes on and starts no join                           |
| 9   | CONNECTION (8)   | Connection Process        | the row's status label, not glowing         | The made-up row shows Cancel; its label cycles               |
| 10  | DONE (9)         | Tutorial Complete!        | nothing: centred                            | "GitHub Releases" copies the releases page address           |

**1.0, variant 1:** step 9 points at the made-up row's second line, since the row's status label went with the state block ([03](03-joining.md) 11). Its button cycles: Cancel, Cancel, then Join off with "same server". Stage 9 of design/plan.md rewrites the steps.

**1.0, variant 1, stage 9 (2026-11-28; design/texts.md, "Tutorial"):** eleven steps, impersonal, with the lobby in place of the token help's three steps and the connection's:

| #   | Title (en)             | Points at                                                  | Tab     | What happens                                   |
| --- | ---------------------- | ---------------------------------------------------------- | ------- | ---------------------------------------------- |
| 1   | Casual Enjoyer         | nothing: centred                                           | Account |                                                |
| 2   | Steam token            | the setup's steps                                          | Account |                                                |
| 3   | Friends                | Load friends                                               | Account | A click loads the real list                    |
| 4   | Join                   | the made-up friend's Join                                  | Friends | A click goes on and starts no join             |
| 5   | The lobby              | the made-up friend's in-lobby square                       | Friends | A click goes on and adds nobody                |
| 6   | Lobby maps             | the chips                                                  | Friends | A chip's click changes nothing                 |
| 7   | Start search           | Start search                                               | Friends | A click goes on and starts no search           |
| 8   | Wait on another server | the check box in the settings (02 AP-8; owner, 2026-11-29) | Account | A click goes on and changes nothing            |
| 9   | Steps                  | the state block's steps                                    | Friends |                                                |
| 10  | Error dialogs          | nothing: centred                                           | Friends | The note on holding Esc in CS2                 |
| 11  | Done                   | nothing: centred                                           | Friends | "GitHub Releases" copies the releases' address |

**1.0 (owner, 2026-12-15):** step 2 is "Steam API key" / "The API key page opens in Steam; everything on it goes into the field." ("Ключ Steam API" / "Страница ключа API открывается в Steam; всё её содержимое — в поле."), as the setup now leads to the key ([02](02-account-and-friends.md) §1). _Test_: `ui/src/tests/tutorial.test.ts` "walks the fourteen steps on their tabs, outlining each target, and leaves Friends at its end".

- **1.0, a fuller tutorial (owner, 2026-12-15):** step 1 says what the tour covers. Step 2 walks a first key: Open in Steam, any name as the domain with localhost as an example, the terms, a possible confirmation in the Steam Mobile app (Steam Guard, [06](06-steam-web-api.md) §1.1), the page copied whole into the field; the key stays on this computer, encrypted by Windows for this Windows user (S4), and goes only to the Steam Web API. Step 3 says that with a key the friends list must be public at least while it loads, and that without a public list friends are added under "Custom friends" ([02](02-account-and-friends.md) §15). Step 4 adds the row shown but blocked, step 5 that a second click takes a member out, step 7 Start search and Stop. Lines break where the texts in design/texts.md have `<br>`. _Test_: `ui/src/tests/tutorial.test.ts` "walks a first key step by step and says where friends come from without a public list".
- The card follows design/components.md, "Tutorial card": "N из 14" (12 before the settings moved to the end, 2026-12-16) over its blue track, the title, the text, the keys line in `text-3` on every step, then Пропустить, Назад and Дальше (Готово on the last) at the right.
- **1.0, the lobby and the map square (owner, 2026-12-16; design/texts.md, "Tutorial: the lobby and the map square"):** twelve steps. Step 5 says what the lobby does and that it is meant for friends who all run the app, each adding the others and checking the same maps, every app finding the same server by the same rule without talking to the others; a member without the app counts where they play and never moves (09 LB-2). Step 7 says the user counts as a member and that a tie moves only toward the lower server id. A new step 9, "Join on a lobby map", after Wait on another server, points at the made-up friend's map square (02 JC-4) and says it joins once, on one of the lobby maps on Valve's servers, waiting with no time limit; a click on it goes on and starts nothing. Steps 9 to 11 of before are 10 to 12. Step 3 points at Refresh friends where Load friends is hidden, the setup closed with friends loaded (by Close during the tutorial); it pointed at nothing then. On a first start no lobby map is checked, so step 9 points at the square shown off, "No lobby map is checked"; a click on it does nothing, and Next or the right arrow goes on, as on steps 6 and 7. _Test_: `ui/src/tests/tutorial.test.ts` "points step 8 at the map square shown off on a first start". _Test_: `ui/src/tests/tutorial.test.ts` "puts the made-up friend first on step 8, where the map square goes on and reaches nobody", "says the lobby is for friends who all run the app, how its server is chosen, and points step 3 at Refresh once friends are loaded".
- **1.0, the settings at the end (owner, 2026-12-16; design/texts.md, "Tutorial: the settings at the end"):** fourteen steps. The settings come after the joins, not between them: "Wait on another server" leaves its place before the map square, so the map square is step 8, Steps 9 and Error dialogs 10. Then three steps on Settings: 11, "Search settings", outlines the Search section and names its three check boxes, all on by default, each with what it does ([02](02-account-and-friends.md) AP-8); 12, "Player sources", outlines that section and says what it is for: Steam lists no casual servers, so the app finds them through players it knows, and the Servers tab, joins by map and the lobby's search rest on it; it names the pool, the friends of pool players and the friends of friends, and that the last two are read with "Read lists" on a Steam Web API key ([04](04-maps.md) §4, §9); 13, "Custom friends", outlines that section and says the people added there count as friends everywhere ([02](02-account-and-friends.md) §15). Done is step 14. A step's section comes into view on the scrolling page, and where the card fits neither under nor over it, the page scrolls as far as it needs and can so that it does (T3). _Test_: `ui/src/tests/tutorial.test.ts` "scrolls the target's page to make room under or over a target the card would cover, as far as the page goes". Its check boxes are not the step's target: a click on one neither goes on nor reaches the core; only a click on the target itself goes on. While the tutorial runs, the sources' Read lists and Clear do nothing, as the custom friends' Add and Remove do not (02 CF-8): step 12 outlines them, and a click there would read lists on the user's key or clear the pool (owner, 2026-12-16). _Test_: `ui/src/tests/servers.test.ts` "lets the sources' Read lists and Clear do nothing while the tutorial runs". _Test_: `ui/src/tests/tutorial.test.ts` "shows the settings after the joins: the search's check boxes, the player sources and the custom friends, a box's click doing nothing", "walks the fourteen steps on their tabs, outlining each target, and leaves Friends at its end".
- **1.0, the player's voice (owner, 2026-12-16; design/texts.md, "The tutorial speaks to the player"):** every step speaks to the player as "you" ("ты"), in plain words, not of "the user"; in Russian the mode is "обычка", as everywhere on the page. _Test_: `ui/src/tests/tutorial.test.ts` "walks a first key step by step and says where friends come from without a public list".
- The made-up friend heads the list on steps 4 and 5 only (**2026-12-16:** and on the map square's step, 8 since the settings moved to the end); 0.9.7's step 9 cycle of his row goes, since the steps are now the state block's.
- While the tutorial runs, clicks on the lobby's controls (chips, the in-lobby squares, Start search, Stop, the check box) tell the core nothing, on every step; a click on the step's own target goes on. Clicks in the friends list do nothing from step 4 on, except Join on step 4, the square on step 5 and the map square on step 9 (2026-12-16; step 8 since the settings moved to the end, the same day), which go on.
- The token help card of 0.9.7's steps 2 and 3 is no longer opened by the tutorial.
- **1.0, the side rail (owner, 2026-12-15; design/texts.md, "Tutorial"):** step 6 points at "Change maps" in the state block's capital line, as the chips went ([09](09-lobby.md) LB-16). A click on it goes on and opens nothing; while the tutorial runs, the link opens nothing on any step. On a first start, before the key, the step points at the link shown off ([09](09-lobby.md) LB-16; owner, 2026-12-15); a click on it does nothing then, and Next or the right arrow goes on, as on step 7 while Start search is off. _Test_: `ui/src/tests/tutorial.test.ts` "points step 6 at Change maps shown off on a first start, before the key". Its text ends with "The maps are chosen through "Change maps"." ("Карты выбираются по ссылке «Изменить карты».").
- **1.0, the side rail (owner, 2026-12-15):** the steps that showed the Account tab, 1 to 3 and 8, show Settings, which took its place (since 2026-12-16 the steps on Settings are 1 to 3 and 11 to 13). Step 11 (step 14 since 2026-12-16) reads "The tutorial opens again from the question mark at the foot of the side rail." ("Обучение снова открывается знаком вопроса внизу боковой панели."). _Test_: `ui/src/tests/tutorial.test.ts` "shows the current step again in the new language".
- _Test_: `ui/src/tests/tutorial.test.ts`.

**Rules**

- T1. A start from the Tutorial button shows the Friends tab first. Starting opens the account panel, because the first steps point into it. A start while the tutorial runs does nothing.
  - **1.0, variant 1, stage 6:** starting opens the Account tab with its setup open for editing. **Stage 9:** steps 1 to 3 show it, since steps 2 and 3 point into the setup; Join, step 4, and every step after it show the Friends tab. **2026-12-16:** but for steps 11 to 13, on the search's check boxes, the player sources and the custom friends, which show Settings. _Test_: `ui/src/tests/tutorial.test.ts` "walks the fourteen steps on their tabs, outlining each target, and leaves Friends at its end".
- T2. The first start of the app starts the tutorial by itself. "First start" means settings.json gives nothing.
  - Nothing records that the tutorial was seen. Any later write to settings.json (credentials, language, a fake friend, Prime only) ends the automatic starts.
  - **Decision (owner, 2026-11-07), 1.0:** the settings remember that the tutorial was finished or skipped, as `tutorial_done: true`. It starts by itself while that mark is missing, whatever else the file holds.
- T3. Placing the card:
  - below its target, 10 px away, kept 20 px from the window's edges;
  - above the target if it does not fit below;
  - otherwise beside the target, right first, then left;
  - otherwise vertically centred;
  - with no target, centred in the window.
  - **1.0 (owner, 2026-12-16):** where the card fits neither under nor over its target, the target's page scrolls first, as far as it needs and can, so that it does: under is tried first, and the target's top stays inside the page with room for its ring. _Test_: `ui/src/tests/tutorial.test.ts` "scrolls the target's page to make room under or over a target the card would cover, as far as the page goes".
  - Step 7 is forced above the list. **1.0, stage 9:** no step is forced; 0.9.7's list step went.
  - The card follows its target as the page changes: on resize and DOM changes, throttled to about 16 ms with a 100 ms debounce, and moves with a 0.3 s ease.
  - It is 504 px wide: three long buttons plus their gaps.
  - **1.0, the side rail (owner, 2026-12-15):** the 20 px at the left are kept from the side rail, not from the window's edge, as the rail is drawn over the card. Before this, step 6's card, under "Change maps" near the rail, lost its left 36 px under it. _Test_: `ui/src/tests/tutorial.test.ts` "goes below its target, else above, else beside, and centres with none".
- T4. The highlight raises the target above the page and pulses a blue ring on a 3 s cycle. A link or label glows as one box.
  - **1.0 (owner, 2026-12-16):** the ring of a zone of the window (the setup's steps, the state block's steps, a settings row) stands 3 px away from it; a button's stays tight against it, as the owner wanted on seeing both. An outline 2 px wide with that offset, its colour pulsing. The scrolling pages keep 6 px of room for it (below). _Test_: `ui/src/tests/style.test.ts` "rings a button tight and a zone of the window a little away, and keeps room for the ring at the scrolling pages' edges, so it is not cut".
  - **1.0 (owner, 2026-12-16):** the ring shows whole. The scrolling pages, the friends list and Settings, clipped it where a row's button or a full-width row meets their edge (Join, the check box of the old step 8); they keep 4 px of room for it inside their edges and take it back outside, so nothing else moves; at the foot they keep the room inside only, as the footer would cover the ring there (review, 2026-12-16). A target at the very foot of a page that scrolls was not scrolled into view then; since 2026-12-16 a step's target comes into view (§5, T3). _Test_: `ui/src/tests/style.test.ts` "rings a button tight and a zone of the window a little away, and keeps room for the ring at the scrolling pages' edges, so it is not cut".
- T5. Made-up data (`TUTORIAL_MOCK_FRIEND`) is a real public Steam profile, Gabe Newell's: his name and avatar, in a casual match on Dust II at 7:0 with a free slot.
  - From step 7 on, this friend heads the friends list.
  - Going back before step 7 removes him.
  - On step 9 his button reads Cancel, and his label cycles waiting, connecting, joined at 1.2 s each until the step is left. Then the label is reset and the button reads Join again.
  - **1.0 (owner, 2026-12-16):** the cycle comes back in the state block, whose steps step 9 outlines: a made-up join to the made-up friend takes the block, its title his name, its sentence and steps those of a friend join to Dust II, 7 : 0, going waiting, connecting, on the server and again at 1.2 s each (display only: nothing waits on it), until the step is left or the tutorial ends; then the block shows what it showed before. Its Cancel cancels nothing, and the block reads nothing out meanwhile (`aria-live` off), the card speaking for the step. Not over the CS2 launch. _Test_: `ui/src/tests/tutorial.test.ts` "shows a made-up join to the made-up friend in the state block on step 9, its steps in turn, until the step is left".
- T6. Clicks during the tutorial:
  - the help link on step 2 opens the help and goes on;
  - on step 8 a Join click in the list goes on and starts no join;
  - on steps 7, 9 and 10, Join and Cancel clicks in the list do nothing;
  - on the last step, "GitHub Releases" copies the releases page address to the clipboard and says "Link copied" in green, or "Copy failed" in red, for 2 s.
- T7. While the tutorial runs, the friends auto-refresh does not start, its rounds are skipped, and a manual load does not start it either.
  - On stop, the refresh resumes after 500 ms if there are saved friends and saved settings.
  - Nothing else pauses: running joins, GSI, the updater and the footer go on.
  - The tutorial does not block the page: its overlay is transparent and lets clicks through.
- T8. Stop (Skip, Esc, or Finish or Enter on the last step; **1.0, 2026-12-15:** the right arrow in Enter's place, §5):
  - removes the card, the highlights and the made-up data;
  - closes the account panel, unless the credentials still need entering;
    - **1.0, variant 1, stage 6:** shows the Friends tab, or the Account tab while the account still needs its setup. _Test_: `ui/src/tests/tutorial.test.ts` "leaves Settings open at its end while the account still needs its setup".
  - resumes the refresh (T7).
  - Listeners hear `true` on start and `false` on stop, once each. A listener that throws does not stop the others.
- T9. A language switch rebuilds the steps and shows the current step again in the new language.

**Edge cases**

- A target not visible within 10 s is given up, and its observer disconnected.
- A nickname filter typed on step 6 that hides the made-up friend leaves steps 7 to 9 without targets, and the card centres.
- An error card open when step 3 begins blocks the help card. The step then waits for a link that never comes (Part 12).
- Enter, Backspace and Esc are captured app-wide while the tutorial runs. Enter on a focused button moves the tutorial on instead of pressing the button, and Esc never reaches the update question.
  - **1.0, the side rail (2026-12-15, §5):** the arrows and Esc are captured app-wide, outside fields. Enter presses the focused button. The arrows no longer scroll a list or Settings while the tutorial runs. Esc on the update question answers No and ends the tutorial too.
- Starting, stopping and leaving step 3 hide whatever card is open, not only the help the tutorial opened.
- Join clicks on steps 1 to 6 are not intercepted: a real friend's Join starts a real join.
- A broken settings file also reads as a first start.

**Stored**

- Nothing. No "done" flag exists. The `tutorial_done` field seen in a settings test is only sample data. **1.0:** `tutorial_done: true` once the tutorial is finished or skipped (T2).

**Why**

- The tutorial has opened on the first start since 0.4.5 (CHANGELOG), with keyboard navigation (Enter, Backspace, Esc).
- The made-up friend: "The tutorial shows a mock friend; the refresh pauses while it runs" (`src/core/app.js:55`).
- The waits keep the code's reasons, or say none was recorded (`tutorial-timing.js:1-22`):
  - 0 ms to let the browser paint;
  - 50 ms "ensure previous process is fully stopped";
  - 500 ms "ensure tutorial cleanup is complete";
  - 2 s for the copy feedback and 10 s for an element: no reason recorded.
- _User decision_ 2026-11-07: the tutorial is one of the PR #16 checklist items that become 1.0 tests.
- No reason is recorded for copying the releases link instead of opening it.

**Code**

- Orchestration: `src/ui/tutorial/tutorial-manager.js:40-105` (start, stop, steps), `:112-234` (show and highlight), `:240-271` (first-run start), `:293-323` (listeners, language).
- Steps: `src/ui/tutorial/tutorial-steps.js:4-15`, `src/ui/tutorial/tutorial-templates.js:13-140`.
- Placement: `src/ui/tutorial/tutorial-ui-manager.js:144-325`, `:330-348`, `:378-429`. Highlight: `src/ui/tutorial/tutorial-highlight-manager.js:12-71`, `css/tutorial.css:104-142`. Card: `css/tutorial.css:17-40`.
- Made-up data: `src/ui/tutorial/tutorial-mock-data-manager.js:34-255` (cycle `:170-174`), `src/shared/constants.js:209-228`, `src/ui/friends-renderer.js:69-77`.
- Keys and clicks: `src/ui/tutorial/tutorial-event-manager.js:42-130`, `src/ui/friends-view.js:54-77`.
- Pauses: `src/core/app.js:56-59`, `src/core/app-friends-manager.js:60-63`, `:110-116`, `:331-337`, `:358-361`, `:419-422`, `:493-508`.
- First start: `src/core/app.js:305-314`. Button: `src/core/app.js:81-87`.
- _Test_:
  - `__tests__/tutorial-manager.test.js`: "tells its listeners true when it starts and false when it stops", "says nothing on a start while running or a stop while stopped", "a failing listener does not stop the others".
  - `__tests__/startup-auto-refresh.test.js`: "does not start while the tutorial is active", "the refresh stops with the tutorial and resumes after its wait", "nothing resumes without saved friends".

## 6. Notifications in general

**What the user sees**

- Every message appears inside the window. The app never uses OS notifications, sounds, taskbar flashing or badges.
- The channels:
  1. **Cards**, at the top of the content column, one at a time: an error, the private-list warning, the SteamID help, or the token/key help. A card stays until its square close button is clicked or another card replaces it. It has no timeout.
     - **1.0, variant 1 (design/components.md, "Notice"):** the card is a **notice**, one at a time, above the state block, on the window's ground. It keeps the card's kinds and its life: no timeout, until closed or replaced.
  2. **The CS2 launch overlay**: it dims (90%) and blurs (5 px) the page under a centred card, with Launch and Close.
     - When the offer comes from the GSI badge, the keyboard goes to Launch, or to Close when CS2 already runs.
     - When the overlay closes, the keyboard returns to the element that had it before.
     - Its flow has its own spec.
     - **1.0, variant 1:** the overlay leaves the channels. The launch's phases are drawn in the state block, which dims and blurs nothing; its first enabled button takes the keyboard as a phase comes, and the keyboard returns once the launch ends, unless the user took it elsewhere meanwhile ([05](05-cs2-gsi-and-local-steam.md) 10.4).
  3. **The join bar** (Part 2), a polite live status region. **1.0, variant 1:** the state block ([03](03-joining.md) 11), for joins and the CS2 launch ([05](05-cs2-gsi-and-local-steam.md) 10.4).
  4. **The footer**: the GSI indicator and the update notice (Parts 2 and 10).
  5. **In place**: field borders, the fake friend's error line, the account status line (clickable while it warns), tab counts and the empty-view texts.
     - **1.0, variant 1, stage 6:** the account's status line is the Account tab's token line, no longer clickable; its last hour and its expiry are notices too ([02](02-account-and-friends.md) NT-2).
  6. **Native tooltips** (V18).

**1.0, variant 1 (owner, 2026-11-26 and 11-27; design/spec-changes.md, "07 UI shell" §6):** the channels are the notice, the state block (joins and the CS2 launch; the lobby once it exists), the footer, in place (fields, the account's status line, counts, empty texts) and tooltips. The launch overlay and the join bar leave the list.

**1.0, the side rail (owner, 2026-12-15; design/spec-changes.md, "07 UI shell" §6):** the footer carries the current or last server's line too ([04](04-maps.md) 7.7), and the update's text takes the CS2 state's place while it shows (L10). The rail's tooltips (L7) join the tooltips.

**Rules**

- N1. A card is a flat `--bg-item` box with 4 px corners, padded 12 px at the top and 18 px elsewhere.
  - **1.0:** until 2026-11-27 no card ever showed. The stylesheet still hid the cards' area as 0.x did (`#notifications { display: none }`), while 1.0's page only toggles `.hidden`, so every error, help card and privacy warning stayed off the screen. Found while restyling; the area now hides only while empty (_Test_: `ui/src/tests/style.test.ts` "never hides the notices' area for good").
  - Its title is 14.5 px semibold, its text and links 13 px, its lists and notes 12.5 px. A closing note is set off by a rule.
  - An error card has a 3 px red line at its left, and its title is light red.
  - The look comes only from the stylesheet: templates carry no inline style.
  - **1.0, variant 1 (design/components.md, "Notice"; design/screens/13-notices.png):** the card is a notice on the ground, with no box, stripe or rule. Its parts sit in one row, 12 px apart, centred, at least 40 px high:
    - a drawn icon, 20 px square;
    - a line, 14 px medium in the primary text colour, over one sentence, 13.5 px in the secondary grey;
    - at the right, its action, a long button, and the square close (N2).
    - The tone lives in the icon alone: Steam's error red (`--red-text`) for errors, yellow (`--yellow`) for warnings, the secondary grey for information. The line is never coloured; the red stripe and the light red title go.
    - The icons are the design's, drawn on a 24 grid, stroked 1.6 px with round ends: no connection, the warning sign, information. Each is its file used as a mask over the tone's colour.
    - The look still comes only from the stylesheet.
    - _Test_: `ui/src/tests/notices.test.ts` "draws each kind of the design: its icon in its tone, the line, the sentence, its action and a square close"; `ui/src/tests/style.test.ts` "the notice".
- N2. The close button is the app's square button, at the card's top right, with the tooltip "Close".
  - **1.0, variant 1:** it is the last part of the notice's row, after the action. A closed notice of the core's stays closed while later snapshots still carry it, and the core drops it (02 NT-1; _Test_: `ui/src/tests/notices.test.ts` "is hidden while there is none, and its close hides it, telling the core of its own").
  - **1.0, variant 1 (the design session's review of stage 4, 2026-11-27):** its sign stays the title bar's close: the same Material cross file, in the same `icon-16` class (_Test_: `ui/src/tests/notices.test.ts` "draws each kind of the design: its icon in its tone, the line, the sentence, its action and a square close"). The review calls it 18 px; `icon-16` draws both crosses at 16 px, as it overrides the square button's 18 px picture rule.
- N3. Error text:
  - the error's code picks the text, in the current language;
  - a plain string is shown as written;
  - an error with no known code shows "Something went wrong: <message>";
  - the text is always escaped.
  - A private friends list shows the privacy warning instead. When a valid SteamID64 is known, the warning links to the user's Steam privacy settings. The link is built only from a SteamID64.
  - **1.0, variant 1 (design/texts.md, "Notices"):** the error's key picks the notice. Five are worded by the design ([02](02-account-and-friends.md) NT-2):

    | The core sends         | When                               | Line / sentence                                                                                                                                                                 | Icon               | Action                                                                                    |
    | ---------------------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------ | ----------------------------------------------------------------------------------------- |
    | `notice.noConnection`  | the friends list got no answer     | No connection to Steam / The friends list did not load: Steam did not answer.                                                                                                   | no connection, red | Retry, grey: loads the friends list again                                                 |
    | `notice.tokenExpired`  | an expired token keeps a join back | Steam token expired / Joins are off until a new token.                                                                                                                          | warning sign, red  | New token, in Join's look: opens the account for editing, the keyboard in the token field |
    | `notice.tokenRejected` | joins ended on a turned-down token | Steam turned the token down / Joins stopped. A new token is needed.                                                                                                             | warning sign, red  | New token, in Join's look                                                                 |
    | `notice.rateLimited`   | the friends list got Steam's 429   | Steam asks to wait / Too many requests at once. The friends list did not load.                                                                                                  | warning sign, red  | none                                                                                      |
    | `notice.privacy`       | a key met a private friends list   | Steam returned no friends list / The list is hidden. It only has to be open for the load; then it can be hidden again. (since 2026-12-15, [02](02-account-and-friends.md) NT-6) | information, grey  | Privacy, grey: the user's Steam privacy settings, only for a SteamID64; none without one  |
    - **1.0 (owner, 2026-12-15):** the token notices' New token reads "Enter key" ("Ввести ключ"), in the same look and place, and their sentences name the key ([02](02-account-and-friends.md) NT-2).
    - **1.0, variant 1 (the design session's review of stage 4, 2026-11-27):** `notice.tokenExpired`'s sentence leaves the lobby out until stage 8 of design/plan.md brings it: "Joins and the lobby are off until a new token." comes back then. `notice.rateLimited`'s sentence promises no retry, since the core makes none.
    - **1.0, variant 1 (the design session's review of stage 6, 2026-11-27):** while the setup is on screen, the Account tab showing it, `notice.tokenExpired` has no action, only its close: New token would open what is already open. Elsewhere it keeps New token. It is drawn again as the setup comes or goes under it ([02](02-account-and-friends.md) NT-2). _Test_: `ui/src/tests/account.test.ts` "tells the expiry with no New token while the setup is on screen, its close alone, and with New token elsewhere".
    - **1.0, variant 1 (owner, 2026-11-28):** the same holds for every notice whose action is New token: `notice.tokenSoon`, `notice.tokenRejected`, `errors.tokenRejected` and `joinBlocked.turnedDown` too. _Test_: `ui/src/tests/account.test.ts` "drops New token from %s while the setup is on screen, and keeps it elsewhere".
    - Every other error keeps its key, red with the warning sign. A text of two parts is a line over a sentence ("Steam answered with error 503" / "The friends list did not load."; the error's own message under "Something went wrong"); a text of one part is the line alone; several keys make one line, with no action.
    - **1.0, variant 1 (the design session's review of stage 4):** the other errors are worded anew ([02](02-account-and-friends.md) NT-2), and six have an action:

      | The core sends            | Line / sentence                                                     | Action                                 |
      | ------------------------- | ------------------------------------------------------------------- | -------------------------------------- |
      | `errors.tokenRejected`    | Steam turned the token down / A new token is needed.                | New token, in Join's look              |
      | `joinBlocked.turnedDown`  | Steam turned the token or key down / A new one is needed first.     | New token, in Join's look              |
      | `errors.keyRejected`      | Steam turned the key down / The key needs checking.                 | Enter key, grey                        |
      | `joinBlocked.steamId`     | SteamID64 needed / An API key does not name the account.            | Account, grey                          |
      | `errors.steamUnavailable` | Steam is unavailable right now / The friends list did not load.     | Retry, grey: loads, as No connection's |
      | `errors.steamError`       | Steam answered with error {status} / The friends list did not load. | Retry, grey: loads, as No connection's |
      - New token, Enter key and Account open the account for editing. New token and Enter key put the keyboard in the token field; Account, asked for when the SteamID64 is missing, puts it in the SteamID64 field. The panel has one field for a token or a key, so Enter key takes the keyboard there too.
      - The errors of one line have no action: `joinBlocked.credential`, `errors.pleaseEnterSteamIdAndApiKey`, `errors.noFriendsFound` and the validation texts, which still show as notices.

    - The text is still escaped.
    - The design's sixth notice, `notice.tokenSoon` ("Token expires in {minutes} min" in yellow with New token), is not built. It comes with stage 6 of design/plan.md: shown when the token has under 60 minutes left (02 EX-2's warn threshold), checked at 02 EX-3's 60 s re-evaluation, once per token; a close hides it for that token, and `notice.tokenExpired` replaces it at expiry ([02](02-account-and-friends.md) NT-2). No notice is yellow yet.
    - **1.0, variant 1, stage 6:** built, and the one yellow notice: the core raises it as the token's last hour begins, with the expiry, and the page counts its minutes down at 02 EX-3's minute. Its action is New token, in Join's look; at the expiry `notice.tokenExpired` takes its place ([02](02-account-and-friends.md) NT-2). _Test_: `ui/src/tests/account.test.ts` "is a yellow notice whose minutes count down, New token in Join's look, and the expiry's notice takes its place".
    - _Test_: `ui/src/tests/notices.test.ts` "tells every other error by its key: two parts as a line over a sentence, one part as a line, red with the warning sign", "says the other errors in Russian, their actions with them", "opens the user's privacy settings only for a SteamID64, through the shell", "retries the friends list, and opens the account for a new token, the key or the SteamID64".
- N4. A help card has a title, then one section per way of doing it (its name, the Steam link, paragraphs, short points), then a closing note.
  - Every link uses the app's one link look.
  - There are no pictures and no pictographs.
  - **1.0, variant 1:** a help is a notice for information: its title is the line, with no sentence and no action. Its ways and closing note follow under the line in the sentence's size and grey, each way's name medium in the primary colour, its links in the app's one link look at the notice's size, medium; the icon and the close stay level with the line. The design draws no help: this keeps the 0.9 content readable until the design words it. The token's way keeps its link to the token page, the target of the tutorial's step 3 (_Test_: `ui/src/tests/notices.test.ts` "draws a help as an info notice: its title the line, its ways under it, its links the app's one link look"; `ui/src/tests/tutorial.test.ts` "opens the token help on step 3 and points at its token page link; leaving the step closes it").
  - **1.0, variant 1 (the design session's review of stage 4, 2026-11-27):** the helps keep this form; their texts are the design session's, with the same keys ([02](02-account-and-friends.md) NT-7): "Steam token or API key: how to get one" and "SteamID64: where to find it", their ways without "Option 1" and "Option 2" (_Test_: `ui/src/tests/notices.test.ts` "words the helps as the design session did, in both languages").
- N5. A language switch re-renders the open card. The card's kind and its error are kept for this.
  - **1.0, variant 1:** the notice is told again, its action and the close's tooltip with it (_Test_: `ui/src/tests/notices.test.ts` "is told again in the new language at a switch, its action and close with it").
- N6. The page may not raise OS notifications: the permission policy denies them (Part 8).

**Edge cases**

- A new card replaces the old one without a trace.
  - **1.0, variant 1:** a help and an error alike; the area takes no room while it holds none (_Test_: `ui/src/tests/notices.test.ts` "shows one at a time: the next replaces the one shown, a help and an error alike").
- If the page fails to start, a card reads "Failed to initialize app: <message>".

**Stored**

- Nothing. Only the open card's kind is kept, in memory.

**Code**

- Cards: `src/ui/notification-manager.js:26-122`, re-render `:127-194`. Templates: `src/ui/notification-templates.js:21-182`. Error texts: `src/utils/error-handler.js:10-79`. Styles: `css/notifications.css:3-174`.
- **1.0, variant 1:** `ui/src/views/notifications.ts`, `ui/src/styles/notifications.css`, the icons `ui/public/assets/icons-svg/offline.svg`, `warning.svg` and `info.svg`.
- Launch overlay: `css/notifications.css:9-88`, focus `src/ui/cs2-launch-dialog.js:116-117`, `:218`, `:287`, language `:375`.
- _Test_:
  - `__tests__/notification-help.test.js`: "the SteamID help opens in the same call, headed by its title alone", "every link in the help texts carries the app's one link look", "no notification sets its own look inline: notifications.css alone does", "a language switch re-renders the help that is open", "the close button is the app's square button and hides the help".
  - `__tests__/notification-error-text.test.js`: "a language switch tells the shown error again", "a private friends list still shows the privacy warning".
  - `__tests__/notification-privacy-link.test.js`: "makes no link out of anything but a SteamID64".

## 7. Settings storage and credential encryption

**What the user sees**

- Credentials and choices survive restarts.
- A token saved by an older version keeps working.
- A settings file copied to another Windows account or PC loses its credentials, and the app asks for them again.

**Rules**

- S1. One file, `settings.json`, in the app's data folder `%APPDATA%\cs2-casual-enjoyer`. It is UTF-8 JSON, indented by 2 spaces.
  - The core owns the file.
  - The page reads it whole and changes it only by sending patches, through two bridge calls: load (the whole file, with credentials decrypted) and update (a patch).
- S2. A patch changes only the keys it names:
  - a key set to `null` is removed;
  - any other value replaces the stored one;
  - keys not in the patch stay as they are.
  - Patches apply one at a time, in the order sent, each on top of a fresh read of the file.
  - Each answers with the whole settings after the change, or `null` on failure. A failed patch does not block later ones.
- S3. A missing file reads as "no settings", without an error. An unreadable or broken file also reads as "no settings", and the error is logged.
- S4. Two fields hold credentials: `auth`, the Steam Web API token or key the app runs on, and `fof_api_key`, the key the Maps tab reads friends lists with.
  - On disk a credential is either a plain string or an object `{"encrypted": "<base64>"}`. An object is never a plain credential, so the two shapes can never be confused.
  - The bridge and the page only ever see plain values.
- S5. Every write encrypts every credential string afresh, so a rotated key is picked up by the next write.
- S6. If encryption is not available, credentials stay plain, and the store warns once per run.
  - A value that fails to encrypt stays plain for that write. The error names the field only.
- S7. A credential that cannot be decrypted reads as absent, and the app asks for it again. The error names the field only.
  - The next write of any field drops it from disk.
- S8. A credential never reaches a log. Logs name fields and keys, never values.
- S9. Encryption works only once the app is ready. The store is reached only through the bridge, which is registered after that point.
- S10. Mechanism today: Electron's safeStorage, asynchronous calls, which on Windows is Chromium's OSCrypt.
  - A random AES-256-GCM key sits in the data folder's `Local State` file (`os_crypt.encrypted_key`), protected by DPAPI for the Windows user.
  - Each value starts with "v10".
  - _Measured_ 2026-11-04: values were decrypted in memory this way, for a research script.
  - The layout after the prefix (12-byte nonce, ciphertext, 16-byte tag) follows Chromium's source and was not re-measured.
  - The synchronous calls are deprecated in Electron 45 and gone in 46. Values written by them still decrypt (_Measured_ 2026-11-06: 0.9.1's encrypted token decrypted under Electron 45, on a copy of settings.json and Local State).
- **S11 in 1.0, the saved account and its friends in a file of their own (owner, 2026-12-15).** `steam_id` and `friends_ids` leave `settings.json` for `friends.json` beside it: `{"version": 1, "steam_id": "<SteamID64>", "friends_ids": ["<SteamID64>", …]}` (`adapters/src/settings_store.rs`). `settings.json` keeps the credentials and the choices.
  - **Why:** the settings can be reset, deleted or broken without losing the list, which a key cannot read again while the list is private ([02](02-account-and-friends.md) SV-5). With the account kept, a key pasted after a reset is for the saved account: SV-6 saves it at its first answer, and a load of a private list keeps the list.
  - **One answer:** the saved account lives in this file alone, written together with its list, so a list never shows for another account. `steam_id` and `friends_ids` left in `settings.json` are not read and go at the next save.
  - **Written:** with every settings save that knows a saved account. A save that knows none writes nothing there, so a list on disk is never lost to a run that read none. A file that could not be read is read again before a write and never written over unread; the log says so once a run. Its write failing leaves the settings written.
  - _Test_: `adapters/src/settings_store.rs` "the account and its friends have a file of their own that outlives the settings", "a save that knows no account leaves the friends file alone", "a friends file that cannot be read is not written over and the settings still are", "ids that are not steamid64s are dropped and each is kept once".
- **2026-12-15 (owner):** 1.0 imports nothing from 0.9 (P13), so what this section says of reading 0.9's file and opening its credentials is history.
- S11. The fields:

  | Field             | Shape                      | Written by                                                         | Meaning                                                                |
  | ----------------- | -------------------------- | ------------------------------------------------------------------ | ---------------------------------------------------------------------- |
  | `steam_id`        | string, a SteamID64        | Load friends                                                       | the account the app works for                                          |
  | `auth`            | credential                 | Load friends; also at once, for a fresh token of the saved account | the token (as taken from the pasted page) or the Web API key           |
  | `friends_ids`     | array of SteamID64 strings | Load friends                                                       | the friends list Steam last gave                                       |
  | `fake_friend_ids` | array of SteamID64 strings | the Fake Friends tab                                               | IDs followed by hand                                                   |
  | `fof_api_key`     | credential                 | the Maps key field (`null` deletes)                                | the key for reading friends lists                                      |
  | `maps_prime_only` | `true`, or absent          | Prime only                                                         | absent means off (1.0, 2026-12-16: `false` while off, absent means on) |
  | `language`        | `"en"` or `"ru"`           | the language button                                                | Part 4                                                                 |

  ```json
  {
    "steam_id": "<SteamID64>",
    "auth": { "encrypted": "<base64>" },
    "friends_ids": ["<SteamID64>", "<SteamID64>"],
    "fake_friend_ids": ["<SteamID64>"],
    "fof_api_key": { "encrypted": "<base64>" },
    "maps_prime_only": true,
    "language": "ru"
  }
  ```

  - **1.0:** 1.0's `settings.json` has no `fake_friend_ids`. 0.9's list is not brought over, and one an earlier 1.0 build wrote is dropped at the next save ([02](02-account-and-friends.md), 15).

**Edge cases**

- A broken file starts the app as on a first start, tutorial included. The next patch then writes a file that holds only that patch, and everything else is gone.
- A transient read failure, such as a file locked by another program, takes the same path and can lose every setting (Part 12).
- The write is not atomic: the file is rewritten in place. A crash mid-write leaves a broken file, with the consequences above.
- Reads are not queued behind writes, so a load during a write may see a half-written file.
- Plain credentials from versions before encryption still read, and the next write encrypts them.
- A non-string value in a credential field is left as it came.

**Stored**, in `%APPDATA%\cs2-casual-enjoyer`:

- `settings.json` (above).
- `Local State`, Chromium's own file, which holds the encryption key.
- Local storage, which holds `app_language`.
- `gsi.json`, `map-finder.json` and `join-journal.log` (rotated to `.old`) belong to other specs.
- The folder takes its name from the package name. The packaged `package.json` has no `productName` (_Measured_ 2026-11-07 in the 0.9.7 build).

**Why**

- Patches: "two parts of the app saving different fields at the same moment can no longer overwrite each other".
- Encryption: "the file is of no use to another Windows account, or to the same account on another PC, instead of handing the token to whoever can read it". CHANGELOG 0.9.0: "The Steam token and the API key are stored encrypted on disk."
- An undecryptable value reads as absent because it is "most likely a settings file copied from another Windows account or PC". A token lives about 24 hours anyway.
- Importing into 1.0 (v1-rewrite-plan, 2026-11-07: "1.0 should import settings, key, friends and the pool"):
  - read settings.json;
  - for each `{"encrypted"}` value, unprotect the key from `Local State` with DPAPI, as the same Windows user, then decrypt the "v10" value with AES-256-GCM;
  - on any failure, ask for the credential again.

**Code**

- Store: `src/main/settings-store.js:4-33` (contract), `:50-61` (read), `:69-91` (patch queue), `:100-192` (encryption), `:201-208` (shape test).
- Bridge: `src/main/main.js:15`, `:57-60`, `:229-233`; `src/main/preload.cjs:41-63`.
- Writers: `src/core/app-friends-manager.js:303-307`, `src/core/app-input-manager.js:183-206`, `src/ui/fake-friends-manager.js:156-158`, `src/ui/map-finder-view.js:272-274`, `src/ui/map-finder-view.js:320-322`, `src/i18n/i18n-manager.js:110-115`.
- _Test_ `__tests__/main-settings.test.js` (SettingsStore):
  - "reads nothing when there is no file yet, without an error";
  - "merges a patch into what is stored";
  - "a null field removes it";
  - "patches sent at the same time all land";
  - "a failed write reports null and does not block later patches";
  - "a broken file reads as no settings and is reported";
  - "come back as they went in, and are not on disk in the clear";
  - "a plain value from before keeps working and is encrypted by the next write";
  - "stay plain when encryption is not available, which is said once";
  - "one that cannot be decrypted reads as absent, is reported and never crashes";
  - "are the only fields touched".

## 8. Security

**Rules**

- C1. The page has no access to the OS or to Node. It runs in the OS sandbox, in an isolated context, and its only door to the system is the bridge, a fixed set of named calls.
  - Today: `nodeIntegration` off, `contextIsolation` on, and `sandbox` on. Sandbox has been Electron's default since version 20; it is set explicitly.
  - The bridge script is CommonJS (`.cjs`), unlike the rest of the code. _Inferred_ reason: a sandboxed preload cannot load ES modules.
- C2. The page's content security policy, delivered in the page because the page is a local file:
  - `default-src 'self'`: everything comes from the app's own files unless a directive says otherwise.
  - `script-src 'self'`: no inline or remote script. The version display was moved out of an inline script for this.
  - `style-src 'self' 'unsafe-inline'`: inline style attributes are still used (Part 12).
  - `img-src 'self' data: https://*.steamstatic.com https://steamcdn-a.akamaihd.net`. These allow:
    - the app's icons;
    - the placeholder avatar a fake friend shows until Steam answers (`data:`);
    - Steam avatars on Valve's static domain and its akamai, fastly and cloudflare variants, "which Valve moves between". The wildcard takes any of them and nothing outside Valve.
    - The older `steamcdn-a.akamaihd.net` is named in full, because akamaihd.net "is shared by every Akamai customer". Narrowed in 0.9.2.
  - `font-src 'self' data:`.
  - `connect-src 'self' https://api.steampowered.com`: the page's only remote endpoint, the Steam Web API, which the page calls itself.
  - `object-src 'none'`, `frame-src 'none'`, `base-uri 'none'`, `form-action 'self'`, `upgrade-insecure-requests`.
  - No `navigate-to`: Chromium never shipped it. The core stops every navigation itself (C8).
- C3. The bridge, complete:

  | Bridge call                                      | Channel                                          | Kind   | In, then out                                          | If the call fails |
  | ------------------------------------------------ | ------------------------------------------------ | ------ | ----------------------------------------------------- | ----------------- |
  | `window.minimize()`, `window.close()`            | `window-minimize`, `window-close`                | send   | none                                                  | none              |
  | `window.isMinimized()`                           | `window-is-minimized`                            | invoke | boolean                                               | `false`           |
  | `window.onMinimized(cb)`                         | `window-minimized`                               | event  | boolean                                               | none              |
  | `settings.load()`                                | `settings-load`                                  | invoke | settings or `null`                                    | `null`            |
  | `settings.update(patch)`                         | `settings-update`                                | invoke | patch, then settings or `null`                        | `null`            |
  | `app.getVersion()`                               | `get-app-version`                                | invoke | version string                                        | `"unknown"`       |
  | `log.error`, `log.warn`, `log.info`, `log.debug` | `log-error`, `log-warn`, `log-info`, `log-debug` | send   | context, message, data                                | none              |
  | `gsi.getStatus()`                                | `gsi-get-status`                                 | invoke | setup status, once the GSI service has started        | `null`            |
  | `gsi.onState(cb)`                                | `gsi-state`                                      | event  | CS2 game state                                        | none              |
  | `updates.getStatus()`                            | `update-get-status`                              | invoke | updater status                                        | `null`            |
  | `updates.onStatus(cb)`                           | `update-status`                                  | event  | updater status                                        | none              |
  | `updates.check()`                                | `update-check`                                   | invoke | `available`, `latest`, `failed` or `off`              | `"failed"`        |
  | `updates.download()`, `updates.install()`        | `update-download`, `update-install`              | invoke | boolean: whether there was one to download or install | `false`           |
  | `mapFinder.load()`, `mapFinder.save(data)`       | `map-finder-load`, `map-finder-save`             | invoke | the Maps store                                        | `null`, `false`   |
  | `steamLog.serverChangesSince(ms)`                | `steam-log-server-changes`                       | invoke | `{usable, changes}`                                   | unusable          |
  | `steamLog.cs2State()`                            | `steam-log-cs2`                                  | invoke | CS2 process state                                     | unusable state    |
  | `steamLog.onCs2State(cb)`                        | `steam-log-cs2`                                  | event  | CS2 process state                                     | none              |
  | `joinJournal.append(lines)`                      | `join-journal-append`                            | invoke | lines, then a result                                  | `false`           |
  | `shell.openExternal(url)`                        | `open-external`                                  | invoke | url, then whether it went to the OS                   | `false`           |

- C4. Every bridge call catches its own failure and returns the safe value in the last column.
  - Every subscription returns its own unsubscribe.
  - The page never gets raw IPC.
  - The core checks the URLs it is asked to open (C6). It does not check the shape of settings patches, Maps data or journal lines, and does not check which frame is calling (Part 12).
- C5. Browser permissions are decided for both requests and checks. Granted:
  - writing to the clipboard (`clipboard-sanitized-write`), for the tutorial's copy;
  - opening an external protocol (`openExternal`), only for a URL that C6 allows.
  - Everything else is denied, among it media, geolocation, notifications, fullscreen, pointer lock, clipboard reading, display capture, file system, and any unknown name.
  - The user's own paste into a field needs no permission, and the app reads the clipboard in no other way.
- C6. Leaving the app. Every way a URL can leave the window goes through one allow-list:

  - a link click or navigation;
  - a new-window request (`target="_blank"`, `window.open`);
  - the bridge's `openExternal`;
  - Chromium's own external-protocol check.

  The allow-list:

  - `https:` to any host opens in the default browser.
  - `steam:` opens in the Steam client, only for the commands in C7.
  - Anything else is refused and logged: `http:`, `file:`, `ms-settings:`, `javascript:`, UNC paths, unparsable text.

- C7. The `steam://` commands. The scheme and the command ignore case; the rest is checked exactly as written, query included:

  | Command   | Allowed shape                                                                                                                                        | Used for                                                                     |
  | --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
  | `run`     | `steam://run/730` or `steam://run/730/`, nothing after                                                                                               | launching CS2                                                                |
  | `rungame` | `steam://rungame/730/<SteamID64>/<token>`. The id is 17 digits; the token is `+gcconnect` followed by 1 to 64 of `A-Z a-z 0-9 : _ -`; nothing after. | joining a player's match                                                     |
  | `openurl` | `steam://openurl/` then an `https:` URL on `steamcommunity.com` or `steampowered.com`, or a subdomain of either                                      | the token page, the API key page, the privacy settings, the author's profile |
  | `url`     | `steam://url/<Name>(/<Name>)*`, with letters, digits, `_` and `-` only, and no query                                                                 | the user's own profile (`SteamIDMyProfile`)                                  |

  Refused: install, uninstall, settings, exit, any other game, any launch options, `http:` or another host inside `openurl`.

- C8. The window never navigates away. Every navigation is cancelled, and an allowed URL goes to the OS instead. Every new window is denied. A file dropped on the window does nothing, because `file:` is refused (_Inferred_).
- C9. Text from other Steam users (names, statuses, scores, avatars) is escaped before it enters markup. An ID is validated before it goes into a link.
- C10. The shipped program cannot be repurposed:
  - it does not run as plain Node;
  - it ignores `NODE_OPTIONS` and inspector arguments;
  - it checks the integrity of its packed app archive, and loads the app only from that archive.
  - Today these are Electron fuses. Their state, and the archive's integrity, were checked in the builds of 0.9.2 to 0.9.6 before release (auto-update).
- C11. Credentials stay on the PC: they are encrypted at rest (Part 7) and sent only to Steam's Web API.

**Edge cases**

- A refused URL is logged in full. A refused join URL holds a SteamID64 and a connect token (Part 12).
- In the hidden-window checks (live-app-checks), the permission path bypasses a patched shell call. So an allowed `steam://` link clicked in such a window could open Steam on the developer's PC. Any harness for the new app must block link clicks and deny permissions itself.

**Stored**

- Nothing beyond Chromium's own data.

**Why**

- Permissions: "Chromium grants a page every permission it asks for unless told otherwise; this page needs almost none of them".
- Schemes: "file:, ms-settings:, a UNC path - would let a link run local programs through the operating system".
- `steam://`: "The client's protocol does far more - run any game with any launch options, install, uninstall - and none of that may be reached through a link, whoever built it". The client's browser "is signed in to the user's account".
- The connect token's pattern keeps whitespace, quotes, percent escapes and further commands out of CS2's launch arguments.
- CHANGELOG 0.9.0 (Security): encrypted credentials, fuses, only the app's own `steam://` commands, denied permissions, restricted links, escaped player text. 0.9.2: images only from the app and Steam's avatar hosts.

**Code**

- Window and isolation: `src/main/main.js:99-111`. Navigation and new windows: `main.js:120-129`. Permissions: `main.js:131-141`, `src/main/permissions.js:3-22`.
- Allow-list: `src/main/external-links.js:3-83`, `main.js:67-79`, `main.js:240-248`, `src/game/steam-protocol.js:11-34`, `src/shared/constants.js:149-156`.
- Policy: `index.html:6-16`.
- Bridge: `src/main/preload.cjs:7-279`; core side `src/main/main.js:196-266`.
- Fuses: `package.json:61-67`.
- Escaping: `src/utils/dom-utils.js:40-59`, `src/ui/notification-manager.js:73-76`.
- _Test_:
  - `__tests__/content-security-policy.test.js`: "images load from the app, data: URLs and Steam's avatar hosts only", "a Steam avatar loads: %s", "any other host stays out: %s", "every remote image the page's own code names may load", "the policy names no navigate-to, which Chromium never shipped".
  - `__tests__/main-permissions.test.js`: "lets the page copy to the clipboard", "denies %s", "lets Chromium open only the links the app may open itself".
  - `__tests__/main-settings.test.js`: the two `isAllowedExternalUrl` tables.
  - `__tests__/update-bridge.test.js` and `__tests__/window-minimized-bridge.test.js`: the bridge's shape.
  - `__tests__/html-escaping.test.js`.

## 9. Logging

**Rules**

- G1. The page logger has five levels: error, warn, info, debug, trace. Its threshold is fixed at info in code: "The one knob: raised by hand for a debug build".
  - Each line reads `[YYYY-MM-DD HH:MM:SS] [LEVEL] [Context] message`, in UTC.
  - Lines go to the page console, with objects shown as tables.
  - Every logged line is also forwarded to the core: error, warn, info and debug as themselves, trace as debug.
- G2. The core logger writes `[ISO time] [MAIN] [LEVEL] message`, and a `Data:` line when there is data, to standard output.
  - Forwarded page lines appear there as `[Context] message`.
  - The updater's own messages go in with an `[updater]` prefix. Its debug messages are dropped.
- G3. The core and page logs are never written to a file. A packaged Windows app has no console, so in practice they are seen only when the app is started from a terminal or with developer tools open (_Inferred_; see Part 12).
- G4. What never goes into a log:
  - credentials: field names only;
  - the auth part of Steam request URLs, which is masked;
  - saved settings: a save logs only the key names, and the start logs only whether an id and a credential exist and how many friends.
- G5. High-frequency lines stay below info, so they do not cross into the core. Steam requests log at debug: "five a second during a join: at info each would also reach the main process over IPC".
- G6. The only log on disk is the join journal (`join-journal.log` in the data folder, moved to `.old` past 5 MB). It is specified with joins.
  - **Decision (owner, 2026-11-07), 1.0:** a second file, `app.log` in the data folder, takes the app's own log lines, info and above, and is moved to `app.log.old` past 1 MiB. Nothing that identifies the user goes in: tokens, keys, SteamIDs and IP addresses are masked before a line is written.

**Edge cases**

- A logged error object prints its stack in the page console. How much of it reaches the core's output was not checked.
- A bridge call that fails reports to the page console only; it is not forwarded.

**Stored**

- No log files besides the journal.

**Code**

- `src/main/main.js:26-55`, `main.js:250-265`.
- `src/main/app-updater.js:60-65`.
- `src/utils/logger.js:12-206`.
- `src/shared/constants.js:158-181`.
- `src/main/preload.cjs:82-91`.
- `src/steam/api-logger.js:18-29`.
- `src/main/settings-store.js:81`, `:118-139`, `:182-190`.
- `src/core/app.js:286-298`.
- `src/main/join-journal-file.js:11`, `:52-53`.

## 10. Updates

**What the user sees and can do**

- The app finds a newer version by itself: at start, every four hours, and at once when the user clicks the version in the footer.
- Everything about an update happens in the footer, to the left of the version. There is no window, no overlay, no release notes and no talk of versions beyond the number on offer.
- **1.0, the side rail (owner, 2026-12-15):** the version sits at the rail's foot (L9), and the table below changes:
  - `available`, `ready` and `failed` show no text: the version turns green, and its tooltip carries the phase: "Update {v} available" / «Доступно обновление {v}», "Update {v} downloaded" / «Обновление {v} скачано», "Update {v} did not download; a click tries again" / «Обновление {v} не скачалось, нажатие повторит загрузку». The version stays green while the version downloads, waits for a join or installs. (**Replaced on 2026-12-16** by "One click" below.)
  - The Install and Retry links go: a click on the green version asks (`available`, `ready`) or downloads again without asking (`failed`, U7). (**Replaced on 2026-12-16** by "One click" below.)
  - **One click (owner, 2026-12-16):** the tooltip of the offer asks: "Update {v} available. Update now?" / «Доступно обновление {v}. Обновить?», and of a downloaded version "Update {v} downloaded. Install now?" / «Обновление {v} скачано. Установить?». A click on the green version updates at once (U7): `confirm` and its Yes and No go. While the version downloads, waits for a join or installs, the tooltip names that step, as the footer does.
  - `confirm` (gone since 2026-12-16), `downloading`, the wait for a join (U10), `installing`, `checking`, `latest` and `checkFailed` show in the footer in the CS2 state's place, and the current or last server drops its label meanwhile (L10). A download that broke off puts the CS2 state back at once.
  - `confirm` reads "Install {v}? The app restarts" / «Установить {v}? Приложение перезапустится»; the wait reads "{v} downloaded, installs after the join" / «{v} скачано, установится после подключения». (**Replaced on 2026-12-16** by "One click" below.)
  - The version's tooltip is "Check for updates" only while nothing is on offer, and "Checking for updates…" while a check runs.
  - While a check runs or a version downloads, waits for a join or installs, a click on the version does nothing, and the pointer stays an arrow. The second click of a double click starts no second download after a broken one, as it asks no second time (U14). _Test_: `ui/src/tests/update.test.ts` "checks on a click on the version, and shows the answer for five seconds".
  - _Test_: `ui/src/tests/update.test.ts` "turns the version green while a version is on offer, its tooltip naming the phase", "updates at a click on the green version, with no question, its tooltip gone; a double click updates once", "shows the update's steps in the CS2 state's place, the server line without its label, and puts CS2 back when a download breaks off".

| Phase       | When                                           | Text (en / ru)                                                                                                       | Links                                                                                                                       | Bar                                                                                                                    |
| ----------- | ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| available   | a version is on offer                          | Update {v} available / Доступно обновление {v}                                                                       | Install / Установить. Tooltip: "Downloads the update and restarts the app" / «Скачает обновление и перезапустит приложение» | none                                                                                                                   |
| confirm     | after Install                                  | Install update {v}? The app restarts / Установить обновление {v}? Приложение перезапустится (in primary text colour) | Yes / Да, No / Нет; the keyboard goes to No                                                                                 | none                                                                                                                   |
| downloading | after Yes, until the version is in             | Downloading update {v} / Скачивается обновление {v}                                                                  | none                                                                                                                        | 90 x 4 px, Steam blue on a 20% blue track, then "{a} of {b} MB" / «{a} из {b} МБ», or "{p}%" while the size is unknown |
| installing  | the version is in and the restart is asked for | Installing update {v} and restarting… / Установка обновления {v} и перезапуск… (green)                               | none                                                                                                                        | full, green                                                                                                            |
| failed      | the download broke off                         | Update {v} did not download / Обновление {v} не скачалось                                                            | Retry / Повторить                                                                                                           | none                                                                                                                   |
| ready       | downloaded but not installing                  | Update {v} downloaded / Обновление {v} скачано                                                                       | Install / Установить, which asks again                                                                                      | none                                                                                                                   |
| checking    | the user's click, until the answer             | Checking for updates… / Проверка обновлений…                                                                         | none                                                                                                                        | none                                                                                                                   |
| latest      | the answer, for 5 s                            | No updates available / Обновлений нет                                                                                | none                                                                                                                        | none                                                                                                                   |
| checkFailed | the answer, for 5 s                            | Couldn't check for updates / Не удалось проверить обновления                                                         | none                                                                                                                        | none                                                                                                                   |

- In every other case the notice is hidden: no version on offer, an automatic check running, or a development run.
- The version's tooltip is "Check for updates" / «Проверить обновления».

**Rules**

- U1. Only an installed build updates. A development run reports "off", checks nothing, and shows the version as a plain label.
- U2. The source is the GitHub releases of `<owner>/cs2-casual-enjoyer`, published ones only (no drafts, no pre-releases).
  - The build carries this setting: provider github, release type "release", cache folder `cs2-casual-enjoyer-updater`.
  - **1.0:** Tauri's updater reads `latest.json` from the latest release (P12). It installs a setup only when the setup's signature is by the key in the config. The version signed must also be the version offered (`requireSignedVersion`), so an older signed setup cannot come back under a newer number.
- U3. Checks run at start and then every 4 hours (`UPDATE_CHECK_INTERVAL_MS`), and at once on a click on the version.
- U4. No check runs while a version is on offer, downloading, or ready. A check asked for then answers "available" without asking GitHub.
- U5. A check asked for while one is running gets that check's answer, with no second request.
- U6. A check answers one of:
  - `available`: a version to offer, found now or before;
  - `latest`: nothing newer;
  - `failed`: no answer from GitHub, or the updater did not run;
  - `off`: a development run.
- U7. Nothing downloads without the user. Install asks first, in the footer.
  - **1.0 (owner, 2026-12-16):** the click on the green version is the user's word, and asks nothing more; its tooltip carries the question. Below, "Yes" reads as that click.
  - Yes downloads the version and restarts into it as soon as it is in, with no second question.
  - Retry, after a download broke off, downloads again without asking.
- U8. The restart into a new version installs silently and starts the app again. An update never shows the installer's pages, and the shortcuts stay as they are.
  - **1.0** (read in `tauri-plugin-updater` 2.14.0 and Tauri's NSIS template on 2026-11-08):
    - Tauri's updater runs the setup as `/S /UPDATE`, ends the app, and adds `/R` unless told not to.
    - `/R` starts the app after the install.
    - `/UPDATE` skips the pages and leaves the shortcuts alone.
- U9. A version downloaded but not installed goes in at the next normal quit, silently, and the app does not restart (W7).
  - **1.0:** an install at a quit tells Tauri's updater not to restart (`restart_after_install(false)`), so `/R` is not passed. Until 2026-11-08 it did not, and the app would have started again.
- U10. The app never restarts on its own, so no join is cut short by surprise. Only the user's Yes restarts it.
  - **1.0:** a Yes while a join runs waits for the joins to end (owner, 2026-11-08). The lobby's attempts are not among them: a running search holds no install, and the restart stops it ([09](09-lobby.md) LB-17; owner, 2026-11-29).
- U11. The core keeps a status: `{state, version?, percent?, transferred?, total?, failed?}`.
  - `state` is one of off, idle, checking, available (with `failed` after a broken download), downloading, ready.
  - The core sends the status on every change, and answers it on request.
  - A status pushed to the page before the page's own request is answered wins over that answer.
- U12. Progress percent is rounded down. Bytes come only once the total is known and above zero.
  - The footer shows bytes as `transferred` and `total` divided by 1,048,576 and rounded, labelled "MB", or the percent until then.
- U13. Errors:
  - during a download: the version is offered again with `failed`. This is logged once, although the update library reports it twice (an error event and a rejected download).
  - during a check: a warning in the log, and back to idle. The user sees nothing of an automatic check.
  - after the download: the install stays on offer.
- U14. The question (**gone in 1.0, 2026-12-16**, U7; still: the second click of a double click on the version starts no second update):
  - the keyboard goes to No, so an Enter right after the click lands on No;
  - No or Escape goes back to the offer, with the keyboard on Install;
  - the second click of a double click on Install is not a Yes.
  - **1.0, the side rail (owner, 2026-12-15):** No or Escape goes back to the green version, with the keyboard on it; the second click of a double click on the version asks no second time, and a Yes is a click of its own.
- U15. An offer that goes away takes its question with it. (No question since 2026-12-16, U7.)
- U16. The user's check:
  - "Checking for updates…" shows until the answer, and a second click meanwhile does nothing;
  - then "No updates available" or "Couldn't check for updates" shows for 5 s (`CHECK_ANSWER_MS`);
  - a version found shows as the offer;
  - after a failure, another click tries again.
- U17. A language switch keeps the phase and renders it in the new language. _Test_: `ui/src/tests/update.test.ts` "keeps its phase in the new language".
- U18. Release files, all three attached to a published GitHub release tagged `v<version>`:

  - `Casual-Enjoyer-Setup-<version>.exe`;
  - its `.blockmap`, which lets the updater fetch only changed blocks;
  - `latest.yml`:

  ```yaml
  version: <version>
  files:
    - url: Casual-Enjoyer-Setup-<version>.exe
      sha512: <base64>
      size: <bytes>
  path: Casual-Enjoyer-Setup-<version>.exe
  sha512: <base64>
  releaseDate: "<ISO time>"
  ```

  Release steps (README): raise `version` in package.json, run `npm run dist`, publish the release with the three files.

- U19. Release order matters. The updater takes the newest non-prerelease entry of the releases feed, ordered by creation, so a release created after a newer one hides it.
- U20. Each version updates through its own footer, so a new flow shows only from the update after the release that ships it:
  - up to 0.9.2: downloads by itself, then "ready, restart";
  - 0.9.3 and 0.9.4: a click downloads, a second click installs;
  - 0.9.5: the question in the footer;
  - from 0.9.6: the version click.

**Edge cases**

- A download that could not start puts the offer back.
- An install the core turns down shows "Update {v} downloaded" with Install, which asks again.
- The same "ready" arriving twice installs once.
- After a page reload during a download, the page no longer knows the user said Yes, and "ready" then waits for another Install (_Inferred_).
- A newer release published while a version is on offer is not seen until the app restarts, because U4 holds off every check (Part 12).

**Stored**

- The status lives in memory only.
- Downloads go to `%LOCALAPPDATA%\cs2-casual-enjoyer-updater\pending` (_Measured_ 2026-11-06, read-only look).

**Why**

- _User decisions_ (auto-update):
  - 2026-11-06: updates as in Discord, «Да, как Discord».
  - 2026-11-06: offer, don't download at once: «человек кликает, загружает, а потом предлагается там же в строке установка». Shipped in 0.9.3.
  - 2026-11-06: a large dialog with release notes, a version comparison and "Updated to X" was rejected: «не нужен вот этот ченджлог и слова о том какая у вас версия».
  - 2026-11-07: no update window at all: «не надо никакое окошко обновления, сделай все в подвале, там же и уведомление, там клик с подтверждением, там же и статус бар скачивания». Shipped in 0.9.5.
  - **Declined**: an update window or overlay, release notes in the UI, talk of versions.
- The version click (0.9.6): the user's 0.9.4 never offered 0.9.5. It had started at 00:28 Moscow time, 0.9.5 came out at 00:38, and its next check fell 4 hours later.
- Four hours: "The app tends to stay open all evening, so a release made meanwhile should still reach the user before the next start, and a few checks a day are nothing to GitHub's public API."
- Yes before the download, so "the user picks the moment for a download that can run past 100 MB".
- _Measured_:
  - 0.9.0 to 0.9.1 worked end to end on 2026-11-06 («работает»).
  - Each release from 0.9.1 on was checked as served: the latest.yml at the "latest" download link named it.
  - From 0.9.4 on, the served latest.yml's sha512 also matched the local installer, or a full download of it (0.9.7).
  - The 0.9.7 installer is 116,098,843 bytes and its blockmap 121,482 bytes (files on disk, 2026-11-07).
- Difference from the notes: auto-update first describes a footer that showed "Загружается обновление X… N%" and later "Доступно обновление X — загрузить". Both are superseded; the table above is the code at 0.9.7.

**Code**

- Updater: `src/main/app-updater.js:1-27` (contract), `:51-104` (start, events, timer), `:115-139` (check), `:154-178` (download, install), `:194-213`.
- Core wiring: `src/main/main.js:209-214`, `:279-289`, `:335`, `:356`. Bridge: `src/main/preload.cjs:117-175`.
- Footer: `src/ui/update-notice.js:6-12` (constants), `:46-74`, `:79-135` (render), `:142-158` (phases), `:177-192` (the click check), `:201-211` (size), `:219-305`; `index.html:280-292`; `css/layout.css:80-156`.
- Texts: `src/i18n/locales/en.js:298-316`, `src/i18n/locales/ru.js:303-321`.
- Source: `package.json:69-74`. Release steps: `README.md:50-54`.
- _Test_:
  - `__tests__/app-updater.test.js`:
    - "a development run neither checks, downloads nor installs";
    - "an installed build checks at start and then on its interval, and downloads nothing by itself";
    - "a new version is offered and waits for the user's click";
    - "a click downloads the offered version, reported until it is ready";
    - "the download's progress carries its sizes once the updater knows them";
    - "a download that breaks off offers the version again, and a click retries it";
    - "a download rejected without an error event is offered again too";
    - "it restarts into the new version only when asked, and only once it is downloaded";
    - "no new check runs while a version downloads or waits to be installed";
    - "a failed check is logged, changes nothing for the user, and the next check runs";
    - "an error after the download leaves the install on offer";
    - "a check that throws is logged rather than left unhandled";
    - "a check asked for says what it found: none newer, no answer, or a version";
    - "a check asked for while one runs gets that one's answer".
  - `__tests__/update-notice.test.js`:
    - "says nothing while there is no new version";
    - "offers a new version with an Install link";
    - "Install asks first, in the footer, and downloads nothing yet";
    - "No, or Escape, goes back to the offer";
    - "the second click of a double click on Install is no Yes";
    - "Yes downloads the version, the bar showing the megabytes in";
    - "once the version is in, the app restarts into it at once";
    - "a download that broke off offers Retry, which downloads again without asking";
    - "a download that could not start puts the offer back";
    - "an install the main process turns down offers Install again, and asks again";
    - "an offer that goes away takes its question along";
    - "a version found before the notice was there is offered at the start";
    - "a click on the version checks at once, and says for a moment when nothing is newer";
    - "a check GitHub did not answer says so, and another click tries again";
    - "a check that finds a version offers it";
    - "the version's title follows the language".
  - `__tests__/update-bridge.test.js`: all five tests.

## 11. Installer and packaging

**Rules**

- P1. A Windows installer, not one-click. Its pages:
  1. install mode: for the current user (the default) or for everyone, which asks for elevation;
  2. the folder;
  3. shortcuts: desktop and Start menu, both checked;
  4. installing;
  5. finish, with "run".
  - Installing for oneself needs no administrator rights.
  - **1.0, decided by the owner on 2026-11-08:** Tauri's own pages:
    1. welcome;
    2. a choice to reinstall or uninstall, only when 1.0 is installed already;
    3. the folder, `%LOCALAPPDATA%\Casual Enjoyer` by default;
    4. installing;
    5. finish, with "Create desktop shortcut" (checked) and "Run".
    - The Start menu shortcut is always made.
    - There is no install-mode page: 1.0 installs for the current user only, without administrator rights (decided 2026-11-07).
- P2. The installer's language follows the system's, Russian or English, with no language picker. The shortcuts page is Russian for language id 1049 and English otherwise.
  - **1.0:** NSIS takes the system's language when it is English or Russian, and English otherwise. No picker is shown (`displayLanguageSelector` off).
- P3. The shortcuts page applies to a fresh install only.
  - An unchecked shortcut is removed after the install has made both.
  - If the Start menu shortcut goes, the finish page starts the program directly.
  - Updates never show the pages and keep the shortcuts as they are.
  - **1.0:** the desktop shortcut is chosen on the finish page. An update (`/UPDATE`) shows no page and makes no shortcut (U8).
- P4. Names:
  - installer `Casual-Enjoyer-Setup-<version>.exe`;
  - program `Casual-Enjoyer.exe`;
  - shortcuts "Casual Enjoyer";
  - uninstall entry "Casual-Enjoyer", under HKCU for a per-user install (_Measured_ 2026-11-06);
  - app id `cs2casualenjoyer`.
  - **1.0:**
    - the setup is built by Tauri as `Casual Enjoyer_<version>_x64-setup.exe` and published as `Casual-Enjoyer-Setup-<version>.exe` (P12);
    - the program is `casual-enjoyer.exe`, after the crate's name;
    - the folder is `%LOCALAPPDATA%\Casual Enjoyer`;
    - the shortcuts are "Casual Enjoyer";
    - the uninstall entry is "Casual Enjoyer", at `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Casual Enjoyer`;
    - the identifier is `io.github.skik4.cs2casualenjoyer`.
- P5. Uninstalling keeps the app's data folder (`%APPDATA%\cs2-casual-enjoyer`), with the settings, the key file and the journal.
  - In electron-builder 26 the assisted uninstaller removes that folder only when run with `--delete-app-data`. `deleteAppDataOnUninstall: false` is a one-click-only option, so it changes nothing here.
  - **1.0, decided by the owner on 2026-11-08:** the data, in `%LOCALAPPDATA%\Casual Enjoyer\data` (P13), stays unless the user ticks "Delete app data" on the uninstaller's first page. The box is unticked by default.
    - Ticked, the data goes: the settings with the sealed token and key, the journal and the pool. So does 0.9's old folder, which 1.0 never reads since 2026-12-15 (P13).
    - The `webview` folder beside it goes on every uninstall, ticked or not: it is a cache of the window's page.
    - The app's folder goes once nothing is left in it.
    - An update never deletes anything.
    - The GSI cfg in CS2's folder stays either way.
    - The installer's hooks do this (`NSIS_HOOK_POSTUNINSTALL`). Left alone, Tauri's uninstaller removes only its own files, and its box only the folders named after the identifier, which 1.0 does not use.
- P6. The installer and the program are unsigned.
  - SmartScreen warns on the first install. README: "More info", then "Run anyway".
  - With no publisher configured, the updater skips its signature check, so an update is verified only against the sha512 in latest.yml.
  - Code signing was declined: this comes from this task's brief, and the notes I read give no date for it.
  - **1.0:** still unsigned. Updates carry a signature by the update key instead (U2), which is no code signing.
- P7. Contents: `src/`, `index.html`, `css/` and `assets/`, packed in one archive whose integrity is checked (C10), with maximum compression.
  - The only runtime dependency is the update library.
  - With Electron 45 the installer is about 116 MB.
  - **1.0:** the setup holds the program alone, the page built into it, and Tauri's uninstaller. There are no resources and no programs beside it.
    - WebView2 comes with Windows. Where it is missing, the setup fetches Microsoft's bootstrapper, Tauri's default.
- P8. There is no portable build, because the update library cannot update a portable exe. Users of the old portable versions need the installer once.
  - **1.0:** the same. Tauri's updater updates an installed copy only.
- P9. Build notes:
  - the include file lives in `installer/` because `build/` is git-ignored;
  - all of it sits under `!ifndef BUILD_UNINSTALLER`, because makensis runs with warnings as errors and unused variables would fail the uninstaller;
  - the file is UTF-8, which works because the build passes `-INPUTCHARSET UTF8`.
  - **1.0:** the hooks file is `app/windows/installer-hooks.nsh`, in UTF-8 for its Russian texts, as Tauri runs makensis with `-INPUTCHARSET UTF8`. Tauri downloads NSIS and its own NSIS plugin on the first build.
- P10. **1.0, decided by the owner on 2026-11-08:** when 0.9 is installed, the installer of 1.0 asks first, before any file of 1.0 goes in, whether to remove it. 1.0 is never installed beside 0.9. The installer's hooks do it (`NSIS_HOOK_PREINSTALL`).
  - 0.9 is found by its uninstall entry: in HKCU for an install for this user, in HKLM for one for all users. electron-builder names the entry, and a key of its own beside it, after a version 5 UUID of the app id `cs2casualenjoyer`: `8d588333-c735-583e-b5c9-6890b2ab610e`. The name is the same on every machine and in every 0.9.x installed with NSIS.
  - The question, in Russian or in English by the installer's language: 0.9 is installed, remove it now? The settings, the key, the pool and the journal stay, and 1.0 will not install while 0.9 is installed. For an install for all users, it adds that Windows will ask for administrator rights.
    - It shows in a silent install too, the one 0.9's updater runs: NSIS shows a message box with no default answer whatever the mode.
    - No stops the install of 1.0.
  - Yes removes 0.9 through its own uninstaller, from a copy outside 0.9's folder, so that the folder goes whole. The installer waits for the uninstaller to end.
    - An install for this user: `/S /currentuser --updated _?=<0.9's folder>`.
    - An install for all users: `/S /allusers --updated _?=<0.9's folder>`, started with administrator rights, which Windows asks for.
    - `--updated` keeps the data folder whatever the build would do by default (P5), and 0.9's files go all at once or not at all.
    - The GSI cfg in CS2's folder stays: 0.9's uninstaller never touches it.
  - Removed means the entry is gone afterwards, whatever the uninstaller's exit code. When 0.9 is still there, the install of 1.0 stops with a message: close 0.9 and run the setup again, or remove 0.9 in Windows Settings, under Apps.
  - Why before any file and before 1.0 runs: 0.9's uninstaller does two things that would hurt 1.0 later.
    - When a program named exactly `Casual-Enjoyer.exe` runs for the user, it closes every program of that name. `taskkill` compares names without case, so 1.0's `casual-enjoyer.exe` would close too.
    - It deletes 0.9's shortcuts "Casual Enjoyer" on the desktop and in the Start menu. For an install for this user, those are the paths of 1.0's own.
  - 0.9 is gone before 1.0 first starts. Its data stays in place; since 2026-12-15 1.0 brings nothing over (P13). Going back means installing 0.9.7 again, and it finds its data where it was.
  - Earlier the same day the hooks removed an install for this user silently, with no question, and left one for all users in place. The owner chose the question instead.
- P11. **1.0:** 0.9's updater runs 1.0's installer as `--updated /S --force-run` after the user's Yes, and as `--updated /S` when it installs at 0.9's quit.
  - Tauri's installer starts the app after a silent install only for `/R`.
  - So the hooks start 1.0 for `--force-run`, as 0.9 started again after each Yes (U8), and not after a quit (U9).
- P12. **1.0:** a release carries three files. `scripts/release-files.mjs` makes them from the setup Tauri built and signed:
  - the setup, `Casual-Enjoyer-Setup-<version>.exe`;
  - `latest.json` for Tauri's updater: the version, the date, and for `windows-x86_64` the setup's address under the tag `v<version>` with its signature;
  - `latest.yml` for 0.9's updater, laid out as 0.9.7's: the version, the setup's name, its sha512 in base64, its size and the date.
  - Before writing them, the script checks the setup as Tauri's updater will (U2): signed by the key in the config, for this version.
  - After writing them, it checks the folder as it will be uploaded: these three files only, and both manifests matching the setup.
  - Every 1.x release carries `latest.yml`, so a 0.9 that skipped releases still moves to the newest 1.x.
- P13. **1.0, decided by the owner on 2026-11-08:** everything 1.0 keeps is in one folder, `%LOCALAPPDATA%\Casual Enjoyer`, Tauri's default install folder (`adapters/src/data_dir.rs`):
  - the program, `casual-enjoyer.exe` and `uninstall.exe`;
  - `data\`: the settings (`settings.json`), the saved account and its friends list (`friends.json`, since 2026-12-15, S11), `gsi.json`, the pool, the journal and the app's log;
  - `webview\`: the WebView2 data of the window's page, a cache. Tauri would put it in a folder named after the identifier.
  - The data's folder is fixed. A user who installs the program elsewhere keeps the data in `%LOCALAPPDATA%\Casual Enjoyer` all the same.
  - **Dropped by the owner on 2026-12-15:** 1.0 brings nothing over from 0.9. Few people have 0.9, and they set 1.0 up anew: the key, the SteamID, the friends list; the pool starts empty and GSI writes its own cfg. The data move (`adapters/src/data_move.rs`, `legacy_settings.rs`, `win/aes_gcm.rs`) is gone. 0.9's folder stays on disk untouched; the uninstaller still removes it with the data when "Delete app data" is ticked. Removing 0.9 itself and the updater path from 0.9 are not data and stay as they are. What follows records the move as it was.
  - Every start that finds 0.9's folder, `%APPDATA%\cs2-casual-enjoyer`, brings it over before anything opens a file in the data folder (`adapters/src/data_move.rs`):
    - the files 1.0 uses move over, and a file 1.0 already has stays as it is. 0.9's `settings.json` never moves: it has the name of 1.0's file but not its format;
    - the GSI token and port move with `gsi.json`, so the cfg in CS2's folder keeps its text and a running CS2 keeps posting;
    - when 1.0 has no settings yet, 0.9's are brought over, credentials opened (S11);
    - then the old folder goes, with what 0.9 alone used: its settings and Electron's files. Going back to 0.9 then starts from nothing, which the owner accepted.
  - The old folder stays, for the next start to try again, when a file cannot be moved, 0.9's settings cannot be read or written, a credential cannot be opened, or the folder cannot be removed. The app's log says which.
  - A check run keeps a folder of its own and brings nothing over.

**Stored**

- The program folder, the shortcuts and the uninstall entry.
- The default per-user folder is `%LOCALAPPDATA%\Programs\cs2-casual-enjoyer`. This is where 0.9.0's one-click install went (_Measured_ 2026-11-06).
  - A read-only look later that day found the user's install elsewhere, and its uninstall entry had no InstallLocation. Unsettled.
  - **Settled** (_Measured_ 2026-11-08, read-only, on the owner's 0.9.7): an assisted install takes the product name, `%LOCALAPPDATA%\Programs\Casual-Enjoyer`. electron-builder keeps the folder in a key of its own, beside the entry.
- 0.9.7's uninstall entry (_Measured_ 2026-11-08, read-only, on the owner's install):
  - the key is `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\8d588333-c735-583e-b5c9-6890b2ab610e`;
  - `DisplayName` is "Casual-Enjoyer 0.9.7";
  - `UninstallString` is `"<folder>\Uninstall Casual-Enjoyer.exe" /currentuser`, and `QuietUninstallString` adds `/S`;
  - there is no `InstallLocation`.
- electron-builder's own key, `HKCU\Software\8d588333-c735-583e-b5c9-6890b2ab610e`, holds `InstallLocation`, `ShortcutName` "Casual Enjoyer" and `KeepShortcuts` "true".
- 0.9's shortcuts are `Casual Enjoyer.lnk` on the desktop and in the Start menu's Programs, each starting `<folder>\Casual-Enjoyer.exe`.

**Why**

- _User decision_ 2026-11-06: installer pages for windows and shortcut choices (0.9.1).
- The installer must need nothing beyond itself. Players are asked for nothing but the token or key (no-extra-setup, recorded by 2026-10-30), and the app writes its GSI config by itself.
- Difference from the notes: auto-update first calls the installer "one-click per-user". The code has been assisted since 0.9.1, and the code wins.
- _Owner decision_ 2026-11-08: 1.0's installer removes 0.9, not 1.0's first start (P10). Run at the first start, 0.9's uninstaller would delete 1.0's shortcuts, and 1.0 itself would close whenever 0.9 was open too.
- _Owner decisions_ 2026-11-08, for 1.0:
  - The installer asks before it removes 0.9, and removes an install for all users too, with the administrator rights Windows asks for (P10). Telling the user to remove 0.9 by hand, and stopping, would break the move from 0.9's updater: once 0.9 is gone, the setup it downloaded sits in a hidden cache, and the user would have to fetch 1.0 from GitHub.
  - Tauri's own pages (P1). Pages like 0.9's would need a copy of Tauri's template, to be carried over by hand with every Tauri update.
  - "Delete app data" also deletes the data folder (P5). Whoever ticks it asks for that, and the token and the key should not stay on disk against that wish.
- What 0.9's uninstaller does was read in electron-builder 26.0.12's templates, the version 0.9.7 was built with: `uninstaller.nsh`, `include/allowOnlyOneInstallerInstance.nsh` (`_CHECK_APP_RUNNING`), `common.nsh` (`setLinkVars`) and `include/installUtil.nsh` (`uninstallOldVersion`). What 0.9's updater passes was read in electron-updater's `NsisUpdater.doInstall`. When Tauri's installer runs the hooks, and that it starts the app for `/R` only, was read in Tauri CLI 2.12.4's template.

**Code**

- `package.json:29-75` (nsis `:43-58`, fuses `:61-67`, publish `:69-74`).
- `installer/installer.nsh:1-73`.
- `README.md:7-11`.
- 1.0:
  - the bundle's settings in `app/tauri.conf.json`, under `bundle`;
  - the hooks in `app/windows/installer-hooks.nsh` (P5, P10, P11), named there under `bundle.windows.nsis.installerHooks`, with their tests in `app/src/installer.rs`;
  - the release files in `scripts/release-files.mjs` (P12), with their tests in `scripts/release-files.test.mjs`;
  - the procedure in `docs/release.md`.

## 12. Smells and open questions

**Settings**

- A read failure turns into data loss. Any failure to read settings.json other than "no file" reads as "no settings": broken JSON, a file locked by an antivirus or a backup tool. That shows the first-start tutorial, and the next patch writes a file holding only that patch.
  - The rewrite should keep the unreadable file, never write over it on a failed read, and write atomically (a temporary file, then a rename).
  - Reads are also not queued behind writes.
  - **1.0** (`adapters/src/settings_store.rs`): its own file, `settings.json` in its own data folder (P13), with a `version` field. It was `settings-v1.json` until the owner dropped the suffix on 2026-11-08. 0.9's file of the same name, in 0.9's folder and format, is brought over and never read as 1. Not since 2026-12-15 (P13).0's. Every write is atomic. A file that is no JSON object is moved aside as `settings.json.broken-<ms>` and never written over. A file that cannot be read blocks every write until a load works. Fields 1.0 does not know are kept. Credentials are sealed with DPAPI as `{"dpapi": "<base64>"}`; one that cannot be sealed is left out of the file rather than kept in the clear, unlike S6. One owner writes the file, so changes no longer race.
- No schema, anywhere:
  - The core accepts any patch keys and values.
  - The `AppSettings` type in `src/shared/types.js:137-142` lists 3 of the 7 fields.
  - `tutorial_done` appears in a test but in no code.
- The first start is defined by the settings file's absence. So a user who skips the tutorial without saving anything sees it again, and a broken file brings it back.

**Languages**

- The language is stored twice: settings.json `language` and local storage `app_language`, each written at different moments (I3).
- Settings are loaded twice at start (`src/core/app.js:156`, `src/core/app.js:285`).
- The DOM pass runs twice per switch, as a listener and again explicitly (`src/i18n/dom-i18n.js:72-84`).
- The DOM pass's `html` target and `data-i18n-params` are unused by the page.
- `t()` returns an empty text for a missing key, and no test checks that the two locales hold the same keys.
- Four keys appear unused: `index.apiTokenKeyLabel`, `index.apiTokenKeyTitle`, `friends.temporarilyNotSupported`, `mapFinder.fofTitle`.
- "An unknown error occurred" is hard-coded English (`src/utils/error-handler.js:63`).
- Number and date formats are spread over three views (I8).
- The page has no `lang` attribute and no `<meta charset>`. Its only non-ASCII characters are three icon alt texts.
- Texts disagree with the UI:
  - the privacy note says "Update Friend List" («Обновить список друзей»), but the button reads "Load friends";
  - the SteamID64 link's tooltip says "Open your profile in Steam", but a click opens the SteamID help card;
  - the key help says to click "the SteamID64 field label".
    - **1.0, variant 1:** closed with [02](02-account-and-friends.md) smell 28: the key help now says the «SteamID64» link explains where to find it.

**Tutorial**

- The 1.2 s steps of the made-up connection are hard-coded outside `TUTORIAL_TIMING` (`tutorial-mock-data-manager.js:170-174`).
- The comment "force position above" for step 9 does not match the call, which forces nothing (`tutorial-manager.js:166-171`).
- Join interception covers every row, not only the made-up friend's, and does nothing on steps 1 to 6.
- The made-up data manager hides whatever card is open.
- Step 3 opens the help only when no card is shown.
- Enter, Backspace and Esc are captured for the whole document.
- The steps carry inline style attributes, which keep `'unsafe-inline'` in the policy.
- The "tutorial running" guard is repeated in five places in `app-friends-manager.js`.
- Copying the releases link, instead of opening it, has no recorded reason.
- Decided for 1.0 (owner, 2026-11-07): the tutorial is remembered once finished or skipped (T2).

**Window and process**

- No single-instance lock. Two instances would mean two GSI listeners, two updaters and two writers of the same settings file. **1.0:** one instance (W10).
- No crash or hang handler for the page.
- No window bounds memory. Is that wanted?
- Nothing is flushed on quit (Part 1, edge cases).
- Electron's default menu is only hidden, so whether reload and developer tools work in the shipped build is unknown. A reload is a real path in the code, and joins of the same account survive a friends reload; whether a page reload must keep running joins is undecided.
- Whether a double-click on the title bar maximizes was not checked.
- `steam-log-cs2` names both an invoke handler and an event.
- The version reads "vunknown" when the core cannot give it.

**Logging**

- Core and forwarded page logs go only to standard output, which a packaged app does not have. Production logs are effectively lost, yet every info line still crosses the bridge.
- A refused URL is logged in full, including a SteamID64 and a connect token.
- Decided (owner, 2026-11-07): a rotating log file with redaction (G6).

**Updates**

- `check()` joins a running check only after the update library has announced it. A click in the moment between the call and the announcement would start a second request; the footer's own guard covers the click, but not the timer.
- A version on offer stops all checks (U4). A release published after the offer is missed until a restart, and the user may first install the older version.
- The user can say Yes during a join, and the app restarts mid-join with no warning. Decide whether to warn, or to wait for the join. **Decision (owner, 2026-11-08), 1.0:** a Yes while a join runs waits for the joins to end, and the notice says the update installs once they have; the restart then comes by itself.
- "MB" here are MiB: the 0.9.7 installer of 116,098,843 bytes would read "of 111 MB".
- Bridge to 1.0 (v1-rewrite-plan): the last 0.9 release must move users to 1.0's updater. 0.9 reads only `latest.yml` and an NSIS setup exe from the GitHub releases, and installs silently with a forced restart. How a Tauri 1.0 is delivered through that path, and how its own updater (Tauri's signed manifest) takes over, is open.
  - **Found 2026-11-08** in the code: 0.9's updater runs the setup named in `latest.yml` as `--updated /S`, adding `--force-run` after a Yes.
  - A Tauri setup knows neither `--` flag, so 1.0's installer hooks ask to remove 0.9 and remove it on a Yes (P10), and start 1.0 after the Yes in 0.9's offer (P11).
  - From then on, Tauri's updater with its signed manifest updates 1.0.
  - Not yet tried: whether 0.9's updater takes a Tauri setup through its `latest.yml` and sha512. That is the test on a spare Windows user, before the release.

**Installer**

- Three names for one app:
  - `cs2-casual-enjoyer`: the package name, used for the data folder, the install folder and the updater cache;
  - `Casual-Enjoyer`: the product name, used for the exe and the uninstall entry;
  - "Casual Enjoyer": the shortcuts and the title.
  - The app id is `cs2casualenjoyer`. 1.0 must still find 0.9's data in `%APPDATA%\cs2-casual-enjoyer`.
- `deleteAppDataOnUninstall: false` has no effect on this assisted installer (P5).
- The uninstaller leaves the GSI config in CS2's folder. Covered by the GSI spec; is that intended? **1.0** needs it: when 1.0's installer removes 0.9 (P10), a running CS2 keeps posting to the same endpoint, now 1.0's.
- Unsigned: the decision is recorded in this task's brief, without a date.
  - SmartScreen judges an unsigned file by that file's own reputation, so each new installer may warn again on a fresh install. This is general behaviour, not measured here.
  - Updates download without a browser, so they should not meet SmartScreen (_Inferred_).

**Visual and markup**

- 24 of the 106 tokens in `css/variables.css` are unused, among them `--gray-100` to `--gray-800` (except 600), `--blue-dark`, `--panel-bg-gradient`, `--shadow-dark`, `--z-base` and `--z-dropdown`.
- Five tokens and three literal hex values are not Steam colours (V1), against the user's rule.
- Font sizes mix em tokens (`--font-size-*`) with px literals (13 px appears 14 times).
- `.gsi-status` declares `gap` twice (`css/gsi-status.css:6`, `css/gsi-status.css:9`).
- Utility and other classes no page or script names: `mb-*` except `mb-sm`, `flex-*`, `center-row`, `link-underline`, `param-link`, `form-element`, `section-spacing`, `underline`, `window-bar-title-container`.
- `css/responsive.css` has Russian comments.
- Icons are tinted two ways: CSS filter chains that approximate the greys, and masks in the current colour.
- The views are not marked as tab panels, and the tabs have no arrow-key navigation.
- Licence: Motiva Sans ships at the user's request (2026-11-06), after the user was told that an app or embedding licence would be needed. Whether 1.0 ships it is a decision to take again knowingly.

**Security**

- `https:` to any host is allowed out to the browser. The app itself links only to GitHub. Narrow it?
- The core does not check payloads or the calling frame (C4).
- Credentials cross the bridge in plain text and sit in the page's field. In a design with a Rust core, they could stay in the core, with the page seeing only "set" or "not set". **Decision (owner, 2026-11-07), 1.0:** they stay in the core. The page sends what the user types or pastes, and gets back the credential's kind, account, expiry and state, never the token or key ([02](02-account-and-friends.md), 2).

**Not settled here**

- Whether values written by the asynchronous encryption calls (0.9.2 and later) keep the "v10" layout measured on 2026-11-04 for older values. **Settled 2026-11-08**, read-only on the owner's file written by 0.9.7: they do, and the key in `Local State` is sealed by DPAPI with no entropy (`adapters/src/legacy_settings.rs`, removed 2026-12-15 (P13)).
- Whether a `steam://` link click passes through navigation, through the external-protocol permission, or both. The allow-list guards both paths, so either is safe.
- Where the user's install actually is (Part 11, Stored).
- For the rewrite's own checks (live-app-checks): a development window steals focus from a running game, and the development app writes the user's real settings. The new app should allow an overridden data folder and a hidden or offscreen run, and its checks must block `steam://` link clicks and never touch the clipboard.
