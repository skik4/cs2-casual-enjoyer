// English locale
// The English texts, carried over from 0.9.7 (07 §4). `**x**` marks bold and `\n` a line
// break; the page draws them as elements, never as markup.
export const en = {
  common: {
    appTitle: "Casual Enjoyer",
    tutorial: "Tutorial",
    showTutorialTitle: "Show Tutorial",
    minimize: "Minimize",
    close: "Close",
    cancel: "Cancel",
    join: "Join",
    previous: "Previous",
    next: "Next",
    finish: "Finish",
    skipTutorial: "Skip Tutorial",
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
    updateFriendsButtonUpdating: "Loading...",
    friendFilterPlaceholder: "Filter by nickname",
    footerSteamProfileTitle: "Open skik4's Steam profile",
    footerGithubProfileTitle: "Open skik4's GitHub profile",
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
      sentence: "Joins and the lobby are off until a new token.",
      action: "New token",
    },
    tokenRejected: {
      line: "Steam turned the token down",
      sentence: "Joins stopped. A new token is needed.",
      action: "New token",
    },
    rateLimited: {
      line: "Steam asks to wait",
      sentence: "Too many requests. Retrying a bit later.",
    },
    privacy: {
      line: "Steam returned no friends list",
      sentence: "The list may be hidden by privacy settings.",
      action: "Privacy",
    },
  },

  help: {
    steamId: {
      title: "How to Get Your SteamID64",
      option1Title: "Option 1: Quick Link (Recommended)",
      openProfileLinkText: "Open your Steam profile in the Steam client",
      openProfileLinkTitle: "Open your Steam profile in the Steam client.",
      option1Body:
        "Your profile will open in the Steam client. Click on the URL in the address bar at the top of the Steam window - this automatically copies it to your clipboard. Then paste it into the **SteamID64** field below.",
      option1Bullet1: "Fast and automatic",
      option1Bullet2: "Works with any Steam profile URL format",
      option1Bullet3: "The app converts URLs to SteamID64 automatically",
      option2Title: "Option 2: Manual Entry",
      option2Body:
        "If you already know your **SteamID64** (17-digit number), you can enter it directly.",
      note: "Your SteamID64 is used to identify your account in Steam Web API requests.",
    },
    apiKey: {
      title: "How to Get Your Steam API Token or Key",
      option1Title: "Option 1: Token (Recommended)",
      getTokenLinkText: "Get your Steam Web API Token in the Steam client",
      getTokenLinkTitle: "Get your Steam Web API Token in the Steam client.",
      option1Body:
        "On the opened page (may appear blank / black), press **Ctrl+A** then **Ctrl+C** to copy, and **Ctrl+V** to paste into the Token field.",
      option1Bullet1:
        "The app will extract your token and SteamID automatically",
      option1Bullet2: "Your friend list can stay private",
      option1Bullet3: "A token is valid for about 24 hours",
      option2Title: "Option 2: API Key",
      getApiKeyLinkText: "Get your Steam Web API Key in the Steam client",
      getApiKeyLinkTitle: "Get your Steam Web API Key in the Steam client.",
      option2Body1:
        "Register a new API key by entering **localhost** as your domain, accept the terms, and copy your key.",
      option2Body2:
        "Click the **SteamID64** field label below to open your Steam profile, then copy your profile URL and paste it into the SteamID64 field.",
      option2Bullet1: "You may need to confirm via Steam Guard or email",
      option2Bullet2:
        "Set your friend list to public at least once for caching",
      option2Bullet3:
        "Make it public again temporarily to update your friends list",
      note1: "Your credentials are stored locally only.",
      note2: "All requests are made only through the official Steam Web API.",
    },
  },

  friends: {
    temporarilyNotSupported: "Temporarily not in supported mode",
  },

  views: {
    friends: "Friends",
    maps: "Maps",
    friendsEmpty:
      "None of your friends is in casual right now. Try the Maps tab.",
  },

  account: {
    savedToken:
      "Token saved, valid until {date}. Paste a new one to replace it.",
    savedTokenExpired: "The saved token has expired. Paste a new one.",
    savedKey: "API key saved. Paste another one to replace it.",
    tokenValidUntil: "Token valid until {date}",
    tokenExpiresIn: "Token expires in {minutes} min",
    tokenExpired: "Token expired, get a new one",
    tokenRejected: "Steam turned the token down, get a new one",
    keyRejected: "Steam turned the key down, check it",
    apiKey: "Steam Web API key",
    edit: "Account",
    refreshTitle: "Update the friends list",
    panelTitle: "Connect to Steam",
    panelIntro:
      "Needed about once a day: a Steam token lives for about 24 hours. Your friends load by themselves.",
    step1: "Open the token page in Steam",
    openInSteam: "Open in Steam",
    step1Hint: "The page may look black, that is fine.",
    step2: "Copy everything and paste it here",
    step2Hint: "Ctrl+A, Ctrl+C on the Steam page, then Ctrl+V in the field.",
    steamIdFromToken: "SteamID taken from the token: {steamid}",
    steamIdPending: "Your SteamID is read from the token",
    steamIdForKey: "With an API key, enter your SteamID64 too",
    help: "Token or API key: how to get one",
    close: "Close",
  },

  join: {
    notInCS2: "Not in CS2",
    matchOver: "match over",
  },

  // The last word of a row's second line, when its Join is off (design/texts.md, "Rows")
  rows: {
    sameServer: "same server",
    currentServer: "current server",
    currentMap: "current map",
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

  mapFinder: {
    servers: { one: "{count} server", other: "{count} servers" },
    round: "Round {round} · {score}",
    finalScore: "Final score {score}",
    keep: "Pin this map. A row above the list then joins any pinned map, and when a match ends the app joins one of them by itself",
    pinnedTitle: "Any pinned map",
    unpinAll: "Unpin all",
    keeping: "Keeping this map. Click to stop",
    noScore: "No score yet",
    searchingAmong: {
      one: "searching {count} player",
      other: "searching {count} players",
    },
    source: {
      pool: "Pool",
      poolTitle: "Players from your casual matches in the last two weeks",
      poolFriends: "Friends of pool players",
      poolFriendsTitle:
        "Friends of pool players, from their public friends lists",
      fof: "Friends of friends",
      fofTitle: "Your friends' friends, from their public friends lists",
    },
    read: {
      button: "Read lists",
      poolFriends:
        "Read the friends lists of pool players whose lists were not read in the last day: {count}",
      poolFriendsNone: "Every pool player's list was read in the last day",
      fof: "Read your friends' friends lists: {count}",
      fofNone: "No friends in your list yet",
      needsKey:
        "Needs a Steam Web API key: a token cannot read other people's friends lists",
      progress: "reading {done} of {total}…",
      failed: "no list could be read",
      at: "read {date}",
    },
    clear: "Clear",
    clearPoolTitle:
      "Remove players from the pool: all of them, or only those without a sign of Prime",
    clearPoolAsk: "Remove from the pool:",
    clearPoolAll: "everyone",
    clearPoolNoPrime: "without a sign of Prime ({count})",
    clearPoolNoPrimeTitle:
      "Keep only the players seen with a sign of Prime: CS2 XP or a Premier match. The others may have Prime too; it just was not seen",
    cancel: "cancel",
    clearPoolFriendsTitle:
      "Forget the friends of pool players. The next read takes every pool player's list again",
    clearFofTitle: "Forget friends of friends. Read lists brings them back",
    confirmClear: "Sure? Click again",
    keyNotSet: "API key not set",
    keySaved: "API key saved",
    keyMain: "Your main API key is used",
    setKey: "Set key",
    changeKey: "Change key",
    hideKey: "Hide",
    searching: "searching…",
    updatedAt: "updated {time}",
    needAuth: "Enter your Steam Web API token or key and SteamID64 first.",
    searchingEmpty: "Looking for players on official servers…",
    nothingFound:
      "Nobody found on official casual servers right now. The search keeps going.",
    fofTitle: "Friends of friends",
    fofKeyPlaceholder: "Steam Web API key (32 characters)",
    fofKeySave: "Save",
    fofNeedsKey:
      "Reading friends lists - your friends' and the pool players' - needs a Steam Web API key: a token cannot read other people's lists.",
    fofKeySaved:
      "API key saved. Friends lists are read only when you click Read lists; without the key the players found stay, but no new ones come through friends.",
    fofKeyDelete: "Delete key",
    fofKeptWithoutKey:
      "Friends of friends ({count}) are kept and checked without a key. A key is only needed to read the lists again.",
    fofUsesMainKey: "Your main API key is used for friends lists.",
    fofKeyInvalid:
      "That is not an API key: it should be 32 letters and digits.",
    fofKeyError: "No friends list could be read with this key. Check the key.",
    primeOnly: "Prime only",
    primeOnlyTitle:
      "List and join by map only servers where a player with a sign of Prime is seen: CS2 XP or a Premier match. Not a guarantee: a Prime player may have joined a friend in a match without Prime. A server you pick yourself is always joined.",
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
    primeServersTag: "Prime: {count}",
    primeServersTitle:
      "Servers where a player with a sign of Prime is seen: {count} of {total}",
    noPrimeServers:
      "No server with a visible Prime player right now. The others are hidden by “Prime only”. Still searching.",
  },

  update: {
    available: "Update {version} available",
    install: "Install",
    installTitle: "Downloads the update and restarts the app",
    confirm: "Install update {version}? The app restarts",
    yes: "Yes",
    no: "No",
    downloading: "Downloading update {version}",
    size: "{transferred} of {total} MB",
    percent: "{percent}%",
    installing: "Installing update {version} and restarting…",
    failed: "Update {version} did not download",
    retry: "Retry",
    ready: "Update {version} downloaded",
    waiting: "Update {version} downloaded: it installs once the join ends",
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
  // as a line over a sentence (design/texts.md, "Notices"). An expired token, a token
  // turned down during joins, the rate limit and no connection have their notice above.
  joinBlocked: {
    credential: "Paste your Steam token or API key first.",
    steamId: {
      line: "Enter your SteamID64 first",
      sentence: "An API key does not name your account.",
    },
    turnedDown: {
      line: "Steam turned your token or key down",
      sentence: "Get a new one first.",
    },
  },

  joinStopped: {
    keyRejected: "Steam turned the API key down, so the join stopped.",
  },

  errors: {
    pleaseEnterSteamIdAndApiKey: "Please enter your SteamID64 and API Key",
    noFriendsFound: "No friends found in your friends list.",
    tokenRejected: {
      line: "Steam turned the token down",
      sentence: "Get a new one.",
    },
    keyRejected: { line: "Steam turned the key down", sentence: "Check it." },
    steamUnavailable: {
      line: "Steam is unavailable right now",
      sentence: "Try again later.",
    },
    steamError: {
      line: "Steam answered with error {status}",
      sentence: "Try again later.",
    },
    unexpected: { line: "Something went wrong", sentence: "{message}" },
  },

  validation: {
    urlMustBeString: "URL must be a string",
    notSteamCommunityUrl: "Not a Steam Community URL",
    unrecognizedSteamUrl: "Unrecognized Steam URL format",
    validSteamIdRequired: "Valid SteamID64 is required",
    validAuthRequired: "Valid API Key or Token is required",
    vanityNeedsAuth:
      "Enter your API token or key first to resolve profile links",
    vanityResolving: "Resolving profile link...",
    vanityNotResolved: {
      line: "Could not resolve the profile link",
      sentence: "Please enter SteamID64 manually.",
    },
    vanityError: "Error resolving the profile link: ",
  },

  tutorial: {
    stepCounter: "{current} of {total}",
    step1Title: "Welcome to Casual Enjoyer",
    step1Content:
      "Quick tutorial on main features.\nUse buttons below to navigate.",
    keyHint: "Press Enter for next step, Backspace for previous, Esc to skip.",
    step2Title: "Steam token",
    step2Content:
      "Click the highlighted link to open help with the Steam link for a token.",
    step3Title: "Get Steam Web API Token",
    step3Content:
      "Click highlighted text to open Steam.\nIt may appear black - press Ctrl+A then Ctrl+C to copy token.",
    step4Title: "Paste Token",
    step4Content:
      "Paste token (Ctrl+V) into highlighted field.\nToken expires in 24 hours, get new one when needed.",
    step5Title: "Load friends",
    step5Content:
      "Click the highlighted button to load your friends from Steam with their game status.",
    step6Title: "Filter Friends",
    step6Content: "Type in highlighted box to filter friends by nickname.",
    step7Title: "Friends List Display",
    step7Content: "Friends currently playing Casual will appear in this list.",
    step8Title: "Join to Friend Game",
    step8Content:
      "For example, your best friend **Gabe Newell** is playing Casual on Dust 2.\nClick 'Join' to automatically connect to his match!",
    step9Title: "Connection Process",
    step9ContentTop:
      "The label next to the score shows what is going on: «free slot» or «no free slot» before you join, «connecting…» once the connect is sent, «waiting for a slot» while the server is full, and «on the server» once you are in. A friend on your server says «you're together» and cannot be joined.",
    step9ContentNote1:
      "While waiting for a slot, the app joins by itself as soon as one opens.",
    step9ContentNote2:
      "The bar above the tabs shows the attempt from any tab, with Cancel.",
    step9ContentNote3:
      "Meanwhile, CS2 will show connection error dialogs (this is normal) - hold ESC to dismiss them all.",
    step10Title: "Tutorial Complete!",
    step10ContentTop:
      "Congratulations! You've completed the tutorial and learned all the main features.\n\nEnjoy using Casual Enjoyer!",
    step10ContentNote1: "Hope you find it useful.",
    step10ContentNote2: "If you like it, please share with your friends.",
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
