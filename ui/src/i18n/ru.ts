// Russian locale
// The Russian texts, carried over from 0.9.7 (07 §4); the same keys as English.
import type { Messages } from "./en";

export const ru: Messages = {
  common: {
    appTitle: "Casual Enjoyer",
    tutorial: "Обучение",
    showTutorialTitle: "Показать обучение",
    minimize: "Свернуть",
    close: "Закрыть",
    cancel: "Отменить",
    join: "Подключиться",
    previous: "Назад",
    next: "Далее",
    finish: "Готово",
    skipTutorial: "Пропустить",
    failedToInitializeAppPrefix: "Не удалось инициализировать приложение: ",
    languageSwitchTitle: "Сменить язык",
  },

  index: {
    apiTokenKeyLabel: "Токен / Ключ Steam Web API",
    apiTokenKeyTitle: "Получить свой токен / ключ Steam Web API в Steam",
    steamId64Label: "SteamID64",
    steamId64Title: "Открыть твой профиль в Steam",
    updateFriendsButton: "Загрузить друзей",
    updateFriendsButtonTitle: "Загрузить список друзей из Steam",
    updateFriendsButtonUpdating: "Загружаю...",
    friendFilterPlaceholder: "Фильтр по нику",
    footerSteamProfileTitle: "Открыть профиль skik4 в Steam",
    footerGithubProfileTitle: "Открыть GitHub профиль skik4",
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
      // Until stage 8 of design/plan.md, which brings the lobby: it then reads "Подключение
      // и лобби недоступны до нового токена." (design session, review of stage 4).
      sentence: "Подключение недоступно до нового токена.",
      action: "Новый токен",
    },
    tokenRejected: {
      line: "Steam отклонил токен",
      sentence: "Подключение остановлено. Нужен новый токен.",
      action: "Новый токен",
    },
    rateLimited: {
      line: "Steam просит подождать",
      sentence: "Слишком много запросов сразу. Список друзей не загружен.",
    },
    privacy: {
      line: "Steam не вернул список друзей",
      sentence: "Возможно, список скрыт настройками приватности.",
      action: "Приватность",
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
      title: "Токен или ключ Steam API: как получить",
      option1Title: "Токен (рекомендуется)",
      getTokenLinkText: "Открыть страницу токена в Steam",
      getTokenLinkTitle: "Открывает страницу токена в клиенте Steam.",
      option1Body:
        "Страница может открыться чёрной или пустой. **Ctrl+A** и **Ctrl+C** на ней, затем **Ctrl+V** в поле токена.",
      option1Bullet1: "Токен и SteamID берутся со страницы",
      option1Bullet2: "Список друзей может оставаться закрытым",
      option1Bullet3: "Токен действует около 24 часов",
      option2Title: "Ключ Steam Web API",
      getApiKeyLinkText: "Открыть страницу ключа API в Steam",
      getApiKeyLinkTitle: "Открывает страницу ключа API в клиенте Steam.",
      option2Body1:
        "Ключ регистрируется с доменом **localhost** после принятия условий и копируется в поле.",
      option2Body2:
        "Ключ не указывает аккаунт, поэтому нужен и **SteamID64**: ссылка «SteamID64» рядом с его полем объясняет, где его взять.",
      option2Bullet1:
        "Steam может запросить подтверждение через Steam Guard или почту",
      option2Bullet2:
        "Список друзей должен хотя бы раз быть открытым, чтобы его можно было сохранить",
      option2Bullet3:
        "Чтобы обновить его позже, его снова нужно на время открыть",
      note1: "Токен и ключ хранятся только на этом компьютере.",
      note2: "Все запросы идут только в официальный Steam Web API.",
    },
  },

  friends: {
    temporarilyNotSupported: "Временно не в поддерживаемом режиме",
  },

  views: {
    friends: "Друзья",
    maps: "Карты",
    friendsEmpty:
      "Никого из друзей сейчас нет в casual. Загляни во вкладку «Карты».",
  },

  account: {
    savedToken:
      "Токен сохранён, действует до {date}. Вставь новый, чтобы заменить.",
    savedTokenExpired: "Сохранённый токен истёк. Вставь новый.",
    savedKey: "Ключ API сохранён. Вставь другой, чтобы заменить.",
    tokenValidUntil: "Токен действует до {date}",
    tokenExpiresIn: "Токен истекает через {minutes} мин",
    tokenExpired: "Токен истёк, получи новый",
    tokenRejected: "Steam не принял токен, получи новый",
    keyRejected: "Steam не принял ключ, проверь его",
    apiKey: "Ключ Steam Web API",
    edit: "Аккаунт",
    refreshTitle: "Обновить список друзей",
    panelTitle: "Подключение к Steam",
    panelIntro:
      "Нужно примерно раз в сутки: токен Steam живёт около 24 часов. Друзья загрузятся сами.",
    step1: "Открой страницу токена в Steam",
    openInSteam: "Открыть в Steam",
    step1Hint: "Страница может быть чёрной, это нормально.",
    step2: "Скопируй всё и вставь сюда",
    step2Hint: "Ctrl+A, Ctrl+C на странице Steam, потом Ctrl+V в поле.",
    steamIdFromToken: "SteamID взят из токена: {steamid}",
    steamIdPending: "SteamID возьмётся из токена",
    steamIdForKey: "С API-ключом укажи ещё SteamID64",
    help: "Токен или API-ключ: как получить",
    close: "Закрыть",
  },

  join: {
    notInCS2: "Не в CS2",
    matchOver: "матч завершён",
  },

  rows: {
    sameServer: "тот же сервер",
    currentServer: "текущий сервер",
    currentMap: "текущая карта",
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
    keep: "Закрепить карту. Над списком появится строка, где «Подключиться» берёт любую закреплённую, а после конца матча приложение само подключит к одной из них",
    pinnedTitle: "Любая из закреплённых",
    unpinAll: "Снять все",
    keeping: "Карта закреплена. Нажми, чтобы снять",
    noScore: "Счёта пока нет",
    searchingAmong: {
      one: "ищем среди {count} игрока",
      few: "ищем среди {count} игроков",
      many: "ищем среди {count} игроков",
      other: "ищем среди {count} игрока",
    },
    source: {
      pool: "Пул",
      poolTitle:
        "Игроки из твоих матчей в обычном режиме за последние две недели",
      poolFriends: "Друзья игроков пула",
      poolFriendsTitle: "Друзья игроков пула из их открытых списков друзей",
      fof: "Друзья друзей",
      fofTitle: "Друзья твоих друзей из их открытых списков друзей",
    },
    read: {
      button: "Прочитать списки",
      poolFriends:
        "Прочитать списки друзей у игроков пула, чьи списки не читались за последние сутки: {count}",
      poolFriendsNone: "Списки всех игроков пула прочитаны за последние сутки",
      fof: "Прочитать списки друзей у твоих друзей: {count}",
      fofNone: "Друзей в списке пока нет",
      needsKey: "Нужен ключ Steam Web API: токен чужие списки друзей не читает",
      progress: "читаю {done} из {total}…",
      failed: "ни один список не прочитался",
      at: "прочитаны {date}",
    },
    clear: "Очистить",
    clearPoolTitle:
      "Удалить игроков из пула: всех или только без признака Prime",
    clearPoolAsk: "Удалить из пула:",
    clearPoolAll: "всех",
    clearPoolNoPrime: "без признака Prime ({count})",
    clearPoolNoPrimeTitle:
      "Оставить в пуле только тех, у кого видели признак Prime: опыт CS2 или игру в Premier. У остальных Prime тоже может быть, просто признака не видно",
    cancel: "отмена",
    clearPoolFriendsTitle:
      "Забыть друзей игроков пула. Следующее чтение возьмёт списки всех игроков пула заново",
    clearFofTitle:
      "Забыть друзей друзей. Прочитать их заново можно кнопкой «Прочитать списки»",
    confirmClear: "Точно? Нажми ещё раз",
    keyNotSet: "Ключ API не задан",
    keySaved: "Ключ API сохранён",
    keyMain: "Используется основной ключ API",
    setKey: "Задать ключ",
    changeKey: "Изменить ключ",
    hideKey: "Скрыть",
    searching: "поиск…",
    updatedAt: "обновлено в {time}",
    needAuth: "Сначала введи токен или ключ Steam Web API и SteamID64.",
    searchingEmpty: "Ищу игроков на официальных серверах…",
    nothingFound:
      "Сейчас никого не нашёл на официальных серверах в обычном режиме. Поиск продолжается.",
    fofTitle: "Друзья друзей",
    fofKeyPlaceholder: "Ключ Steam Web API (32 символа)",
    fofKeySave: "Сохранить",
    fofNeedsKey:
      "Чтобы читать списки друзей — друзей твоих друзей и игроков пула, — нужен ключ Steam Web API: токен чужие списки не читает.",
    fofKeySaved:
      "Ключ сохранён. Списки друзей читаются, только когда нажмёшь «Прочитать списки»; ключ можно удалить — найденные игроки останутся, но новых через друзей не прибавится.",
    fofKeyDelete: "Удалить ключ",
    fofKeptWithoutKey:
      "Друзья друзей ({count}) сохранены и проверяются без ключа. Ключ нужен, только чтобы прочитать списки заново.",
    fofUsesMainKey: "Для списков друзей используется твой основной API-ключ.",
    fofKeyInvalid: "Это не API-ключ: нужно 32 буквы и цифры.",
    fofKeyError:
      "С этим ключом не прочитался ни один список друзей. Проверь ключ.",
    primeOnly: "Только Prime",
    primeOnlyTitle:
      "Показывать и подключать к карте только серверы, где виден игрок с признаком Prime: опыт CS2 или игра в Premier. Это не гарантия: игрок с Prime мог зайти к другу в матч без Prime. К серверу, выбранному вручную, подключает всегда.",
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
    primeServersTag: "Prime: {count}",
    primeServersTitle:
      "Серверов, где виден игрок с признаком Prime: {count} из {total}",
    noPrimeServers:
      "Сейчас нет серверов, где виден игрок с Prime. Остальные скрыты переключателем «Только Prime». Поиск продолжается.",
  },

  update: {
    available: "Доступно обновление {version}",
    install: "Установить",
    installTitle: "Скачает обновление и перезапустит приложение",
    confirm: "Установить обновление {version}? Приложение перезапустится",
    yes: "Да",
    no: "Нет",
    downloading: "Скачивается обновление {version}",
    size: "{transferred} из {total} МБ",
    percent: "{percent}%",
    installing: "Установка обновления {version} и перезапуск…",
    failed: "Обновление {version} не скачалось",
    retry: "Повторить",
    ready: "Обновление {version} скачано",
    waiting:
      "Обновление {version} скачано: установится, когда закончится подключение",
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
      action: "Аккаунт",
    },
    turnedDown: {
      line: "Steam отклонил токен или ключ",
      sentence: "Сначала нужен новый.",
      action: "Новый токен",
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
      sentence: "Нужен новый токен.",
      action: "Новый токен",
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
    step1Title: "Добро пожаловать в Casual Enjoyer",
    step1Content:
      "Короткое обучение по основным функциям.\nИспользуй кнопки ниже для навигации.",
    keyHint: "Enter — далее, Backspace — назад, Esc — пропустить.",
    step2Title: "Токен Steam",
    step2Content:
      "Нажми на подсвеченную ссылку, чтобы открыть помощь со ссылкой на страницу токена в Steam.",
    step3Title: "Получение токена Steam Web API",
    step3Content:
      "Нажми на подсвеченный текст для открытия Steam.\nСтраница может быть чёрной — просто тыкни по странице, нажми Ctrl+A, затем Ctrl+C, чтобы скопировать токен.",
    step4Title: "Вставь токен",
    step4Content:
      "Вставь токен (Ctrl+V) в подсвеченное поле.\nТокен истекает через 24 часа, при необходимости получи новый.",
    step5Title: "Загрузи друзей",
    step5Content:
      "Нажми на подсвеченную кнопку, чтобы загрузить друзей из Steam со статусом игры.",
    step6Title: "Фильтруй друзей",
    step6Content: "Введи текст для фильтрации по нику если необходимо.",
    step7Title: "Отображение списка друзей",
    step7Content: "Друзья, играющие в Casual, появятся в этом списке.",
    step8Title: "Присоединись к игре друга",
    step8Content:
      "Например, твой лучший друг **Gabe Newell** играет в Casual на Dust 2.\nНажми «Подключиться», чтобы автоматически подключиться к его матчу!",
    step9Title: "Процесс подключения",
    step9ContentTop:
      "Метка рядом со счётом показывает, что происходит: «есть место» или «мест нет» до подключения, «подключаемся…» после попытки, «ждём место», пока сервер полон, и «на сервере», когда ты зашёл. Друг на твоём сервере помечен «вы вместе», к нему подключаться не нужно.",
    step9ContentNote1:
      "Пока ждём место, приложение подключится само, как только оно освободится.",
    step9ContentNote2:
      "Полоса над вкладками показывает попытку с любой вкладки, там же её можно отменить.",
    step9ContentNote3:
      "В это время CS2 покажет ошибки соединения (это нормально) — удерживай ESC в игре, чтобы закрыть все.",
    step10Title: "Обучение завершено!",
    step10ContentTop:
      "Поздравляем! Ты завершил обучение и узнал об основных функциях.\n\nПриятного пользования Casual Enjoyer!",
    step10ContentNote1: "Надеюсь, приложение будет полезным.",
    step10ContentNote2: "Если понравилось — расскажи друзьям.",
    githubReleases: "GitHub Releases",
    linkCopied: "Ссылка скопирована",
    copyFailed: "Не удалось скопировать",
  },
};
