// Snapshots and a shell for the page's tests: the core played as data.

import type { FriendRow, PageInput, Shell, Snapshot } from "../contract";

export const ID = "76561198000000002";

export function friend(overrides: Partial<FriendRow> = {}): FriendRow {
  return {
    steamId: ID,
    name: "Gabe",
    avatar: null,
    placeholder: false,
    casual: true,
    here: false,
    community: false,
    map: "Dust II",
    score: "3 : 1",
    status: null,
    join: null,
    joinOnMaps: false,
    inLobby: false,
    lobbyServer: false,
    ...overrides,
  };
}

export function snapshot(overrides: Partial<Snapshot> = {}): Snapshot {
  return {
    language: "en",
    tutorialDone: true,
    account: {
      panel: "working",
      steamId: "76561198000000001",
      savedSteamId: "76561198000000001",
      steamIdFill: null,
      name: "Owner",
      avatar: null,
      kind: "token",
      expiresAt: Date.now() + 10 * 60 * 60 * 1000,
      state: "ok",
      savedKind: "token",
      savedExpiresAt: Date.now() + 10 * 60 * 60 * 1000,
      tokenLook: "empty",
      steamIdLook: "valid",
      loadEnabled: true,
      loading: false,
      resolving: false,
    },
    custom: { usable: true, friends: [], outcome: null },
    friends: [],
    friendsLoaded: true,
    joins: [],
    launch: null,
    launchOfferBusy: false,
    gsi: "waiting",
    notification: null,
    maps: {
      refreshing: false,
      lastRoundAt: null,
      polled: 0,
      primeOnly: false,
      hasCredential: true,
      hiddenByPrimeOnly: false,
      maps: [],
      sources: {
        pool: 0,
        poolWithoutPrime: 0,
        poolFriends: 0,
        poolFriendsRead: { state: "idle" },
        poolDue: 0,
        fof: 0,
        fofRead: { state: "idle" },
        fofReadAt: null,
        friends: 1,
        hasKey: false,
      },
      mainIsKey: false,
      keySaved: false,
      place: null,
    },
    lobby: {
      chips: [],
      maps: [],
      members: [],
      waitElsewhere: true,
      pauseInMenu: false,
      running: false,
      canStart: false,
      state: { kind: "setUp" },
    },
    update: {
      phase: "idle",
      version: null,
      transferred: null,
      total: null,
      answer: null,
    },
    ...overrides,
  };
}

/** A shell that records what the page sends. */
export class FakeShell implements Shell {
  sent: PageInput[] = [];
  opened: string[] = [];
  private listener: ((snapshot: Snapshot) => void) | null = null;

  send(input: PageInput): void {
    this.sent.push(input);
  }
  snapshot(): Promise<Snapshot | null> {
    return Promise.resolve(null);
  }
  onSnapshot(listener: (snapshot: Snapshot) => void): Promise<void> {
    this.listener = listener;
    return Promise.resolve();
  }
  errors: string[] = [];
  reportError(message: string): void {
    this.errors.push(message);
  }
  openLink(url: string): Promise<boolean> {
    this.opened.push(url);
    return Promise.resolve(true);
  }
  version(): Promise<string> {
    return Promise.resolve("1.0.0");
  }
  minimize(): void {
    this.sent.push({ type: "focused", focused: false });
  }
  close(): void {
    // A test never closes anything.
  }
  /** The core sends a snapshot. */
  push(next: Snapshot): void {
    this.listener?.(next);
  }
}
