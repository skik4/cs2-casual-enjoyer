// The contract with the core: the snapshot it sends after every change, and what the page
// may send back. It mirrors `core/src/app/snapshot.rs`, `core/src/app/maps_view.rs` and
// `app/src/ipc.rs`; the page never gets a token or a key (02 §2).

export type JoinStatus =
  "waiting" | "connecting" | "missing" | "waitingMap" | "joined";
export type FieldLook = "empty" | "invalid" | "expired" | "valid";

export interface Keyed {
  serial: number;
  value: string;
}

/** The Account tab (02 §16): the setup with no Close, the profile, or the setup with Close. */
export interface AccountView {
  panel: "setup" | "working" | "editing";
  steamId: string | null;
  savedSteamId: string | null;
  steamIdFill: Keyed | null;
  name: string | null;
  avatar: string | null;
  kind: "token" | "key" | null;
  expiresAt: number | null;
  /** The token line's state, the core's answer alone (02 EX-2, RJ-3). */
  state: "ok" | "warn" | "expired" | "turnedDown";
  savedKind: "token" | "key" | null;
  savedExpiresAt: number | null;
  tokenLook: FieldLook;
  steamIdLook: FieldLook;
  loadEnabled: boolean;
  loading: boolean;
  resolving: boolean;
}

export interface FriendRow {
  steamId: string;
  name: string;
  avatar: string | null;
  placeholder: boolean;
  casual: boolean;
  here: boolean;
  /** In casual on a community server: shown, but not joinable (02 RW-10). */
  community: boolean;
  map: string | null;
  score: string | null;
  status: string | null;
  join: JoinStatus | null;
  /** The row's join is one on the lobby maps: the map square is lit (02 JC-4). */
  joinOnMaps: boolean;
  /** A lobby member: the in-lobby square is on (09 LB-1). */
  inLobby: boolean;
  /** On the lobby server (09 LB-16). */
  lobbyServer: boolean;
}

export interface JoinView {
  id: string;
  kind: "friend" | "map" | "server";
  /** The friend's id, the map's code or the server's id. */
  target: string | null;
  name: string | null;
  status: JoinStatus;
  /** A friend join on the lobby maps: their names; empty for any other (02 JC-4). */
  maps?: string[];
}

/** The CS2 launch, drawn in the state block while one of its phases shows (05 §10.4). */
export interface LaunchView {
  phase: "offer" | "launching" | "failed" | "running";
  forJoin: boolean;
}

export interface Notification {
  serial: number;
  kind: "error" | "privacy";
  keys: string[];
  params: Record<string, string>;
}

export type ReadView =
  | { state: "idle" }
  | { state: "reading"; done: number; total: number }
  | { state: "error" };

export interface ServerRow {
  server: string;
  score: [number, number] | null;
  rounds: number | null;
  over: boolean;
  here: boolean;
  primePlayers: number;
  check: { verdict: string; reason: string | null } | null;
  /** The friends in casual on it, by the names their rows show (04 §10.5). */
  friends: string[];
  /** The lobby server, while the lobby's search runs (09 LB-16). */
  lobbyServer: boolean;
  /** Excluded from map joins for the run: its button is Return (04 §7.7). */
  excluded: boolean;
  /** Counts as not Prime: marked, or a player marked not Prime plays on it (04 §8.6). */
  notPrime: boolean;
  join: JoinStatus | null;
}

export interface MapRow {
  map: string;
  label: string;
  servers: number;
  primeServers: number;
  here: boolean;
  join: JoinStatus | null;
  rows: ServerRow[];
}

export interface Sources {
  pool: number;
  poolWithoutPrime: number;
  poolFriends: number;
  poolFriendsRead: ReadView;
  poolDue: number;
  fof: number;
  fofRead: ReadView;
  fofReadAt: number | null;
  friends: number;
  hasKey: boolean;
}

export interface MapsView {
  refreshing: boolean;
  lastRoundAt: number | null;
  polled: number;
  primeOnly: boolean;
  hasCredential: boolean;
  hiddenByPrimeOnly: boolean;
  maps: MapRow[];
  sources: Sources;
  mainIsKey: boolean;
  keySaved: boolean;
  /** The current server, else the last one, for the state block's line (04 §7.7). */
  place: PlaceView | null;
}

/** The current or last server under the state block's steps (04 §7.7, §8.6). */
export interface PlaceView {
  kind: "current" | "last";
  server: string;
  label: string;
  score: [number, number] | null;
  excluded: boolean;
  notPrime: boolean;
  /** After Exclude, ask "Start a new search?": the user plays on it, on a lobby map, with no
   * lobby server once it is excluded, and the lobby's search may start or runs (04 §7.7). */
  mayLeave: boolean;
}

/** A place the lobby's block names: a map's name and its score (09 LB-3). */
export interface Place {
  map: string;
  score: string | null;
}

/** The lobby's state, as the state block draws it (09 LB-3, LB-8). */
export type LobbyState =
  | { kind: "setUp" }
  | { kind: "quiet" }
  | { kind: "waitingNoServer" }
  | {
      kind: "waitingFull";
      server: Place;
      members: string[];
      at: "menu" | "here" | "elsewhere";
      here: Place | null;
    }
  | { kind: "connecting"; server: Place | null }
  | {
      kind: "isHere";
      server: Place;
      here: string[];
      others: string[];
      othersPlace: Place | null;
    }
  | { kind: "together"; server: Place }
  | { kind: "over" }
  | { kind: "alone"; server: Place };

/** A map's chip (09 LB-1, LB-14). */
export interface LobbyChip {
  map: string;
  label: string;
  on: boolean;
  gone: boolean;
}

/** The lobby (09 LB-16). */
export interface LobbyView {
  chips: LobbyChip[];
  /** The names of the lobby's maps still in casual, in casual's order. */
  maps: string[];
  /** The members' names, in the order added. */
  members: string[];
  waitElsewhere: boolean;
  /** "Pause in the menu" (09 LB-8). */
  pauseInMenu: boolean;
  /** The search runs, quiet or not: every row's Join is off (09 LB-9). */
  running: boolean;
  /** A map in casual, and no plain join running (09 LB-1, LB-9). */
  canStart: boolean;
  state: LobbyState;
}

export type GsiIndicator =
  "active" | "otherAccount" | "restart" | "waiting" | "unavailable" | "error";

export interface UpdateView {
  phase:
    | "off"
    | "idle"
    | "checking"
    | "available"
    | "failed"
    | "downloading"
    | "waiting"
    | "ready"
    | "installing";
  version: string | null;
  transferred: number | null;
  total: number | null;
  answer: Keyed | null;
}

/** One custom friend in the Edit window (02 CF-7). */
export interface CustomFriend {
  steamId: string;
  name: string | null;
  avatar: string | null;
}

/** What an add did, counted by reason (02 CF-3). */
export interface CustomOutcome {
  serial: number;
  resolving: number;
  added: number;
  own: number;
  listed: number;
  unreadable: number;
  noKey: number;
  notFound: number;
  failed: number;
  /** The entries not added for a reason the user can fix: they go back into the field. */
  back: string[];
}

/** The custom friends on Settings (02 CF-1, CF-3, CF-7). */
export interface CustomView {
  usable: boolean;
  friends: CustomFriend[];
  outcome: CustomOutcome | null;
}

export interface Snapshot {
  language: "en" | "ru" | null;
  tutorialDone: boolean;
  account: AccountView;
  custom: CustomView;
  friends: FriendRow[];
  friendsLoaded: boolean;
  joins: JoinView[];
  launch: LaunchView | null;
  launchOfferBusy: boolean;
  gsi: GsiIndicator;
  notification: Notification | null;
  maps: MapsView;
  lobby: LobbyView;
  update: UpdateView;
}

/** A tab of the window (07 L4): the Servers tab keeps the core's name for its view. */
export type ViewName = "friends" | "maps" | "account";

export type JoinTarget =
  | { kind: "friend"; id: string }
  | { kind: "friendOnMaps"; id: string }
  | { kind: "map"; map: string }
  | { kind: "server"; server: string; map: string; label: string };

export type PageInput =
  | { type: "tokenInput"; text: string }
  | { type: "steamIdInput"; text: string }
  | { type: "steamIdPaste"; text: string }
  | { type: "load" }
  | { type: "customFriendsAdd"; text: string }
  | { type: "customFriendsRemove"; ids: string[] }
  | { type: "editAccount"; open: boolean }
  | { type: "join"; target: JoinTarget }
  | { type: "cancel"; id: string }
  | { type: "launch" }
  | { type: "closeLaunch" }
  | { type: "offerLaunch" }
  | { type: "setView"; view: ViewName }
  | { type: "setLanguage"; language: "en" | "ru" }
  | { type: "tutorial"; running: boolean }
  | { type: "dismissNotification" }
  | { type: "lobbyMap"; map: string }
  | { type: "lobbyClearMaps" }
  | { type: "lobbyCheckAllMaps" }
  | { type: "lobbyMember"; id: string }
  | { type: "lobbyWaitElsewhere"; on: boolean }
  | { type: "lobbyPauseInMenu"; on: boolean }
  | { type: "lobbyStart" }
  | { type: "lobbyStop" }
  | { type: "setPrimeOnly"; on: boolean }
  | { type: "readLists"; source: "poolFriends" | "friendsOfFriends" }
  | { type: "clearPool"; keepPrime: boolean }
  | { type: "clearPoolFriends" }
  | { type: "clearFof" }
  | { type: "setListKey"; key: string | null }
  | { type: "excludeServer"; server: string; on: boolean }
  | { type: "notPrime"; server: string; on: boolean }
  | { type: "newSearch"; server: string }
  | { type: "focused"; focused: boolean }
  | { type: "checkForUpdate" }
  | { type: "installUpdate" };

/** The shell, as the page talks to it; tests give a fake one. */
export interface Shell {
  send(input: PageInput): void;
  snapshot(): Promise<Snapshot | null>;
  /** Resolves once the page listens. */
  onSnapshot(listener: (snapshot: Snapshot) => void): Promise<void>;
  /** An error of the page, for the app log (redacted there). */
  reportError(message: string): void;
  openLink(url: string): Promise<boolean>;
  version(): Promise<string>;
  minimize(): void;
  close(): void;
}
