// English locale
// The English texts, carried over from 0.9.7 (07 §4). `**x**` marks bold and `\n` a line
// break; the page draws them as elements, never as markup.
export const en = {
  common: {
    appTitle: "Casual Enjoyer",
    showTutorialTitle: "Show Tutorial",
    minimize: "Minimize",
    close: "Close",
    cancel: "Cancel",
    join: "Join",
    return: "Return",
    previous: "Back",
    next: "Next",
    finish: "Done",
    skipTutorial: "Skip",
    failedToInitializeAppPrefix: "Failed to initialize app: ",
    languageSwitchTitle: "Switch Language",
  },

  index: {
    apiTokenKeyLabel: "Steam Web API Token / Key",
    apiTokenKeyTitle: "Get your Steam Web API Token / Key in Steam",
    steamId64Label: "SteamID64",
    steamId64Title: "Open your profile in Steam",
    updateFriendsButton: "Load friends",
    updateFriendsButtonTitle: "Load your friends list from Steam",
    // The ellipsis sign, as `update.checking` writes it (the design session's review of stage 6)
    updateFriendsButtonUpdating: "Loading…",
    friendFilterPlaceholder: "Filter by nickname",
    footerSteamProfileTitle: "Open the author's Steam profile",
    footerGithubProfileTitle: "Open the author's GitHub profile",
    hiddenH1Title: "Casual Enjoyer",
  },

  notifications: {
    closeButtonTitle: "Close",
  },

  // The notices the design words anew (02 §17, 07 §6; design/texts.md, "Notices"): a line
  // over one sentence, and the action at the right. The core sends these keys as it sends
  // the error keys below; views/notifications.ts gives each its icon and its action.
  notice: {
    noConnection: {
      line: "No connection to Steam",
      sentence: "The friends list did not load: Steam did not answer.",
      action: "Retry",
    },
    tokenExpired: {
      line: "Steam token expired",
      sentence: "Joins and the lobby are off until an API key or a new token.",
      action: "Enter key",
    },
    tokenRejected: {
      line: "Steam turned the token down",
      sentence: "Joins stopped. An API key or a new token is needed.",
      action: "Enter key",
    },
    rateLimited: {
      line: "Steam asks to wait",
      sentence: "Too many requests at once. The friends list did not load.",
    },
    privacy: {
      line: "Steam returned no friends list",
      sentence:
        "The list is hidden. It only has to be open for the load; then it can be hidden again.",
      action: "Privacy",
    },
    // The token's last hour (02 NT-2, stage 6): {minutes} counts down from its expiry
    tokenSoon: {
      line: "Token expires in {minutes} min",
      sentence: "A Steam Web API key does not expire.",
      action: "Enter key",
    },
  },

  // The help notices (02 NT-7), as the design session worded them in its review of stage 4
  help: {
    steamId: {
      title: "SteamID64: where to find it",
      option1Title: "From the profile link (recommended)",
      openProfileLinkText: "Open the profile in Steam",
      openProfileLinkTitle:
        "Opens the signed-in account's profile in the Steam client.",
      option1Body:
        "A click on the address at the top of the Steam window copies it; the copied link goes into the **SteamID64** field.",
      option1Bullet1: "Quick, with nothing typed",
      option1Bullet2: "Any Steam profile link works",
      option1Bullet3: "The link becomes the SteamID64 by itself",
      option2Title: "By hand",
      option2Body:
        "A known **SteamID64** (17 digits) goes straight into the field.",
      note: "The SteamID64 names the account in Steam Web API requests.",
    },
    // The key first since 2026-12-15 (02 NT-7): Steam's pages show no token any more
    apiKey: {
      title: "Steam Web API key: how to get one",
      option1Title: "Steam Web API key (recommended)",
      getApiKeyLinkText: "Open the API key page in Steam",
      getApiKeyLinkTitle: "Opens the API key page in the Steam client.",
      option1Body1:
        "A key is registered there once, after the terms are accepted; any name will do as its domain, such as **localhost**. **Ctrl+A** and **Ctrl+C** on the page, then **Ctrl+V** in the field: the key is taken from the page.",
      // 02 smell 28: the SteamID64 link opens the SteamID help, not the profile (SI-5)
      option1Body2:
        "A key does not name the account, so the **SteamID64** is taken from Steam on this computer. Another one is entered by hand: the «SteamID64» link next to its field explains where to find it.",
      option1Bullet1: "Does not expire",
      option1Bullet2: "Steam may require the Steam Guard mobile authenticator",
      option1Bullet3:
        "The friends list has to be open only while it loads; then it can be hidden again until the next refresh",
      option2Title: "Token",
      option2Body:
        "Steam's pages stopped showing the token in December 2026. The field still takes one: the SteamID is then read from it, and it lasts about 24 hours.",
      note1:
        "The key and the token are kept on this computer only, encrypted by Windows for this Windows user.",
      note2: "Every request goes to the official Steam Web API only.",
    },
  },

  friends: {
    temporarilyNotSupported: "Temporarily not in supported mode",
  },

  views: {
    friends: "Friends",
    // The Servers tab, 0.9's Maps tab (design/texts.md, "Tabs and lists")
    servers: "Servers",
    // The Settings page, the Account tab before (02 §16; design/texts.md, "The side rail")
    settings: "Settings",
    friendsEmpty: "No friends in casual",
    friendsEmptySub:
      "The lobby works without friends too: it searches the lobby maps.",
  },

  // The Account tab (02 §16; design/texts.md, "Account" and "Setup")
  account: {
    // The token field's placeholder: the saved credential (02 §2), else what it takes
    savedToken:
      "Token saved, valid until {date}. An API key or a new token replaces it.",
    savedTokenExpired: "The saved token has expired. An API key replaces it.",
    savedKey: "API key saved. Paste another one to replace it.",
    fieldPlaceholder: "The API key page's contents",
    // The profile's token line (02 EX-2, RJ-3)
    tokenValidUntil: "Token valid until {date}",
    tokenExpiresIn: "Token expires in {minutes} min",
    tokenExpired: "Token expired",
    tokenRejected: "Steam turned the token down",
    keyRejected: "Steam turned the key down, check it",
    apiKey: "Steam Web API key",
    // The profile and its rows
    refresh: "Refresh friends",
    tokenRow: "Steam token",
    tokenRowSub: "Lasts about a day. A Steam Web API key does not expire.",
    steamIdRow: "SteamID",
    steamIdFromTokenShort: "Taken from the token",
    // The SteamID row with a key: the SteamID64 alone, typed or taken from Steam (02 SI-7)
    steamIdEntered: "{steamid}",
    // The credential's row with a key or none (02 §16, 1.0 of 2026-12-15)
    keyRow: "Steam Web API key",
    keyRowSub: "Does not expire. It comes from the key page in Steam.",
    newKey: "New key",
    enterKey: "Enter key",
    // The setup's three steps
    step1: "The API key page in Steam",
    openInSteam: "Open in Steam",
    step1Hint:
      "Once: a key is registered there, with any name as its domain, such as localhost.",
    step2: "Everything on the page goes into this field",
    step2Hint: "Ctrl+A and Ctrl+C on the page, then Ctrl+V here.",
    step3: "SteamID",
    step3Hint:
      "Taken from Steam on this computer or from a token. Another SteamID64 is entered by hand.",
    help: "API key: how to get one",
    close: "Close",
  },

  join: {
    notInCS2: "Not in CS2",
    matchOver: "match over",
  },

  // The last word of a row's second line, when its Join is off (design/texts.md, "Rows")
  rows: {
    sameServer: "same server",
    searchOn: "Joins from the lists are off while the lobby searches",
    currentServer: "current server",
    currentMap: "current map",
    lobbyServer: "lobby server",
    notInCasual: "not in casual",
    communityServer: "community server",
    waitingMap: "waiting for a map",
    excluded: "excluded",
    notPrime: "not Prime",
  },

  // The current or last server under the state block's steps (04 §7.7, §8.6).
  place: {
    current: "Current server",
    last: "Last server",
    notPrime: "Not Prime",
    notPrimeTitle:
      "The server is remembered as not Prime, and the pool players seen on it without a sign of Prime are marked",
    exclude: "Exclude",
    excludeTitle:
      "Map joins and the lobby's search skip this server until the app restarts",
    returnTitle: "Map joins and the lobby's search take this server again",
    // Asked after Exclude (04 §7.7; owner, 2026-12-16).
    ask: "Start a new search?",
    yes: "Yes",
    yesTitle:
      "The lobby's search moves to another server of a lobby map once a slot frees there; until then the match here goes on",
    no: "No",
    noTitle: "The server stays excluded, and the search does not move from it",
  },

  // The state block's lobby texts (design/texts.md, "State block: the lobby"; 09 LB-3).
  // {place} is a server's map and score, "Dust II, 3 : 1", or the map alone while its score
  // is not known: texts.md's "{map}, {score}" as one value. {names} and {others} end with
  // "and" before the last name. `quiet` and `quietSub` are not in texts.md: the owner's
  // answer of 2026-11-28 made a quiet search (09 LB-8), which the design did not draw.
  // The custom friends on Settings and their window (02 §15, CF-1 to CF-7).
  custom: {
    title: "Custom friends",
    placeholder: "SteamID64 or profile link, several at once",
    add: "Add",
    edit: "Edit",
    sub: "For a friends list Steam keeps private: the people added here count as friends.",
    needsAccount: "Friends are added once the account has loaded.",
    empty: "The list is empty.",
    resolving: "Reading profile links…",
    added: "Added: {count}.",
    listed: "Already friends: {count}.",
    own: "The account's own profile is not added.",
    unreadable: "Not a SteamID64 or a profile link: {count}.",
    noKey: "Links with /id/ need a Steam Web API key: {count}.",
    notFound: "No such profile: {count}.",
    failed: "Steam did not answer: {count}.",
    back: "What was not added stays in the field.",
    selectAll: "Select all",
    clearSelection: "Clear selection",
    checked: "Checked: {count}",
    remove: "Remove",
    done: "Done",
  },
  // The Settings page's sections (02 §16): the account, then the search's check boxes
  // (02 AP-8; owner, 2026-11-29).
  settings: {
    accountTitle: "Account",
    title: "Search",
    pauseInMenu: "Pause in the menu",
    pauseInMenuSub:
      "After leaving a match for the main menu, the lobby's search joins nothing until the next casual match or Start search.",
    primeOnly: "Prime only",
    primeOnlySub:
      "Lists and joins by map only servers where a player with a sign of Prime is seen. No proof that the server is all Prime.",
    waitElsewhere: "Wait on another server",
    waitElsewhereSub:
      "While the lobby server is full, the search plays on another server of a lobby map and moves over once a slot opens.",
  },
  lobby: {
    cap: "Lobby",
    capMaps: "Lobby · {maps}",
    capAlone: "Lobby without friends · {maps}",
    idle: "Members: {names}. Only {maps} servers are searched.",
    idleAlone: "No members: any {maps} server with a free slot.",
    waiting: "Waiting for a slot",
    waitingNoServer:
      "No lobby member is on {maps}: any {maps} server with a free slot will do.",
    waitingMenu:
      "Lobby server: {place}, with {names}. It is full; waiting in the main menu.",
    waitingHere:
      "Lobby server: {place}, with {names}. It is full; waiting on the current server.",
    waitingElsewhere: "Lobby server: {place}, full. Moving once a slot opens.",
    isHere: "This server is the lobby server",
    isHereSub: "{names} here too. {others} on another server: {place}.",
    isHereSubAlone: "{others} on another server: {place}.",
    connecting: "Connecting",
    connectingSub:
      "Moving to the lobby server: {place}. If it has no slot after all, the current server stays.",
    connectingMaps: "Connecting to a {maps} server.",
    together: "Everyone on one server",
    togetherSub:
      "{place}. After the match the search starts again; if the server itself changes to a lobby map, it stops.",
    over: "Match over",
    overSub:
      "Waiting for a slot on a {maps} server. If the server itself changes to a lobby map, the search stops.",
    alone: "On {map}",
    aloneSub:
      "{place}. After the match a {maps} server is searched; if the server itself changes to one, it stops.",
    quiet: "Paused in the menu",
    quietSub:
      "The search resumes at the next casual match, or now with Start search.",
    noToken: "Steam API key needed",
    noTokenSub: "The lobby and joins work once the friends list has loaded.",
    start: "Start search",
    stop: "Stop",
    editMaps: "Change maps",
    mapsNeedFriends:
      "The lobby's maps are chosen once the friends list has loaded.",
    mapsUnknown: "Casual's maps are not known yet.",
    maps: "Lobby maps",
    mapsHint:
      "Only servers of the checked maps are searched. With no map checked, the search does not start.",
    mapsAll: "Check all",
    mapsClear: "Uncheck all",
    mapsDone: "Done",
    mapGone: "not in casual",
    addTitle: "Add to the lobby",
    removeTitle: "In the lobby. Click to take out",
    onMapsTitle: "Join once on a lobby map: {maps}",
    onMapsRunning: "Waiting for a lobby map. Click to cancel",
    onMapsNone: "No lobby map is checked",
    onMapsBusy: "A join to this friend runs",
    and: "and",
  },

  // The state block while a join runs (03 §11; design/texts.md, "State block: a join").
  // {place} is a server's map and score, "Dust II, 2 : 2", or the map alone while its score
  // is not known: texts.md's "{map}, {score}" as one value.
  joinState: {
    cap: "Joining",
    waiting: "Waiting for a free slot on the server: {place}.",
    connecting: "Connecting to the server: {place}.",
    joined: "On the server: {place}.",
    missing:
      "{name} is not in casual now. The attempt ends if there is no return within a minute.",
    mapOne: "Waiting for a free slot on the {map} server.",
    map: {
      one: "Waiting for a free slot on any of {count} {map} servers.",
      other: "Waiting for a free slot on any of {count} {map} servers.",
    },
    // A map, server or pinned-maps join with nothing to join (03 §4.3): not in texts.md,
    // which words "missing" for a friend only
    missingServer:
      "No server to join now. The attempt ends if none opens within a minute.",
    waitingMap:
      "{name} is not on a lobby map ({maps}) now. The join goes once that changes.",
  },

  // The CS2 launch in the state block (05 §10.4; design/texts.md, "CS2 launch, in the state
  // block"): the capital line, then a title and a sentence by phase. The offer reads
  // `initial` for a join and `launchOnly` from the footer's link.
  cs2Launch: {
    cap: "CS2",
    initial: {
      title: "CS2 is not running",
      sentence: "The join starts once CS2's main menu has loaded.",
    },
    launchOnly: {
      title: "Launch CS2?",
      sentence: "CS2 starts through Steam, without joining anyone.",
    },
    launching: {
      title: "Launching CS2",
      sentence: "Waiting for CS2's main menu.",
    },
    timeout: {
      title: "CS2 did not start",
      sentence: "CS2's main menu did not load. Steam must be running.",
    },
    running: {
      title: "CS2 is already running",
      sentence:
        "Steam shows CS2 running. Waiting for the game to answer: it is usually still loading.",
    },
    launch: "Launch CS2",
    retry: "Retry",
  },

  steps: {
    waiting: "Waiting",
    connecting: "Connecting",
    onServer: "On the server",
  },

  // The Servers tab (04 §10; design/texts.md, "Tabs and lists", and the renders 08 and 09)
  mapFinder: {
    servers: { one: "{count} server", other: "{count} servers" },
    round: "Round {round} · {score}",
    finalScore: "Final score {score}",
    noScore: "No score yet",
    // The second line of "No score yet"
    noScoreSub: "new match",
    // {count} with a thousands separator (04 smell 24)
    searchingAmong: "players searched: {count}",
    sourcesTitle: "Player sources",
    keyTitle: "Steam Web API key",
    // Each source's name, and what it is as its second line
    source: {
      pool: "Pool",
      poolTitle: "players from casual matches in the last month",
      poolFriends: "Friends of pool players",
      poolFriendsTitle: "from public friends lists",
      fof: "Friends of friends",
      fofTitle: "from public friends lists",
    },
    read: {
      button: "Read lists",
      poolFriends:
        "Reads the friends lists of pool players whose lists were not read in the last day: {count}",
      poolFriendsNone: "Every pool player's list was read in the last day",
      fof: "Reads the friends' friends lists: {count}",
      fofNone: "No friends in the list yet",
      needsKey:
        "Needs a Steam Web API key: a token cannot read other people's friends lists",
      progress: "reading: {done} of {total}",
      failed: "no list could be read",
      at: "read {date}",
    },
    clear: "Clear",
    clearPoolTitle:
      "Removes players from the pool: all of them, or only those without a sign of Prime",
    clearPoolAsk: "Remove from the pool:",
    clearPoolAll: "Everyone",
    clearPoolNoPrime: "Without Prime: {count}",
    clearPoolNoPrimeTitle:
      "Keeps only the players seen with a sign of Prime: CS2 XP or a Premier match. The others may have Prime too; it just was not seen",
    cancel: "Cancel",
    clearPoolFriendsTitle:
      "Forgets the friends of pool players. The next read takes every pool player's list again",
    clearFofTitle: "Forgets friends of friends. Read lists brings them back",
    // A friends list's clear after its first click: the second one within 3 s clears
    confirmClear: "Confirm",
    keyNotSet: "No key saved",
    keySaved: "Key saved",
    changeKey: "Change",
    hideKey: "Hide",
    searching: "searching…",
    updatedAt: "updated {time}",
    needAuth: "A Steam Web API token or key and SteamID64 are needed first.",
    searchingEmpty: "Looking for players on official servers…",
    nothingFound:
      "Nobody found on official casual servers right now. The search keeps going.",
    fofKeyPlaceholder: "Steam Web API key (32 characters)",
    fofKeySave: "Save",
    fofNeedsKey:
      "Reading friends lists, the friends' and the pool players', needs a Steam Web API key: a token cannot read other people's lists.",
    fofKeySaved: "Friends lists are read only with Read lists.",
    fofKeyDelete: "Delete",
    fofKeptWithoutKey:
      "Friends of friends ({count}) are kept and checked without a key. A key is only needed to read the lists again.",
    fofUsesMainKey: "The main API key reads the friends lists.",
    fofKeyInvalid:
      "That is not an API key: it should be 32 letters and digits.",
    fofKeyError:
      "No friends list could be read with this key. The key may be wrong.",
    primeOnlyTitle:
      "Lists and joins by map only servers where a player with a sign of Prime is seen: CS2 XP or a Premier match. Not a guarantee: a Prime player may have joined a friend in a match without Prime. A server picked by hand is always joined.",
    primeTag: "Prime",
    primeTagDoubt: "Prime?",
    primeTagTitle:
      "Players with a sign of Prime here: {count}. The sign is CS2 XP or a Premier match; it does not promise that everyone here has Prime.",
    // What the check of their friends found, after primeTagTitle
    primeCheck: {
      alone:
        "A player with a sign of Prime has none of their friends here: most likely came through matchmaking. Friends who hide their game details do not show.",
      "prime-friends":
        "A player with a sign of Prime plays with friends who show a sign of Prime too. Friends who hide their game details do not show.",
      friend:
        "A player with a sign of Prime plays with a friend who shows none: may have joined that friend's match without Prime.",
      pending:
        "The friends of the player with a sign of Prime are not checked yet.",
      "no-key": "Their friends could not be checked: no API key.",
      closed:
        "Their friends could not be checked: the friends list is private or could not be read.",
    },
    // The map row's tag, as the render 08 draws it: "Prime 2"
    primeServersTag: "Prime {count}",
    primeServersTitle:
      "Servers where a player with a sign of Prime is seen: {count} of {total}",
    noPrimeServers:
      "No server with a visible Prime player right now. The others are hidden by “Prime only” in the settings. Still searching.",
  },

  update: {
    // The version's tooltips while one is on offer (design/texts.md, "Updates")
    available: "Update {version} available. Update now?",
    downloading: "Downloading update {version}",
    size: "{transferred} of {total} MB",
    percent: "{percent}%",
    installing: "Installing update {version} and restarting…",
    failedTitle: "Update {version} did not download; a click tries again",
    ready: "Update {version} downloaded. Install now?",
    waiting: "{version} downloaded, installs after the join",
    checkTitle: "Check for updates",
    checking: "Checking for updates…",
    latest: "No updates available",
    checkFailed: "Couldn't check for updates",
  },

  gsi: {
    label: {
      active: "CS2 connected",
      waiting: "Waiting for CS2",
      restart: "Restart CS2",
      "other-account": "CS2 on another account",
      unavailable: "GSI off",
      error: "GSI error",
    },
    // The link after "Waiting for CS2" that offers the launch (05 §6)
    launchLink: "Launch CS2",
    active:
      "CS2 Game State Integration is connected: the app gets the game state straight from CS2.",
    waiting:
      "CS2 Game State Integration is set up and connects when CS2 starts.",
    restart:
      "CS2 Game State Integration was just set up, and the open CS2 reads it only after a restart: one restart of CS2 is needed.",
    otherAccount:
      "CS2 is running on a different Steam account than the one entered here, so its game state is ignored.",
    unavailable:
      "CS2 installation not found, so Game State Integration is off. The app uses the Steam Web API instead.",
    error:
      "Could not set up CS2 Game State Integration. The app uses the Steam Web API instead.",
  },

  // The errors the core sends by key, each told as a notice (02 §17): a text of two parts
  // as a line over a sentence (design/texts.md, "Notices"), and its `action` the notice's
  // button, which views/notifications.ts wires. An expired token, a token turned down
  // during joins, the rate limit and no connection have their notice above.
  joinBlocked: {
    credential: "A Steam token or API key is needed first.",
    steamId: {
      line: "SteamID64 needed",
      sentence: "An API key does not name the account.",
      action: "Settings",
    },
    turnedDown: {
      line: "Steam turned the token or key down",
      sentence: "A new one is needed first.",
      action: "Enter key",
    },
  },

  joinStopped: {
    keyRejected: "Steam turned the API key down, so the join stopped.",
  },

  errors: {
    pleaseEnterSteamIdAndApiKey: "SteamID64 and API key needed",
    noFriendsFound: "The friends list is empty.",
    tokenRejected: {
      line: "Steam turned the token down",
      sentence: "An API key or a new token is needed.",
      action: "Enter key",
    },
    keyRejected: {
      line: "Steam turned the key down",
      sentence: "The key needs checking.",
      action: "Enter key",
    },
    steamUnavailable: {
      line: "Steam is unavailable right now",
      sentence: "The friends list did not load.",
      action: "Retry",
    },
    steamError: {
      line: "Steam answered with error {status}",
      sentence: "The friends list did not load.",
      action: "Retry",
    },
    unexpected: { line: "Something went wrong", sentence: "{message}" },
  },

  validation: {
    urlMustBeString: "URL must be a string",
    notSteamCommunityUrl: "Not a Steam Community URL",
    unrecognizedSteamUrl: "Unrecognized Steam URL format",
    validSteamIdRequired: "A valid SteamID64 is needed",
    validAuthRequired: "A valid API key or token is needed",
    vanityNeedsAuth: "Profile links are read with a token or key",
    vanityResolving: "Resolving profile link...",
    vanityNotResolved: {
      line: "The profile link did not resolve",
      sentence: "The SteamID64 is entered by hand then.",
    },
    vanityError: "Error resolving the profile link: ",
  },

  // The tutorial's fourteen steps (07 §5; design/texts.md, "Tutorial"), impersonal.
  tutorial: {
    stepCounter: "{current} of {total}",
    keyLeft: "Left arrow",
    keyRight: "Right arrow",
    keyBack: "back",
    keyNext: "next",
    keySkip: "skip",
    step1Title: "Casual Enjoyer",
    step1Content:
      "A short tour: where your friends come from, how to join a friend, how a lobby gets you all onto one server, and what is in the settings.",
    step2Title: "Steam API key",
    step2Content:
      'You make the key once, and it does not expire.\n1. "Open in Steam" opens the API key page in the Steam client.\n2. Type any name as the domain, such as **localhost**, and accept the terms: the key is registered.\n3. Steam may ask you to confirm in the Steam Mobile app (Steam Guard).\n4. On the page with the key, press **Ctrl+A** and **Ctrl+C**, then **Ctrl+V** in the field: the app finds the key itself.\nThe key stays on your computer only, encrypted by Windows for your Windows account, and goes only to the official Steam Web API.',
    step3Title: "Friends",
    step3Content:
      '"Load friends" gets your friends list from Steam, with what each friend plays.\nWith a key, your friends list must be public at least while it loads; you can make it private again afterwards, until the next load.\nIf your list is private, add friends by hand under "Custom friends" below, by SteamID64 or profile link.',
    step4Title: "Join",
    step4Content:
      'Your friends playing casual are listed here. "Join" takes you to a friend\'s server and waits for a free slot by itself.\nIf you cannot join a friend, for example they are on your own server, Join is off and its tooltip says why.',
    step5Title: "The lobby",
    step5Content:
      "The button adds a friend to your lobby; a second click takes them out.\nThe lobby gets you all onto one server of the lobby maps and, after each match, looks for it again. It is meant for friends who all run the app: each adds the others to their lobby and checks the same maps, and every app finds the same server by the same rule, without talking to the others.\nA friend without the app counts where they play but never moves by themselves. For such a friend there is the button with the map, a couple of steps on.",
    step6Title: "Lobby maps",
    step6Content:
      "Servers are searched only on the checked maps, and you all end up on one server of one of them. Choose the maps with “Change maps”.",
    step7Title: "Start search",
    step7Content:
      'The lobby server is the server on a lobby map with the most lobby members, you included. Between servers with as many members, a move goes only to one with a lower server id in Steam, so the apps meet rather than swap.\n"Start search" takes you there, waits for a slot, and follows the lobby server as members move. "Stop" ends the search.',
    step8Title: "Join on a lobby map",
    step8Content:
      "The button joins you to a friend once they play one of the lobby maps on Valve's servers. Until then the join waits with no time limit, the button lit and Join showing Cancel. The maps are those checked at the click.\nIt joins once, as Join does; to stay together match after match, the friend needs the app and the lobby too.",
    step9Title: "Steps",
    step9Content:
      "This is how a join goes: waiting, connecting, on the server. Steam tells neither the time nor the queue, so there is no timer.",
    step10Title: "Error dialogs",
    step10Content:
      "While you wait, CS2 may show connection error dialogs. Hold Esc to close them all.",
    step11Title: "Search settings",
    step11Content:
      "Three check boxes, all on by default.\n**Pause in the menu**: once you leave a match for the main menu, the lobby's search joins you nowhere until your next casual match or Start search.\n**Prime only**: the server list and joins by map keep to servers where a player with a sign of Prime is seen.\n**Wait on another server**: while the lobby server is full, you play on another server of a lobby map and move over once a slot opens.",
    step12Title: "Player sources",
    step12Content:
      "Steam shows no list of casual servers. The app learns of them from players it knows: when one of them plays casual on Valve's servers, you see that server, its map and score. The Servers tab, joins by map and the lobby's search all come from this.\n**Pool**: players from your own casual matches, kept for a month.\n**Friends of pool players** and **Friends of friends**: taken from public friends lists with \"Read lists\"; this needs a Steam Web API key.\nThe more players the app knows, the more servers you see.",
    step13Title: "Custom friends",
    step13Content:
      'If your friends list on Steam is private, add your friends here by SteamID64 or profile link: they count as friends everywhere, in the list, joins and the lobby. You can add several at once; links with /id/ need a Steam Web API key. "Edit" opens the list to remove some.',
    step14Title: "Done",
    step14Content:
      "You can open the tutorial again from the question mark at the foot of the side rail.",
    githubReleases: "GitHub Releases",
    linkCopied: "Link copied",
    copyFailed: "Copy failed",
  },
} as const;

/** The shape of a locale: every key a string, or a plural form set. */
export type Messages = DeepStrings<typeof en>;

/** The forms of a text about a number: one per plural category of the language (07 I6). */
interface Plural {
  zero?: string;
  one?: string;
  two?: string;
  few?: string;
  many?: string;
  other: string;
}

type DeepStrings<T> = {
  [K in keyof T]: T[K] extends string
    ? string
    : T[K] extends { other: string }
      ? Plural
      : DeepStrings<T[K]>;
};
