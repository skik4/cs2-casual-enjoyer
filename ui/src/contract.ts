// The contract with the core: the snapshot it sends after every change, and what the page
// may send back. It mirrors `core/src/app/snapshot.rs`, `core/src/app/maps_view.rs` and
// `app/src/ipc.rs`; the page never gets a token or a key (02 §2).

export type JoinStatus = "waiting" | "connecting" | "missing" | "joined";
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
  map: string | null;
  score: string | null;
  status: string | null;
  join: JoinStatus | null;
}

export interface JoinView {
  id: string;
  kind: "friend" | "map" | "server" | "pinned";
  /** The friend's id, the map's code or the server's id; none for the pinned maps. */
  target: string | null;
  name: string | null;
  status: JoinStatus;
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
  join: JoinStatus | null;
}

export interface MapRow {
  map: string;
  label: string;
  servers: number;
  primeServers: number;
  here: boolean;
  pinned: boolean;
  join: JoinStatus | null;
  rows: ServerRow[];
}

export interface PinnedRow {
  label: string;
  here: boolean;
  join: JoinStatus | null;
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
  pinned: PinnedRow | null;
  maps: MapRow[];
  sources: Sources;
  mainIsKey: boolean;
  keySaved: boolean;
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

export interface Snapshot {
  language: "en" | "ru" | null;
  tutorialDone: boolean;
  account: AccountView;
  friends: FriendRow[];
  friendsLoaded: boolean;
  joins: JoinView[];
  launch: LaunchView | null;
  launchOfferBusy: boolean;
  gsi: GsiIndicator;
  notification: Notification | null;
  maps: MapsView;
  update: UpdateView;
}

/** A tab of the window (07 L4): the Servers tab keeps the core's name for its view. */
export type ViewName = "friends" | "maps" | "account";

export type JoinTarget =
  | { kind: "friend"; id: string }
  | { kind: "map"; map: string }
  | { kind: "server"; server: string; map: string; label: string }
  | { kind: "pinned" };

export type PageInput =
  | { type: "tokenInput"; text: string }
  | { type: "steamIdInput"; text: string }
  | { type: "steamIdPaste"; text: string }
  | { type: "load" }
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
  | { type: "togglePin"; map: string }
  | { type: "unpinAll" }
  | { type: "setPrimeOnly"; on: boolean }
  | { type: "readLists"; source: "poolFriends" | "friendsOfFriends" }
  | { type: "clearPool"; keepPrime: boolean }
  | { type: "clearPoolFriends" }
  | { type: "clearFof" }
  | { type: "setListKey"; key: string | null }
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
