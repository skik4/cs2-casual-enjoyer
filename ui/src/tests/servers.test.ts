// The Servers tab, 0.9's Maps tab (04 §10; design/components.md, "Tabs", "Check box", "Map
// and server rows", "Sources and key"): the status line on top, the map rows with their
// servers, the player sources and the key under their heads, and "Prime only" beside the
// tabs. Its look is checked from the stylesheets in style.test.ts.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { MapRow, MapsView, ServerRow, Snapshot } from "../contract";
import { setLanguage, type Language } from "../i18n";
import { CLEAR_CONFIRM_MS } from "../views/maps";
import { FakeShell, snapshot } from "./fixtures";

const KEY = "ABCDEF0123456789ABCDEF0123456789";
/** 21:05:03 on 2026-11-07, local time, as the status line writes it. */
const ROUND_AT = new Date(2026, 10, 7, 21, 5, 3).getTime();
/** 24.11.2026, local time. */
const READ_AT = new Date(2026, 10, 24, 18, 30).getTime();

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
    servers: 12,
    primeServers: 0,
    here: false,
    join: null,
    rows: [],
    ...over,
  };
}

/**
 * A snapshot whose Servers tab holds `over`, in `language`. The page takes a snapshot's
 * language at the first one only, so the language is switched here too, as its button does.
 */
function withMaps(
  over: Partial<MapsView>,
  language: Language = "en"
): Snapshot {
  setLanguage(language);
  const base = snapshot();
  return snapshot({ language, maps: { ...base.maps, ...over } });
}

function sources(over: Partial<MapsView["sources"]>): Partial<MapsView> {
  return { sources: { ...snapshot().maps.sources, ...over } };
}

function el(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
}

/** Text as read, with the no-break spaces of Russian thousands as plain spaces. */
function text(selector: string): string {
  return el(selector).textContent.replace(/\s+/g, " ").trim();
}

function hidden(selector: string): boolean {
  return el(selector).classList.contains("hidden");
}

/** A row as the user reads it: its name, its second line, its button. */
function row(element: Element | null) {
  if (!element) throw new Error("no row");
  const button = element.querySelector<HTMLButtonElement>(
    "button[data-running]"
  );
  return {
    name: element.querySelector(".personaname")?.textContent ?? "",
    line: (element.querySelector(".game-line")?.textContent ?? "").replace(
      /\s+/g,
      " "
    ),
    off: element.classList.contains("off"),
    button: button?.textContent ?? null,
    disabled: button?.disabled ?? null,
  };
}

/** Each source row: its name, second line, count and buttons, as read. */
function sourceRows() {
  return [...document.querySelectorAll("#map-sources .source-row")].map(
    (each) => ({
      name: each.querySelector(".personaname")?.textContent ?? "",
      line: (each.querySelector(".game-line")?.textContent ?? "").replace(
        /\s+/g,
        " "
      ),
      count: (each.querySelector(".source-count")?.textContent ?? "").replace(
        /\s+/g,
        " "
      ),
      buttons: [...each.querySelectorAll("button")].map((button) => [
        button.textContent,
        button.disabled,
      ]),
    })
  );
}

describe("the Servers tab", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    ({ shell, app } = mount());
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  function open(code: string): void {
    el(`.map-row[data-toggle-map=${code}] .friend-info`).click();
  }

  // spec: 07 L4, 07 L5, 07 L6, 04 §10.1, 04 §10.3
  it("is named Servers, counts its maps, with the status line in its head and the sources on Settings", () => {
    shell.push(
      withMaps({
        lastRoundAt: ROUND_AT,
        polled: 1214,
        maps: [map("de_dust2", "Dust II"), map("de_mirage", "Mirage")],
      })
    );
    app.showView("maps");
    const tab = el(".view-tab[data-view=maps]");
    expect(tab.getAttribute("aria-label")).toBe("Servers");
    expect(text("#tab-count-maps")).toBe("2");
    expect(text("#page-count-maps")).toBe("2");
    expect(text("#maps-name")).toBe("Servers");
    // The status line is the page's tool, in its head (07 L6).
    expect(el("#map-finder-status").closest(".page-head")).not.toBeNull();
    const view = el("#maps-view");
    expect([...view.querySelectorAll("[id]")].map((child) => child.id)).toEqual(
      [
        "maps-name",
        "page-count-maps",
        "map-finder-status",
        "maps-list",
        "maps-empty",
      ]
    );
    // The sources and the key's rows are on Settings, under "Player sources".
    const settings = el("#account-view");
    expect(el("#map-sources").closest("#account-view")).toBe(settings);
    expect(el("#fof-key-section").closest("#account-view")).toBe(settings);
    const heads = () =>
      [...settings.querySelectorAll(".section-head")].map((head) =>
        head.textContent.trim()
      );
    expect(heads()).toEqual([
      "Account",
      "Custom friends",
      "Search",
      "Player sources",
      "Steam Web API key",
    ]);
    el("#language-btn").click();
    expect(text("#maps-name")).toBe("Серверы");
    expect(heads()).toEqual([
      "Аккаунт",
      "Свои друзья",
      "Поиск",
      "Источники игроков",
      "Ключ Steam Web API",
    ]);
  });

  // spec: 04 §10.3
  it("gives the key's rows way to one line while the main key reads the lists", () => {
    shell.push(withMaps({}));
    expect(hidden("#fof-key-section")).toBe(false);
    expect(hidden("#fof-main-key")).toBe(true);
    shell.push(withMaps({ mainIsKey: true }));
    expect(hidden("#fof-key-section")).toBe(true);
    expect(hidden("#fof-main-key")).toBe(false);
    expect(text("#fof-main-key")).toBe(
      "The main API key reads the friends lists."
    );
  });

  // spec: 04 §10.2, 07 I8
  it("says when it last looked and how many players it searches, in both languages", () => {
    shell.push(withMaps({}));
    expect(text("#map-finder-status")).toBe("");
    shell.push(withMaps({ refreshing: true }));
    expect(text("#map-finder-status")).toBe("searching…");
    shell.push(withMaps({ lastRoundAt: ROUND_AT, polled: 1214 }));
    expect(text("#map-finder-status")).toBe(
      "updated 21:05:03 · players searched: 1,214"
    );
    shell.push(withMaps({ lastRoundAt: ROUND_AT, polled: 1214 }, "ru"));
    expect(text("#map-finder-status")).toBe(
      "обновлено в 21:05:03 · игроков в поиске: 1 214"
    );
    shell.push(withMaps({ refreshing: true }, "ru"));
    expect(text("#map-finder-status")).toBe("поиск…");
  });

  // spec: 04 §10.2
  it("keeps the empty texts, the first that applies, in both languages", () => {
    const cases: [Partial<MapsView>, string, string][] = [
      [
        { hasCredential: false, hiddenByPrimeOnly: true },
        "A Steam Web API token or key and SteamID64 are needed first.",
        "Сначала нужен токен или ключ Steam Web API и SteamID64.",
      ],
      [
        { hiddenByPrimeOnly: true, lastRoundAt: ROUND_AT },
        "No server with a visible Prime player right now. The others are hidden by “Prime only” in the settings. Still searching.",
        "Сейчас нет серверов, где виден игрок с Prime. Остальные скрыты галочкой «Только Prime» в настройках. Поиск продолжается.",
      ],
      [
        { refreshing: true, lastRoundAt: ROUND_AT },
        "Looking for players on official servers…",
        "Поиск игроков на официальных серверах…",
      ],
      [
        { lastRoundAt: ROUND_AT },
        "Nobody found on official casual servers right now. The search keeps going.",
        "На официальных серверах обычки сейчас никого не найдено. Поиск продолжается.",
      ],
    ];
    for (const [over, english, russian] of cases) {
      shell.push(withMaps(over));
      expect(hidden("#maps-empty")).toBe(false);
      expect(text("#maps-empty")).toBe(english);
      shell.push(withMaps(over, "ru"));
      expect(text("#maps-empty")).toBe(russian);
    }
    shell.push(withMaps({ maps: [map("de_dust2", "Dust II")] }));
    expect(hidden("#maps-empty")).toBe(true);
  });

  // spec: 04 §10.4, 04 §8.3
  it("draws a map row: the chevron, the name, its servers and Prime tag, and Join, off on the user's map", () => {
    shell.push(
      withMaps({
        maps: [
          map("de_dust2", "Dust II", { here: true, primeServers: 2 }),
          map("de_mirage", "Mirage", { servers: 9 }),
          map("de_inferno", "Inferno", { servers: 8, primeServers: 1 }),
        ],
      })
    );
    const card = el(".map-card[data-map=de_dust2]");
    const first = card.querySelector(".map-row")?.firstElementChild;
    expect(first?.classList.contains("map-chevron")).toBe(true);
    expect(first?.getAttribute("aria-hidden")).toBe("true");
    expect(card.classList.contains("expanded")).toBe(false);
    expect(card.querySelector(".map-row")?.getAttribute("aria-expanded")).toBe(
      "false"
    );
    expect(row(card.querySelector(".map-row"))).toEqual({
      name: "Dust II",
      line: "12 serversPrime 2·current map",
      off: true,
      button: "Join",
      disabled: true,
    });
    expect(row(el(".map-row[data-toggle-map=de_mirage]"))).toEqual({
      name: "Mirage",
      line: "9 servers",
      off: false,
      button: "Join",
      disabled: false,
    });
    expect(
      el(".map-row[data-toggle-map=de_inferno] .prime-tag").textContent
    ).toBe("Prime 1");
    // A click on the row opens it: the chevron points down.
    open("de_dust2");
    expect(
      el(".map-card[data-map=de_dust2]").classList.contains("expanded")
    ).toBe(true);
    expect(
      el(".map-row[data-toggle-map=de_dust2]").getAttribute("aria-expanded")
    ).toBe("true");
    // With Prime only on every listed server has a Prime player: no tag.
    shell.push(
      withMaps({
        primeOnly: true,
        maps: [map("de_inferno", "Inferno", { servers: 8, primeServers: 1 })],
      })
    );
    expect(document.querySelector(".map-row .prime-tag")).toBeNull();
    shell.push(
      withMaps(
        {
          maps: [
            map("de_dust2", "Dust II", { here: true, primeServers: 2 }),
            map("de_mirage", "Mirage", { servers: 9 }),
          ],
        },
        "ru"
      )
    );
    expect(row(el(".map-row[data-toggle-map=de_dust2]"))).toMatchObject({
      line: "12 серверовPrime 2·текущая карта",
      button: "Подключиться",
      disabled: true,
    });
    expect(row(el(".map-row[data-toggle-map=de_mirage]")).line).toBe(
      "9 серверов"
    );
  });

  // spec: 04 §7.7, 04 §8.6, 04 §10.5
  it("gives an excluded server Return and the word excluded, and says not Prime in the Prime tag's place", () => {
    const servers = [
      server("90071992547409921", { excluded: true, primePlayers: 1 }),
      server("90071992547409922", { notPrime: true, primePlayers: 1 }),
      server("90071992547409923", { excluded: true, over: true }),
      server("90071992547409924", { excluded: true, here: true }),
    ];
    shell.push(
      withMaps({ maps: [map("de_dust2", "Dust II", { rows: servers })] })
    );
    open("de_dust2");
    const rows = [...document.querySelectorAll(".map-servers .server-row")];
    expect(rows.map((each) => row(each))).toEqual([
      {
        name: "Round 5 · 3 : 1",
        line: "Prime·excluded",
        off: false,
        button: "Return",
        disabled: false,
      },
      {
        name: "Round 5 · 3 : 1",
        line: "not Prime",
        off: false,
        button: "Join",
        disabled: false,
      },
      {
        name: "Final score 3 : 1",
        line: "excluded",
        off: false,
        button: "Return",
        disabled: false,
      },
      {
        name: "Round 5 · 3 : 1",
        line: "current server",
        off: true,
        button: "Join",
        disabled: true,
      },
    ]);
    expect(rows[0]?.querySelector("button")?.getAttribute("title")).toBe(
      "Map joins and the lobby's search take this server again"
    );
    rows[0]?.querySelector<HTMLButtonElement>("button")?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "excludeServer",
      server: "90071992547409921",
      on: false,
    });
    shell.push(
      withMaps(
        { maps: [map("de_dust2", "Dust II", { rows: servers.slice(0, 2) })] },
        "ru"
      )
    );
    const ru = [...document.querySelectorAll(".map-servers .server-row")];
    expect(ru.map((each) => [row(each).line, row(each).button])).toEqual([
      ["Prime·исключён", "Вернуть"],
      ["не Prime", "Подключиться"],
    ]);
  });

  // spec: 04 §10.5, 04 §8.3, 04 §10.6
  it("draws the servers under their map: the round, no score yet as a new match, or the final score; the Prime tag, the friends, and why Join is off", () => {
    const servers = [
      server("1", {
        primePlayers: 2,
        friends: ["Misha", "kolya"],
        score: [3, 1],
        rounds: 4,
      }),
      server("2", { here: true, score: [1, 4], rounds: 5 }),
      server("3", {
        primePlayers: 1,
        check: { verdict: "friend", reason: null },
        score: [1, 1],
        rounds: 2,
      }),
      server("4", { score: null, rounds: null }),
      server("5", { over: true, score: [8, 4], rounds: 12 }),
    ];
    shell.push(
      withMaps({ maps: [map("de_dust2", "Dust II", { rows: servers })] })
    );
    open("de_dust2");
    const rows = [...document.querySelectorAll(".map-servers .server-row")];
    expect(rows.map((each) => row(each))).toEqual([
      {
        name: "Round 5 · 3 : 1",
        line: "Prime·kolya, Misha",
        off: false,
        button: "Join",
        disabled: false,
      },
      {
        name: "Round 6 · 1 : 4",
        line: "current server",
        off: true,
        button: "Join",
        disabled: true,
      },
      {
        name: "Round 3 · 1 : 1",
        line: "Prime?",
        off: false,
        button: "Join",
        disabled: false,
      },
      {
        name: "No score yet",
        line: "new match",
        off: false,
        button: "Join",
        disabled: false,
      },
      {
        name: "Final score 8 : 4",
        line: "match over",
        off: true,
        button: "Join",
        disabled: true,
      },
    ]);
    // The Prime tags: solid on a sign of Prime, dashed as "Prime?" on the friend check's
    // doubt, each with its tooltip.
    const tags = [...document.querySelectorAll(".server-row .prime-tag")];
    expect(tags.map((tag) => [tag.textContent, tag.className])).toEqual([
      ["Prime", "prime-tag"],
      ["Prime?", "prime-tag doubt"],
    ]);
    expect(tags[0]?.getAttribute("title")).toMatch(
      /^Players with a sign of Prime here: 2\./
    );
    // The friends' names are text, never markup (04 §10.7).
    shell.push(
      withMaps({
        maps: [
          map("de_dust2", "Dust II", {
            rows: [server("6", { friends: ["<img src=x>"] })],
          }),
        ],
      })
    );
    expect(document.querySelector(".server-row img")).toBeNull();
    expect(row(el(".server-row")).line).toBe("<img src=x>");
    shell.push(
      withMaps({ maps: [map("de_dust2", "Dust II", { rows: servers })] }, "ru")
    );
    expect(
      [...document.querySelectorAll(".map-servers .server-row")].map((each) => {
        const read = row(each);
        return [read.name, read.line, read.button];
      })
    ).toEqual([
      ["Раунд 5 · 3 : 1", "Prime·kolya, Misha", "Подключиться"],
      ["Раунд 6 · 1 : 4", "текущий сервер", "Подключиться"],
      ["Раунд 3 · 1 : 1", "Prime?", "Подключиться"],
      ["Счёта пока нет", "новый матч", "Подключиться"],
      ["Итог 8 : 4", "матч завершён", "Подключиться"],
    ]);
  });

  // spec: 04 §8.4, 02 AP-8
  it("has Prime only as a check box in the Account tab's settings, which a click asks the core to turn over", () => {
    shell.push(withMaps({}));
    const box = el("#setting-prime-only");
    expect(box.closest("#account-view")).not.toBeNull();
    expect(box.getAttribute("role")).toBe("checkbox");
    expect(box.getAttribute("aria-checked")).toBe("false");
    expect(box.querySelector(".check-box-mark")).not.toBeNull();
    expect(text("#setting-prime-only .setting-label")).toBe("Prime only");
    box.click();
    expect(shell.sent.at(-1)).toEqual({ type: "setPrimeOnly", on: true });
    // The core decides: the box follows its snapshot, not the click.
    expect(box.getAttribute("aria-checked")).toBe("false");
    shell.push(withMaps({ primeOnly: true }));
    expect(box.getAttribute("aria-checked")).toBe("true");
    box.click();
    expect(shell.sent.at(-1)).toEqual({ type: "setPrimeOnly", on: false });
  });

  // spec: 09 LB-9
  it("turns Join off on map and server rows while the lobby searches, and keeps a running join's Cancel", () => {
    const maps = [
      map("de_dust2", "Dust II", { rows: [server("90071992547409921")] }),
      map("de_mirage", "Mirage", { join: "waiting" }),
    ];
    const searching = withMaps({ maps });
    shell.push({ ...searching, lobby: { ...searching.lobby, running: true } });
    app.showView("maps");
    open("de_dust2");
    const dust = el(".map-row[data-toggle-map=de_dust2]");
    expect(row(dust)).toMatchObject({
      button: "Join",
      disabled: true,
      off: false,
    });
    expect(
      dust.querySelector<HTMLButtonElement>("button[data-running]")?.title
    ).toBe("Joins from the lists are off while the lobby searches");
    expect(row(el(".server-row"))).toMatchObject({
      button: "Join",
      disabled: true,
    });
    expect(row(el(".map-row[data-toggle-map=de_mirage]"))).toMatchObject({
      button: "Cancel",
      disabled: false,
    });

    shell.push(withMaps({ maps }));
    expect(row(el(".map-row[data-toggle-map=de_dust2]"))).toMatchObject({
      button: "Join",
      disabled: false,
    });
  });

  // spec: 04 §10.3, 07 §5
  it("lets the sources' Read lists and Clear do nothing while the tutorial runs", () => {
    shell.push(
      withMaps(
        sources({
          pool: 1214,
          poolWithoutPrime: 312,
          poolFriends: 3480,
          poolDue: 40,
          fof: 860,
          fofReadAt: READ_AT,
          friends: 30,
          hasKey: true,
        })
      )
    );
    app.tutorial.start();
    const before = shell.sent.length;
    const click = (selector: string) => {
      el(`#map-sources ${selector}`).click();
    };
    click("[data-source=fof][data-action=read]");
    click("[data-source=poolFriends][data-action=read]");
    click("[data-source=fof][data-action=clear]");
    click("[data-source=fof][data-action=clear]");
    click("[data-source=pool][data-action=clear]");
    expect(
      document.querySelector("#map-sources [data-action=clear-all]"),
      "no question to clear the pool"
    ).toBeNull();
    expect(
      shell.sent
        .slice(before)
        .filter((sent) => sent.type !== "setView" && sent.type !== "tutorial")
    ).toEqual([]);
    // Once it ends, they work again.
    document.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true })
    );
    click("[data-source=fof][data-action=read]");
    expect(shell.sent.at(-1)).toEqual({
      type: "readLists",
      source: "friendsOfFriends",
    });
  });

  // spec: 04 §10.3, 07 I8
  it("lists each source with what it is, its count, and its buttons, in both languages", () => {
    const over = sources({
      pool: 1214,
      poolWithoutPrime: 312,
      poolFriends: 3480,
      poolDue: 40,
      fof: 860,
      fofReadAt: READ_AT,
      friends: 30,
      hasKey: true,
    });
    shell.push(withMaps(over));
    expect(sourceRows()).toEqual([
      {
        name: "Pool",
        line: "players from casual matches in the last month",
        count: "1,214",
        buttons: [["Clear", false]],
      },
      {
        name: "Friends of pool players",
        line: "from public friends lists",
        count: "3,480",
        buttons: [
          ["Read lists", false],
          ["Clear", false],
        ],
      },
      {
        name: "Friends of friends",
        line: "read 24.11",
        count: "860",
        buttons: [
          ["Read lists", false],
          ["Clear", false],
        ],
      },
    ]);
    // Every source button is a long grey button: links became buttons.
    for (const button of document.querySelectorAll("#map-sources button"))
      expect(button.className).toBe("action-btn cancel-btn");
    el("#map-sources [data-source=fof][data-action=read]").click();
    expect(shell.sent.at(-1)).toEqual({
      type: "readLists",
      source: "friendsOfFriends",
    });
    el("#map-sources [data-source=poolFriends][data-action=read]").click();
    expect(shell.sent.at(-1)).toEqual({
      type: "readLists",
      source: "poolFriends",
    });
    shell.push(withMaps(over, "ru"));
    expect(sourceRows()).toEqual([
      {
        name: "Пул",
        line: "игроки из матчей в обычке за последний месяц",
        count: "1 214",
        buttons: [["Очистить", false]],
      },
      {
        name: "Друзья игроков пула",
        line: "из открытых списков друзей",
        count: "3 480",
        buttons: [
          ["Прочитать", false],
          ["Очистить", false],
        ],
      },
      {
        name: "Друзья друзей",
        line: "прочитано 24.11",
        count: "860",
        buttons: [
          ["Прочитать", false],
          ["Очистить", false],
        ],
      },
    ]);
  });

  // spec: 04 §10.3, 04 §9.2, 04 §9.4
  it("shows a read under way in its row with the spinner, Read lists off meanwhile, and a failed read", () => {
    const reading = sources({
      poolFriends: 3480,
      poolFriendsRead: { state: "reading", done: 12, total: 40 },
      poolDue: 40,
      fof: 860,
      fofRead: { state: "error" },
      friends: 30,
      hasKey: true,
    });
    shell.push(withMaps(reading));
    const [, pool, fof] = sourceRows();
    expect(pool?.line).toBe("reading: 12 of 40");
    expect(pool?.buttons).toEqual([
      ["Read lists", true],
      ["Clear", false],
    ]);
    expect(
      document.querySelector(
        "[data-source-row=poolFriends] .source-reading .loading-spinner"
      )
    ).not.toBeNull();
    expect(fof?.line).toBe("no list could be read");
    shell.push(withMaps(reading, "ru"));
    expect(sourceRows()[1]?.line).toBe("чтение: 12 из 40");
    expect(sourceRows()[2]?.line).toBe("ни один список не прочитался");
    // Off without a key, and with no list to read, each saying why.
    shell.push(withMaps(sources({ poolDue: 40, friends: 30, hasKey: false })));
    const needsKey = el("[data-source=poolFriends][data-action=read]");
    expect((needsKey as HTMLButtonElement).disabled).toBe(true);
    expect(needsKey.title).toMatch(/^Needs a Steam Web API key/);
    shell.push(withMaps(sources({ poolDue: 0, friends: 30, hasKey: true })));
    const none = el("[data-source=poolFriends][data-action=read]");
    expect((none as HTMLButtonElement).disabled).toBe(true);
    expect(none.title).toBe(
      "Every pool player's list was read in the last day"
    );
  });

  // spec: 04 §10.3
  it("keeps a source row that reads the same, so a button under the mouse does not blink", () => {
    const before = sources({
      pool: 10,
      poolFriends: 20,
      fof: 30,
      hasKey: true,
      friends: 3,
      poolDue: 4,
    });
    shell.push(withMaps(before));
    const rows = () => [
      ...document.querySelectorAll("#map-sources .source-row"),
    ];
    const first = rows();
    const button = el("[data-source=fof][data-action=read]");
    // A round that changes nothing in the sources keeps every row and button.
    shell.push(withMaps({ ...before, polled: 7 }));
    expect(rows()).toEqual(first);
    expect(el("[data-source=fof][data-action=read]")).toBe(button);
    // A count that changes redraws its row alone.
    shell.push(
      withMaps(
        sources({
          pool: 10,
          poolFriends: 21,
          fof: 30,
          hasKey: true,
          friends: 3,
          poolDue: 4,
        })
      )
    );
    const after = rows();
    expect(after[0]).toBe(first[0]);
    expect(after[1]).not.toBe(first[1]);
    expect(after[2]).toBe(first[2]);
    expect(after[1]?.textContent).toContain("21");
    // A click on a kept row still works.
    el("[data-source=fof][data-action=read]").click();
    expect(shell.sent.at(-1)).toEqual({
      type: "readLists",
      source: "friendsOfFriends",
    });
  });

  // spec: 07 V2, 02 §13
  it("keeps the player sources' rows and the key's on two lines, the pool's question on one", () => {
    shell.push(withMaps(sources({ pool: 1214, poolWithoutPrime: 312 })));
    el("[data-source=pool][data-action=clear]").click();
    expect(
      [...document.querySelectorAll("#map-sources .source-row")].map((row) => [
        row.getAttribute("data-source-row"),
        row.classList.contains("two-line"),
      ])
    ).toEqual([
      ["pool", true],
      ["poolAsk", false],
      ["poolFriends", true],
      ["fof", true],
    ]);
    expect(el("#fof-key-section .key-row").classList.contains("two-line")).toBe(
      true
    );
  });

  // spec: 04 §10.3
  it("asks before clearing the pool, in a row of its own: Everyone, Without Prime: N, Cancel", () => {
    shell.push(withMaps(sources({ pool: 1214, poolWithoutPrime: 312 })));
    const ask = () => document.querySelector("[data-source-row=poolAsk]");
    expect(ask()).toBeNull();
    el("[data-source=pool][data-action=clear]").click();
    expect(shell.sent).toEqual([]);
    const rows = [...document.querySelectorAll("#map-sources .source-row")];
    expect(rows[1]).toBe(ask());
    expect(ask()?.querySelector(".pool-ask-label")?.textContent).toBe(
      "Remove from the pool:"
    );
    expect(
      [...(ask()?.querySelectorAll("button") ?? [])].map((button) => [
        button.textContent,
        button.className,
        button.disabled,
      ])
    ).toEqual([
      ["Everyone", "action-btn cancel-btn", false],
      ["Without Prime: 312", "action-btn cancel-btn", false],
      ["Cancel", "action-btn cancel-btn", false],
    ]);
    el("[data-action=clear-no-prime]").click();
    expect(shell.sent.at(-1)).toEqual({ type: "clearPool", keepPrime: true });
    expect(ask()).toBeNull();
    el("[data-source=pool][data-action=clear]").click();
    el("[data-action=clear-all]").click();
    expect(shell.sent.at(-1)).toEqual({ type: "clearPool", keepPrime: false });
    expect(ask()).toBeNull();
    el("[data-source=pool][data-action=clear]").click();
    el("[data-source=pool][data-action=cancel]").click();
    expect(shell.sent).toHaveLength(2);
    expect(ask()).toBeNull();
    // Nobody without a sign of Prime: that choice is off. Russian, as the design words it.
    shell.push(withMaps(sources({ pool: 1214, poolWithoutPrime: 0 }), "ru"));
    el("[data-source=pool][data-action=clear]").click();
    expect(
      [...(ask()?.querySelectorAll("button") ?? [])].map((button) => [
        button.textContent,
        button.disabled,
      ])
    ).toEqual([
      ["Всех", false],
      ["Без Prime: 0", true],
      ["Отмена", false],
    ]);
    expect(ask()?.querySelector(".pool-ask-label")?.textContent).toBe(
      "Удалить из пула:"
    );
    // The pool's own Clear is off with nobody in it.
    shell.push(withMaps(sources({ pool: 0 })));
    expect(
      (el("[data-source=pool][data-action=clear]") as HTMLButtonElement)
        .disabled
    ).toBe(true);
  });

  // spec: 04 §10.3
  it("clears a friends list on a second click within 3 s, and forgets the first click after", () => {
    vi.useFakeTimers();
    shell.push(withMaps(sources({ poolFriends: 3480, fof: 860 })));
    const clear = (source: string) =>
      el(`[data-source=${source}][data-action=clear]`);
    clear("fof").click();
    expect(shell.sent).toEqual([]);
    expect(clear("fof").textContent).toBe("Confirm");
    clear("fof").click();
    expect(shell.sent.at(-1)).toEqual({ type: "clearFof" });
    expect(clear("fof").textContent).toBe("Clear");
    clear("poolFriends").click();
    vi.advanceTimersByTime(CLEAR_CONFIRM_MS);
    expect(clear("poolFriends").textContent).toBe("Clear");
    clear("poolFriends").click();
    clear("poolFriends").click();
    expect(shell.sent.at(-1)).toEqual({ type: "clearPoolFriends" });
    shell.push(withMaps(sources({ poolFriends: 0, fof: 0 }), "ru"));
    expect((clear("fof") as HTMLButtonElement).disabled).toBe(true);
    shell.push(withMaps(sources({ fof: 860 }), "ru"));
    clear("fof").click();
    expect(clear("fof").textContent).toBe("Подтвердить");
  });

  // spec: 04 §9.3
  it("shows a saved key as a row with Change, and on Change the field with Save and Delete", () => {
    shell.push(withMaps({ keySaved: true }));
    expect(text("#fof-summary")).toBe("Key saved");
    expect(text("#fof-key-hint")).toBe(
      "Friends lists are read only with Read lists."
    );
    expect(hidden("#fof-key-toggle")).toBe(false);
    expect(text("#fof-key-toggle")).toBe("Change");
    expect(el("#fof-key-toggle").className).toBe("action-btn cancel-btn");
    expect(hidden("#fof-key-details")).toBe(true);
    el("#fof-key-toggle").click();
    expect(hidden("#fof-key-details")).toBe(false);
    expect(el("#fof-key-toggle").getAttribute("aria-expanded")).toBe("true");
    // The toggle says what its next click does.
    expect(text("#fof-key-toggle")).toBe("Hide");
    // The field, 32 high and outlined as every field is, then Save in Join's look and
    // Delete in grey.
    const input = el("#fof-key-input") as HTMLInputElement;
    expect(input.type).toBe("password");
    expect(input.placeholder).toBe("Steam Web API key (32 characters)");
    expect(el("#fof-key-save").className).toBe("action-btn");
    expect(el("#fof-key-delete").className).toBe("action-btn cancel-btn");
    expect((el("#fof-key-delete") as HTMLButtonElement).disabled).toBe(false);
    // A value that is no key is marked, and nothing is saved.
    input.value = "not a key";
    el("#fof-key-save").click();
    expect(shell.sent).toEqual([]);
    expect(input.classList.contains("invalid-input")).toBe(true);
    expect(text("#fof-key-hint")).toBe(
      "That is not an API key: it should be 32 letters and digits."
    );
    input.value = KEY;
    input.dispatchEvent(new Event("input"));
    expect(input.classList.contains("invalid-input")).toBe(false);
    el("#fof-key-save").click();
    expect(shell.sent.at(-1)).toEqual({ type: "setListKey", key: KEY });
    expect(input.value).toBe("");
    expect(hidden("#fof-key-details")).toBe(true);
    el("#fof-key-toggle").click();
    el("#fof-key-delete").click();
    expect(shell.sent.at(-1)).toEqual({ type: "setListKey", key: null });
    shell.push(withMaps({ keySaved: true }, "ru"));
    expect(
      [
        "#fof-summary",
        "#fof-key-hint",
        "#fof-key-toggle",
        "#fof-key-save",
        "#fof-key-delete",
      ].map(text)
    ).toEqual([
      "Ключ сохранён",
      "Списки друзей читаются только по кнопке «Прочитать».",
      "Изменить",
      "Сохранить",
      "Удалить",
    ]);
    expect((el("#fof-key-input") as HTMLInputElement).placeholder).toBe(
      "Ключ Steam Web API (32 символа)"
    );
  });

  // spec: 04 §9.3
  it("opens the field at once with no key, after a failed read, and never with the main key", () => {
    shell.push(withMaps({}));
    expect(text("#fof-summary")).toBe("No key saved");
    expect(text("#fof-key-hint")).toMatch(
      /^Reading friends lists, the friends' and the pool players', needs a Steam Web API key/
    );
    expect(hidden("#fof-key-toggle")).toBe(true);
    expect(hidden("#fof-key-details")).toBe(false);
    // Delete is shown but off: there is no key to delete.
    expect((el("#fof-key-delete") as HTMLButtonElement).disabled).toBe(true);
    shell.push(withMaps(sources({ fof: 860 })));
    expect(text("#fof-key-hint")).toBe(
      "Friends of friends (860) are kept and checked without a key. A key is only needed to read the lists again."
    );
    shell.push(
      withMaps({ keySaved: true, ...sources({ fofRead: { state: "error" } }) })
    );
    expect(hidden("#fof-key-details")).toBe(false);
    expect(text("#fof-key-hint")).toBe(
      "No friends list could be read with this key. The key may be wrong."
    );
    // With the main key, the key's rows give way to one line under the sources.
    shell.push(withMaps({ mainIsKey: true }));
    expect(hidden("#fof-key-section")).toBe(true);
    expect(hidden("#fof-main-key")).toBe(false);
    expect(text("#fof-main-key")).toBe(
      "The main API key reads the friends lists."
    );
    shell.push(withMaps({}, "ru"));
    expect(text("#fof-summary")).toBe("Ключ не задан");
    expect(text("#fof-key-hint")).toBe(
      "Для чтения списков друзей — у друзей и у игроков пула — нужен ключ Steam Web API: токен чужие списки не читает."
    );
  });

  // spec: 09 LB-11, 09 LB-16
  it("has no pins, and marks the lobby server's row while the search runs", () => {
    shell.push(
      withMaps({
        maps: [
          map("de_dust2", "Dust II", {
            rows: [
              server("1", { lobbyServer: true, friends: ["Миша"] }),
              server("2"),
            ],
          }),
        ],
      })
    );
    expect(document.querySelector(".keep-btn, .pinned-row")).toBeNull();
    el(".map-row[data-toggle-map=de_dust2] .friend-info").click();
    const rows = [...document.querySelectorAll<HTMLElement>(".server-row")];
    expect(rows.map((each) => row(each).line)).toEqual([
      "Миша·lobby server",
      "",
    ]);
    expect(rows[0]?.querySelector(".row-reason.here")?.textContent).toBe(
      "lobby server"
    );
  });
});
