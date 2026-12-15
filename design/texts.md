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
| `lobby.noToken`          | Steam API key needed                                                                                            | Нужен ключ Steam API                                                                                                       |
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

Added 2026-12-15 (04 §7.7, §8.6):

| Key             | English   | Russian  | Notes                                     |
| --------------- | --------- | -------- | ----------------------------------------- |
| `common.return` | Return    | Вернуть  | an excluded server's button, row and line |
| `rows.excluded` | excluded  | исключён | an excluded server's row                  |
| `rows.notPrime` | not Prime | не Prime | in the Prime tag's place, Prime only off  |

Gone: `join.freeSlot`, `join.noSlot`, `join.waitButton`, `join.connecting`, `join.waitingForSlot`, `join.missing`, `join.joined`, `join.onPinnedMap` and the whole `joinBar` group. The state block says the status, and the rows no longer do.

## State block: the current or last server

Added 2026-12-15 (04 §7.7, §8.6). The line under the steps.

| Key                   | English                                                                                                   | Russian                                                                                              |
| --------------------- | --------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `place.current`       | Current server                                                                                            | Текущий сервер                                                                                       |
| `place.last`          | Last server                                                                                               | Последний сервер                                                                                     |
| `place.notPrime`      | Not Prime                                                                                                 | Не Prime                                                                                             |
| `place.notPrimeTitle` | The server is remembered as not Prime, and the pool players seen on it without a sign of Prime are marked | Сервер запоминается как не Prime, а игроки пула без знака Prime, замеченные на нём, получают пометку |
| `place.exclude`       | Exclude                                                                                                   | Исключить                                                                                            |
| `place.excludeTitle`  | Map joins and the lobby's search skip this server until the app restarts                                  | Подключение по карте и поиск лобби пропускают этот сервер до перезапуска приложения                  |
| `place.returnTitle`   | Map joins and the lobby's search take this server again                                                   | Подключение по карте и поиск лобби снова берут этот сервер                                           |

## Tabs and lists

| Key                             | English                                                          | Russian                                                  | Notes                                                       |
| ------------------------------- | ---------------------------------------------------------------- | -------------------------------------------------------- | ----------------------------------------------------------- |
| `views.friends`                 | Friends                                                          | Друзья                                                   | kept                                                        |
| `views.servers`                 | Servers                                                          | Серверы                                                  | replaces `views.maps`                                       |
| `views.account`                 | Account                                                          | Аккаунт                                                  | new tab                                                     |
| `index.friendFilterPlaceholder` | Filter by nickname                                               | Фильтр по нику                                           | kept                                                        |
| `views.friendsEmpty`            | No friends in casual                                             | Друзей в casual нет                                      | changed                                                     |
| `views.friendsEmptySub`         | The lobby works without friends too: it searches the lobby maps. | Лобби работает и без друзей: поиск идёт по картам лобби. | new                                                         |
| `mapFinder.updatedAt`           | updated {time}                                                   | обновлено в {time}                                       | kept                                                        |
| `mapFinder.searchingAmong`      | players searched: {count}                                        | игроков в поиске: {count}                                | changed; with a thousands separator (04 smell 24)           |
| `mapFinder.noScoreSub`          | new match                                                        | новый матч                                               | second line of "No score yet"                               |
| `mapFinder.sourcesTitle`        | Player sources                                                   | Источники игроков                                        | new head                                                    |
| `mapFinder.keyTitle`            | Steam Web API key                                                | Ключ Steam Web API                                       | new head                                                    |
| `mapFinder.clearPoolAsk`        | Remove from the pool:                                            | Удалить из пула:                                         | kept                                                        |
| `mapFinder.clearPoolAll`        | Everyone                                                         | Всех                                                     | now a button                                                |
| `mapFinder.clearPoolNoPrime`    | Without Prime: {count}                                           | Без Prime: {count}                                       | now a button                                                |
| `mapFinder.sourceListsSub`      | from public friends lists                                        | из открытых списков друзей                               | second line of both friends-list sources (stage 5)          |
| `mapFinder.confirmClear`        | Confirm                                                          | Подтвердить                                              | the armed clear, in place of 0.9's two-click text (stage 5) |
| `mapFinder.hideKey`             | Hide                                                             | Скрыть                                                   | kept; the key toggle while the field is open                |
| `mapFinder.cancel`              | Cancel                                                           | Отмена                                                   | now a button                                                |

The other Servers tab texts (map and server rows, Prime, sources, key) keep their keys. Their Russian is in the renders.

## Account

**Key first (owner, 2026-12-15).** Steam's pages stopped showing the token on 2026-12-01/02 (`docs/research/2026-12-steam-token-source.md`). The setup, its help, the tutorial's step 2 and the notices of a token now lead to the API key, in the words below. The profile's token and key rows became one credential row ([02](../docs/spec/02-account-and-friends.md) §16).

| Key                                                  | English                                                 | Russian                                                | Notes                                                                                            |
| ---------------------------------------------------- | ------------------------------------------------------- | ------------------------------------------------------ | ------------------------------------------------------------------------------------------------ |
| `account.refresh`                                    | Refresh friends                                         | Обновить друзей                                        | replaces the square refresh                                                                      |
| `account.tokenRow`                                   | Steam token                                             | Токен Steam                                            | the credential row while a token is in use (02 §16, 2026-12-15)                                  |
| `account.tokenRowSub`                                | Lasts about a day. A Steam Web API key does not expire. | Действует около суток. Ключ Steam Web API не истекает. | changed 2026-12-15                                                                               |
| `account.newKey`                                     | New key                                                 | Новый ключ                                             | the credential row with a key, 2026-12-15; replaces `account.newToken`                           |
| `account.steamIdRow`                                 | SteamID                                                 | SteamID                                                | new                                                                                              |
| `account.steamIdFromTokenShort`                      | Taken from the token                                    | Берётся из токена                                      | new                                                                                              |
| `account.keyRow`                                     | Steam Web API key                                       | Ключ Steam Web API                                     | the credential row with a key or none, 2026-12-15                                                |
| `account.keyRowSub`                                  | Does not expire. It comes from the key page in Steam.   | Не истекает. Берётся со страницы ключа в Steam.        | changed 2026-12-15                                                                               |
| `account.enterKey`                                   | Enter key                                               | Ввести ключ                                            | the credential row with a token, and the notices of an expired or turned-down token (2026-12-15) |
| `account.tokenValidUntil` and the other status lines | kept                                                    | Токен действует до {date}                              | kept                                                                                             |

Decided in the review of stage 6:

| Key                                 | English                                      | Russian                                            | Notes                                                                        |
| ----------------------------------- | -------------------------------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------- |
| `account.steamIdEntered`            | {steamid}                                    | {steamid}                                          | the SteamID row with a key: typed, or taken from Steam (02 SI-7, 2026-12-15) |
| `lobby.noTokenCapBefore8`           | Account                                      | Аккаунт                                            | the no-token block's capital line until stage 8                              |
| `lobby.noTokenSubBefore8`           | Joins work once the friends list has loaded. | Подключение доступно после загрузки списка друзей. | its sentence until stage 8; no steps under it until then                     |
| `index.updateFriendsButtonUpdating` | Loading…                                     | Загрузка…                                          | the ellipsis sign, as in `update.checking`                                   |

The account's status lines and placeholders are impersonal as built in stage 6: «Токен истёк, нужен новый», «Steam отклонил токен, нужен новый», «Steam отклонил ключ, его нужно проверить», «Токен сохранён, действует до {date}. Новый токен заменит его.», «Сохранённый токен истёк. Нужен новый.», «Ключ API сохранён. Другой ключ заменит его.». Since 2026-12-15 the token's lines name the key: «Токен истёк», «Steam отклонил токен», «Токен сохранён, действует до {date}. Ключ API или новый токен заменит его.», «Сохранённый токен истёк. Ключ API заменит его.» (en: "Token saved, valid until {date}. An API key or a new token replaces it.", "The saved token has expired. An API key replaces it.").

## Setup

| Key                         | English                                                                                  | Russian                                                                               | Notes                            |
| --------------------------- | ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- | -------------------------------- |
| `account.step1`             | The API key page in Steam                                                                | Страница ключа API в Steam                                                            | changed 2026-12-15: the key page |
| `account.step1Hint`         | Once: a key is registered there with the domain localhost.                               | Один раз: там регистрируется ключ с доменом localhost.                                | changed 2026-12-15               |
| `account.openInSteam`       | Open in Steam                                                                            | Открыть в Steam                                                                       | kept                             |
| `account.step2`             | Everything on the page goes into this field                                              | Всё содержимое страницы — в это поле                                                  | changed                          |
| `account.step2Hint`         | Ctrl+A and Ctrl+C on the page, then Ctrl+V here.                                         | Ctrl+A и Ctrl+C на странице, затем Ctrl+V здесь.                                      | changed                          |
| `account.fieldPlaceholder`  | The API key page's contents                                                              | Содержимое страницы ключа API                                                         | changed 2026-12-15               |
| `account.step3`             | SteamID                                                                                  | SteamID                                                                               | new title                        |
| `account.step3Hint`         | Taken from Steam on this computer or from a token. Another SteamID64 is entered by hand. | Берётся из Steam на этом компьютере или из токена. Другой SteamID64 вводится вручную. | changed 2026-12-15 (02 SI-7)     |
| `account.help`              | API key: how to get one                                                                  | Ключ API: как получить                                                                | changed 2026-12-15               |
| `index.updateFriendsButton` | Load friends                                                                             | Загрузить друзей                                                                      | kept                             |

## Notices

| Key                    | Line                               | Sentence                                                                              | Action      |
| ---------------------- | ---------------------------------- | ------------------------------------------------------------------------------------- | ----------- |
| `notice.noConnection`  | No connection to Steam             | The friends list did not load: Steam did not answer.                                  | Retry       |
|                        | Нет связи со Steam                 | Список друзей не загружен: Steam не ответил.                                          | Повторить   |
| `notice.tokenExpired`  | Steam token expired                | Joins and the lobby are off until an API key or a new token.                          | Enter key   |
|                        | Токен Steam истёк                  | Подключение и лобби недоступны до ключа API или нового токена.                        | Ввести ключ |
| `notice.tokenRejected` | Steam turned the token down        | Joins stopped. An API key or a new token is needed.                                   | Enter key   |
|                        | Steam отклонил токен               | Подключение остановлено. Нужен ключ API или новый токен.                              | Ввести ключ |
| `notice.tokenSoon`     | Token expires in {minutes} min     | A Steam Web API key does not expire.                                                  | Enter key   |
|                        | Токен истекает через {minutes} мин | Ключ Steam Web API не истекает.                                                       | Ввести ключ |
| `notice.rateLimited`   | Steam asks to wait                 | Too many requests at once. The friends list did not load.                             | none        |
|                        | Steam просит подождать             | Слишком много запросов сразу. Список друзей не загружен.                              |             |
| `notice.privacy`       | Steam returned no friends list     | The list is hidden. It only has to be open for the load; then it can be hidden again. | Privacy     |
|                        | Steam не вернул список друзей      | Список закрыт. Открыть его нужно только на время загрузки, потом можно снова закрыть. | Приватность |

Every notice has a square close: the window's own 18 px cross, so the app has one close sign. Decided in the review of stage 4:

- `notice.rateLimited` promises no retry: the core does not retry a load after a 429, and an immediate retry would only meet another one, so it has no action.
- `notice.tokenExpired` says "Joins are off until a new token." / "Подключение недоступно до нового токена." until stage 8 brings the lobby, then the text above.
- `notice.tokenSoon` comes with stage 6, when the account bar leaves the main view; until then the bar's yellow line says it. It shows when the token has under 60 minutes left (EX-2's threshold, checked on EX-3's 60 s re-evaluation), once per token; a close hides it for that token; `notice.tokenExpired` replaces it at expiry.

The other errors of 02 §17, as line / sentence / action:

| Key                                  | English                                                                        | Russian                                                                 |
| ------------------------------------ | ------------------------------------------------------------------------------ | ----------------------------------------------------------------------- |
| `errors.tokenRejected`               | Steam turned the token down / An API key or a new token is needed. / Enter key | Steam отклонил токен / Нужен ключ API или новый токен. / Ввести ключ    |
| `errors.keyRejected`                 | Steam turned the key down / The key needs checking. / Enter key                | Steam отклонил ключ / Ключ нужно проверить. / Ввести ключ               |
| `errors.steamUnavailable`            | Steam is unavailable right now / The friends list did not load. / Retry        | Steam сейчас недоступен / Список друзей не загружен. / Повторить        |
| `errors.steamError`                  | Steam answered with error {status} / The friends list did not load. / Retry    | Steam ответил ошибкой {status} / Список друзей не загружен. / Повторить |
| `errors.unexpected`                  | Something went wrong / {message}                                               | Что-то пошло не так / {message}                                         |
| `validation.vanityNotResolved`       | The profile link did not resolve / The SteamID64 is entered by hand then.      | Ссылка на профиль не распознана / SteamID64 тогда вводится вручную.     |
| `joinBlocked.steamId`                | SteamID64 needed / An API key does not name the account. / Account             | Нужен SteamID64 / Ключ API не указывает аккаунт. / Аккаунт              |
| `joinBlocked.turnedDown`             | Steam turned the token or key down / A new one is needed first. / Enter key    | Steam отклонил токен или ключ / Сначала нужен новый. / Ввести ключ      |
| `joinBlocked.credential`             | A Steam token or API key is needed first.                                      | Сначала нужен токен Steam или ключ API.                                 |
| `errors.pleaseEnterSteamIdAndApiKey` | SteamID64 and API key needed                                                   | Нужны SteamID64 и ключ API                                              |
| `validation.vanityNeedsAuth`         | Profile links are read with a token or key                                     | Ссылки на профиль читаются с токеном или ключом                         |
| `validation.validSteamIdRequired`    | A valid SteamID64 is needed                                                    | Нужен правильный SteamID64                                              |
| `validation.validAuthRequired`       | A valid API key or token is needed                                             | Нужен правильный ключ API или токен                                     |
| `errors.noFriendsFound`              | The friends list is empty.                                                     | Список друзей пуст.                                                     |

New token is in the Join look; Enter key, Retry and Account are grey. Since 2026-12-15 the token notices' New token reads Enter key and keeps the Join look; `errors.keyRejected`'s Enter key stays grey. Until stage 6 they open today's account panel.

## Help cards

Shown as info notices: the title as the line, the sections under it in the sentence's style, links 13.5 medium.

| Key                                 | English                                                                                                                                                                                              | Russian                                                                                                                                                                       |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `help.apiKey.title`                 | Steam Web API key: how to get one                                                                                                                                                                    | Ключ Steam Web API: как получить                                                                                                                                              |
| `help.apiKey.option1Title`          | Steam Web API key (recommended)                                                                                                                                                                      | Ключ Steam Web API (рекомендуется)                                                                                                                                            |
| `help.apiKey.getApiKeyLinkText`     | Open the API key page in Steam                                                                                                                                                                       | Открыть страницу ключа API в Steam                                                                                                                                            |
| `help.apiKey.getApiKeyLinkTitle`    | Opens the API key page in the Steam client.                                                                                                                                                          | Открывает страницу ключа API в клиенте Steam.                                                                                                                                 |
| `help.apiKey.option1Body1`          | A key is registered there once, with **localhost** as its domain, after the terms are accepted. **Ctrl+A** and **Ctrl+C** on the page, then **Ctrl+V** in the field: the key is taken from the page. | Ключ регистрируется там один раз, с доменом **localhost**, после принятия условий. **Ctrl+A** и **Ctrl+C** на странице, затем **Ctrl+V** в поле: ключ берётся со страницы.    |
| `help.apiKey.option1Body2`          | A key does not name the account, so the **SteamID64** is taken from Steam on this computer. Another one is entered by hand: the «SteamID64» link next to its field explains where to find it.        | Ключ не указывает аккаунт, поэтому **SteamID64** берётся из Steam на этом компьютере. Другой вводится вручную: ссылка «SteamID64» рядом с его полем объясняет, где его взять. |
| `help.apiKey.option1Bullet1`        | Does not expire                                                                                                                                                                                      | Не истекает                                                                                                                                                                   |
| `help.apiKey.option1Bullet2`        | Steam may require the Steam Guard mobile authenticator                                                                                                                                               | Steam может потребовать мобильный аутентификатор Steam Guard                                                                                                                  |
| `help.apiKey.option1Bullet3`        | The friends list has to be open only while it loads; then it can be hidden again until the next refresh                                                                                              | Список друзей нужно открыть только на время загрузки, потом его можно снова закрыть до следующего обновления                                                                  |
| `help.apiKey.option2Title`          | Token                                                                                                                                                                                                | Токен                                                                                                                                                                         |
| `help.apiKey.option2Body`           | Steam's pages stopped showing the token in December 2026. The field still takes one: the SteamID is then read from it, and it lasts about 24 hours.                                                  | Страницы Steam перестали показывать токен в декабре 2026 года. Поле по-прежнему его принимает: SteamID тогда берётся из токена, а действует он около 24 часов.                |
| `help.apiKey.note1`                 | The key and the token are kept on this computer only.                                                                                                                                                | Ключ и токен хранятся только на этом компьютере.                                                                                                                              |
| `help.apiKey.note2`                 | Every request goes to the official Steam Web API only.                                                                                                                                               | Все запросы идут только в официальный Steam Web API.                                                                                                                          |
| `help.steamId.title`                | SteamID64: where to find it                                                                                                                                                                          | SteamID64: где взять                                                                                                                                                          |
| `help.steamId.option1Title`         | From the profile link (recommended)                                                                                                                                                                  | По ссылке на профиль (рекомендуется)                                                                                                                                          |
| `help.steamId.openProfileLinkText`  | Open the profile in Steam                                                                                                                                                                            | Открыть профиль в Steam                                                                                                                                                       |
| `help.steamId.openProfileLinkTitle` | Opens the signed-in account's profile in the Steam client.                                                                                                                                           | Открывает профиль текущего аккаунта в клиенте Steam.                                                                                                                          |
| `help.steamId.option1Body`          | A click on the address at the top of the Steam window copies it; the copied link goes into the **SteamID64** field.                                                                                  | Щелчок по адресу вверху окна Steam копирует его; скопированная ссылка вставляется в поле **SteamID64**.                                                                       |
| `help.steamId.option1Bullet1`       | Quick, with nothing typed                                                                                                                                                                            | Быстро, без ручного ввода                                                                                                                                                     |
| `help.steamId.option1Bullet2`       | Any Steam profile link works                                                                                                                                                                         | Подходит любая ссылка на профиль Steam                                                                                                                                        |
| `help.steamId.option1Bullet3`       | The link becomes the SteamID64 by itself                                                                                                                                                             | Ссылка сама превращается в SteamID64                                                                                                                                          |
| `help.steamId.option2Title`         | By hand                                                                                                                                                                                              | Вручную                                                                                                                                                                       |
| `help.steamId.option2Body`          | A known **SteamID64** (17 digits) goes straight into the field.                                                                                                                                      | Известный **SteamID64** (17 цифр) вводится прямо в поле.                                                                                                                      |
| `help.steamId.note`                 | The SteamID64 names the account in Steam Web API requests.                                                                                                                                           | SteamID64 указывает аккаунт в запросах к Steam Web API.                                                                                                                       |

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
| 2   | Steam API key / Ключ Steam API                   | The API key page opens in Steam; everything on it goes into the field. / Страница ключа API открывается в Steam; всё её содержимое — в поле.                                                                                                                                                                                     |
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

## The side rail (2026-12-15)

Stage 10's texts. Changed keys keep their names, so the code that reads them stays; `views.account` gives way to `views.settings`.

### Pages and the rail

| Key                         | English                                                                                                                  | Russian                                                                                                                  | Notes                                             |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------- |
| `views.friends`             | Friends                                                                                                                  | Друзья                                                                                                                   | kept; also the rail's tooltip                     |
| `views.servers`             | Servers                                                                                                                  | Серверы                                                                                                                  | kept; also the rail's tooltip                     |
| `views.settings`            | Settings                                                                                                                 | Настройки                                                                                                                | replaces `views.account`; also the rail's tooltip |
| `settings.accountTitle`     | Account                                                                                                                  | Аккаунт                                                                                                                  | the Settings page's first section                 |
| `settings.title`            | Search                                                                                                                   | Поиск                                                                                                                    | changed: the section of the three check boxes     |
| `mapFinder.sourcesTitle`    | Player sources                                                                                                           | Источники игроков                                                                                                        | kept; now on Settings                             |
| `index.showTutorialTitle`   | kept                                                                                                                     | Показать обучение                                                                                                        | the rail's tooltip                                |
| `index.languageSwitchTitle` | kept                                                                                                                     | Сменить язык                                                                                                             | the rail's tooltip                                |
| `account.apiKey`            | Steam Web API key                                                                                                        | Ключ Steam Web API                                                                                                       | kept: the profile's line with a key               |
| `mapFinder.noPrimeServers`  | No server with a visible Prime player right now. The others are hidden by "Prime only" in the settings. Still searching. | Сейчас нет серверов, где виден игрок с Prime. Остальные скрыты галочкой «Только Prime» в настройках. Поиск продолжается. | changed: names Settings                           |
| `joinBlocked.steamId`       | SteamID64 needed / An API key does not name the account. / Settings                                                      | Нужен SteamID64 / Ключ API не указывает аккаунт. / Настройки                                                             | changed: the action                               |

### The lobby

| Key                      | English                                                                                        | Russian                                                                                | Notes                                                                               |
| ------------------------ | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `lobby.editMaps`         | Change maps                                                                                    | Изменить карты                                                                         | new: the link in the capital line                                                   |
| `lobby.mapsNeedFriends`  | The lobby's maps are chosen once the friends list has loaded.                                  | Карты лобби выбираются после загрузки списка друзей.                                   | new: the tooltip of Change maps shown off before the key (owner, 2026-12-15)        |
| `lobby.mapsUnknown`      | Casual's maps are not known yet.                                                               | Карты casual пока не известны.                                                         | new: the tooltip of Change maps shown off while no map is known (owner, 2026-12-15) |
| `lobby.maps`             | Lobby maps                                                                                     | Карты лобби                                                                            | kept: the window's title                                                            |
| `lobby.mapsHint`         | Only servers of the checked maps are searched. With no map checked, the search does not start. | Поиск идёт только по серверам выбранных карт. Без выбранной карты поиск не начинается. | new; 09 LB-1                                                                        |
| `lobby.mapsAll`          | Check all                                                                                      | Отметить все                                                                           | new (owner, 2026-12-15)                                                             |
| `lobby.mapsClear`        | Uncheck all                                                                                    | Снять все                                                                              | new                                                                                 |
| `lobby.mapsDone`         | Done                                                                                           | Готово                                                                                 | new                                                                                 |
| `lobby.waitingElsewhere` | Lobby server: {map}, {score}, full. Moving once a slot opens.                                  | Сервер лобби: {map}, {score}, мест нет. Переход, когда освободится место.              | changed: the current server is in the footer                                        |

The mock-ups of 12-15 said that with no map any casual server would do; 09 LB-1 says the search does not start, and the hint follows the rule.

### The footer's server line

The keys of "State block: the current or last server" stay; the line moves to the footer and Исключить and Вернуть become links.

### Updates

The version at the rail's foot carries the offer; the other phases show in the footer in the CS2 state's place (owner, 2026-12-15).

| Key                                                     | English                                                | Russian                                                      | Notes                                                      |
| ------------------------------------------------------- | ------------------------------------------------------ | ------------------------------------------------------------ | ---------------------------------------------------------- |
| `update.available`                                      | Update {version} available                             | Доступно обновление {version}                                | kept; now the green version's tooltip                      |
| `update.ready`                                          | Update {version} downloaded                            | Обновление {version} скачано                                 | kept; now the green version's tooltip                      |
| `update.failedTitle`                                    | Update {version} did not download; a click tries again | Обновление {version} не скачалось, нажатие повторит загрузку | new: the green version's tooltip; replaces `update.failed` |
| `update.confirm`                                        | Install {version}? The app restarts                    | Установить {version}? Приложение перезапустится              | changed: shorter, to fit beside the server line            |
| `update.waiting`                                        | {version} downloaded, installs after the join          | {version} скачано, установится после подключения             | changed: shorter, to fit beside the server line            |
| `update.checkTitle`                                     | Check for updates                                      | Проверить обновления                                         | kept; the version's tooltip while nothing is on offer      |
| `update.install`, `update.installTitle`, `update.retry` |                                                        |                                                              | gone: the click on the version replaces the links          |

### Tutorial

| Key                      | English                                                                                                                                              | Russian                                                                                                                                                  | Notes                                                         |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `tutorial.keyBack`       | back                                                                                                                                                 | назад                                                                                                                                                    | after the left arrow's cap                                    |
| `tutorial.keyNext`       | next                                                                                                                                                 | дальше                                                                                                                                                   | after the right arrow's cap                                   |
| `tutorial.keyLeft`       | Left arrow                                                                                                                                           | Стрелка влево                                                                                                                                            | the left arrow's cap, for screen readers (added in stage 10)  |
| `tutorial.keyRight`      | Right arrow                                                                                                                                          | Стрелка вправо                                                                                                                                           | the right arrow's cap, for screen readers (added in stage 10) |
| `tutorial.keySkip`       | skip                                                                                                                                                 | пропустить                                                                                                                                               | after the Esc cap; replaces `keyHint`                         |
| `tutorial.step6Content`  | Only the checked maps are searched for a server. Lobby members end up on one server of one of these maps. The maps are chosen through "Change maps". | Поиск сервера идёт только по отмеченным картам. Участники лобби попадают на один сервер одной из этих карт. Карты выбираются по ссылке «Изменить карты». | changed                                                       |
| `tutorial.step11Content` | The tutorial opens again from the question mark at the foot of the side rail.                                                                        | Обучение снова открывается знаком вопроса внизу боковой панели.                                                                                          | changed                                                       |

### Custom friends (2026-12-15, 02 CF-1 to CF-7)

| Key                     | English                                                                         | Russian                                                                     | Status |
| ----------------------- | ------------------------------------------------------------------------------- | --------------------------------------------------------------------------- | ------ |
| `custom.title`          | Custom friends                                                                  | Свои друзья                                                                 | new    |
| `custom.placeholder`    | SteamID64 or profile link, several at once                                      | SteamID64 или ссылка на профиль, можно несколько                            | new    |
| `custom.add`            | Add                                                                             | Добавить                                                                    | new    |
| `custom.edit`           | Edit                                                                            | Изменить                                                                    | new    |
| `custom.sub`            | For a friends list Steam keeps private: the people added here count as friends. | Для списка друзей, закрытого в Steam: добавленные здесь считаются друзьями. | new    |
| `custom.needsAccount`   | Friends are added once the account has loaded.                                  | Друзья добавляются после загрузки аккаунта.                                 | new    |
| `custom.empty`          | The list is empty.                                                              | Список пуст.                                                                | new    |
| `custom.resolving`      | Reading profile links…                                                          | Чтение ссылок на профили…                                                   | new    |
| `custom.added`          | Added: {count}.                                                                 | Добавлено: {count}.                                                         | new    |
| `custom.listed`         | Already friends: {count}.                                                       | Уже в друзьях: {count}.                                                     | new    |
| `custom.own`            | The account's own profile is not added.                                         | Свой профиль не добавляется.                                                | new    |
| `custom.unreadable`     | Not a SteamID64 or a profile link: {count}.                                     | Не SteamID64 и не ссылка на профиль: {count}.                               | new    |
| `custom.noKey`          | Links with /id/ need a Steam Web API key: {count}.                              | Ссылкам с /id/ нужен ключ Steam Web API: {count}.                           | new    |
| `custom.notFound`       | No such profile: {count}.                                                       | Профиль не найден: {count}.                                                 | new    |
| `custom.failed`         | Steam did not answer: {count}.                                                  | Steam не ответил: {count}.                                                  | new    |
| `custom.back`           | What was not added stays in the field.                                          | Не добавленное осталось в поле.                                             | new    |
| `custom.selectAll`      | Select all                                                                      | Выбрать все                                                                 | new    |
| `custom.clearSelection` | Clear selection                                                                 | Снять выбор                                                                 | new    |
| `custom.checked`        | Checked: {count}                                                                | Выбрано: {count}                                                            | new    |
| `custom.remove`         | Remove                                                                          | Удалить                                                                     | new    |
| `custom.done`           | Done                                                                            | Готово                                                                      | new    |
