// The Servers tab, 0.9's Maps tab (04 §10; design/components.md, "Map and server rows" and
// "Sources and key"): the status line, the map rows with their servers, the
// player sources and the key. "Prime only" is the tab's tool beside the tabs. The list is
// rewritten only when what it shows changed, so rows stay steady under the mouse (04
// §10.7). Each row has one long button, as a friend's row has (04 §10.6, rows.ts).

import type {
  MapRow,
  MapsView,
  ReadView,
  ServerRow,
  Shell,
  Snapshot,
} from "../contract";
import { byId, h, show } from "../dom";
import { formatCount, t, tPlural } from "../i18n";
import {
  buttonLook,
  currentMap,
  currentServer,
  excluded,
  matchOver,
  rowLook,
  secondLine,
  type RowLook,
} from "./rows";

/** The window for the confirming second click of a clear (04 §10.3, `CLEAR_CONFIRM_MS`). */
export const CLEAR_CONFIRM_MS = 3000;

/** A Steam Web API key: 32 letters and digits (04 §9.3). */
const KEY_FORMAT = /^[A-Za-z0-9]{32}$/;

/** "updated at HH:MM:SS · players searched: N", "searching…", or nothing (04 §10.2). */
export function statusText(view: MapsView): string {
  if (view.lastRoundAt === null)
    return view.refreshing ? t("mapFinder.searching") : "";
  const time = new Date(view.lastRoundAt).toLocaleTimeString("en-GB", {
    hour12: false,
  });
  const count = formatCount(view.polled);
  return `${t("mapFinder.updatedAt", { time })} · ${t("mapFinder.searchingAmong", { count })}`;
}

/** The empty list's message, the first that applies (04 §10.2). */
export function emptyText(view: MapsView): string {
  if (!view.hasCredential) return t("mapFinder.needAuth");
  if (view.hiddenByPrimeOnly) return t("mapFinder.noPrimeServers");
  if (view.refreshing || view.lastRoundAt === null)
    return t("mapFinder.searchingEmpty");
  return t("mapFinder.nothingFound");
}

/** "X : Y", as Steam writes a score without its brackets. */
export function scoreText(score: [number, number]): string {
  return `${String(score[0])} : ${String(score[1])}`;
}

/** A server row's title (04 §10.5). */
export function serverTitle(server: ServerRow): string {
  if (!server.score) return t("mapFinder.noScore");
  const score = scoreText(server.score);
  if (server.over) return t("mapFinder.finalScore", { score });
  if (server.rounds !== null)
    return t("mapFinder.round", { round: server.rounds + 1, score });
  return t("mapFinder.noScore");
}

/**
 * A map row's look (04 §10.4): Join off on the map the user plays, "текущая карта", and
 * while the lobby's search runs (09 LB-9).
 */
export function mapLook(map: MapRow, searching = false): RowLook {
  return rowLook(
    map.join,
    map.here ? currentMap() : null,
    currentMap(),
    searching
  );
}

/**
 * A server row's look (04 §10.5): Join off on a finished match, "матч завершён", and on
 * the user's own server, "текущий сервер". A finished match says so first, as 0.9.7's
 * label did: the server is about to load another map. An excluded server has Return in
 * place of Join, "исключён" (04 §7.7), a finished match and the lobby's search
 * notwithstanding, since Return joins nothing and may be the only one left once the server
 * is neither the current nor the last. The user's own server keeps "текущий сервер": the
 * state block's line has its Return. Off too while the lobby's search runs (09 LB-9).
 */
export function serverLook(server: ServerRow, searching = false): RowLook {
  const blocked = server.over
    ? matchOver()
    : server.here
      ? currentServer()
      : null;
  const look = rowLook(server.join, blocked, currentServer(), searching);
  const ownServer = server.here || server.join === "joined";
  if (server.excluded && look.button !== "cancel" && !ownServer)
    return { button: "return", reason: excluded() };
  return look;
}

/** The friends on a server, by name as the Friends tab orders them (02 FL-2). */
export function friendNames(server: ServerRow): string {
  return [...server.friends]
    .sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }))
    .join(", ");
}

/** "Read DD.MM": the day of a read, as the source row says it (04 §10.3). */
export function readDay(at: number): string {
  const day = new Date(at);
  const two = (n: number) => String(n).padStart(2, "0");
  return `${two(day.getDate())}.${two(day.getMonth() + 1)}`;
}

function joinButton(look: RowLook, data: Record<string, string>): HTMLElement {
  const drawn = buttonLook(look);
  const props: Record<string, string | boolean | undefined> = {
    type: "button",
    class: drawn.className,
    disabled: drawn.disabled,
    title: drawn.title || undefined,
    "data-running": look.button === "cancel" ? "1" : "0",
    "data-return": look.button === "return" ? "1" : "0",
  };
  for (const [name, value] of Object.entries(data))
    props[`data-${name}`] = value;
  return h("button", props, drawn.text);
}

/** A row's class: a row whose Join is off has its name in the secondary grey. */
function rowClass(base: string, look: RowLook): string {
  return look.button === "off" ? `${base} off` : base;
}

/** The groups of a row's line, a middle dot between two groups (design: "12 · Миша"). */
function dotted(groups: Node[][]): Node[] {
  const kept = groups.filter((group) => group.length > 0);
  return kept.flatMap((group, index) =>
    index === 0
      ? group
      : [h("span", { class: "row-dot", "aria-hidden": "true" }, "·"), ...group]
  );
}

/** The gold Prime tag of a server row (04 §8.3): "Prime?" on the friend check's doubt. */
function primeTag(server: ServerRow): HTMLElement | null {
  // A server that counts as not Prime says so in the tag's place (04 §8.6).
  if (server.notPrime)
    return h("span", { class: "game-where" }, t("rows.notPrime"));
  if (server.primePlayers <= 0) return null;
  const doubt = server.check?.verdict === "friend";
  const found = server.check
    ? (server.check.reason ?? server.check.verdict)
    : "";
  const title = [
    t("mapFinder.primeTagTitle", { count: server.primePlayers }),
    found && t(`mapFinder.primeCheck.${found}`),
  ]
    .filter(Boolean)
    .join(" ");
  return h(
    "span",
    { class: `prime-tag${doubt ? " doubt" : ""}`, title },
    t(doubt ? "mapFinder.primeTagDoubt" : "mapFinder.primeTag")
  );
}

/** A long grey button of the sources and the key (04 §10.3: links became buttons). */
function greyButton(
  data: Record<string, string>,
  text: string,
  title = "",
  disabled = false
): HTMLElement {
  const props: Record<string, string | boolean | undefined> = {
    type: "button",
    class: "action-btn cancel-btn",
    title: title || undefined,
    disabled,
  };
  for (const [name, value] of Object.entries(data))
    props[`data-${name}`] = value;
  return h("button", props, text);
}

export class MapsTab {
  /**
   * While the tutorial runs, the sources' Read lists and Clear do nothing: its step 12
   * outlines them (04 §10.3; owner, 2026-12-16).
   */
  tutorial = false;
  private view: MapsView | null = null;
  /** The lobby's search runs: every Join is off (09 LB-9). */
  private searching = false;
  private drawn = "";
  private readonly expanded = new Set<string>();
  private readonly armed = new Set<string>();
  private poolAsk = false;
  private keyOpen = false;
  private keyInvalid = false;
  private readonly list = byId("maps-list");
  private readonly sources = byId("map-sources");

  constructor(private readonly shell: Shell) {
    this.list.addEventListener("click", (event) => {
      this.click(event);
    });
    this.sources.addEventListener("click", (event) => {
      this.sourceClick(event);
    });
    byId("fof-key-toggle").addEventListener("click", () => {
      this.keyOpen = !this.keyOpen;
      this.draw(true);
    });
    const input = byId<HTMLInputElement>("fof-key-input");
    input.addEventListener("input", () => {
      if (!this.keyInvalid) return;
      this.keyInvalid = false;
      this.draw(true);
    });
    byId("fof-key-save").addEventListener("click", () => {
      const key = input.value.trim();
      if (!KEY_FORMAT.test(key)) {
        this.keyInvalid = true;
        this.draw(true);
        return;
      }
      this.shell.send({ type: "setListKey", key });
      input.value = "";
      this.keyInvalid = false;
      this.keyOpen = false;
      this.draw(true);
    });
    byId("fof-key-delete").addEventListener("click", () => {
      this.shell.send({ type: "setListKey", key: null });
      input.value = "";
      this.keyInvalid = false;
      this.keyOpen = false;
      this.draw(true);
    });
  }

  update(snapshot: Snapshot): void {
    this.view = snapshot.maps;
    this.searching = snapshot.lobby.running;
    this.draw(false);
  }

  /** Draws the tab; `force` rewrites the list even when nothing changed (a language switch). */
  draw(force: boolean): void {
    const view = this.view;
    if (!view) return;
    byId("map-finder-status").textContent = statusText(view);
    // The count on the rail's item and in the page's head (07 L5).
    const count = view.maps.length > 0 ? String(view.maps.length) : "";
    byId("tab-count-maps").textContent = count;
    byId("page-count-maps").textContent = count;
    const model = JSON.stringify([
      view.maps,
      [...this.expanded],
      view.primeOnly,
      this.searching,
    ]);
    if (force || model !== this.drawn) {
      this.drawn = model;
      this.list.replaceChildren(
        ...view.maps.map((map) => this.mapCard(map, view.primeOnly))
      );
    }
    const empty = byId("maps-empty");
    empty.textContent = emptyText(view);
    show(empty, view.maps.length === 0);
    this.drawSources(view);
    this.drawKey(view);
  }

  private mapCard(map: MapRow, primeOnly: boolean): HTMLElement {
    const open = this.expanded.has(map.map);
    const look = mapLook(map, this.searching);
    // 04 §8.3: with "Prime only" on every listed server has a Prime player, so no tag.
    const tag =
      !primeOnly && map.primeServers > 0
        ? h(
            "span",
            {
              class: "prime-tag",
              title: t("mapFinder.primeServersTitle", {
                count: map.primeServers,
                total: map.servers,
              }),
            },
            t("mapFinder.primeServersTag", { count: map.primeServers })
          )
        : null;
    return h(
      "div",
      { class: `map-card${open ? " expanded" : ""}`, "data-map": map.map },
      h(
        "div",
        {
          class: rowClass("friend map-row", look),
          "data-toggle-map": map.map,
          "aria-expanded": String(open),
        },
        h("span", { class: "row-sign map-chevron", "aria-hidden": "true" }),
        h(
          "div",
          { class: "friend-info" },
          h("span", { class: "personaname" }, map.label),
          h(
            "span",
            { class: "game-line" },
            ...secondLine(
              [
                h(
                  "span",
                  { class: "game-where" },
                  tPlural("mapFinder.servers", map.servers)
                ),
                ...(tag ? [tag] : []),
              ],
              look.reason
            )
          )
        ),
        joinButton(look, {
          kind: "map",
          id: `map-${map.map}`,
          map: map.map,
        })
      ),
      open
        ? h(
            "div",
            { class: "map-servers" },
            ...map.rows.map((server) => this.serverRow(map, server))
          )
        : null
    );
  }

  /**
   * A server row (04 §10.5): its title, then its line: "новый матч" after "Счёта
   * пока нет", the Prime tag, the friends on it, and why Join is off, a middle dot between.
   */
  private serverRow(map: MapRow, server: ServerRow): HTMLElement {
    const look = serverLook(server, this.searching);
    const tag = primeTag(server);
    const names = friendNames(server);
    const fresh = !server.score && !server.over;
    const where = dotted([
      [
        ...(fresh
          ? [h("span", { class: "game-where" }, t("mapFinder.noScoreSub"))]
          : []),
        ...(tag ? [tag] : []),
      ],
      names ? [h("span", { class: "game-where game-friends" }, names)] : [],
      server.lobbyServer && !look.reason
        ? [h("span", { class: "row-reason here" }, t("rows.lobbyServer"))]
        : [],
    ]);
    return h(
      "div",
      { class: rowClass("friend server-row", look) },
      h(
        "div",
        { class: "friend-info" },
        h("span", { class: "personaname" }, serverTitle(server)),
        h("span", { class: "game-line" }, ...secondLine(where, look.reason))
      ),
      joinButton(look, {
        kind: "server",
        id: `srv-${server.server}`,
        server: server.server,
        map: map.map,
        label:
          `${map.label} ${server.score ? scoreText(server.score) : ""}`.trim(),
      })
    );
  }

  private click(event: Event): void {
    const target = event.target as HTMLElement;
    const button = target.closest<HTMLButtonElement>("button[data-kind]");
    if (button) {
      if (button.disabled) return;
      const data = button.dataset;
      if (data.running === "1" && data.id) {
        this.shell.send({ type: "cancel", id: data.id });
      } else if (data.return === "1" && data.server) {
        this.shell.send({
          type: "excludeServer",
          server: data.server,
          on: false,
        });
      } else if (data.kind === "map" && data.map) {
        this.shell.send({
          type: "join",
          target: { kind: "map", map: data.map },
        });
      } else if (data.kind === "server" && data.server && data.map) {
        this.shell.send({
          type: "join",
          target: {
            kind: "server",
            server: data.server,
            map: data.map,
            label: data.label ?? "",
          },
        });
      }
      return;
    }
    // 04 §10.4: a click on the row, not its buttons, opens or closes its servers.
    const toggle =
      target.closest<HTMLElement>("[data-toggle-map]")?.dataset.toggleMap;
    if (toggle) {
      if (this.expanded.has(toggle)) this.expanded.delete(toggle);
      else this.expanded.add(toggle);
      this.draw(false);
    }
  }

  private sourceClick(event: Event): void {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>(
      "button[data-action]"
    );
    if (!button || button.disabled || this.tutorial) return;
    const source = button.dataset.source;
    const action = button.dataset.action;
    if (source === "pool") {
      // 04 §10.3: the first click asks in a row of its own; a choice clears at once.
      if (action === "clear") this.poolAsk = true;
      if (action === "clear-all")
        this.shell.send({ type: "clearPool", keepPrime: false });
      if (action === "clear-no-prime")
        this.shell.send({ type: "clearPool", keepPrime: true });
      if (action !== "clear") this.poolAsk = false;
    } else if (action === "read") {
      this.shell.send({
        type: "readLists",
        source: source === "fof" ? "friendsOfFriends" : "poolFriends",
      });
    } else if (action === "clear" && source) {
      if (this.armed.has(source)) {
        this.armed.delete(source);
        this.shell.send({
          type: source === "fof" ? "clearFof" : "clearPoolFriends",
        });
      } else {
        this.armed.add(source);
        setTimeout(() => {
          this.armed.delete(source);
          if (this.view) this.drawSources(this.view);
        }, CLEAR_CONFIRM_MS);
      }
    }
    if (this.view) this.drawSources(this.view);
  }

  /** Read lists: off while reading, without a key, or with no list to read (04 §10.3). */
  private readButton(
    source: "poolFriends" | "fof",
    hasKey: boolean,
    reading: boolean,
    lists: number
  ): HTMLElement {
    let title = t(`mapFinder.read.${source}`, { count: lists });
    if (!hasKey) title = t("mapFinder.read.needsKey");
    else if (!lists) title = t(`mapFinder.read.${source}None`);
    return greyButton(
      { source, action: "read" },
      t("mapFinder.read.button"),
      reading ? "" : title,
      reading || !hasKey || !lists
    );
  }

  /** A friends list's clear: a second click within 3 s confirms it (04 §10.3). */
  private clearButton(source: string, count: number): HTMLElement {
    const armed = this.armed.has(source);
    const button = greyButton(
      { source, action: "clear" },
      t(armed ? "mapFinder.confirmClear" : "mapFinder.clear"),
      t(
        source === "fof"
          ? "mapFinder.clearFofTitle"
          : "mapFinder.clearPoolFriendsTitle"
      ),
      !count && !armed
    );
    if (armed) button.dataset.armed = "1";
    return button;
  }

  /** A source's second line: what it is, its read under way with the spinner, or its last read. */
  private sourceLine(
    what: string,
    read: ReadView,
    readAt: number | null = null
  ): (Node | string)[] {
    if (read.state === "reading") {
      return [
        h(
          "span",
          { class: "source-reading" },
          h("span", { class: "loading-spinner", "aria-hidden": "true" }),
          t("mapFinder.read.progress", { done: read.done, total: read.total })
        ),
      ];
    }
    if (read.state === "error") return [t("mapFinder.read.failed")];
    if (readAt !== null)
      return [t("mapFinder.read.at", { date: readDay(readAt) })];
    return [t(what)];
  }

  private sourceRow(
    source: string,
    count: number,
    line: (Node | string)[],
    actions: HTMLElement[]
  ): HTMLElement {
    return h(
      "div",
      { class: "friend source-row two-line", "data-source-row": source },
      h(
        "div",
        { class: "friend-info" },
        h("span", { class: "personaname" }, t(`mapFinder.source.${source}`)),
        h(
          "span",
          { class: "game-line" },
          h("span", { class: "game-where" }, ...line)
        )
      ),
      h("span", { class: "source-count" }, formatCount(count)),
      h("span", { class: "source-actions" }, ...actions)
    );
  }

  /** "Удалить из пула:" with Всех, Без Prime: N and Отмена, in a row of its own. */
  private poolAskRow(withoutPrime: number): HTMLElement {
    return h(
      "div",
      { class: "friend source-row pool-ask", "data-source-row": "poolAsk" },
      h("span", { class: "pool-ask-label" }, t("mapFinder.clearPoolAsk")),
      greyButton(
        { source: "pool", action: "clear-all" },
        t("mapFinder.clearPoolAll")
      ),
      greyButton(
        { source: "pool", action: "clear-no-prime" },
        t("mapFinder.clearPoolNoPrime", {
          count: formatCount(withoutPrime),
        }),
        t("mapFinder.clearPoolNoPrimeTitle"),
        !withoutPrime
      ),
      greyButton({ source: "pool", action: "cancel" }, t("mapFinder.cancel"))
    );
  }

  private drawSources(view: MapsView): void {
    const s = view.sources;
    const poolReading = s.poolFriendsRead.state === "reading";
    const fofReading = s.fofRead.state === "reading";
    this.keepSame(
      this.sources,
      this.sourceRow(
        "pool",
        s.pool,
        this.sourceLine("mapFinder.source.poolTitle", { state: "idle" }),
        [
          greyButton(
            { source: "pool", action: "clear" },
            t("mapFinder.clear"),
            t("mapFinder.clearPoolTitle"),
            !s.pool
          ),
        ]
      ),
      ...(this.poolAsk ? [this.poolAskRow(s.poolWithoutPrime)] : []),
      this.sourceRow(
        "poolFriends",
        s.poolFriends,
        this.sourceLine("mapFinder.source.poolFriendsTitle", s.poolFriendsRead),
        [
          this.readButton("poolFriends", s.hasKey, poolReading, s.poolDue),
          this.clearButton("poolFriends", s.poolFriends),
        ]
      ),
      this.sourceRow(
        "fof",
        s.fof,
        this.sourceLine("mapFinder.source.fofTitle", s.fofRead, s.fofReadAt),
        [
          this.readButton("fof", s.hasKey, fofReading, s.friends),
          this.clearButton("fof", s.fof),
        ]
      )
    );
  }

  /**
   * Puts `rows` into `list`, keeping each drawn row that reads the same: every snapshot
   * draws the sources again, and a row replaced under the mouse loses its hover and its
   * tooltip for a moment, so its buttons blinked. Clicks are read from the list, not from
   * the rows, so a kept row needs nothing new.
   */
  private keepSame(list: HTMLElement, ...rows: HTMLElement[]): void {
    const drawn = new Map(
      [...list.children].map((row) => [
        (row as HTMLElement).dataset.sourceRow,
        row as HTMLElement,
      ])
    );
    const next = rows.map((row) => {
      const was = drawn.get(row.dataset.sourceRow);
      return was?.outerHTML === row.outerHTML ? was : row;
    });
    const old = [...list.children];
    // The same rows in the same order: only the ones that changed are swapped.
    if (
      next.length === old.length &&
      next.every(
        (row, index) =>
          (old[index] as HTMLElement | undefined)?.dataset.sourceRow ===
          row.dataset.sourceRow
      )
    ) {
      next.forEach((row, index) => {
        const was = old[index];
        if (was && was !== row) was.replaceWith(row);
      });
      return;
    }
    list.replaceChildren(...next);
  }

  /**
   * The key (04 §9.3): a row that says whether a key is saved, with its sentence and
   * Change; the field with Save in Join's look and Delete under it, open with no key, on
   * Change, or after a read with the key failed. With the main key as credential, the
   * key's rows give way to one line under the sources: that key reads the lists (04 §10.3;
   * owner, 2026-12-15).
   */
  private drawKey(view: MapsView): void {
    show(byId("fof-key-section"), !view.mainIsKey);
    show(byId("fof-main-key"), view.mainIsKey);
    if (view.mainIsKey) return;
    const failed = view.sources.fofRead.state === "error";
    byId("fof-summary").textContent = t(
      view.keySaved ? "mapFinder.keySaved" : "mapFinder.keyNotSet"
    );
    byId("fof-key-hint").textContent = this.keyInvalid
      ? t("mapFinder.fofKeyInvalid")
      : failed
        ? t("mapFinder.fofKeyError")
        : view.keySaved
          ? t("mapFinder.fofKeySaved")
          : view.sources.fof > 0
            ? t("mapFinder.fofKeptWithoutKey", {
                count: formatCount(view.sources.fof),
              })
            : t("mapFinder.fofNeedsKey");
    const open = this.keyOpen || !view.keySaved || failed;
    const toggle = byId("fof-key-toggle");
    show(toggle, view.keySaved);
    toggle.setAttribute("aria-expanded", String(open));
    // A toggle says what its next click does: Hide while the field is open.
    toggle.textContent = t(open ? "mapFinder.hideKey" : "mapFinder.changeKey");
    show(byId("fof-key-details"), open);
    byId<HTMLButtonElement>("fof-key-delete").disabled = !view.keySaved;
    byId("fof-key-input").classList.toggle("invalid-input", this.keyInvalid);
  }
}
