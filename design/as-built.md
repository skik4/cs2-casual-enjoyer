# As built

How each stage of [plan.md](plan.md) came out against the design, after the design session's review of its renders. Differences the review accepted are listed here, so the design and the app do not drift apart silently.

## Stage 1: the window and its style (5a8b29d, fixed in d1689f4)

Reviewed on 2026-11-27 against headless renders of the page.

- Matches: one ground and the tokens, the 720 column, the title bar, the two button sizes, outlined fields, tabs underlined only when active.
- Fixed after the review: weight 500 in place of 600 for names and titles (Motiva Sans has no 600, so 600 drew bold); the map name in a second line at 400; the tab count 4 after the name; the drawn magnifier in the nickname filter; the tutorial text left-aligned.
- Accepted as built:
  - the CS2 launch overlay in the tutorial card's look until stage 3 removes it;
  - the active tab's count in `text-2`, the others in `text-3`;
  - the column 900 wide from a 1200 px window and 1080 from 1600 px (today's L3 scaled by 720/800);
  - the footer's Steam and GitHub logo links in place of text links.

## Stage 2: the state block and one button per row (0132854)

Reviewed on 2026-11-27.

- Matches: the state block with its steps (done grey; the current line red, yellow or green; plain text), one long button per row, avatars without frames, the reasons in the second line, the attempt started last shown in the block.
- Decided in the review:
  - a sentence takes one place: the map and the score, or the map alone;
  - `joinState.missingServer` and `joinState.mapOne` ([texts.md](texts.md));
  - a map join names the map alone while connecting;
  - every row with Join off has its name in `text-2`, the joined friend and the user's map included (the renders 07 and 08 were redrawn to match).

## Stage 3: the CS2 launch in the state block (02feb62)

Reviewed on 2026-11-27.

- Matches: the five phases in the state block (title, sentence, buttons; the spinner and the warning sign before the title; no steps), the overlay gone, "Ожидание CS2" with the link "Запустить CS2" in the footer.
- Decided in the review:
  - the spinner's track is `hair`, a token, in place of the stand's 15% white (the stand now draws the same);
  - the update notice's links are weight 500, like every footer link;
  - `gsi.restart` without the imperative, and "the game state" in `gsi.active` ([texts.md](texts.md)).
- Left to the owner: whether Close or Launch takes the focus when a launch phase opens.

The owner's answer on stage 3's question: Close keeps the focus when a launch phase opens (recorded in 05 §10.4).

## Stage 4: notices (516f56c, fixed in 99d6fa2)

Reviewed on 2026-11-27.

- Matches: one notice at a time above the state block, on the ground: icon, line, sentence, action, square close.
- Accepted as built: the help cards as info notices (title as the line, sections in the sentence's style, links 13.5 medium).
- Decided in the review ([texts.md](texts.md), "Notices" and "Help cards"):
  - impersonal texts for the remaining errors and both help cards;
  - `notice.rateLimited` promises no retry;
  - `notice.tokenExpired` names no lobby until stage 8;
  - `notice.tokenSoon` comes with stage 6, on EX-2's 60-minute threshold;
  - New token, Enter key, Retry and Account as the credential and load notices' actions;
  - the window's 18 px cross as the notices' close.

## Stage 5: the Servers tab (c88a328)

Reviewed on 2026-11-27.

- Matches: the status line on top and "Только Prime" in the tabs row; drawn chevrons; server rows with their friends, "новый матч" and the reasons; the sections, the pool asking in place, the key rows.
- Accepted as built:
  - the pins stay until stage 8: the square before Join, the pinned row above the maps, a 1.6-stroke pushpin;
  - the friends-list sources keep two buttons, Прочитать and Очистить, with every count in one column;
  - "Подтвердить" / "Confirm" for the armed clear; "Prime {count}" with no colon; the stopgap empty text pointing to «Серверы».
- Decided in the review:
  - section heads at 500;
  - the reading line in `text-2`, the spinner's arc `blue`, added to 07 V5's blue uses;
  - the key toggle reads Скрыть while the field is open;
  - "из открытых списков друзей" as both friends-list sources' second line.

## Stage 6: the Account tab (4d2a953)

Reviewed on 2026-11-27. The last stage built by the session that built stages 1 to 6.

- Matches: the profile, the token, SteamID and key rows, the setup with its numbered steps, `notice.tokenSoon`, the Friends tab without the account bar; positions as in 10 and 11, offset only by the lobby maps row, which comes in stage 8.
- Decided in the review:
  - every start that needs the setup opens the Account tab, not the first start alone (02 ST-3's daily expiry, where 0.9 forced its panel open);
  - `notice.tokenExpired` shows at expiry even after `notice.tokenSoon` was closed: each is once per token;
  - until stage 8 the no-token block says "Аккаунт" / "Account" and names no lobby, with no steps under it ([texts.md](texts.md));
  - with a key, the SteamID row shows the entered SteamID64;
  - an expired token always opens the setup (AP-1), so the profile's red dot is for a token Steam turned down; the token line is not clickable, New token sits one row below it;
  - the Russian status lines and placeholders as built; "Загрузка…" with the ellipsis sign;
  - while the setup is already on screen, `notice.tokenExpired` drops its New token action and keeps its close. Widened by the owner on 2026-11-28: every notice with New token drops it there.

## Stage 8: the lobby

Built on 2026-11-28 by the main session, checked by `screen-checker` against 01, 02, 03, 04, 06, 11 and 12 on the stand (`design/stand/app`).

- Matches: the block's texts, steps, Start search and Stop, the check box under the button, the chips, the in-lobby square, the empty Friends view.
- Decided by the owner on 2026-11-28 (09 LB-8, LB-13): leaving a match for the menu makes the search quiet; the design had no such state, so the block says "Пауза в меню" / "Paused in the menu" with a sentence of its own (`lobby.quiet`, `lobby.quietSub`), Stop and Start search as its buttons, and no current step.
- Built as the design draws it, where `components.md` said nothing:
  - the check box shows only while the lobby has members (12-empty and 05's lobby without friends have none);
  - the chips show in the setup too (11-first-start), and only once casual's maps or a server are known;
  - "Участники: Миша и Коля" with «и» before the last name, as `texts.md` says, where 01 had a comma;
  - a lobby attempt that connects to any lobby map says "Подключение к серверу {maps}." (`lobby.connectingMaps`), since the design words only the move to the lobby server;
  - on the lobby server with members elsewhere and none beside the user, "{others} на другом сервере: {place}." (`lobby.isHereSubAlone`);
  - "и" / "and" before the last name of a list (`lobby.and`).
- Left as before, outside the stage: the dot before a row's last word sits 2 px further right than in the renders; the title bar's icons differ by a pixel or so.

## Stage 9: the tutorial

Built on 2026-11-28 by the main session, checked on the stand's 16-tutorial against the design's.

- Matches: the card's width, "6 из 11" over its track, the title, the text, the keys line, the three buttons at the right, the target's outline.
- As built: the card stands 10 px under its target, as 07 T3 places it, where the render had it lower; the made-up friend shows on steps 4 and 5 only (and on the map square's step 9 since 2026-12-16, of twelve; step 8 of fourteen later that day), and the old step 9 cycle of his row went, since the steps are now the state block's.
- Step 8 points at the check box; while the lobby has no members, and so no check box, the card centres. Since 2026-12-16 the settings are steps 11 to 13 at the end, the check boxes' Search section one of them.

## Exclude server and Not Prime

Built on 2026-12-15 by the main session, on the owner's decisions of that day (04 §7.7, §8.6). The design's renders predate it, so there is no screen to compare with.

- The line under the state block's steps and the server rows' Return and "not Prime" are as `components.md` and `texts.md` now describe them.
- The stand has two scenes for the line, `18-current-server` and `19-last-server` (renamed `place-current` and `place-last` in stage 10). They were not rendered on 2026-12-15: headless Edge 159 gave an empty page there, even for a bare data URL, so the line's look in a real window is unchecked.

## Key first

Built on 2026-12-15 by the main session, on the owner's decision of that day: Steam's pages stopped showing the token on 2026-12-01/02 (`docs/research/2026-12-steam-token-source.md`). The renders predate it.

- The setup's step 1 opens the API key page, the field takes that page copied whole, and the SteamID fills itself from Steam on this computer (02 CR-1, SI-7). The step's look is as before; its words are in `texts.md`.
- The profile's token row and its "Ключ Steam Web API вместо токена" row became one credential row that names the credential in use, so the profile has two rows where 06 drew three. With no token to get, a row offering a token had nothing to offer.
- The notices of an expired or turned-down token offer "Ввести ключ" in Join's look, where the design had "Новый токен".
- The help leads with the key and its page; the token follows with no link.

## Stage 10: the side rail (573ae82, 99e64ac, 67b036e, c957712)

Built on 2026-12-15 by the main session in four commits: the frame (the rail, the page heads, Settings, the footer's server line and the update), the lobby maps window, the one-line rows, and the tutorial's keys.

- The rail's foot: the hairline stands 10 from the buttons on each side and the version 8 under the logos, as the design's render spaces them, where `components.md` says 6 and 4.
- Settings: while a token is in use, the key's rows stand under their own head "Ключ Steam Web API" after the player sources, so the page has four heads then; with a key it has three and the line "Списки друзей читает основной ключ API.".
- The lobby maps window:
  - "Снять все" is one input to the core, not a toggle per map, so a second click before the next snapshot checks nothing again.
  - "Изменить карты" is shown off, its reason in its tooltip, before the key and before any map is known (owner, 2026-12-15) (no rotation, no finder's map, no lobby map); the window closes when its link goes or turns off (a join, the CS2 launch, the setup).
  - While it is open it keeps the keyboard: Esc closes it wherever the focus is, and Tab goes round its own controls.
  - On a first start the account is still in its setup, and the tutorial's step 6 points at the link shown off; a click on it does nothing there, Next goes on.
- The rows: the player sources' rows and the key's keep two lines, 52 high; "Удалить из пула:" stays 13.5 where the design's row has 13.
- The tutorial: two texts more than the design had, the arrows' names for screen readers; Enter presses the focused button, and the keyboard stays on the same button of the next step's card; a held arrow walks one step.
- Not yet compared with `design/screens`: CS2 ran while parts D and E were built, and checks render only while it is closed. Only the maps window and the state block were rendered on the stand, while part C was built: they matched `10-maps-window` and `01-idle`, but for a focus ring on the window's first box after a synthetic click.
