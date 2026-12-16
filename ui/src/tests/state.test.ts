// The state block for joins (03 §11; design/components.md, "State block" and "Steps"): every
// status of 03 §4.3 with its step, its line's colour, its sentence and its button, in both
// languages; several joins; the block's place in the snapshots' flow.

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type {
  JoinStatus,
  JoinView,
  MapRow,
  ServerRow,
  Snapshot,
} from "../contract";
import { setLanguage } from "../i18n";
import { FakeShell, ID, friend, snapshot } from "./fixtures";

function mount(): FakeShell {
  const parsed = new DOMParser().parseFromString(page, "text/html");
  for (const script of parsed.querySelectorAll("script")) script.remove();
  document.body.innerHTML = parsed.body.innerHTML;
  setLanguage("en");
  const shell = new FakeShell();
  const app = new App(shell);
  void shell.onSnapshot((next) => {
    app.render(next);
  });
  return shell;
}

function block(): HTMLElement {
  const element = document.getElementById("state-block");
  if (!element) throw new Error("no state block");
  return element;
}

/** What the block shows, as the user reads it. */
function drawn() {
  const element = block();
  const text = (selector: string) =>
    element.querySelector(selector)?.textContent ?? null;
  const cancel = element.querySelector<HTMLButtonElement>(
    "button[data-action=cancel]"
  );
  const steps = [...element.querySelectorAll<HTMLElement>(".steps > .step")];
  return {
    shown: !element.classList.contains("hidden"),
    cap: text(".state-cap"),
    title: text(".state-title"),
    sentence: text(".state-sentence"),
    steps: steps.map((step) => step.textContent),
    classes: steps.map((step) => step.className),
    current: steps.findIndex((step) => step.getAttribute("aria-current")),
    cancel:
      cancel && !cancel.classList.contains("hidden")
        ? cancel.textContent
        : null,
  };
}

const KOLYA = friend({ name: "Kolya", map: "Dust II", score: "2 : 2" });

function friendJoin(status: JoinStatus, id = ID): JoinView {
  return { id, kind: "friend", target: id, name: null, status };
}

function server(over: Partial<ServerRow> = {}): ServerRow {
  return {
    server: "90071992547409921",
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

function map(over: Partial<MapRow> = {}): MapRow {
  return {
    map: "de_mirage",
    label: "Mirage",
    servers: 9,
    primeServers: 0,
    here: false,
    join: null,
    rows: [],
    ...over,
  };
}

describe("the state block", () => {
  let shell: FakeShell;

  beforeEach(() => {
    shell = mount();
  });

  // spec: 03 §11, 03 §4.3
  it("draws every status of a join: its step, the line's colour, the sentence and Cancel", () => {
    const cases: [JoinStatus, string[], number, string, string | null][] = [
      [
        "waiting",
        ["step step-red", "step", "step"],
        0,
        "Waiting for a free slot on the server: Dust II, 2 : 2.",
        "Cancel",
      ],
      [
        "missing",
        ["step step-red", "step", "step"],
        0,
        "Kolya is not in casual now. The attempt ends if there is no return within a minute.",
        "Cancel",
      ],
      [
        "connecting",
        ["step step-done", "step step-yellow", "step"],
        1,
        "Connecting to the server: Dust II, 2 : 2.",
        "Cancel",
      ],
      [
        "joined",
        ["step step-done", "step step-done", "step step-green"],
        2,
        "On the server: Dust II, 2 : 2.",
        null,
      ],
    ];
    for (const [status, classes, current, sentence, cancel] of cases) {
      shell.push(
        snapshot({
          friends: [{ ...KOLYA, join: status }],
          joins: [friendJoin(status)],
        })
      );
      expect(drawn(), status).toEqual({
        shown: true,
        cap: "Joining",
        title: "Kolya",
        sentence,
        steps: ["Waiting", "Connecting", "On the server"],
        classes,
        current,
        cancel,
      });
    }
  });

  // spec: 02 JC-4
  it("says a join on the lobby maps waits for a map, on the step Waiting, with Cancel", () => {
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "waitingMap", joinOnMaps: true }],
        joins: [{ ...friendJoin("waitingMap"), maps: ["Dust II", "Mirage"] }],
      })
    );
    expect(drawn()).toMatchObject({
      sentence:
        "Kolya is not on a lobby map (Dust II and Mirage) now. The join goes once that changes.",
      classes: ["step step-red", "step", "step"],
      cancel: "Cancel",
    });
  });

  // spec: 03 §11, 07 I2
  it("says the same in Russian, as the design words it", () => {
    shell.push(snapshot({ language: "ru" }));
    setLanguage("ru");
    const cases: [JoinStatus, string, string | null][] = [
      [
        "waiting",
        "Ожидание свободного места на сервере: Dust II, 2 : 2.",
        "Отменить",
      ],
      [
        "missing",
        "Kolya сейчас не в обычке. Если возвращения не будет в течение минуты, попытка закончится.",
        "Отменить",
      ],
      ["connecting", "Подключение к серверу: Dust II, 2 : 2.", "Отменить"],
      ["joined", "На сервере: Dust II, 2 : 2.", null],
    ];
    for (const [status, sentence, cancel] of cases) {
      shell.push(
        snapshot({
          language: "ru",
          friends: [{ ...KOLYA, join: status }],
          joins: [friendJoin(status)],
        })
      );
      const now = drawn();
      expect(now.cap, status).toBe("Подключение");
      expect(now.title, status).toBe("Kolya");
      expect(now.sentence, status).toBe(sentence);
      expect(now.steps, status).toEqual([
        "Ожидание",
        "Подключение",
        "На сервере",
      ]);
      expect(now.cancel, status).toBe(cancel);
    }
    shell.push(
      snapshot({
        language: "ru",
        maps: {
          ...snapshot().maps,
          maps: [map()],
        },
        joins: [
          {
            id: "map-de_mirage",
            kind: "map",
            target: "de_mirage",
            name: "Mirage",
            status: "waiting",
          },
        ],
      })
    );
    expect(drawn().sentence).toBe(
      "Ожидание свободного места на любом из 9 серверов Mirage."
    );
    for (const [servers, sentence] of [
      [1, "Ожидание свободного места на сервере Mirage."],
      [21, "Ожидание свободного места на любом из 21 сервера Mirage."],
    ] as const) {
      shell.push(
        snapshot({
          language: "ru",
          maps: { ...snapshot().maps, maps: [map({ servers })] },
          joins: [
            {
              id: "map-de_mirage",
              kind: "map",
              target: "de_mirage",
              name: "Mirage",
              status: "waiting",
            },
          ],
        })
      );
      expect(drawn().sentence).toBe(sentence);
    }
  });

  // spec: 03 §11, 03 §10
  it("shows the join started last; its Cancel cancels that one, and every running row keeps its own", () => {
    const other = "76561198000000003";
    shell.push(
      snapshot({
        friends: [
          { ...KOLYA, join: "waiting" },
          friend({ steamId: other, name: "Misha", join: "connecting" }),
        ],
        maps: { ...snapshot().maps, maps: [map()] },
        joins: [
          friendJoin("waiting"),
          friendJoin("connecting", other),
          {
            id: "map-de_mirage",
            kind: "map",
            target: "de_mirage",
            name: "Mirage",
            status: "waiting",
          },
        ],
      })
    );
    expect(drawn().title).toBe("Mirage");
    expect(drawn().sentence).toBe(
      "Waiting for a free slot on any of 9 Mirage servers."
    );
    const rows = [
      ...document.querySelectorAll<HTMLButtonElement>(
        "#friends .friend [data-action=join]"
      ),
    ];
    expect(rows.map((button) => button.textContent)).toEqual([
      "Cancel",
      "Cancel",
    ]);
    block()
      .querySelector<HTMLButtonElement>("button[data-action=cancel]")
      ?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "cancel", id: "map-de_mirage" });
    // The map's join ended: the block goes back to the one started before it.
    shell.push(
      snapshot({
        friends: [
          { ...KOLYA, join: "waiting" },
          friend({ steamId: other, name: "Misha", join: "connecting" }),
        ],
        joins: [friendJoin("waiting"), friendJoin("connecting", other)],
      })
    );
    expect(drawn().title).toBe("Misha");
    expect(drawn().classes).toEqual([
      "step step-done",
      "step step-yellow",
      "step",
    ]);
  });

  // spec: 03 §11, 07 L7, 09 LB-3
  it("is a live status region that keeps its elements, the lobby's with no join", () => {
    expect(block().getAttribute("role")).toBe("status");
    expect(block().getAttribute("aria-live")).toBe("polite");
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(drawn()).toMatchObject({ shown: true, cap: "Lobby" });
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "waiting" }],
        joins: [friendJoin("waiting")],
      })
    );
    expect(drawn().cap).toBe("Joining");
    const title = block().querySelector(".state-title");
    const titleText = title?.firstChild;
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "joined" }],
        joins: [friendJoin("joined")],
      })
    );
    expect(block().querySelector(".state-title")).toBe(title);
    expect(title?.firstChild, "an unchanged text keeps its node").toBe(
      titleText
    );
    expect(drawn().cancel).toBeNull();
    // The core drops the join once its JOINED display ends (03 §4.3): the lobby is back.
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(drawn()).toMatchObject({ shown: true, cap: "Lobby" });
  });

  // spec: 02 AP-1, 03 §11, 07 L7, 07 I2, 09 LB-16
  it("says Steam token needed under Lobby while the account cannot work, with Start search off", () => {
    const base = snapshot();
    const setup = {
      ...base,
      account: { ...base.account, panel: "setup" as const },
      friendsLoaded: false,
    };
    shell.push(setup);
    // The setup opens Settings, which has no state block; Friends shows it.
    expect(drawn().shown).toBe(false);
    document
      .querySelector<HTMLElement>(".view-tab[data-view=friends]")
      ?.click();
    expect(drawn()).toMatchObject({
      shown: true,
      cap: "Lobby",
      title: "Steam API key needed",
      sentence: "The lobby and joins work once the friends list has loaded.",
      cancel: null,
      steps: ["Waiting", "Connecting", "On the server"],
      classes: ["step", "step", "step"],
      current: -1,
    });
    const start = block().querySelector<HTMLButtonElement>(
      "button[data-action=lobbyStart]"
    );
    expect([start?.textContent, start?.disabled]).toEqual([
      "Start search",
      true,
    ]);
    expect(
      block().querySelector("[data-action=editMaps]")?.hasAttribute("disabled"),
      "Change maps off before the key"
    ).toBe(true);
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(drawn()).toMatchObject({
      cap: "Лобби",
      title: "Нужен ключ Steam API",
      sentence: "Лобби и подключение доступны после загрузки списка друзей.",
    });
    // The link's reason follows the language (07 I2).
    expect(
      block().querySelector<HTMLButtonElement>("[data-action=editMaps]")?.title
    ).toBe("Карты лобби выбираются после загрузки списка друзей.");
    document.querySelector<HTMLElement>("#language-btn")?.click();
    // A join or the CS2 launch takes the block first, its steps with it.
    shell.push({ ...setup, joins: [friendJoin("waiting")], friends: [KOLYA] });
    expect(drawn().cap).toBe("Joining");
    expect(start?.classList.contains("hidden"), "the lobby's button goes").toBe(
      true
    );
    // Editing a working account is no setup: the lobby as it is set up.
    shell.push({
      ...base,
      account: { ...base.account, panel: "editing" },
    });
    expect(drawn()).toMatchObject({ shown: true, cap: "Lobby" });
  });

  // spec: 03 §11, 03 §7, 03 §4.3
  it("names a map or server join and its place from their rows, and says when there is nothing to join", () => {
    const base = snapshot().maps;
    const dust = map({
      map: "de_dust2",
      label: "Dust II",
      servers: 2,
      rows: [server()],
    });
    const serverJoin = (status: JoinStatus): JoinView => ({
      id: "srv-90071992547409921",
      kind: "server",
      target: "90071992547409921",
      name: "Dust II 3 : 1",
      status,
    });
    shell.push(
      snapshot({
        maps: { ...base, maps: [dust] },
        joins: [serverJoin("waiting")],
      })
    );
    expect(drawn().title).toBe("Dust II 3 : 1");
    expect(drawn().sentence).toBe(
      "Waiting for a free slot on the server: Dust II, 3 : 1."
    );
    shell.push(
      snapshot({
        maps: { ...base, maps: [dust] },
        joins: [serverJoin("missing")],
      })
    );
    expect(drawn().sentence).toBe(
      "No server to join now. The attempt ends if none opens within a minute."
    );
    expect(drawn().classes[0]).toBe("step step-red");
    const mapJoin = (status: JoinStatus): JoinView => ({
      id: "map-de_mirage",
      kind: "map",
      target: "de_mirage",
      name: "Mirage",
      status,
    });
    shell.push(
      snapshot({
        maps: { ...base, maps: [map({ servers: 1 })] },
        joins: [mapJoin("waiting")],
      })
    );
    // Exactly one server reads without a number.
    expect(drawn().sentence).toBe(
      "Waiting for a free slot on the Mirage server."
    );
    shell.push(
      snapshot({
        maps: { ...base, maps: [map()] },
        joins: [mapJoin("connecting")],
      })
    );
    expect(drawn().sentence, "the server is not known yet").toBe(
      "Connecting to the server: Mirage."
    );
    shell.push(
      snapshot({
        maps: {
          ...base,
          maps: [
            map({
              here: true,
              rows: [server({ here: true, score: [5, 3] })],
            }),
          ],
        },
        joins: [mapJoin("joined")],
      })
    );
    expect(drawn().sentence, "the user's own server").toBe(
      "On the server: Mirage, 5 : 3."
    );
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, score: null, join: "connecting" }],
        joins: [friendJoin("connecting")],
      })
    );
    expect(drawn().sentence, "no score yet: the map alone").toBe(
      "Connecting to the server: Dust II."
    );
  });

  // spec: 04 §7.7, 04 §8.6, 07 L8
  it("shows the current or last server in the footer with Not Prime and Exclude, or Return", () => {
    const line = () => document.getElementById("footer-place");
    const button = (action: string) =>
      document.querySelector<HTMLButtonElement>(
        `#footer-place button[data-action=${action}]`
      );
    const withPlace = (place: Snapshot["maps"]["place"]) => {
      const base = snapshot({ friends: [KOLYA] });
      return { ...base, maps: { ...base.maps, place } };
    };
    expect(block().querySelector(".state-place")).toBeNull();
    shell.push(withPlace(null));
    expect(line()?.classList.contains("hidden")).toBe(true);
    const current = {
      kind: "current" as const,
      server: "90071992547409921",
      label: "Dust II",
      score: [3, 1] as [number, number],
      excluded: false,
      notPrime: false,
      mayLeave: false,
    };
    shell.push(withPlace(current));
    expect(line()?.classList.contains("hidden")).toBe(false);
    // After the CS2 state, in the footer; no live region reads its score out.
    expect(line()?.parentElement?.classList.contains("custom-footer-bar")).toBe(
      true
    );
    expect(line()?.closest("[aria-live]")).toBeNull();
    expect(line()?.querySelector(".footer-place-cap")?.textContent).toBe(
      "Current server"
    );
    expect(line()?.querySelector(".footer-place-name")?.textContent).toBe(
      "Dust II, 3 : 1"
    );
    expect(button("notPrime")?.getAttribute("aria-checked")).toBe("false");
    expect(button("notPrime")?.textContent.trim()).toBe("Not Prime");
    // Exclude and Return are links, as the footer's other actions are.
    expect(button("exclude")?.classList.contains("link-btn")).toBe(true);
    expect(button("exclude")?.textContent).toBe("Exclude");
    button("exclude")?.click();
    button("notPrime")?.click();
    expect(shell.sent.slice(-2)).toEqual([
      { type: "excludeServer", server: current.server, on: true },
      { type: "notPrime", server: current.server, on: true },
    ]);
    shell.push(
      withPlace({
        ...current,
        kind: "last",
        score: null,
        excluded: true,
        notPrime: true,
      })
    );
    expect(line()?.querySelector(".footer-place-cap")?.textContent).toBe(
      "Last server"
    );
    expect(line()?.querySelector(".footer-place-name")?.textContent).toBe(
      "Dust II"
    );
    expect(button("notPrime")?.getAttribute("aria-checked")).toBe("true");
    expect(button("exclude")?.textContent).toBe("Return");
    expect(button("exclude")?.title).toBe(
      "Map joins and the lobby's search take this server again"
    );
    button("exclude")?.click();
    button("notPrime")?.click();
    expect(shell.sent.slice(-2)).toEqual([
      { type: "excludeServer", server: current.server, on: false },
      { type: "notPrime", server: current.server, on: false },
    ]);
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(line()?.querySelector(".footer-place-cap")?.textContent).toBe(
      "Последний сервер"
    );
    expect(button("notPrime")?.textContent.trim()).toBe("Не Prime");
    expect(button("exclude")?.textContent).toBe("Вернуть");
    // The footer keeps it through a CS2 launch and on every page.
    const base = withPlace(current);
    shell.push({
      ...base,
      language: "ru",
      launch: { phase: "launching", forJoin: false },
    });
    document
      .querySelector<HTMLElement>(".view-tab[data-view=account]")
      ?.click();
    expect(line()?.classList.contains("hidden")).toBe(false);
  });

  // spec: 04 §7.7
  it("asks to start a new search after Exclude where the core says it stands", () => {
    const button = (action: string) =>
      document.querySelector<HTMLButtonElement>(
        `#footer-place button[data-action=${action}]`
      );
    const ask = () =>
      document.querySelector<HTMLElement>("#footer-place .footer-place-ask");
    const current = {
      kind: "current" as const,
      server: "90071992547409921",
      label: "Dust II",
      score: [3, 1] as [number, number],
      excluded: false,
      notPrime: false,
      mayLeave: true,
    };
    const push = (place: Snapshot["maps"]["place"]) => {
      const base = snapshot({ friends: [KOLYA] });
      shell.push({ ...base, maps: { ...base.maps, place } });
    };
    // The last server, or anywhere the search moves the user anyway: Exclude asks nothing.
    push({ ...current, kind: "last", mayLeave: false });
    button("exclude")?.click();
    expect(ask()?.classList.contains("hidden")).toBe(true);
    // Playing on a lobby map: the question takes the link's place, the keyboard on Yes.
    push(current);
    button("exclude")?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "excludeServer",
      server: current.server,
      on: true,
    });
    expect(ask()?.classList.contains("hidden")).toBe(false);
    expect(ask()?.querySelector(".footer-place-question")?.textContent).toBe(
      "Start a new search?"
    );
    expect(button("exclude")?.classList.contains("hidden")).toBe(true);
    expect(document.activeElement).toBe(button("newSearch"));
    // The snapshot before the exclusion shows keeps the question.
    push(current);
    expect(ask()?.classList.contains("hidden")).toBe(false);
    push({ ...current, excluded: true });
    button("newSearch")?.click();
    expect(shell.sent.at(-1)).toEqual({
      type: "newSearch",
      server: current.server,
    });
    expect(ask()?.classList.contains("hidden")).toBe(true);
    expect(button("exclude")?.textContent).toBe("Return");
    expect(document.activeElement).toBe(button("exclude"));
    // No: the server stays excluded, and nothing is sent.
    push(current);
    button("exclude")?.click();
    document.querySelector<HTMLElement>("#language-btn")?.click();
    const sent = shell.sent.length;
    expect(ask()?.querySelector(".footer-place-question")?.textContent).toBe(
      "Начать новый поиск?"
    );
    expect(button("newSearch")?.textContent).toBe("Да");
    expect(button("keep")?.textContent).toBe("Нет");
    button("keep")?.click();
    expect(shell.sent.length).toBe(sent);
    expect(ask()?.classList.contains("hidden")).toBe(true);
    // Another server, or Return through its row, takes the question away.
    button("exclude")?.click();
    push({ ...current, server: "90071992547409922" });
    expect(ask()?.classList.contains("hidden")).toBe(true);
    push(current);
    button("exclude")?.click();
    push({ ...current, excluded: true });
    push(current);
    expect(ask()?.classList.contains("hidden")).toBe(true);
    // The question no longer stands, a member come to play there: it goes, the keyboard
    // to Return.
    button("exclude")?.click();
    expect(document.activeElement).toBe(button("newSearch"));
    push({ ...current, excluded: true, mayLeave: false });
    expect(ask()?.classList.contains("hidden")).toBe(true);
    expect(document.activeElement).toBe(button("exclude"));
  });

  // spec: 07 L7
  it("is not on Settings, but for the CS2 launch", () => {
    shell.push(snapshot({ friends: [KOLYA] }));
    const tab = (view: string) =>
      document.querySelector<HTMLElement>(`.view-tab[data-view=${view}]`);
    expect(drawn().shown).toBe(true);
    tab("account")?.click();
    expect(drawn().shown).toBe(false);
    tab("maps")?.click();
    expect(drawn().shown).toBe(true);
    tab("account")?.click();
    // The footer's Launch CS2 opens the launch from Settings too: the block shows it.
    shell.push(
      snapshot({
        friends: [KOLYA],
        launch: { phase: "offer", forJoin: false },
      })
    );
    expect(drawn()).toMatchObject({ shown: true, cap: "CS2" });
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(drawn().shown).toBe(false);
  });

  // spec: 03 §11
  it("redraws in the new language at once", () => {
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "connecting" }],
        joins: [friendJoin("connecting")],
      })
    );
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(drawn().cap).toBe("Подключение");
    expect(drawn().sentence).toBe("Подключение к серверу: Dust II, 2 : 2.");
    expect(drawn().cancel).toBe("Отменить");
  });
});
