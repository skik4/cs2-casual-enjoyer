# Plan: from today's page to variant 1

Stages for the UI work after [docs/plan.md](../docs/plan.md) step 9. They follow that plan's rules:

- each stage ends with its tests passing and a clean `npm run check`;
- every rule has a test that names it;
- the real window is never opened without the owner's word;
- each stage's spec edits go into `docs/spec/` with its tests, as [spec-changes.md](spec-changes.md) lists them.

Stages 1 to 6 change the look and the wording only. Stages 7 and 8 add behaviour. Stage 9 is the tutorial. A stage that changes something met in game ends with its list of what is still unverified there.

1. **The window and its style** (07 §2, §3).
   - One ground, `#25282e`, for the title bar, the content and the footer: the tokens of [tokens.json](tokens.json) in place of today's V1 set. `--bg-item`, the radial dialog gradient and the bands go.
   - Corners: 2 for controls, 14 for chips, 4 for the tutorial card.
   - No lines between zones or rows; the 720 column; 26 between parts.
   - The title bar: name, language, tutorial, minimise, close. The Tutorial button becomes a square with the drawn question mark.
   - Tabs: Друзья, Серверы, Аккаунт. Only the active tab has a line, and the tab's own tool sits at the right.
   - Tests: the V rules as rewritten; every colour of the page's CSS found in `sp.css` (the stand's `check-colors.mjs` as a script test); the two button sizes; no emoji; every character in the fonts.
2. **The state block and the rows, for joins** (03 §11, 02 §13).
   - The join bar becomes the state block with its steps: waiting red, connecting yellow, on the server green. Done steps are grey, and nothing else turns a colour.
   - Rows keep one long button:
     - Join;
     - Cancel while an attempt to that friend or server runs;
     - Join off, with the reason in the second line ("тот же сервер", "матч завершён", "текущий сервер").
   - Gone: "Wait for a slot", the "free slot" words, avatar frame colours and the status words in rows.
   - Tests: every status of 03 §4.3 drawn in the block; every row case of the table in [components.md](components.md); several attempts (see "Open questions" in [spec-changes.md](spec-changes.md)).
3. **CS2 launch in the state block** (05 §10.4, §10.5).
   - Today's overlay goes, and its five phases are drawn in the block.
   - The footer's "Ожидание CS2" gets a "Запустить CS2" link.
   - Tests: each phase, the footer offer, Close dropping the join.
4. **Notices on the same ground** (07 §6, 02 §17).
   - One notice at a time above the state block: a drawn icon, a line, a sentence, its action, a square close.
   - Tests: each kind, replacement by the next, close.
5. **Servers tab** (04 §10).
   - Maps → Servers.
   - Rows as in [components.md](components.md): the status line on top, and the sources and the key at the bottom with buttons in place of links.
   - Clearing the pool asks in a row of three buttons.
   - Tests: the 04 §10 cases in the new form.
6. **Account tab and setup** (02 §16).
   - The account bar and panel become the Account tab: profile, token row, SteamID, the key instead of a token.
   - Setup: three steps, impersonal.
   - The first start opens the Account tab, with "Нужен токен Steam" in the state block.
   - Tests: 02 §16's states (setup, working, editing) in the tab.
7. **Casual's maps from CS2's files** (new; 05 §2, 04 §10.4).
   - In the adapters, a read-only reader of CS2's `game/csgo/pak01_dir.vpk` (VPK version 2). The tree gives each file's archive, offset and length; data with archive index 0x7fff sits after the tree. A reader of about 50 lines did this for the design.
   - Read two files:
     - `gamemodes.txt`: through the KeyValues parser of 05 §3, `gameTypes` → `classic` → `gameModes` → `casual` → `mapgroupsMP` → its `template#include` (`sddhcasual` on 2026-11-23) → each listed map group's `maps`;
     - `resource/csgo_english.txt`: `SFUI_Map_<code>` for each name.
   - Read once per start, with CS2's folder.
   - Without CS2, or when a read fails: the maps seen on casual servers, named by 04 §10.4's rule.
   - Map names everywhere come from here, replacing 04 §10.4's fixed table.
   - Tests: a small VPK built in the test with both files, in the dir file and in an archive; `gamemodes.txt` with a commented-out group; a missing file; a missing name.
8. **The lobby** (new spec section, drafted in [spec-changes.md](spec-changes.md), "The lobby").
   - The model: maps, members, the check box.
   - The lobby server rule; the states and their steps; joins toward the lobby server.
   - "Ждать на другом сервере".
   - After a match: search again, and stop if the server itself moves to a lobby map.
   - A plain Join stops the lobby, and the settings stay.
   - Lobby members outside casual stay listed.
   - A lobby without friends replaces the pins and the keeper of 04 §12, which go.
   - The core gets the lobby as a state machine beside the join engine; it starts attempts through the engine and never sends a connect itself.
   - Tests: replay tests over recorded presence and GSI for each rule; the pins' and keeper's tests are rewritten for the lobby without friends.
   - Unverified in game:
     - whether the official rotation matches `gamemodes.txt`;
     - a connect from inside a match to the lobby server when a slot opens;
     - telling the server's own map change from the user's server change after a match;
     - the lobby server rule with friends who do not run the app.
9. **Tutorial** (07 §5).
   - The card on the window's ground with Steam's menu shadow, and no scrim.
   - Eleven steps, impersonal, as [texts.md](texts.md) lists them; the made-up friend stays for steps 4 and 5. Twelve since 2026-12-16, with the map square's step 9, where the made-up friend shows too (07 §5); fourteen later that day, the settings moved after the joins with steps of their own for the search's check boxes, the player sources and the custom friends (07 §5).
   - Tests: 07 §5's T rules for the new steps.

10. **The side rail** (owner, 2026-12-15; [spec-changes.md](spec-changes.md), "The side rail"). Before the 1.0 release.
    - The window: the rail with Друзья, Серверы and Настройки, their counts, the tutorial and the language at its foot, tooltips on hover and focus; the title bar without the name; the content from 20 after the rail to 64 before the edge.
    - The pages: a head with the name, the count and the page's tool. The Account tab becomes Настройки, with Аккаунт, Поиск and Источники игроков; the sources and the key's rows leave Серверы.
    - The state block: the title at 19, the link "Изменить карты" in the capital line, hidden on Настройки. The chips row goes for the lobby maps window.
    - One-line rows for friends, maps, servers and the profile's rows.
    - The current or last server moves to the footer, with its actions as links.
    - The version and the logos move to the rail's foot. A version on offer turns the version green; the update's question (gone since 2026-12-16), download, install and the user's check show in the footer in the CS2 state's place, and the server line drops its label meanwhile.
    - The tutorial: the arrow keys and Esc, drawn as caps; step 6 at the link; steps that opened the Account tab open Настройки.
    - Tests: the rail's items, counts, selection and tooltips; the state block hidden on Настройки only; the maps window (ticks saved at once; Готово, Esc and a click outside close it; the focus back on the link); the footer's server line with Не Prime, Исключить and Вернуть; the green version and its tooltips per phase; the update's phases in the CS2 state's place with the label gone; a broken download putting the CS2 state back; the tutorial's keys, Enter and Backspace taken no more; the page's colours in `sp.css`; the two button sizes.
    - `tokens.json` gains `shade`, rgba(0, 0, 0, 0.5), with the stage: the dimmed window and the tooltip's shadow. The style test binds every colour token to a variable of the page, so the token waits for the code.
    - Unverified in the real window (WebView2): the rail's drag region, the tooltips' timing, the maps window over the page, the footer's fit with Windows' own font rendering.

Texts move with their stage: each stage adds its keys of [texts.md](texts.md) to `en.ts` and `ru.ts`, removes the keys it ends, and keeps both locales with the same keys.
