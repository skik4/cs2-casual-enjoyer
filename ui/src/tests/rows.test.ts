// The rows' one long button and their second line (03 §11; design/components.md, "Friend
// row" and "Map and server rows"): Join; Cancel while a join to the row runs, with no
// status word; Join off with the reason as the line's last word. No "Wait for a slot", no
// free-slot words, no frame colours.

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { FriendRow, MapRow, ServerRow } from "../contract";
import { en, keysOf, ru, setLanguage } from "../i18n";
import { FakeShell, ID, friend, snapshot } from "./fixtures";

function mount(): { shell: FakeShell; app: App } {
  const parsed = new DOMParser().parseFromString(page, "text/html");
  for (const script of parsed.querySelectorAll("script")) script.remove();
  document.body.innerHTML = parsed.body.innerHTML;
  setLanguage("en");
  const shell = new FakeShell();
  const app = new App(shell);
  void shell.onSnapshot((next) => {
    app.render(next);
  });
  return { shell, app };
}

/**
 * A row's line as the user reads it: a middle dot between its parts, or, for a friend's
 * word that follows with no dot, a space.
 */
function lineText(row: Element): string {
  let text = "";
  for (const part of row.querySelector(".game-line")?.children ?? []) {
    if (text && !text.endsWith("·") && !part.classList.contains("row-dot"))
      text += " ";
    text += part.textContent;
  }
  return text;
}

/** A row as the user reads it: its name's look, its line, its button. */
function read(row: Element | null) {
  if (!row) throw new Error("no row");
  const button = row.querySelector<HTMLButtonElement>(
    "button[data-running]:not([data-action=joinOnMaps])"
  );
  const reason = row.querySelector(".row-reason");
  return {
    off: row.classList.contains("off"),
    line: lineText(row),
    reason: reason?.textContent ?? null,
    here: reason?.classList.contains("here") ?? null,
    button: button?.textContent ?? null,
    look: button?.className ?? null,
    disabled: button?.disabled ?? null,
    running: button?.dataset.running ?? null,
  };
}

const JOIN = {
  button: "Join",
  look: "action-btn join-btn",
  disabled: false,
  running: "0",
};
const CANCEL = {
  button: "Cancel",
  look: "action-btn cancel-btn join-btn",
  disabled: false,
  running: "1",
};
const OFF = { ...JOIN, disabled: true };

describe("a friend's row", () => {
  let shell: FakeShell;

  beforeEach(() => {
    ({ shell } = mount());
  });

  function draw(row: FriendRow) {
    shell.push(snapshot({ friends: [row] }));
    return read(document.querySelector("#friends .friend"));
  }

  // spec: 02 §13, 02 §14, 02 RW-7, 02 RW-6, 03 §11
  it("has one button: Join, Cancel while its join runs, Join off with the reason", () => {
    expect(draw(friend())).toEqual({
      ...JOIN,
      off: false,
      line: "Dust II·3 : 1",
      reason: null,
      here: null,
    });
    for (const status of ["waiting", "connecting", "missing"] as const) {
      expect(draw(friend({ join: status })), status).toEqual({
        ...CANCEL,
        off: false,
        line: "Dust II·3 : 1",
        reason: null,
        here: null,
      });
    }
    expect(draw(friend({ join: "joined" })), "joined").toEqual({
      ...OFF,
      off: true,
      line: "Dust II·3 : 1 same server",
      reason: "same server",
      here: true,
    });
    expect(draw(friend({ here: true })), "the user's server").toEqual({
      ...OFF,
      off: true,
      line: "Dust II·3 : 1 same server",
      reason: "same server",
      here: true,
    });
    // Out of casual, the join waiting for a return: Cancel and Steam's own words (02 FL-3).
    expect(
      draw(
        friend({
          casual: false,
          map: null,
          score: null,
          status: "Main menu",
          join: "missing",
        })
      )
    ).toEqual({
      ...CANCEL,
      off: false,
      line: "Main menu",
      reason: null,
      here: null,
    });
  });

  // spec: 02 §14, 02 RW-7
  it("speaks Russian", () => {
    shell.push(snapshot({ language: "ru", friends: [friend({ here: true })] }));
    expect(read(document.querySelector("#friends .friend"))).toMatchObject({
      button: "Подключиться",
      reason: "тот же сервер",
      disabled: true,
    });
    shell.push(
      snapshot({ language: "ru", friends: [friend({ join: "waiting" })] })
    );
    expect(read(document.querySelector("#friends .friend"))).toMatchObject({
      button: "Отменить",
      reason: null,
    });
  });

  // spec: 02 RW-8, 02 JC-2
  it("is updated in place: the same row and button as its join starts, runs and lands", () => {
    shell.push(snapshot({ friends: [friend()] }));
    const row = document.querySelector("#friends .friend");
    const button = row?.querySelector<HTMLButtonElement>(
      "button[data-action=join]"
    );
    for (const join of ["waiting", "joined", null] as const) {
      shell.push(snapshot({ friends: [friend({ join })] }));
      expect(document.querySelector("#friends .friend")).toBe(row);
      expect(row?.querySelector("button[data-action=join]")).toBe(button);
    }
    button?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "join",
      target: { kind: "friend", id: ID },
    });
  });

  // spec: 02 JC-4
  it("has the map square: on, lit while its join runs, off with the reason", () => {
    const lobby = (maps: string[], running = false) => ({
      ...snapshot().lobby,
      maps,
      running,
    });
    const square = (row: FriendRow, maps = ["Dust II"], running = false) => {
      shell.push(snapshot({ friends: [row], lobby: lobby(maps, running) }));
      const element = document.querySelector<HTMLButtonElement>(
        "#friends .friend [data-action=joinOnMaps]"
      );
      if (!element) throw new Error("no map square");
      return {
        lit: element.classList.contains("on"),
        disabled: element.disabled,
        title: element.title,
      };
    };
    // On in every row, out of casual too: that is what it is for.
    const off = friend({ casual: false, map: null, score: null });
    expect(square(off)).toEqual({
      lit: false,
      disabled: false,
      title: "Join once on a lobby map: Dust II",
    });
    expect(square(friend({ community: true })).disabled).toBe(false);
    // A click starts the join on the lobby maps.
    document
      .querySelector<HTMLButtonElement>("[data-action=joinOnMaps]")
      ?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "join",
      target: { kind: "friendOnMaps", id: ID },
    });
    // Its join runs: lit, Join shows Cancel, the word, and a click on it cancels.
    const waiting = friend({ join: "waitingMap", joinOnMaps: true });
    expect(square(waiting)).toEqual({
      lit: true,
      disabled: false,
      title: "Waiting for a lobby map. Click to cancel",
    });
    expect(read(document.querySelector("#friends .friend"))).toMatchObject({
      ...CANCEL,
      reason: "waiting for a map",
      here: false,
    });
    document
      .querySelector<HTMLButtonElement>("[data-action=joinOnMaps]")
      ?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "cancel", id: ID });
    // Off: the row's plain join runs, no lobby map, the search runs, the user's server.
    expect(square(friend({ join: "waiting" }))).toEqual({
      lit: false,
      disabled: true,
      title: "A join to this friend runs",
    });
    expect(square(friend(), [])).toEqual({
      lit: false,
      disabled: true,
      title: "No lobby map is checked",
    });
    expect(square(friend(), ["Dust II"], true).disabled).toBe(true);
    expect(square(friend({ here: true }))).toMatchObject({
      disabled: true,
      title: "same server",
    });
  });

  // spec: 02 RW-6, 03 §11
  it("never shows a free-slot word, a status word or Wait for a slot", () => {
    for (const key of [
      "join.freeSlot",
      "join.noSlot",
      "join.waitButton",
      "join.connecting",
      "join.waitingForSlot",
      "join.missing",
      "join.joined",
      "join.onPinnedMap",
      "join.youAreHere",
      "join.together",
      "join.onThisMap",
      "joinBar.title",
      "mapFinder.freeServers",
    ]) {
      expect(keysOf(en), key).not.toContain(key);
      expect(keysOf(ru), key).not.toContain(key);
    }
    shell.push(
      snapshot({
        friends: [
          friend({ name: "A", steamId: "1" }),
          friend({ name: "B", steamId: "2", join: "waiting" }),
          friend({ name: "C", steamId: "3", join: "connecting" }),
          friend({ name: "D", steamId: "4", join: "joined" }),
        ],
      })
    );
    const text = document.getElementById("friends")?.textContent ?? "";
    for (const word of [
      "free slot",
      "Wait for a slot",
      "connecting",
      "waiting",
    ])
      expect(text).not.toContain(word);
  });

  // spec: 02 RW-10
  it("shows a friend on a community server with Join off and the reason", () => {
    expect(draw(friend({ community: true }))).toEqual({
      ...OFF,
      off: true,
      line: "Dust II·3 : 1 community server",
      reason: "community server",
      here: false,
    });
    // A running join keeps Cancel; landed, or beside the user, reads "same server".
    expect(draw(friend({ community: true, join: "waiting" }))).toMatchObject({
      ...CANCEL,
      reason: null,
    });
    for (const row of [
      friend({ community: true, join: "joined" }),
      friend({ community: true, here: true }),
    ])
      expect(draw(row)).toMatchObject({ ...OFF, reason: "same server" });
  });

  // spec: 02 RW-10
  it("names a community server in Russian", () => {
    shell.push(
      snapshot({ language: "ru", friends: [friend({ community: true })] })
    );
    expect(read(document.querySelector("#friends .friend"))).toMatchObject({
      button: "Подключиться",
      reason: "кастомный сервер",
      disabled: true,
    });
  });

  // spec: 02 FL-1, 02 FL-2, 09 LB-10
  it("lists friends in CS2 outside casual after those in casual, Join off with the reason, the square on", () => {
    const menu = friend({
      steamId: "76561198000000009",
      name: "Alice",
      casual: false,
      map: null,
      score: null,
      status: "Main Menu",
    });
    shell.push(snapshot({ friends: [menu, friend({ name: "Zed" })] }));
    const rows = [...document.querySelectorAll("#friends .friend")];
    // Casual first, though "Alice" comes before "Zed" by name.
    expect(
      rows.map((row) => row.querySelector(".personaname")?.textContent)
    ).toEqual(["Zed", "Alice"]);
    expect(read(rows[1] ?? null)).toEqual({
      ...OFF,
      off: true,
      line: "Main Menu not in casual",
      reason: "not in casual",
      here: false,
    });
    const square = rows[1]?.querySelector<HTMLButtonElement>(
      "button[data-action=lobby]"
    );
    expect(square?.disabled).toBe(false);
    square?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "lobbyMember",
      id: "76561198000000009",
    });
    // The tab counts the friends in casual only.
    expect(document.getElementById("tab-count-friends")?.textContent).toBe("1");
  });
});

function server(id: string, over: Partial<ServerRow> = {}): ServerRow {
  return {
    server: id,
    score: [3, 1],
    rounds: 4,
    over: false,
    here: false,
    primePlayers: 0,
    check: null,
    friends: [],
    lobbyServer: false,
    excluded: false,
    notPrime: false,
    join: null,
    ...over,
  };
}

function map(code: string, label: string, over: Partial<MapRow> = {}): MapRow {
  return {
    map: code,
    label,
    servers: 4,
    primeServers: 0,
    here: false,
    join: null,
    rows: [],
    ...over,
  };
}

describe("the map and server rows", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    ({ shell, app } = mount());
  });

  const MAP_JOIN = { ...JOIN, look: "action-btn" };
  const MAP_OFF = { ...MAP_JOIN, disabled: true };
  const MAP_CANCEL = { ...CANCEL, look: "action-btn cancel-btn" };

  /** The Maps tab with maps, Dust II open. */
  function show(maps: MapRow[]): void {
    shell.push(snapshot({ maps: { ...snapshot().maps, maps } }));
    app.showView("maps");
    document
      .querySelector<HTMLElement>(
        ".map-row[data-toggle-map=de_dust2] .friend-info"
      )
      ?.click();
  }

  function mapRow(code: string) {
    return read(document.querySelector(`.map-row[data-toggle-map=${code}]`));
  }

  function serverRow(index: number) {
    return read(document.querySelectorAll(".server-row")[index] ?? null);
  }

  // spec: 04 §10.4, 04 §10.5, 04 §10.6
  it("have Join, Cancel while running, and Join off on the user's map and server and a finished match", () => {
    show([
      map("de_dust2", "Dust II", {
        here: true,
        rows: [
          server("1"),
          server("2", { join: "connecting" }),
          server("3", { here: true, score: [1, 4] }),
          server("4", { over: true, score: [8, 4] }),
          server("5", { primePlayers: 1, here: true }),
        ],
      }),
      map("de_mirage", "Mirage", { join: "waiting" }),
      map("de_nuke", "Nuke", { join: "joined" }),
      map("de_inferno", "Inferno"),
    ]);
    expect(mapRow("de_dust2")).toEqual({
      ...MAP_OFF,
      off: true,
      line: "4 servers·current map",
      reason: "current map",
      here: true,
    });
    expect(mapRow("de_mirage")).toMatchObject({
      ...MAP_CANCEL,
      off: false,
      reason: null,
    });
    expect(mapRow("de_nuke"), "joined: the user is on the map").toMatchObject({
      ...MAP_OFF,
      off: true,
      reason: "current map",
    });
    expect(mapRow("de_inferno")).toEqual({
      ...MAP_JOIN,
      off: false,
      line: "4 servers",
      reason: null,
      here: null,
    });
    expect(serverRow(0)).toEqual({
      ...MAP_JOIN,
      off: false,
      line: "",
      reason: null,
      here: null,
    });
    expect(serverRow(1)).toMatchObject({ ...MAP_CANCEL, reason: null });
    expect(serverRow(2)).toEqual({
      ...MAP_OFF,
      off: true,
      line: "current server",
      reason: "current server",
      here: true,
    });
    expect(serverRow(3)).toEqual({
      ...MAP_OFF,
      off: true,
      line: "match over",
      reason: "match over",
      here: false,
    });
    expect(serverRow(4), "after the Prime tag, a middle dot").toMatchObject({
      off: true,
      line: "Prime·current server",
    });
  });

  // spec: 04 §10.6
  it("say it in Russian", () => {
    shell.push(
      snapshot({
        language: "ru",
        maps: {
          ...snapshot().maps,
          maps: [
            map("de_dust2", "Dust II", {
              here: true,
              rows: [
                server("3", { here: true }),
                server("4", { over: true, score: [8, 4] }),
              ],
            }),
          ],
        },
      })
    );
    app.showView("maps");
    document.querySelector<HTMLElement>(".map-row .friend-info")?.click();
    expect(mapRow("de_dust2").reason).toBe("текущая карта");
    expect(serverRow(0).reason).toBe("текущий сервер");
    expect(serverRow(1).reason).toBe("матч завершён");
  });

  // spec: 04 §11.1, 04 §10.6
  it("join and cancel through their one button", () => {
    show([
      map("de_dust2", "Dust II", {
        rows: [server("9", { join: "waiting" })],
      }),
    ]);
    document
      .querySelector<HTMLButtonElement>(".map-row button[data-kind=map]")
      ?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "join",
      target: { kind: "map", map: "de_dust2" },
    });
    document
      .querySelector<HTMLButtonElement>(".server-row button[data-kind=server]")
      ?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "cancel", id: "srv-9" });
  });
});
