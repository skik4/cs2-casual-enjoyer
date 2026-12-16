# Components

Every part of the window, as [style.css](style.css) draws it. Class names are the stand's, not a requirement for the app. Sizes are CSS pixels. Colours are named as in [tokens.json](tokens.json).

The side rail of 2026-12-15 changed the window's frame, the state block, the rows and the pages; the steps, buttons, check box, notices, the empty list and the setup stay as they were.

## Window

- 850 x 900 at start, as today (07 W1); minimum 850 x 800. One colour edge to edge: `ground` #25282e.
- Left to right: the side rail, 56 wide and the window's full height, then the page.
- The page, top to bottom: the title bar, the page's content, the footer.
- The content runs from 20 after the rail to 64 before the window's right edge (710 wide at 850), with 8 above its first part. Its parts are 22 apart and separated by space only:
  1. notice (when there is one);
  2. state block (on Друзья and Серверы; not on Настройки);
  3. the page's head;
  4. the page's list or sections.
- The list scrolls; the parts above it stay. Настройки scrolls whole. The renders cut a list at the footer.
- A wider window widens the content; the margins stay.

## Side rail (`.rail`)

- 56 wide, on the ground, the window's full height. Its top 40 belongs to the title bar's drag region.
- From 52 down, 4 apart, one 40 x 40 item per page, each a drawn icon 20 square in `text-2`:
  - Друзья: two people (`users`), with the count of listed friends;
  - Серверы: the folded map (`map`), with the count of maps in the list;
  - Настройки: a cog (`cog`).
- The count: 10.5 bold `text-2`, at the icon's top right (28 from the item's left, 2 from its top). No count while there is nothing to count.
- The active page: its icon in `text`, and a bar 3 x 22, radius 2, in `blue` at the window's left edge, centred on the item.
- At the rail's foot, 12 above the window's edge, top to bottom:
  - the tutorial (the drawn question mark, 16 square) and the language (RU / EN, 11.5 bold), the 32 x 32 window buttons of the title bar before, 8 apart;
  - a 24 x 1 `hair` line, 6 above and below;
  - Steam's and GitHub's logo links, 32 x 32 window buttons with the logo 18 square, grey, white on hover, as 1.0 draws them in the footer today;
  - the version, "v1.0.0" at 11 in `text-3`, 4 below the logos: a button that checks for updates (07 U3, U16), or with a version on offer, opens the install's question; **since 2026-12-16 (owner)** updates at once, its tooltip asking.
- The page items are tabs, not buttons, so 07 V3 and V4 keep two sizes.
- **An update on offer** (owner, 2026-12-15): the version turns `green`, 11 bold, and that is the only sign. The footer shows nothing until the version is clicked. The same holds once a version is downloaded but not installing, and after a download broke off.
- Each item names itself in a tooltip on hover and on keyboard focus: Друзья, Серверы, Настройки, Показать обучение, Сменить язык; the logos keep their titles of today (`index.footerSteamProfileTitle`, `index.footerGithubProfileTitle`) as tooltips. The version's tooltip:
  - nothing on offer: Проверить обновления;
  - a version on offer: Доступно обновление 1.0.1. Обновить? (2026-12-16; a click updates);
  - downloaded, not installing: Обновление 1.0.1 скачано. Установить? (2026-12-16);
  - downloading, waiting for a join, installing: the footer's text of that step (2026-12-16);
  - after a broken download: Обновление 1.0.1 не скачалось, нажатие повторит загрузку.

## Tooltip (`.tipbox`)

- Steam's button grey #3d4450, with `text` at 12.5 regular; 6 above and below, 10 at the sides; radius 2; one line.
- Lifted by a shadow `0 2px 8px rgba(0, 0, 0, 0.5)`.
- On the rail: 10 right of the item and centred on it, with an 8 square arrow, turned 45 degrees, pointing at the item.

## Title bar (`.bar`)

- 40 high, on the ground, over the page only; a drag region together with the rail's top.
- No name: the taskbar names the window.
- At the right, two 32 x 32 window buttons in `text-2`: minimise and close, 8 from the window's edge.

## State block (`.state`)

What the app does now. It shows on Друзья and Серверы. On Настройки it is hidden, and the page fits the window. Before the first friends list loads, it says "Нужен ключ Steam API" ("Нужен токен Steam" until 2026-12-15).

- Left column, top to bottom, 5 apart:
  - the capital line, 11.5 bold, letter-spaced 1.2, upper-case, `text-2` ("Лобби · Dust II", "Подключение", "CS2");
    - in the lobby's states it is followed, 14 after, by the link "Изменить карты" (13 medium `blue`), which opens the lobby maps window;
    - with no key yet the link is shown off, in `text-3`, its reason in its tooltip: "Карты лобби выбираются после загрузки списка друзей." (owner, 2026-12-15: show but block, so that the tutorial's step 6 points at it on a first start); so it is while no map is known yet, "Карты casual пока не известны.";
  - the title, 19 medium;
  - one sentence, 13.5 `text-2`, line height 1.5, on one line where it fits.
- Right column (`.side`): one or two long buttons, aligned right. The check box "Ждать на другом сервере" is in Настройки only, as since 2026-11-29 (02 AP-8); the mock-ups of 12-15 drew it here by mistake.
- Under both columns, 12 below, the steps.
- Buttons by state:

  | State                  | Buttons                            |
  | ---------------------- | ---------------------------------- |
  | lobby set up           | Начать поиск (Join look)           |
  | lobby running          | Остановить                         |
  | join running           | Отменить                           |
  | join done              | none                               |
  | CS2 launch offer       | Закрыть, Запустить CS2 (Join look) |
  | CS2 launch failed      | Закрыть, Повторить (Join look)     |
  | CS2 launching, running | Закрыть                            |
  | no key                 | Начать поиск, off                  |

- Titles may carry a drawn icon before them, 20 square: the spinner while CS2 launches, the warning sign when it failed.
- The sentence does not repeat the current server, since the footer shows it.
- The current or last server's line, added under the steps on the morning of 2026-12-15, moved to the footer the same day.

## Steps (`.steps`)

- Three equal columns, 4 apart; each a 2 high track above its name (12 regular, 8 under the track).
- The names are the same for the lobby and a plain join: Ожидание, Подключение, На сервере.
- States:

  | Step                | Track            | Name     |
  | ------------------- | ---------------- | -------- |
  | not reached         | `hair`           | `text-3` |
  | done                | `text-2`         | `text-2` |
  | current, waiting    | `red` #de3618    | `text`   |
  | current, connecting | `yellow` #ffc82c | `text`   |
  | current, on server  | `green` #59bf40  | `text`   |

- Nothing else turns a colour: not the title, not the names, not the rows.
- No step is current before the lobby's search starts.
- The lobby is on "На сервере" both when everyone is on one server and when the user is on the lobby server while others are elsewhere.

## Buttons (`.btn`)

- Two sizes only, as 07 V3 and V4 keep them: long 144 x 32, square 32 x 32; radius 2; 13.5 medium.
- Join (`.pri`): Steam's gradient `linear-gradient(to right, #47bfff 0%, #1a44c2 60%)`, 330% wide at 25%, sliding to 0% on hover; white text.
- Every other button: `button` #3d4450 with #dfe3e6 text.
- Off (`.off`): `button-off` #2e3136 with 50% white text, no hover.
- The in-lobby square (`.sq`): grey with the drawn person-plus. In the lobby (`.on`): `in-lobby` rgba(26, 159, 255, 0.22) with the person-check in `online`.
- The map square (02 JC-4, owner 2026-12-16): the same 32 square with the drawn map (`map.svg`, the rail's Maps icon), between the in-lobby square and Join. While its join waits for a lobby map it is lit as a member's in-lobby square is, and Join shows Cancel.

## Check box (`.check`)

- 16 square, radius 2, 8 from its label (13, `text-2`).
- Off: a 1 outline in `edge`.
- On: filled `blue` with a white drawn check.
- Used for the search settings in Настройки ("Ждать на другом сервере" on by default), the lobby maps and "Не Prime".

## Lobby maps window (`.maps`)

The lobby's maps leave the page (2026-12-15): the chips row is gone.

- "Изменить карты" in the state block's capital line opens it.
- The window is 400 wide, centred in the app's window, on the ground, radius 4, lifted by Steam's menu shadow `0 10px 32px 0px rgba(0, 0, 0, 0.6705882353)`.
- Behind it the whole window is dimmed by `rgba(0, 0, 0, 0.5)`.
- Inside, 22 padding, 14 apart:
  - the title "Карты лобби", 17 medium;
  - one check box per map of casual's rotation, in CS2's group order, in three columns, 12 apart in height, labels 13.5 `text`;
  - the hint, 12.5 `text-2`: "Поиск идёт только по серверам выбранных карт. Без выбранной карты поиск не начинается." (09 LB-1);
  - the links "Отметить все" and "Снять все" side by side at the left, 16 apart (owner, 2026-12-15), and the long button "Готово" at the right.
- Each tick is saved at once. Готово, Esc and a click on the dimmed window close it; the focus returns to the link.
- A lobby map that left the rotation follows the rotation's maps, its name in `text-2` with "нет в casual" after it. It is not searched, and a click takes it out (09 LB-14).

## Custom friends window (2026-12-15)

Built as the lobby maps window, for 02 CF-7: Изменить under Свои друзья on Настройки opens it.

- The title "Свои друзья", 17 medium; then the link "Выбрать все" ("Снять выбор" while every row is checked) at the left and "Выбрано: N", 12.5 `text-2`, at the right.
- One check box per custom friend, a row 40 high: the box, the avatar 28 (radius 2; the silhouette until Steam answers), the name 13.5 `text`, or the SteamID64 until Steam names it. Ten rows show; more scroll inside the list.
- Удалить (long, off while nothing is checked) at the left and Готово at the right.
- Удалить sends the checked ones to the core at once. Готово, Esc and a click on the dimmed window close it; the focus returns to Изменить. It closes by itself when the list empties.

## Page head (`.ph`)

- 32 high: the page's name, 17 medium, then its count, 6 after, in `text-3` regular.
- The page's own tool at the right:
  - Друзья: the nickname filter, 210 x 32, outlined in `hair`, with a drawn magnifier;
  - Серверы: the status line, 13 `text-2`: "обновлено в 00:13:47 · игроков в поиске: 1 214";
  - Настройки: nothing.

## Friend row (`.row`)

- One line, 40 high, 4 apart, no lines.
- Parts, 14 apart:
  - avatar 28, radius 2;
  - the name, 14.5 medium, cut with an ellipsis past 230;
  - 10 after it, the map and score, 13 `text-2`, with a middle dot in `text-3` 6 from each side ("Mirage · 5 : 6"); cut with an ellipsis when the room runs out;
  - after it, at most one word, 12.5: "сервер лобби" or "тот же сервер" in `online`, "вне casual", "кастомный сервер" (02 RW-10) or "ждёт карту" (02 JC-4) in `text-2`;
  - the free space;
  - the in-lobby square;
  - the map square (02 JC-4), 14 after it;
  - one long button.
- A friend not on a server shows the state Steam gives in place of the map and score ("Главное меню").
- The button by state:

  | Row                                                                           | Button                       | Word after the map                    |
  | ----------------------------------------------------------------------------- | ---------------------------- | ------------------------------------- |
  | joinable                                                                      | Подключиться (Join look)     | сервер лобби, if so                   |
  | an attempt to this friend runs                                                | Отменить                     | none                                  |
  | a join on the lobby maps waits for one (02 JC-4, 2026-12-16)                  | Отменить, the map square lit | ждёт карту                            |
  | the user is on this server                                                    | Подключиться, off            | тот же сервер                         |
  | in casual on a community server (02 RW-10, 2026-12-16)                        | Подключиться, off            | кастомный сервер                      |
  | in CS2 outside casual, or a lobby member outside casual (02 FL-1, 2026-12-15) | Подключиться, off            | вне casual, after Steam's status line |
  | the lobby's search runs                                                       | Подключиться, off            | as above                              |

- A row with Join off has its name in `text-2`, except while the lobby's search runs: then every Join is off, the reason is the button's tooltip (09 LB-9), and the names stay in `text`. The same holds for map and server rows.
- No avatar frame colours, no "free slot" / "no free slot" words, no "Wait for a slot" button: Join is the one action, and it waits for a slot by itself.

## Map and server rows (Серверы)

- One line, 40 high, the same shape as a friend row: name, then the grey line after it, then the button.
- Map row:
  - a drawn chevron 16 (right closed, down open);
  - the map's name (14.5 medium);
  - "12 серверов" and the Prime tag;
  - Join.
  - On the user's map, Join is off and the line adds "текущая карта" in `online`.
- Server rows sit under their map, 30 in.
  - Name: "Раунд N · score", "Счёта пока нет" or "Итог score".
  - After it: the Prime tag, or "не Prime" in its place; the friends on it; "сервер лобби".
  - The user's own server ("текущий сервер") and a finished match ("матч завершён") keep Join off.
  - An excluded server says "исключён", and its button is Вернуть, not off (04 §7.7).
- Prime tag: 18 high, 11 bold, a 1 outline in `gold`, 6 padding. "Prime?" has a dashed outline.

## Settings page (Настройки)

The Account tab of variant 1 became Настройки on 2026-12-15, and took the player sources from the Servers tab. The state block is hidden here.

- The head "Настройки", then four sections, each under its head (15 medium, 4 above its rows), 22 apart:
- **Аккаунт:**
  - the profile: avatar 48, radius 2; the name, 17 medium; the credential line, 13 `text-2`, after a 7 dot: green while the credential works, yellow in a token's last hour, red when turned down; Обновить друзей at the right;
  - the credential row: Ключ Steam Web API, with Новый ключ; or, while a token is in use, Токен Steam, with Ввести ключ;
  - the SteamID row.
  - Rows here are one line, 40 high: the name, then its sentence in `text-2` after it.
- **Свои друзья** (2026-12-15, 02 CF-1): the field (32 high, outlined, "SteamID64 или ссылка на профиль, можно несколько"), Добавить (Join look) and Изменить; under them one line, 12.5 `text-2`: the section's sentence, or the last add's outcome. Before an account is saved the field and both buttons are off, and the line gives the reason.
- **Поиск:** three check boxes, 16 apart, each with its name (14 medium) over its sentence (13 `text-2`, line height 1.45):
  - Пауза в меню;
  - Только Prime;
  - Ждать на другом сервере.
- **Источники игроков:**
  - source rows, 52 high: the name over its second line ("из открытых списков друзей"; "чтение: 12 из 40" in `text-2` after a spinner whose arc is `blue`; "прочитано 24.11"); the count, right-aligned in 70, 13.5 `text-2` with tabular figures; then Прочитать and Очистить (Очистить alone for the pool; off while reading);
  - clearing the pool asks in place, in a row of its own: "Удалить из пула:" then Всех, Без Prime: 312, Отмена;
  - with the main credential a key, one line under the rows, 13.5 `text-2`: "Списки друзей читает основной ключ API.";
  - with a token, the key's rows of today under the head "Ключ Steam Web API": "Ключ сохранён" with its sentence and Изменить (Скрыть while the field is open), or "Ключ не задан" with the field open; the field (32 high, outlined), Сохранить (Join look) and Удалить.
- Without the state block, the three sections fit a window 900 high.

## Setup (first start, or a new key)

- On Настройки, in place of the profile and its rows, under the Аккаунт head; the other sections stay below it.
- Three numbered steps, 22 apart.
- The number sits in a 26 circle outlined in `edge`: `blue` for the current step, `green` with a drawn check for a done one.
- Each step has a title (14.5 medium) and a hint (13 `text-2`).
- Step 1 carries Открыть в Steam (Join look) at the right. Step 2 carries the field across the column.
- Under the steps: the help link (13 medium `blue`) at the left and Загрузить друзей (off until valid) at the right.
- The state block shows "Нужен ключ Steam API" on Друзья and Серверы meanwhile.

## Notice (`.note`)

- One at a time, above the state block (at the top of Настройки), on the same ground: no box, no stripe.
- A drawn icon, 20 square:
  - `red-text` for errors;
  - `yellow` for warnings;
  - `text-2` for info.
- Then a bold line (14 medium) over one sentence (13.5 `text-2`).
- At the right: its action (a long button; Join look when it is the way out, such as Ввести ключ) and a square close.
- An action that led to the Account tab now opens Настройки, and its label reads "Настройки".

## Empty list (`.empty`)

- Centred, 56 above and below.
- A drawn icon 28 in `text-3`, a line (15 medium), one sentence (14 `text-2`).

## Footer (`.foot`)

- 36 high, on the ground, 12.5 `text-2`, from 20 after the rail to 64 before the edge.
- Left: a 7 dot and the CS2 state:
  - green: CS2 на связи;
  - grey: Ожидание CS2, followed by the link "Запустить CS2";
  - yellow: Нужен перезапуск CS2, CS2 на другом аккаунте;
  - red: GSI выключен, Ошибка GSI.
- **The current or last server** (04 §7.7), while one exists: 18 after the CS2 state, behind a 1 `hair` line with 18 after it, 12 apart:
  - "Текущий сервер" or "Последний сервер" in `text-2`;
  - the map and score in `text`, cut with an ellipsis when the room runs out;
  - the check box "Не Prime";
  - the link "Исключить", or "Вернуть" once excluded (13 medium `blue`), each with its tooltip.
  - after "Исключить" on the current server, on a lobby map, with no lobby server once it is excluded, while the lobby's search may start or runs: "Начать новый поиск?" in `text`, then Да and Нет as links, in the link's place until answered (owner, 2026-12-16).
- Nothing at the right: the version and the logos live at the rail's foot (owner, 2026-12-15). With them in the footer, the line lacked 5 to 25 px in Russian while CS2 is not running ("Ожидание CS2 · Запустить CS2", "Последний сервер Ancient, 10 : 12"), measured in Edge at 850.
- **The update's text** (owner, 2026-12-15) takes the CS2 state's place, dot and all, while the user's own steps run:
  - the question after a click on the version: "Установить 1.0.1? Приложение перезапустится" in `text`, then Да and Нет as links (gone since 2026-12-16: the click updates, the tooltip asks);
  - the download: "Скачивается обновление 1.0.1", the bar 90 x 4 (`hair` track, `blue` fill), "12 из 30 МБ";
  - a Yes while a join runs: "1.0.1 скачано, установится после подключения", for as long as the join runs;
  - the install: "Установка обновления 1.0.1 и перезапуск…" and the bar, both `green`;
  - the user's check: "Проверка обновлений…", then "Обновлений нет" or "Не удалось проверить обновления" for 5 s (07 U16).
- Meanwhile the server line drops its label ("Текущий сервер", "Последний сервер"); the map, the score, "Не Prime" and the link stay. With the label, the question lacked 146 px and the wait 163 in Russian.
- A download that broke off puts the CS2 state back at once; the version stays green, and its click downloads again without asking (07 U7).
- The CS2 state is hidden while the update's text shows: for seconds during the question, the download and the install, and for the whole join after a Yes during one.

## Tutorial card (`.pop`)

- 500 wide, so three long buttons fit, as today (07 §5).
- The window's own colour, radius 4, lifted by Steam's menu shadow `0 10px 32px 0px rgba(0, 0, 0, 0.6705882353)`. No scrim.
- Inside:
  - "6 из 14" with a 2 track filling `blue`;
  - the title, 17 medium;
  - the text, 13.5 `text-2`;
  - the keys line, 12 `text-3`: the drawn key caps ←, → and Esc, each followed by its word (назад, дальше, пропустить);
  - Пропустить, Назад, Дальше (Join look) at the right.
- A key cap: at least 22 x 20, a 1 outline in `edge`, radius 2, 11 bold `text-2`; the arrows drawn 12 square.
- The step's target gets a 2 outline in `chip-on`. Step 6 points at the link "Изменить карты".

## Icons

Drawn on a 24 grid, stroke 1.6, round ends, in the current colour ([stand/common.mjs](stand/common.mjs) holds their paths). No emoji; nothing relies on a typed sign the fonts lack (07 V12). The app icon stays as it is. The rail adds `cog`, and the tutorial's keys add the two arrows.
