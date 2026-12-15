# Components

Every part of the window, as [style.css](style.css) draws it. Class names are the stand's, not a requirement for the app. Sizes are CSS pixels. Colours are named as in [tokens.json](tokens.json).

## Window

- 850 x 900 at start, as today (07 W1); minimum 850 x 800. One colour top to bottom: `ground` #25282e.
- Top to bottom: title bar, then the content column, then the footer.
- The column is 720 wide, centred, with 14 above its first part. Its parts are 26 apart and separated by space only:
  1. notice (when there is one);
  2. state block;
  3. lobby maps;
  4. tabs;
  5. the tab's content.
- The tab's content scrolls inside the column; the parts above it stay. The renders cut it at the footer.

## Title bar (`.bar`)

- 40 high, on the ground, a drag region.
- The app's name at the left, 13 regular, `text-2`.
- At the right, four 32 x 32 window buttons in `text-2`: the language (RU / EN, 11.5 bold), the tutorial (drawn question mark), minimise, close.

## State block (`.state`)

What the app does now. It is always there; before the first friends list loads, it says "Нужен ключ Steam API" ("Нужен токен Steam" until 2026-12-15).

- Left column, top to bottom:
  - the capital line, 11.5 bold, letter-spaced 1.2, upper-case, `text-2` (Лобби · Dust II, Подключение, CS2);
  - the title, 24 medium;
  - one or two sentences, 13.5 `text-2`, line height 1.5.
- Right column (`.side`), aligned right:
  - one or two long buttons;
  - under the lobby's button, the check box "Ждать на другом сервере" (lobby states only).
- Under both columns, the steps.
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
  | no token               | Начать поиск, off                  |

- Titles may carry a drawn icon before them, 22 square: the spinner while CS2 launches, the warning sign when it failed.
- **Added 2026-12-15 (04 §7.7, §8.6):** under the steps, while a current or last server exists and no CS2 launch shows, one line (`.state-place`), 16 between its parts:
  - at the left, the capital line's style ("Текущий сервер" or "Последний сервер"), then the map and its score, 13.5 `text`, cut with an ellipsis;
  - at the right, the check box "Не Prime", then one long grey button: "Исключить", or "Вернуть" once excluded.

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

## Check box (`.check`)

- 16 square, radius 2, 8 from its label (13, `text-2`).
- Off: a 1 outline in `edge`.
- On: filled `blue` with a white drawn check.
- Used for "Ждать на другом сервере" (under the lobby's button, on by default) and "Только Prime" (beside the Servers tab).

## Lobby maps (`.lob`, `.chip`)

- A row: the label "Карты лобби" in a 120 column (13.5 `text-2`, top-aligned), then the chips wrapping in the rest.
- One chip per map of casual's rotation, in CS2's group order. 28 high, radius 14, 12 padding, 6 apart, 13 regular.
- Off: a 1 outline in `hair`, `text-2`.
- On: a 1 outline in `chip-on`, `text` and a drawn check in `blue`.
- A lobby map that left the rotation stays, off, with "нет в casual" (not drawn yet).

## Tabs (`.tabs`)

- Друзья, Серверы, Аккаунт; 15 regular, 24 apart; counts after the name in `text-3`.
- Only the active tab has a line: 2 `blue` under it, and its name in `text`.
- The tab's own tool at the right:
  - Друзья: the nickname filter, 210 x 32, outlined in `hair`, with a drawn magnifier;
  - Серверы: the "Только Prime" check box;
  - Аккаунт: nothing.

## Friend row (`.row`)

- 52 high, 4 apart, no lines.
- Parts, 14 apart:
  - avatar 34, radius 2;
  - name, 14.5 medium;
  - second line, 12.5 `text-2`;
  - the in-lobby square;
  - one long button.
- The second line is the map in `text`, then the score. After a middle dot, at most one word follows:
  - in `online`: сервер лобби, тот же сервер;
  - in `text-2`: вне casual.
- The button by state:

  | Row                            | Button                   | Second line ends with |
  | ------------------------------ | ------------------------ | --------------------- |
  | joinable                       | Подключиться (Join look) | сервер лобби, if so   |
  | an attempt to this friend runs | Отменить                 | nothing               |
  | the user is on this server     | Подключиться, off        | тот же сервер         |
  | lobby member outside casual    | Подключиться, off        | вне casual            |

- A row with Join off has its name in `text-2`.
- No avatar frame colours, no "free slot" / "no free slot" words, no "Wait for a slot" button: Join is the one action, and it waits for a slot by itself.

## Map and server rows (Servers tab)

- The status line on top: "обновлено в 00:13:47 · игроков в поиске: 1 214", 13.5 `text-2`.
- Map row:
  - a drawn chevron (right closed, down open);
  - the map's name (14.5 medium);
  - the second line: "12 серверов" and the Prime tag;
  - Join.
  - On the user's map, Join is off and the line says "текущая карта".
- Server rows sit under their map, 30 in.
  - Title: "Раунд N · score", "Счёта пока нет" or "Итог score".
  - Second line: the Prime tag; the friends on it; "сервер лобби".
  - The user's own server ("текущий сервер") and a finished match ("матч завершён") keep Join off.
- Prime tag: 18 high, 11 bold, a 1 outline in `gold`, 6 padding. "Prime?" has a dashed outline.

## Sources and key (Servers tab, further down)

- Section heads: "Источники игроков" and "Ключ Steam Web API", 15 medium (500), so a head never reads weaker than its rows' names.
- Source row:
  - the name;
  - the second line ("из открытых списков друзей"; "чтение: 12 из 40" in `text-2` after a spinner whose arc is `blue`; "прочитано 24.11");
  - the count, right-aligned in 80, 15 regular with tabular figures;
  - one long button (Очистить, Прочитать; off while reading).
- Clearing the pool asks in place, in a row of its own: "Удалить из пула:" then Всех, Без Prime: 312, Отмена.
- Key:
  - a row "Ключ сохранён", with its sentence and Изменить, which reads Скрыть while the field is open; with no key, "Ключ не задан" with the field open and Удалить off; with the main credential a key, the row alone, with no field;
  - a row with the key field (32 high, outlined), Сохранить (Join look) and Удалить.

## Account tab

- Profile:
  - avatar 56;
  - name, 20 medium;
  - the token line with a 7 dot: green while valid, yellow in its last hour, red when expired or turned down;
  - Обновить друзей.
- Rows, each with a sentence and one long button or none (one credential row since 2026-12-15):
  - the credential: Ключ Steam Web API, with Новый ключ; or, while a token is in use, Токен Steam, with Ввести ключ;
  - SteamID.

## Setup (first start, or a new key)

- Three numbered steps, 18 apart.
- The number sits in a 26 circle outlined in `edge`: `blue` for the current step, `green` with a drawn check for a done one.
- Each step has a title (14.5 medium) and a hint (12.5 `text-2`).
- Step 1 carries Открыть в Steam (Join look) at the right. Step 2 carries the field across the column.
- Under the steps: the help link (13.5 medium `blue`) at the left and Загрузить друзей (off until valid) at the right.

## Notice (`.note`)

- One at a time, above the state block, on the same ground: no box, no stripe.
- A drawn icon, 20 square:
  - `red-text` for errors;
  - `yellow` for warnings;
  - `text-2` for info.
- Then a bold line (14 medium) over one sentence (13.5 `text-2`).
- At the right: its action (a long button; Join look when it is the way out, such as Ввести ключ) and a square close.

## Empty list (`.empty`)

- Centred, 56 above and below.
- A drawn icon 28 in `text-3`, a line (15 medium), one sentence (14 `text-2`).

## Footer (`.foot`)

- 36 high, on the ground, 12.5 `text-2`.
- Left: a 7 dot and the CS2 state:
  - green: CS2 на связи;
  - grey: Ожидание CS2, followed by the link "Запустить CS2";
  - yellow: Нужен перезапуск CS2, CS2 на другом аккаунте;
  - red: GSI выключен, Ошибка GSI.
- Right: the update notice, then v1.0.0, then Steam's and GitHub's logo links, as 1.0 already draws them (the mock-ups drew text links; kept as built, 2026-11-27).
- Update notice:
  - links in `blue`;
  - the question in `text`;
  - the download bar 90 x 4 (`hair` track, `blue` fill) and "12 из 30 МБ".

## Tutorial card (`.pop`)

- 504 wide, so three long buttons fit, as today (07 §5).
- The window's own colour, radius 4, lifted by Steam's menu shadow `0 10px 32px 0px rgba(0, 0, 0, 0.6705882353)`. No scrim.
- Inside:
  - "6 из 11" with a 2 track filling `blue`;
  - the title, 17 medium;
  - the text, 13.5 `text-2`;
  - the keys line, 12 `text-3`;
  - Пропустить, Назад, Дальше (Join look) at the right.
- The step's target gets a 2 outline in `chip-on`.

## Icons

Drawn on a 24 grid, stroke 1.6, round ends, in the current colour ([stand/common.mjs](stand/common.mjs) holds their paths). No emoji; nothing relies on a typed sign the fonts lack (07 V12). The app icon stays as it is.
