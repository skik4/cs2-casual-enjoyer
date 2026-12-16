// Friend rows (02 §13) and the one long button every joinable row has, friend, map and
// server rows alike (03 §11, 04 §10.6; design/components.md, "Friend row"). A running join
// shows Cancel and no word: its status is in the state block. A row that cannot be joined
// shows Join off and says why as the last word of its line. Every other row shows
// Join, which waits for a slot by itself. While the lobby's search runs, Join is off on
// every row with its reason in the button's tooltip, and a row whose own join runs keeps
// its Cancel (09 LB-9). A friend's row has the in-lobby square before its button
// (09 LB-1), and ends its line with "lobby server" on the lobby server (09 LB-16). A row
// is one line, 40 high: the name, then where the friend plays, then the word.

import type { FriendRow, JoinStatus } from "../contract";
import { h } from "../dom";
import { t } from "../i18n";
import { joinNames } from "./lobby";

/** Why a row's Join is off: the last word of its line. */
export interface Reason {
  text: string;
  /** The user's own place, in Steam's online blue (07 V7): same server, current map. */
  here: boolean;
}

/**
 * A row's one button, and the reason when it is off. `blocked` is Join off for the lobby's
 * search, its reason in the tooltip (09 LB-9).
 */
export interface RowLook {
  button: "join" | "cancel" | "off" | "blocked" | "return";
  reason: Reason | null;
}

/** A row's button as it is drawn; `title` is its tooltip, empty for none. */
export interface ButtonLook {
  text: string;
  className: string;
  disabled: boolean;
  title: string;
}

/** A neutral silhouette until Steam names a picture (02 RW-1). */
export const PLACEHOLDER_AVATAR =
  "data:image/svg+xml,%3Csvg xmlns=%27http://www.w3.org/2000/svg%27 viewBox=%270 0 32 32%27 width=%2732%27 height=%2732%27%3E%3Ccircle cx=%2716%27 cy=%2716%27 r=%2716%27 fill=%27%23718096%27/%3E%3Cpath d=%27M16 8a4 4 0 110 8 4 4 0 010-8zm0 10c4.42 0 8 1.79 8 4v2H8v-2c0-2.21 3.58-4 8-4z%27 fill=%27%23ffffff%27/%3E%3C/svg%3E";

const RUNNING: (JoinStatus | null)[] = [
  "waiting",
  "connecting",
  "missing",
  "waitingMap",
];

/** Whether a row's join runs, so its button cancels it (03 §1). */
export function isRunning(status: JoinStatus | null): boolean {
  return RUNNING.includes(status);
}

/** "тот же сервер": the user on a friend's server (02 RW-7). */
export function sameServer(): Reason {
  return { text: t("rows.sameServer"), here: true };
}

/** "текущий сервер": the user's own server (04 §10.5). */
export function currentServer(): Reason {
  return { text: t("rows.currentServer"), here: true };
}

/** "текущая карта": the map the user plays (04 §10.4). */
export function currentMap(): Reason {
  return { text: t("rows.currentMap"), here: true };
}

/** "вне casual": a lobby member out of casual, listed so they can be taken out (09 LB-10). */
export function notInCasual(): Reason {
  return { text: t("rows.notInCasual"), here: false };
}

/** "кастомный сервер": a friend in casual on a server not Valve's (02 RW-10). */
export function communityServer(): Reason {
  return { text: t("rows.communityServer"), here: false };
}

/** "ждёт карту": a join on the lobby maps waits for the friend to play one (02 JC-4). */
export function waitingMap(): Reason {
  return { text: t("rows.waitingMap"), here: false };
}

/** "сервер лобби": the row's server is the lobby server (09 LB-16). */
export function lobbyServer(): Reason {
  return { text: t("rows.lobbyServer"), here: true };
}

/** "исключён": the user excluded the server from map joins for the run (04 §7.7). */
export function excluded(): Reason {
  return { text: t("rows.excluded"), here: false };
}

/** "матч завершён": the server is about to load another map (04 §10.5). */
export function matchOver(): Reason {
  return { text: t("join.matchOver"), here: false };
}

/**
 * A row's look (03 §11, 04 §10.6): Cancel while its join runs, with no word; Join off
 * while its join shows that it landed, as `landed` says, since the user is there now;
 * Join off with `blocked` when the row cannot be joined; Join off while the lobby's search
 * runs (09 LB-9); Join otherwise, whether a slot shows or not.
 */
export function rowLook(
  status: JoinStatus | null,
  blocked: Reason | null,
  landed: Reason,
  searching = false
): RowLook {
  if (isRunning(status)) return { button: "cancel", reason: null };
  if (status === "joined") return { button: "off", reason: landed };
  if (blocked) return { button: "off", reason: blocked };
  if (searching) return { button: "blocked", reason: null };
  return { button: "join", reason: null };
}

/**
 * The button of a look: Join in Steam's blue, Cancel in grey, Join off (07 V3); off for
 * the lobby's search with the reason in its tooltip (09 LB-9).
 */
export function buttonLook(look: RowLook): ButtonLook {
  if (look.button === "cancel" || look.button === "return") {
    const cancel = look.button === "cancel";
    return {
      text: t(cancel ? "common.cancel" : "common.return"),
      className: "action-btn cancel-btn",
      disabled: false,
      title: cancel ? "" : t("place.returnTitle"),
    };
  }
  return {
    text: t("common.join"),
    className: "action-btn",
    disabled: look.button !== "join",
    title: look.button === "blocked" ? t("rows.searchOn") : "",
  };
}

/**
 * A friend's look (02 §13, §14): Join off on the user's own server (02 RW-7), and for a
 * friend out of casual, a lobby member or a friend in CS2 elsewhere (02 FL-1, 09 LB-10),
 * and for a friend on a community server (02 RW-10);
 * off on every row while the search runs (09 LB-9).
 */
export function friendLook(row: FriendRow, searching = false): RowLook {
  const blocked = !row.casual
    ? notInCasual()
    : row.here
      ? sameServer()
      : row.community
        ? communityServer()
        : null;
  return rowLook(row.join, blocked, sameServer(), searching);
}

/** The word a friend's line ends with: why Join is off, else "lobby server". */
export function friendWord(row: FriendRow, look: RowLook): Reason | null {
  if (row.join === "waitingMap") return waitingMap();
  if (look.reason) return look.reason;
  const joinable = look.button === "join" || look.button === "blocked";
  return row.lobbyServer && joinable ? lobbyServer() : null;
}

/**
 * A row's line after its name: what the row shows, then the reason, if any, after a middle
 * dot; a friend's word follows with no dot (design/components.md, "Friend row"). The word
 * is the user's place in Steam's online blue, or a plain fact in the line's grey.
 */
export function secondLine(
  where: Node[],
  reason: Reason | null,
  dotted = true
): Node[] {
  if (!reason) return where;
  const word = h(
    "span",
    { class: `row-reason${reason.here ? " here" : ""}` },
    reason.text
  );
  if (where.length === 0) return [word];
  if (!dotted) return [...where, word];
  return [
    ...where,
    h("span", { class: "row-dot", "aria-hidden": "true" }, "·"),
    word,
  ];
}

function whereNodes(row: FriendRow): Node[] {
  if (row.casual && row.map) {
    return [
      h(
        "span",
        { class: "game-where" },
        h("span", { class: "game-map" }, row.map),
        // "Mirage · 5 : 6": the map and the score a middle dot apart.
        ...(row.score
          ? [
              h("span", { class: "row-dot", "aria-hidden": "true" }, "·"),
              h("span", { class: "game-score" }, row.score),
            ]
          : [])
      ),
    ];
  }
  return [
    h(
      "span",
      { class: "game-where" },
      h("span", { class: "game-text" }, row.status ?? t("join.notInCS2"))
    ),
  ];
}

/** Puts a look's button on `button`, touching only what changed (02 RW-8). */
export function applyButton(
  button: HTMLButtonElement,
  look: RowLook,
  extraClass = ""
): void {
  const drawn = buttonLook(look);
  // The tutorial's outline stays through a redraw (07 T4).
  const outline = button.classList.contains("tutorial-highlight")
    ? "tutorial-highlight"
    : "";
  const className = [drawn.className, extraClass, outline]
    .filter(Boolean)
    .join(" ");
  if (button.className !== className) button.className = className;
  if (button.textContent !== drawn.text) button.textContent = drawn.text;
  if (button.disabled !== drawn.disabled) button.disabled = drawn.disabled;
  if (button.title !== drawn.title) button.title = drawn.title;
  button.dataset.running = look.button === "cancel" ? "1" : "0";
}

/** One friend row (02 §13): avatar, name, where they play, the one button. */
export function friendElement(
  row: FriendRow,
  searching = false,
  lobbyMaps: string[] = []
): HTMLElement {
  const element = h(
    "div",
    { class: "friend", "data-id": row.steamId },
    h("img", { class: "friend-avatar", alt: "" }),
    h(
      "div",
      { class: "friend-info" },
      h("span", { class: "personaname" }),
      h("span", { class: "game-line friend-line" })
    ),
    h(
      "div",
      { class: "join-section" },
      h(
        "button",
        { class: "icon-btn lobby-btn", type: "button", "data-action": "lobby" },
        h("span", { class: "lobby-icon", "aria-hidden": "true" })
      ),
      h(
        "button",
        {
          class: "icon-btn maps-btn",
          type: "button",
          "data-action": "joinOnMaps",
        },
        h("span", { class: "maps-icon", "aria-hidden": "true" })
      ),
      h("button", { class: "action-btn join-btn", "data-action": "join" })
    )
  );
  updateFriendElement(element, row, searching, lobbyMaps);
  return element;
}

/** Updates a row in place, touching only what changed (02 RW-8). */
export function updateFriendElement(
  element: HTMLElement,
  row: FriendRow,
  searching = false,
  lobbyMaps: string[] = []
): void {
  const look = friendLook(row, searching);
  element.classList.toggle("off", look.button === "off");
  const avatar = element.querySelector<HTMLImageElement>(".friend-avatar");
  const src = row.avatar ?? PLACEHOLDER_AVATAR;
  if (avatar && avatar.getAttribute("src") !== src)
    avatar.setAttribute("src", src);
  const name = element.querySelector(".personaname");
  if (name && name.textContent !== row.name) name.textContent = row.name;
  const line = element.querySelector(".game-line");
  const word = friendWord(row, look);
  const nodes = secondLine(whereNodes(row), word, false);
  // The line is redrawn only when what it says changed, the word's colour included.
  const text = JSON.stringify([
    nodes.map((node) => node.textContent),
    word?.here ?? null,
  ]);
  if (line && line.getAttribute("data-text") !== text) {
    line.replaceChildren(...nodes);
    line.setAttribute("data-text", text);
  }
  const button = element.querySelector<HTMLButtonElement>("[data-action=join]");
  if (button) applyButton(button, look, "join-btn");
  const square = element.querySelector<HTMLButtonElement>(
    "[data-action=lobby]"
  );
  if (square) {
    square.classList.toggle("on", row.inLobby);
    square.setAttribute("aria-pressed", String(row.inLobby));
    const title = t(row.inLobby ? "lobby.removeTitle" : "lobby.addTitle");
    if (square.title !== title) square.title = title;
  }
  const maps = element.querySelector<HTMLButtonElement>(
    "[data-action=joinOnMaps]"
  );
  if (maps) applyMapsSquare(maps, mapsSquare(row, searching, lobbyMaps));
}

/** The map square's look (02 JC-4): lit while its join runs, else on or off. */
export interface MapsSquare {
  lit: boolean;
  disabled: boolean;
  title: string;
}

/**
 * The map square of a friend's row (02 JC-4): lit, and a click cancels, while its join
 * runs; off while the row's plain join runs, the lobby's search runs, no lobby map is
 * checked, or the friend is on the user's server.
 */
export function mapsSquare(
  row: FriendRow,
  searching: boolean,
  lobbyMaps: string[]
): MapsSquare {
  const running = isRunning(row.join);
  if (running && row.joinOnMaps)
    return { lit: true, disabled: false, title: t("lobby.onMapsRunning") };
  if (running || row.join === "joined")
    return { lit: false, disabled: true, title: t("lobby.onMapsBusy") };
  if (searching)
    return { lit: false, disabled: true, title: t("rows.searchOn") };
  if (lobbyMaps.length === 0)
    return { lit: false, disabled: true, title: t("lobby.onMapsNone") };
  if (row.here)
    return { lit: false, disabled: true, title: t("rows.sameServer") };
  return {
    lit: false,
    disabled: false,
    title: t("lobby.onMapsTitle", { maps: joinNames(lobbyMaps) }),
  };
}

function applyMapsSquare(button: HTMLButtonElement, look: MapsSquare): void {
  button.classList.toggle("on", look.lit);
  button.setAttribute("aria-pressed", String(look.lit));
  button.dataset.running = look.lit ? "1" : "0";
  if (button.disabled !== look.disabled) button.disabled = look.disabled;
  if (button.title !== look.title) button.title = look.title;
}

/**
 * Brings a list to `rows`, in order, keeping the rows that stay (02 RW-8); `searching`
 * turns every Join off for the lobby's search (09 LB-9).
 */
export function renderRows(
  container: HTMLElement,
  rows: FriendRow[],
  searching = false,
  lobbyMaps: string[] = []
): void {
  const existing = new Map<string, HTMLElement>();
  for (const child of [...container.children]) {
    const id = (child as HTMLElement).dataset.id;
    if (id) existing.set(id, child as HTMLElement);
  }
  const wanted = new Set(rows.map((row) => row.steamId));
  for (const [id, element] of existing) {
    if (!wanted.has(id)) {
      element.remove();
      existing.delete(id);
    }
  }
  let previous: Element | null = null;
  for (const row of rows) {
    let element = existing.get(row.steamId);
    if (element) updateFriendElement(element, row, searching, lobbyMaps);
    else element = friendElement(row, searching, lobbyMaps);
    const next: Element | null = previous
      ? previous.nextElementSibling
      : container.firstElementChild;
    if (element !== next) container.insertBefore(element, next);
    previous = element;
  }
}

/** Rows by name, ignoring case and accents (02 FL-2). */
export function byName(a: FriendRow, b: FriendRow): number {
  return a.name.localeCompare(b.name, undefined, { sensitivity: "base" });
}
