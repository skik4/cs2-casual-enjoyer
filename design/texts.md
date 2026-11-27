# Texts

Every text the design shows, in English (the app's first language) and Russian. Keys are proposals in the shape of `ui/src/i18n/en.ts`. "Kept" means the key and its English stay as they are in `en.ts` today.

Rules for both languages:

- Plain and impersonal: no "we" or "you" chatter.
- In Russian: no "мы", "ты" or "вы", and no imperative in hints or the tutorial.
- In Russian, a friend's name is never declined or given a gender ("Коля сейчас не в casual", not "Коля вышел").
- The lobby's server is "the lobby server" / "сервер лобби".
- No time and no percentages, since Steam gives neither.

Placeholders:

- `{maps}`: the lobby's maps, joined by ", ".
- `{names}`: lobby members, joined by ", ", with "и" / "and" before the last.
- `{map}`, `{score}`: a server's map and score ("Dust II", "3 : 1").

## State block: the lobby

| Key                      | English                                                                                                         | Russian                                                                                                                    |
| ------------------------ | --------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `lobby.cap`              | Lobby                                                                                                           | Лобби                                                                                                                      |
| `lobby.capMaps`          | Lobby · {maps}                                                                                                  | Лобби · {maps}                                                                                                             |
| `lobby.capAlone`         | Lobby without friends · {maps}                                                                                  | Лобби без друзей · {maps}                                                                                                  |
| `lobby.idle`             | Members: {names}. Only {maps} servers are searched.                                                             | Участники: {names}. Поиск идёт только по серверам {maps}.                                                                  |
| `lobby.idleAlone`        | No members: any {maps} server with a free slot.                                                                 | Участников нет: поиск свободного места на серверах {maps}.                                                                 |
| `lobby.waiting`          | Waiting for a slot                                                                                              | Ожидание места                                                                                                             |
| `lobby.waitingNoServer`  | No lobby member is on {maps}: any {maps} server with a free slot will do.                                       | Участников лобби на {maps} нет: подходит любой сервер {maps} со свободным местом.                                          |
| `lobby.waitingMenu`      | Lobby server: {map}, {score}, with {names}. It is full; waiting in the main menu.                               | Сервер лобби: {map}, {score}, участники {names}. Мест нет; ожидание в главном меню.                                        |
| `lobby.waitingHere`      | Lobby server: {map}, {score}, with {names}. It is full; waiting on the current server.                          | Сервер лобби: {map}, {score}, участники {names}. Мест нет; ожидание на текущем сервере.                                    |
| `lobby.waitingElsewhere` | Lobby server: {map}, {score}, full. Meanwhile on another server: {map2}, {score2}. Moving once a slot opens.    | Сервер лобби: {map}, {score}, мест нет. Пока игра на другом сервере: {map2}, {score2}. Переход, когда освободится место.   |
| `lobby.isHere`           | This server is the lobby server                                                                                 | Текущий сервер — сервер лобби                                                                                              |
| `lobby.isHereSub`        | {names} here too. {others} on another server: {map}, {score}.                                                   | Здесь же {names}. {others} на другом сервере: {map}, {score}.                                                              |
| `lobby.connecting`       | Connecting                                                                                                      | Подключение                                                                                                                |
| `lobby.connectingSub`    | Moving to the lobby server: {map}, {score}. If it has no slot after all, the current server stays.              | Переход на сервер лобби: {map}, {score}. Если места не окажется, текущий сервер сохраняется.                               |
| `lobby.together`         | Everyone on one server                                                                                          | Все на одном сервере                                                                                                       |
| `lobby.togetherSub`      | {map}, {score}. After the match the search starts again; if the server itself changes to a lobby map, it stops. | {map}, {score}. После матча начнётся поиск; если сервер сам сменит карту на карту лобби, поиск остановится.                |
| `lobby.over`             | Match over                                                                                                      | Матч завершён                                                                                                              |
| `lobby.overSub`          | Waiting for a slot on a {maps} server. If the server itself changes to a lobby map, the search stops.           | Ожидание места на сервере {maps}. Если сервер сам сменит карту на карту лобби, поиск остановится.                          |
| `lobby.alone`            | On {map}                                                                                                        | На сервере {map}                                                                                                           |
| `lobby.aloneSub`         | {map}, {score}. After the match a {maps} server is searched; if the server itself changes to one, it stops.     | {map}, {score}. После матча начнётся поиск сервера {maps}; если сервер сам сменит карту на одну из них, поиск остановится. |
| `lobby.noToken`          | Steam token needed                                                                                              | Нужен токен Steam                                                                                                          |
| `lobby.noTokenSub`       | The lobby and joins work once the friends list has loaded.                                                      | Лобби и подключение доступны после загрузки списка друзей.                                                                 |
| `lobby.start`            | Start search                                                                                                    | Начать поиск                                                                                                               |
| `lobby.stop`             | Stop                                                                                                            | Остановить                                                                                                                 |
| `lobby.waitElsewhere`    | Wait on another server                                                                                          | Ждать на другом сервере                                                                                                    |
| `lobby.maps`             | Lobby maps                                                                                                      | Карты лобби                                                                                                                |
| `lobby.mapGone`          | not in casual                                                                                                   | нет в casual                                                                                                               |
| `lobby.addTitle`         | Add to the lobby                                                                                                | Добавить в лобби                                                                                                           |
| `lobby.removeTitle`      | In the lobby. Click to take out                                                                                 | В лобби. Нажатие убирает из лобби                                                                                          |

## State block: a join

| Key                       | English                                                                              | Russian                                                                                       | Replaces                                                    |
| ------------------------- | ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| `joinState.cap`           | Joining                                                                              | Подключение                                                                                   | `joinBar.title`                                             |
| `joinState.waiting`       | Waiting for a free slot on the server: {map}, {score}.                               | Ожидание свободного места на сервере: {map}, {score}.                                         | `joinBar.waiting`                                           |
| `joinState.lobbyStopped`  | The lobby is stopped; its settings are kept.                                         | Лобби остановлено, его настройки сохранены.                                                   | new                                                         |
| `joinState.connecting`    | Connecting to the server: {map}, {score}.                                            | Подключение к серверу: {map}, {score}.                                                        | `joinBar.connecting`                                        |
| `joinState.joined`        | On the server: {map}, {score}.                                                       | На сервере: {map}, {score}.                                                                   | `joinBar.joined`                                            |
| `joinState.missing`       | {name} is not in casual now. The attempt ends if there is no return within a minute. | {name} сейчас не в casual. Если возвращения не будет в течение минуты, попытка закончится.    | `joinBar.missing`                                           |
| `joinState.map`           | Waiting for a free slot on any of {count} {map} servers.                             | Ожидание свободного места на любом из {count} серверов {map}.                                 | new; plural forms by 07 §4                                  |
| `joinState.mapOne`        | Waiting for a free slot on the {map} server.                                         | Ожидание свободного места на сервере {map}.                                                   | exactly one server; `joinState.map` for every other count   |
| `joinState.missingServer` | No server to join now. The attempt ends if none opens within a minute.               | Сервера для подключения сейчас нет. Если он не появится в течение минуты, попытка закончится. | a map, server or pinned join with nothing to join (stage 2) |

The title of a join is the friend's name or the map's name. `{map}, {score}` stand for one place: the map and the score when there is a score, the map alone when there is none. A map join names the map alone while connecting, and the user's server once joined (stage 2).

## Steps

| Key                | English       | Russian     |
| ------------------ | ------------- | ----------- |
| `steps.waiting`    | Waiting       | Ожидание    |
| `steps.connecting` | Connecting    | Подключение |
| `steps.onServer`   | On the server | На сервере  |

## Rows

| Key                  | English        | Russian        | Notes                                       |
| -------------------- | -------------- | -------------- | ------------------------------------------- |
| `common.join`        | Join           | Подключиться   | kept                                        |
| `common.cancel`      | Cancel         | Отменить       | kept                                        |
| `rows.sameServer`    | same server    | тот же сервер  | replaces `join.together`, `join.youAreHere` |
| `rows.lobbyServer`   | lobby server   | сервер лобби   | new                                         |
| `rows.notInCasual`   | not in casual  | вне casual     | a lobby member outside casual               |
| `rows.currentServer` | current server | текущий сервер | Servers tab; replaces `join.youAreHere`     |
| `rows.currentMap`    | current map    | текущая карта  | Servers tab; replaces `join.onThisMap`      |
| `join.matchOver`     | match over     | матч завершён  | kept                                        |

Gone: `join.freeSlot`, `join.noSlot`, `join.waitButton`, `join.connecting`, `join.waitingForSlot`, `join.missing`, `join.joined`, `join.onPinnedMap` and the whole `joinBar` group. The state block says the status, and the rows no longer do.

## Tabs and lists

| Key                             | English                                                          | Russian                                                  | Notes                                             |
| ------------------------------- | ---------------------------------------------------------------- | -------------------------------------------------------- | ------------------------------------------------- |
| `views.friends`                 | Friends                                                          | Друзья                                                   | kept                                              |
| `views.servers`                 | Servers                                                          | Серверы                                                  | replaces `views.maps`                             |
| `views.account`                 | Account                                                          | Аккаунт                                                  | new tab                                           |
| `index.friendFilterPlaceholder` | Filter by nickname                                               | Фильтр по нику                                           | kept                                              |
| `views.friendsEmpty`            | No friends in casual                                             | Друзей в casual нет                                      | changed                                           |
| `views.friendsEmptySub`         | The lobby works without friends too: it searches the lobby maps. | Лобби работает и без друзей: поиск идёт по картам лобби. | new                                               |
| `mapFinder.updatedAt`           | updated {time}                                                   | обновлено в {time}                                       | kept                                              |
| `mapFinder.searchingAmong`      | players searched: {count}                                        | игроков в поиске: {count}                                | changed; with a thousands separator (04 smell 24) |
| `mapFinder.noScoreSub`          | new match                                                        | новый матч                                               | second line of "No score yet"                     |
| `mapFinder.sourcesTitle`        | Player sources                                                   | Источники игроков                                        | new head                                          |
| `mapFinder.keyTitle`            | Steam Web API key                                                | Ключ Steam Web API                                       | new head                                          |
| `mapFinder.clearPoolAsk`        | Remove from the pool:                                            | Удалить из пула:                                         | kept                                              |
| `mapFinder.clearPoolAll`        | Everyone                                                         | Всех                                                     | now a button                                      |
| `mapFinder.clearPoolNoPrime`    | Without Prime: {count}                                           | Без Prime: {count}                                       | now a button                                      |
| `mapFinder.cancel`              | Cancel                                                           | Отмена                                                   | now a button                                      |

The other Servers tab texts (map and server rows, Prime, sources, key) keep their keys. Their Russian is in the renders.

## Account

| Key                                                  | English                                                          | Russian                                                          | Notes                       |
| ---------------------------------------------------- | ---------------------------------------------------------------- | ---------------------------------------------------------------- | --------------------------- |
| `account.refresh`                                    | Refresh friends                                                  | Обновить друзей                                                  | replaces the square refresh |
| `account.tokenRow`                                   | Steam token                                                      | Токен Steam                                                      | new                         |
| `account.tokenRowSub`                                | Lasts about a day. A new one comes from the token page in Steam. | Действует около суток. Новый токен — со страницы токена в Steam. | new                         |
| `account.newToken`                                   | New token                                                        | Новый токен                                                      | new                         |
| `account.steamIdRow`                                 | SteamID                                                          | SteamID                                                          | new                         |
| `account.steamIdFromTokenShort`                      | Taken from the token                                             | Берётся из токена                                                | new                         |
| `account.keyRow`                                     | Steam Web API key instead of a token                             | Ключ Steam Web API вместо токена                                 | new                         |
| `account.keyRowSub`                                  | Does not expire; SteamID64 is then entered by hand.              | Не истекает; SteamID64 тогда вводится вручную.                   | new                         |
| `account.enterKey`                                   | Enter key                                                        | Ввести ключ                                                      | new                         |
| `account.tokenValidUntil` and the other status lines | kept                                                             | Токен действует до {date}                                        | kept                        |

## Setup

| Key                         | English                                                              | Russian                                                     | Notes                                      |
| --------------------------- | -------------------------------------------------------------------- | ----------------------------------------------------------- | ------------------------------------------ |
| `account.step1`             | The token page in Steam                                              | Страница токена в Steam                                     | changed: no imperative                     |
| `account.step1Hint`         | The page may open black; that is not an error.                       | Страница может открыться чёрной, это не ошибка.             | changed                                    |
| `account.openInSteam`       | Open in Steam                                                        | Открыть в Steam                                             | kept                                       |
| `account.step2`             | Everything on the page goes into this field                          | Всё содержимое страницы — в это поле                        | changed                                    |
| `account.step2Hint`         | Ctrl+A and Ctrl+C on the page, then Ctrl+V here.                     | Ctrl+A и Ctrl+C на странице, затем Ctrl+V здесь.            | changed                                    |
| `account.fieldPlaceholder`  | The token page's contents                                            | Содержимое страницы токена                                  | new                                        |
| `account.step3`             | SteamID                                                              | SteamID                                                     | new title                                  |
| `account.step3Hint`         | Taken from the token. With an API key, SteamID64 is entered by hand. | Берётся из токена. С ключом API SteamID64 вводится вручную. | replaces `steamIdPending`, `steamIdForKey` |
| `account.help`              | Token or API key: how to get one                                     | Токен или ключ API: как получить                            | kept                                       |
| `index.updateFriendsButton` | Load friends                                                         | Загрузить друзей                                            | kept                                       |

## Notices

| Key                    | Line                               | Sentence                                             | Action      |
| ---------------------- | ---------------------------------- | ---------------------------------------------------- | ----------- |
| `notice.noConnection`  | No connection to Steam             | The friends list did not load: Steam did not answer. | Retry       |
|                        | Нет связи со Steam                 | Список друзей не загружен: Steam не ответил.         | Повторить   |
| `notice.tokenExpired`  | Steam token expired                | Joins and the lobby are off until a new token.       | New token   |
|                        | Токен Steam истёк                  | Подключение и лобби недоступны до нового токена.     | Новый токен |
| `notice.tokenRejected` | Steam turned the token down        | Joins stopped. A new token is needed.                | New token   |
|                        | Steam отклонил токен               | Подключение остановлено. Нужен новый токен.          | Новый токен |
| `notice.tokenSoon`     | Token expires in {minutes} min     | A new token comes from the token page in Steam.      | New token   |
|                        | Токен истекает через {minutes} мин | Новый токен — со страницы токена в Steam.            | Новый токен |
| `notice.rateLimited`   | Steam asks to wait                 | Too many requests. Retrying a bit later.             | none        |
|                        | Steam просит подождать             | Слишком много запросов. Повтор — чуть позже.         |             |
| `notice.privacy`       | Steam returned no friends list     | The list may be hidden by privacy settings.          | Privacy     |
|                        | Steam не вернул список друзей      | Возможно, список скрыт настройками приватности.      | Приватность |

Every notice has a square close. The other error keys of 02 §17 keep their texts, as a line over a sentence where they have two parts.

## CS2 launch, in the state block

| Key                    | Title                  | Sentence                                                                              | Buttons                |
| ---------------------- | ---------------------- | ------------------------------------------------------------------------------------- | ---------------------- |
| `cs2Launch.initial`    | CS2 is not running     | The join starts once CS2's main menu has loaded.                                      | Close, Launch CS2      |
|                        | CS2 не запущен         | Подключение начнётся после загрузки главного меню CS2.                                | Закрыть, Запустить CS2 |
| `cs2Launch.launchOnly` | Launch CS2?            | CS2 starts through Steam, without joining anyone.                                     | Close, Launch CS2      |
|                        | Запустить CS2?         | CS2 запускается через Steam, без подключения к кому-либо.                             | Закрыть, Запустить CS2 |
| `cs2Launch.launching`  | Launching CS2          | Waiting for CS2's main menu.                                                          | Close                  |
|                        | Запуск CS2             | Ожидание главного меню CS2.                                                           | Закрыть                |
| `cs2Launch.timeout`    | CS2 did not start      | CS2's main menu did not load. Steam must be running.                                  | Close, Retry           |
|                        | CS2 не запустился      | Главное меню CS2 не загрузилось. Steam должен быть запущен.                           | Закрыть, Повторить     |
| `cs2Launch.running`    | CS2 is already running | Steam shows CS2 running. Waiting for the game to answer: it is usually still loading. | Close                  |
|                        | CS2 уже запущен        | Steam показывает CS2 запущенным. Ожидание ответа игры: обычно она ещё загружается.    | Закрыть                |

The capital line is "CS2". The hints of today's overlay go.

## Footer

| Key                       | English                                                     | Russian                                          |
| ------------------------- | ----------------------------------------------------------- | ------------------------------------------------ |
| `gsi.label.active`        | CS2 connected                                               | CS2 на связи                                     |
| `gsi.label.waiting`       | Waiting for CS2                                             | Ожидание CS2                                     |
| `gsi.launchLink`          | Launch CS2                                                  | Запустить CS2                                    |
| `gsi.label.restart`       | Restart CS2                                                 | Нужен перезапуск CS2                             |
| `gsi.label.other-account` | CS2 on another account                                      | CS2 на другом аккаунте                           |
| `gsi.label.unavailable`   | GSI off                                                     | GSI выключен                                     |
| `gsi.label.error`         | GSI error                                                   | Ошибка GSI                                       |
| `update.checking`         | Checking for updates…                                       | Проверка обновлений…                             |
| `update.available`        | Update {version} available                                  | Доступно обновление {version}                    |
| `update.install`          | Install                                                     | Установить                                       |
| `update.confirm`          | Install update {version}? The app restarts                  | Установить {version}? Приложение перезапустится  |
| `update.downloading`      | Downloading update {version}                                | Загрузка {version}                               |
| `update.size`             | {transferred} of {total} MB                                 | {transferred} из {total} МБ                      |
| `update.waiting`          | Update {version} downloaded: it installs once the join ends | {version} загружено, установка после подключения |
| `update.failed`           | Update {version} did not download                           | Не удалось загрузить {version}                   |
| `update.retry`            | Retry                                                       | Повторить                                        |

English is kept for all but `gsi.launchLink`, which is new: the waiting label is no longer the button itself.

The footer's tooltips keep their texts, but two (stage 3 review):

| Key           | English                                                                                                                   | Russian                                                                                                                           |
| ------------- | ------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `gsi.restart` | CS2 Game State Integration was just set up, and the open CS2 reads it only after a restart: one restart of CS2 is needed. | CS2 Game State Integration только что настроена, а открытая CS2 прочитает её только после перезапуска: нужен один перезапуск CS2. |
| `gsi.active`  | CS2 Game State Integration is connected: the app gets the game state straight from CS2.                                   | kept: CS2 Game State Integration подключена: приложение получает состояние игры прямо из CS2.                                     |

All the footer's links are weight 500, the update notice's included.

## Tutorial

| #   | Title (EN / RU)                                  | Text (EN / RU)                                                                                                                                                                                                                                                                                                                   |
| --- | ------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Casual Enjoyer / Casual Enjoyer                  | A short tour of the window. / Короткий обзор окна.                                                                                                                                                                                                                                                                               |
| 2   | Steam token / Токен Steam                        | The token page opens in Steam; everything on it goes into the field. / Страница токена открывается в Steam; всё её содержимое — в поле.                                                                                                                                                                                          |
| 3   | Friends / Друзья                                 | "Load friends" reads the friends list from Steam, with what each friend plays. / «Загрузить друзей» читает список друзей из Steam вместе с тем, во что каждый играет.                                                                                                                                                            |
| 4   | Join / Подключение                               | Friends in casual are listed here. "Join" goes to a friend's server and waits for a free slot by itself. / Здесь — друзья в casual. «Подключиться» ведёт на сервер друга и само ждёт свободного места.                                                                                                                           |
| 5   | The lobby / Лобби                                | The square button adds a friend to the lobby. / Квадратная кнопка добавляет друга в лобби.                                                                                                                                                                                                                                       |
| 6   | Lobby maps / Карты лобби                         | The server search covers only the checked maps. Lobby members end up on one server of one of these maps. / Поиск сервера идёт только по отмеченным картам. Участники лобби попадают на один сервер одной из этих карт.                                                                                                           |
| 7   | Start search / Начать поиск                      | The lobby server is the server on a lobby map with the most lobby members. / Сервер лобби — сервер на карте лобби, где больше всего участников.                                                                                                                                                                                  |
| 8   | Wait on another server / Ждать на другом сервере | While the lobby server is full, play goes on on another server of the lobby maps, and the move happens once a slot opens. Without the check, the wait is in the menu. / Пока на сервере лобби нет места, игра идёт на другом сервере карт лобби, а переход случается, когда место освободится. Без галочки ожидание идёт в меню. |
| 9   | Steps / Шаги                                     | Waiting, connecting, on the server. Steam tells neither the time nor the queue, so there is no timer. / Ожидание, подключение, на сервере. Steam не сообщает ни времени, ни очереди, поэтому таймера нет.                                                                                                                        |
| 10  | Error dialogs / Окна ошибок                      | While waiting, CS2 may show connection error dialogs. Holding Esc closes them all. / Пока идёт ожидание, CS2 может показывать окна ошибок подключения. Удержание Esc закрывает их все.                                                                                                                                           |
| 11  | Done / Готово                                    | The tutorial opens again from the question mark in the title bar. / Обучение снова открывается знаком вопроса в заголовке окна.                                                                                                                                                                                                  |

| Key                    | English                                  | Russian                                              |
| ---------------------- | ---------------------------------------- | ---------------------------------------------------- |
| `tutorial.stepCounter` | {current} of {total}                     | {current} из {total}                                 |
| `tutorial.keyHint`     | Enter: next, Backspace: back, Esc: skip. | Enter — дальше, Backspace — назад, Esc — пропустить. |
| `common.skipTutorial`  | Skip                                     | Пропустить                                           |
| `common.previous`      | Back                                     | Назад                                                |
| `common.next`          | Next                                     | Дальше                                               |
| `common.finish`        | Done                                     | Готово                                               |

Step 10 repeats today's note (`step9ContentNote3`). Step 11 keeps today's GitHub Releases link button.
