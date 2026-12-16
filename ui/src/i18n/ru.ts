// Russian locale
// The Russian texts, carried over from 0.9.7 (07 §4); the same keys as English.
import type { Messages } from "./en";

export const ru: Messages = {
  common: {
    appTitle: "Casual Enjoyer",
    showTutorialTitle: "Показать обучение",
    minimize: "Свернуть",
    close: "Закрыть",
    cancel: "Отменить",
    join: "Подключиться",
    return: "Вернуть",
    previous: "Назад",
    next: "Дальше",
    finish: "Готово",
    skipTutorial: "Пропустить",
    failedToInitializeAppPrefix: "Не удалось инициализировать приложение: ",
    languageSwitchTitle: "Сменить язык",
  },

  index: {
    apiTokenKeyLabel: "Токен / Ключ Steam Web API",
    apiTokenKeyTitle: "Получить свой токен / ключ Steam Web API в Steam",
    steamId64Label: "SteamID64",
    steamId64Title: "Открыть профиль в Steam",
    updateFriendsButton: "Загрузить друзей",
    updateFriendsButtonTitle: "Загрузить список друзей из Steam",
    updateFriendsButtonUpdating: "Загрузка…",
    friendFilterPlaceholder: "Фильтр по нику",
    footerSteamProfileTitle: "Открыть профиль автора в Steam",
    footerGithubProfileTitle: "Открыть профиль автора на GitHub",
    hiddenH1Title: "Casual Enjoyer",
  },

  notifications: {
    closeButtonTitle: "Закрыть",
  },

  notice: {
    noConnection: {
      line: "Нет связи со Steam",
      sentence: "Список друзей не загружен: Steam не ответил.",
      action: "Повторить",
    },
    tokenExpired: {
      line: "Токен Steam истёк",
      sentence:
        "Подключение и лобби недоступны до ключа API или нового токена.",
      action: "Ввести ключ",
    },
    tokenRejected: {
      line: "Steam отклонил токен",
      sentence: "Подключение остановлено. Нужен ключ API или новый токен.",
      action: "Ввести ключ",
    },
    rateLimited: {
      line: "Steam просит подождать",
      sentence: "Слишком много запросов сразу. Список друзей не загружен.",
    },
    privacy: {
      line: "Steam не вернул список друзей",
      sentence:
        "Список закрыт. Открыть его нужно только на время загрузки, потом можно снова закрыть.",
      action: "Приватность",
    },
    tokenSoon: {
      line: "Токен истекает через {minutes} мин",
      sentence: "Ключ Steam Web API не истекает.",
      action: "Ввести ключ",
    },
  },

  help: {
    steamId: {
      title: "SteamID64: где взять",
      option1Title: "По ссылке на профиль (рекомендуется)",
      openProfileLinkText: "Открыть профиль в Steam",
      openProfileLinkTitle:
        "Открывает профиль текущего аккаунта в клиенте Steam.",
      option1Body:
        "Щелчок по адресу вверху окна Steam копирует его; скопированная ссылка вставляется в поле **SteamID64**.",
      option1Bullet1: "Быстро, без ручного ввода",
      option1Bullet2: "Подходит любая ссылка на профиль Steam",
      option1Bullet3: "Ссылка сама превращается в SteamID64",
      option2Title: "Вручную",
      option2Body: "Известный **SteamID64** (17 цифр) вводится прямо в поле.",
      note: "SteamID64 указывает аккаунт в запросах к Steam Web API.",
    },
    apiKey: {
      title: "Ключ Steam Web API: как получить",
      option1Title: "Ключ Steam Web API (рекомендуется)",
      getApiKeyLinkText: "Открыть страницу ключа API в Steam",
      getApiKeyLinkTitle: "Открывает страницу ключа API в клиенте Steam.",
      option1Body1:
        "Ключ регистрируется там один раз, после принятия условий; доменом подходит любое имя, например **localhost**. **Ctrl+A** и **Ctrl+C** на странице, затем **Ctrl+V** в поле: ключ берётся со страницы.",
      option1Body2:
        "Ключ не указывает аккаунт, поэтому **SteamID64** берётся из Steam на этом компьютере. Другой вводится вручную: ссылка «SteamID64» рядом с его полем объясняет, где его взять.",
      option1Bullet1: "Не истекает",
      option1Bullet2:
        "Steam может потребовать мобильный аутентификатор Steam Guard",
      option1Bullet3:
        "Список друзей нужно открыть только на время загрузки, потом его можно снова закрыть до следующего обновления",
      option2Title: "Токен",
      option2Body:
        "Страницы Steam перестали показывать токен в декабре 2026 года. Поле по-прежнему его принимает: SteamID тогда берётся из токена, а действует он около 24 часов.",
      note1:
        "Ключ и токен хранятся только на этом компьютере, зашифрованными Windows для этого пользователя Windows.",
      note2: "Все запросы идут только в официальный Steam Web API.",
    },
  },

  friends: {
    temporarilyNotSupported: "Временно не в поддерживаемом режиме",
  },

  views: {
    friends: "Друзья",
    servers: "Серверы",
    settings: "Настройки",
    friendsEmpty: "Друзей в casual нет",
    friendsEmptySub: "Лобби работает и без друзей: поиск идёт по картам лобби.",
  },

  account: {
    savedToken:
      "Токен сохранён, действует до {date}. Ключ API или новый токен заменит его.",
    savedTokenExpired: "Сохранённый токен истёк. Ключ API заменит его.",
    savedKey: "Ключ API сохранён. Другой ключ заменит его.",
    fieldPlaceholder: "Содержимое страницы ключа API",
    tokenValidUntil: "Токен действует до {date}",
    tokenExpiresIn: "Токен истекает через {minutes} мин",
    tokenExpired: "Токен истёк",
    tokenRejected: "Steam отклонил токен",
    keyRejected: "Steam отклонил ключ, его нужно проверить",
    apiKey: "Ключ Steam Web API",
    refresh: "Обновить друзей",
    tokenRow: "Токен Steam",
    tokenRowSub: "Действует около суток. Ключ Steam Web API не истекает.",
    steamIdRow: "SteamID",
    steamIdFromTokenShort: "Берётся из токена",
    steamIdEntered: "{steamid}",
    keyRow: "Ключ Steam Web API",
    keyRowSub: "Не истекает. Берётся со страницы ключа в Steam.",
    newKey: "Новый ключ",
    enterKey: "Ввести ключ",
    step1: "Страница ключа API в Steam",
    openInSteam: "Открыть в Steam",
    step1Hint:
      "Один раз: там регистрируется ключ, домен — любое имя, например localhost.",
    step2: "Всё содержимое страницы — в это поле",
    step2Hint: "Ctrl+A и Ctrl+C на странице, затем Ctrl+V здесь.",
    step3: "SteamID",
    step3Hint:
      "Берётся из Steam на этом компьютере или из токена. Другой SteamID64 вводится вручную.",
    help: "Ключ API: как получить",
    close: "Закрыть",
  },

  join: {
    notInCS2: "Не в CS2",
    matchOver: "матч завершён",
  },

  rows: {
    sameServer: "тот же сервер",
    searchOn: "Подключение из списков недоступно, пока идёт поиск лобби",
    currentServer: "текущий сервер",
    currentMap: "текущая карта",
    lobbyServer: "сервер лобби",
    notInCasual: "вне casual",
    communityServer: "кастомный сервер",
    waitingMap: "ждёт карту",
    excluded: "исключён",
    notPrime: "не Prime",
  },

  place: {
    current: "Текущий сервер",
    last: "Последний сервер",
    notPrime: "Не Prime",
    notPrimeTitle:
      "Сервер запоминается как не Prime, а игроки пула без знака Prime, замеченные на нём, получают пометку",
    exclude: "Исключить",
    excludeTitle:
      "Подключение по карте и поиск лобби пропускают этот сервер до перезапуска приложения",
    returnTitle: "Подключение по карте и поиск лобби снова берут этот сервер",
  },

  custom: {
    title: "Свои друзья",
    placeholder: "SteamID64 или ссылка на профиль, можно несколько",
    add: "Добавить",
    edit: "Изменить",
    sub: "Для списка друзей, закрытого в Steam: добавленные здесь считаются друзьями.",
    needsAccount: "Друзья добавляются после загрузки аккаунта.",
    empty: "Список пуст.",
    resolving: "Чтение ссылок на профили…",
    added: "Добавлено: {count}.",
    listed: "Уже в друзьях: {count}.",
    own: "Свой профиль не добавляется.",
    unreadable: "Не SteamID64 и не ссылка на профиль: {count}.",
    noKey: "Ссылкам с /id/ нужен ключ Steam Web API: {count}.",
    notFound: "Профиль не найден: {count}.",
    failed: "Steam не ответил: {count}.",
    back: "Не добавленное осталось в поле.",
    selectAll: "Выбрать все",
    clearSelection: "Снять выбор",
    checked: "Выбрано: {count}",
    remove: "Удалить",
    done: "Готово",
  },
  settings: {
    accountTitle: "Аккаунт",
    title: "Поиск",
    pauseInMenu: "Пауза в меню",
    pauseInMenuSub:
      "Если выйти из матча в главное меню, поиск лобби никуда не подключает до следующего матча casual или до кнопки «Начать поиск».",
    primeOnly: "Только Prime",
    primeOnlySub:
      "Показывать и подключать к карте только серверы, где виден игрок с признаком Prime. Это не гарантия, что на сервере только Prime.",
    waitElsewhere: "Ждать на другом сервере",
    waitElsewhereSub:
      "Пока на сервере лобби нет мест, поиск сажает на любой сервер карт лобби и переводит на сервер лобби, когда место освободится.",
  },
  lobby: {
    cap: "Лобби",
    capMaps: "Лобби · {maps}",
    capAlone: "Лобби без друзей · {maps}",
    idle: "Участники: {names}. Поиск идёт только по серверам {maps}.",
    idleAlone: "Участников нет: поиск свободного места на серверах {maps}.",
    waiting: "Ожидание места",
    waitingNoServer:
      "Участников лобби на {maps} нет: подходит любой сервер {maps} со свободным местом.",
    waitingMenu:
      "Сервер лобби: {place}, участники {names}. Мест нет; ожидание в главном меню.",
    waitingHere:
      "Сервер лобби: {place}, участники {names}. Мест нет; ожидание на текущем сервере.",
    waitingElsewhere:
      "Сервер лобби: {place}, мест нет. Переход, когда освободится место.",
    isHere: "Текущий сервер — сервер лобби",
    isHereSub: "Здесь же {names}. {others} на другом сервере: {place}.",
    isHereSubAlone: "{others} на другом сервере: {place}.",
    connecting: "Подключение",
    connectingSub:
      "Переход на сервер лобби: {place}. Если места не окажется, текущий сервер сохраняется.",
    connectingMaps: "Подключение к серверу {maps}.",
    together: "Все на одном сервере",
    togetherSub:
      "{place}. После матча начнётся поиск; если сервер сам сменит карту на карту лобби, поиск остановится.",
    over: "Матч завершён",
    overSub:
      "Ожидание места на сервере {maps}. Если сервер сам сменит карту на карту лобби, поиск остановится.",
    alone: "На сервере {map}",
    aloneSub:
      "{place}. После матча начнётся поиск сервера {maps}; если сервер сам сменит карту на одну из них, поиск остановится.",
    quiet: "Пауза в меню",
    quietSub:
      "Поиск продолжится со следующего матча casual или сразу по кнопке «Начать поиск».",
    noToken: "Нужен ключ Steam API",
    noTokenSub: "Лобби и подключение доступны после загрузки списка друзей.",
    start: "Начать поиск",
    stop: "Остановить",
    editMaps: "Изменить карты",
    mapsNeedFriends: "Карты лобби выбираются после загрузки списка друзей.",
    mapsUnknown: "Карты casual пока не известны.",
    maps: "Карты лобби",
    mapsHint:
      "Поиск идёт только по серверам выбранных карт. Без выбранной карты поиск не начинается.",
    mapsAll: "Отметить все",
    mapsClear: "Снять все",
    mapsDone: "Готово",
    mapGone: "нет в casual",
    addTitle: "Добавить в лобби",
    removeTitle: "В лобби. Нажатие убирает из лобби",
    onMapsTitle: "Подключиться, когда будет на карте лобби: {maps}",
    onMapsRunning: "Ожидание карты лобби. Нажатие отменяет",
    onMapsNone: "Карты лобби не выбраны",
    onMapsBusy: "Подключение к этому другу уже идёт",
    and: "и",
  },

  joinState: {
    cap: "Подключение",
    waiting: "Ожидание свободного места на сервере: {place}.",
    connecting: "Подключение к серверу: {place}.",
    joined: "На сервере: {place}.",
    missing:
      "{name} сейчас не в casual. Если возвращения не будет в течение минуты, попытка закончится.",
    mapOne: "Ожидание свободного места на сервере {map}.",
    map: {
      one: "Ожидание свободного места на любом из {count} сервера {map}.",
      few: "Ожидание свободного места на любом из {count} серверов {map}.",
      many: "Ожидание свободного места на любом из {count} серверов {map}.",
      other: "Ожидание свободного места на любом из {count} сервера {map}.",
    },
    missingServer:
      "Сервера для подключения сейчас нет. Если он не появится в течение минуты, попытка закончится.",
    waitingMap:
      "{name} сейчас не на карте лобби ({maps}). Подключение начнётся, когда это изменится.",
  },

  cs2Launch: {
    cap: "CS2",
    initial: {
      title: "CS2 не запущен",
      sentence: "Подключение начнётся после загрузки главного меню CS2.",
    },
    launchOnly: {
      title: "Запустить CS2?",
      sentence: "CS2 запускается через Steam, без подключения к кому-либо.",
    },
    launching: {
      title: "Запуск CS2",
      sentence: "Ожидание главного меню CS2.",
    },
    timeout: {
      title: "CS2 не запустился",
      sentence: "Главное меню CS2 не загрузилось. Steam должен быть запущен.",
    },
    running: {
      title: "CS2 уже запущен",
      sentence:
        "Steam показывает CS2 запущенным. Ожидание ответа игры: обычно она ещё загружается.",
    },
    launch: "Запустить CS2",
    retry: "Повторить",
  },

  steps: {
    waiting: "Ожидание",
    connecting: "Подключение",
    onServer: "На сервере",
  },

  mapFinder: {
    servers: {
      one: "{count} сервер",
      few: "{count} сервера",
      many: "{count} серверов",
      other: "{count} сервера",
    },
    round: "Раунд {round} · {score}",
    finalScore: "Итог {score}",
    noScore: "Счёта пока нет",
    noScoreSub: "новый матч",
    searchingAmong: "игроков в поиске: {count}",
    sourcesTitle: "Источники игроков",
    keyTitle: "Ключ Steam Web API",
    source: {
      pool: "Пул",
      poolTitle: "игроки из матчей casual за последний месяц",
      poolFriends: "Друзья игроков пула",
      poolFriendsTitle: "из открытых списков друзей",
      fof: "Друзья друзей",
      fofTitle: "из открытых списков друзей",
    },
    read: {
      button: "Прочитать",
      poolFriends:
        "Читает списки друзей у игроков пула, чьи списки не читались за последние сутки: {count}",
      poolFriendsNone: "Списки всех игроков пула прочитаны за последние сутки",
      fof: "Читает списки друзей у друзей: {count}",
      fofNone: "Друзей в списке пока нет",
      needsKey: "Нужен ключ Steam Web API: токен чужие списки друзей не читает",
      progress: "чтение: {done} из {total}",
      failed: "ни один список не прочитался",
      at: "прочитано {date}",
    },
    clear: "Очистить",
    clearPoolTitle:
      "Удаляет игроков из пула: всех или только без признака Prime",
    clearPoolAsk: "Удалить из пула:",
    clearPoolAll: "Всех",
    clearPoolNoPrime: "Без Prime: {count}",
    clearPoolNoPrimeTitle:
      "В пуле остаются только те, у кого видели признак Prime: опыт CS2 или игру в Premier. У остальных Prime тоже может быть, просто признака не видно",
    cancel: "Отмена",
    clearPoolFriendsTitle:
      "Забывает друзей игроков пула. Следующее чтение возьмёт списки всех игроков пула заново",
    clearFofTitle: "Забывает друзей друзей. Кнопка «Прочитать» возвращает их",
    confirmClear: "Подтвердить",
    keyNotSet: "Ключ не задан",
    keySaved: "Ключ сохранён",
    changeKey: "Изменить",
    hideKey: "Скрыть",
    searching: "поиск…",
    updatedAt: "обновлено в {time}",
    needAuth: "Сначала нужен токен или ключ Steam Web API и SteamID64.",
    searchingEmpty: "Поиск игроков на официальных серверах…",
    nothingFound:
      "На официальных серверах casual сейчас никого не найдено. Поиск продолжается.",
    fofKeyPlaceholder: "Ключ Steam Web API (32 символа)",
    fofKeySave: "Сохранить",
    fofNeedsKey:
      "Для чтения списков друзей — у друзей и у игроков пула — нужен ключ Steam Web API: токен чужие списки не читает.",
    fofKeySaved: "Списки друзей читаются только по кнопке «Прочитать».",
    fofKeyDelete: "Удалить",
    fofKeptWithoutKey:
      "Друзья друзей ({count}) сохранены и проверяются без ключа. Ключ нужен, только чтобы прочитать списки заново.",
    fofUsesMainKey: "Списки друзей читает основной ключ API.",
    fofKeyInvalid: "Это не ключ API: нужно 32 буквы и цифры.",
    fofKeyError:
      "С этим ключом не прочитался ни один список друзей. Возможно, ключ неверен.",
    primeOnlyTitle:
      "Показывать и подключать к карте только серверы, где виден игрок с признаком Prime: опыт CS2 или игра в Premier. Это не гарантия: игрок с Prime мог зайти к другу в матч без Prime. К серверу, выбранному вручную, подключение идёт всегда.",
    primeTag: "Prime",
    primeTagDoubt: "Prime?",
    primeTagTitle:
      "Игроков с признаком Prime на сервере: {count}. Признак — опыт CS2 или игра в Premier; что Prime здесь у всех, он не обещает.",
    // What the check of their friends found, after primeTagTitle
    primeCheck: {
      alone:
        "Игрок с признаком Prime, рядом нет его друзей: скорее всего, пришёл через поиск. Друзей, скрывших игровую информацию, не видно.",
      "prime-friends":
        "Игрок с признаком Prime играет с друзьями, у которых тоже есть признак Prime. Друзей, скрывших игровую информацию, не видно.",
      friend:
        "Игрок с признаком Prime играет с другом без признака Prime: мог зайти к нему в матч без Prime.",
      pending: "Друзей игрока с признаком Prime ещё не проверили.",
      "no-key": "Друзей проверить не удалось: нет ключа API.",
      closed:
        "Друзей проверить не удалось: список друзей закрыт или не прочитался.",
    },
    primeServersTag: "Prime {count}",
    primeServersTitle:
      "Серверов, где виден игрок с признаком Prime: {count} из {total}",
    noPrimeServers:
      "Сейчас нет серверов, где виден игрок с Prime. Остальные скрыты галочкой «Только Prime» в настройках. Поиск продолжается.",
  },

  update: {
    available: "Доступно обновление {version}",
    confirm: "Установить {version}? Приложение перезапустится",
    yes: "Да",
    no: "Нет",
    downloading: "Скачивается обновление {version}",
    size: "{transferred} из {total} МБ",
    percent: "{percent}%",
    installing: "Установка обновления {version} и перезапуск…",
    failedTitle: "Обновление {version} не скачалось, нажатие повторит загрузку",
    ready: "Обновление {version} скачано",
    waiting: "{version} скачано, установится после подключения",
    checkTitle: "Проверить обновления",
    checking: "Проверка обновлений…",
    latest: "Обновлений нет",
    checkFailed: "Не удалось проверить обновления",
  },

  gsi: {
    label: {
      active: "CS2 на связи",
      waiting: "Ожидание CS2",
      restart: "Нужен перезапуск CS2",
      "other-account": "CS2 на другом аккаунте",
      unavailable: "GSI выключен",
      error: "Ошибка GSI",
    },
    launchLink: "Запустить CS2",
    active:
      "CS2 Game State Integration подключена: приложение получает состояние игры прямо из CS2.",
    waiting:
      "CS2 Game State Integration настроена и подключится, когда запустится CS2.",
    restart:
      "CS2 Game State Integration только что настроена, а открытая CS2 прочитает её только после перезапуска: нужен один перезапуск CS2.",
    otherAccount:
      "CS2 запущена на другом аккаунте Steam, а не на указанном здесь, поэтому её данные не используются.",
    unavailable:
      "Папка CS2 не найдена, поэтому Game State Integration выключена. Приложение использует Steam Web API.",
    error:
      "Не удалось настроить CS2 Game State Integration. Приложение использует Steam Web API.",
  },

  joinBlocked: {
    credential: "Сначала нужен токен Steam или ключ API.",
    steamId: {
      line: "Нужен SteamID64",
      sentence: "Ключ API не указывает аккаунт.",
      action: "Настройки",
    },
    turnedDown: {
      line: "Steam отклонил токен или ключ",
      sentence: "Сначала нужен новый.",
      action: "Ввести ключ",
    },
  },

  joinStopped: {
    keyRejected: "Steam отклонил ключ API, поэтому подключение остановлено.",
  },

  errors: {
    pleaseEnterSteamIdAndApiKey: "Нужны SteamID64 и ключ API",
    noFriendsFound: "Список друзей пуст.",
    tokenRejected: {
      line: "Steam отклонил токен",
      sentence: "Нужен ключ API или новый токен.",
      action: "Ввести ключ",
    },
    keyRejected: {
      line: "Steam отклонил ключ",
      sentence: "Ключ нужно проверить.",
      action: "Ввести ключ",
    },
    steamUnavailable: {
      line: "Steam сейчас недоступен",
      sentence: "Список друзей не загружен.",
      action: "Повторить",
    },
    steamError: {
      line: "Steam ответил ошибкой {status}",
      sentence: "Список друзей не загружен.",
      action: "Повторить",
    },
    unexpected: { line: "Что-то пошло не так", sentence: "{message}" },
  },

  validation: {
    urlMustBeString: "URL должен быть строкой",
    notSteamCommunityUrl: "Это не URL сообщества Steam",
    unrecognizedSteamUrl: "Неизвестный формат ссылки Steam",
    validSteamIdRequired: "Нужен правильный SteamID64",
    validAuthRequired: "Нужен правильный ключ API или токен",
    vanityNeedsAuth: "Ссылки на профиль читаются с токеном или ключом",
    vanityResolving: "Распознаю ссылку на профиль...",
    vanityNotResolved: {
      line: "Ссылка на профиль не распознана",
      sentence: "SteamID64 тогда вводится вручную.",
    },
    vanityError: "Ошибка при распознавании ссылки на профиль: ",
  },

  tutorial: {
    stepCounter: "{current} из {total}",
    keyLeft: "Стрелка влево",
    keyRight: "Стрелка вправо",
    keyBack: "назад",
    keyNext: "дальше",
    keySkip: "пропустить",
    step1Title: "Casual Enjoyer",
    step1Content:
      "Короткий обзор окна: откуда берутся друзья, как подключиться к другу и как лобби собирает участников на одном сервере.",
    step2Title: "Ключ Steam API",
    step2Content:
      "Ключ создаётся один раз и не истекает.\n1. «Открыть в Steam» открывает страницу ключа API в клиенте Steam.\n2. В поле домена подходит любое имя, например **localhost**; ключ регистрируется после принятия условий.\n3. Steam может попросить подтверждение в приложении Steam Mobile (Steam Guard).\n4. **Ctrl+A** и **Ctrl+C** на странице с ключом, затем **Ctrl+V** в поле: ключ берётся со страницы.\nКлюч хранится только на этом компьютере, зашифрованный Windows для этого пользователя Windows, и уходит только в официальный Steam Web API.",
    step3Title: "Друзья",
    step3Content:
      "«Загрузить друзей» читает список друзей из Steam вместе с тем, во что каждый играет.\nС ключом список друзей должен быть открыт хотя бы на время загрузки; потом его можно снова закрыть до следующей загрузки.\nБез открытого списка друзья добавляются в разделе «Свои друзья» ниже, по SteamID64 или ссылке на профиль.",
    step4Title: "Подключение",
    step4Content:
      "Здесь — друзья в casual. «Подключиться» ведёт на сервер друга и само ждёт свободного места.\nСтрока, к которой подключиться нельзя, например свой сервер, остаётся в списке с выключенной кнопкой, а подсказка объясняет почему.",
    step5Title: "Лобби",
    step5Content:
      "Квадратная кнопка добавляет друга в лобби, повторное нажатие убирает.\nЛобби — друзья, с которыми нужно оказаться на одном сервере.",
    step6Title: "Карты лобби",
    step6Content:
      "Поиск сервера идёт только по отмеченным картам. Участники лобби попадают на один сервер одной из этих карт. Карты выбираются по ссылке «Изменить карты».",
    step7Title: "Начать поиск",
    step7Content:
      "Сервер лобби — сервер на карте лобби, где больше всего участников.\n«Начать поиск» ведёт туда, «Остановить» завершает поиск.",
    step8Title: "Ждать на другом сервере",
    step8Content:
      "Пока на сервере лобби нет места, игра идёт на другом сервере карт лобби, а переход случается, когда место освободится. Без галочки ожидание идёт в меню.",
    step9Title: "Шаги",
    step9Content:
      "Ожидание, подключение, на сервере. Steam не сообщает ни времени, ни очереди, поэтому таймера нет.",
    step10Title: "Окна ошибок",
    step10Content:
      "Пока идёт ожидание, CS2 может показывать окна ошибок подключения. Удержание Esc закрывает их все.",
    step11Title: "Готово",
    step11Content:
      "Обучение снова открывается знаком вопроса внизу боковой панели.",
    githubReleases: "GitHub Releases",
    linkCopied: "Ссылка скопирована",
    copyFailed: "Не удалось скопировать",
  },
};
