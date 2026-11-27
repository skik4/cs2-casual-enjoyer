// The state block for joins (03 §11; design/components.md, "State block" and "Steps"): every
// status of 03 §4.3 with its step, its line's colour, its sentence and its button, in both
// languages; several joins; the block's place in the snapshots' flow.

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { JoinStatus, JoinView, MapRow, ServerRow } from "../contract";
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
    pinned: false,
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
        "Kolya сейчас не в casual. Если возвращения не будет в течение минуты, попытка закончится.",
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

  // spec: 03 §11, 03 §4.3, 07 L7
  it("is a live status region, hidden with no join, that keeps its elements and goes after the joined display", () => {
    expect(block().getAttribute("role")).toBe("status");
    expect(block().getAttribute("aria-live")).toBe("polite");
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(drawn().shown, "no join: nothing to say until the lobby").toBe(
      false
    );
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "waiting" }],
        joins: [friendJoin("waiting")],
      })
    );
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
    // The core drops the join once its JOINED display ends (03 §4.3).
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(drawn().shown).toBe(false);
  });

  // spec: 02 AP-1, 03 §11, 07 L7, 07 I2
  it("says Steam token needed under Account while the account cannot work, with no steps and no button until the lobby", () => {
    const base = snapshot();
    const setup = {
      ...base,
      account: { ...base.account, panel: "setup" as const },
      friendsLoaded: false,
    };
    const stepsShown = () =>
      !block().querySelector(".steps")?.classList.contains("hidden");
    shell.push(setup);
    // Until stage 8 the block names no lobby, and nothing waits for anything: no steps
    // (the design session's review of stage 6).
    expect(drawn()).toMatchObject({
      shown: true,
      cap: "Account",
      title: "Steam token needed",
      sentence: "Joins work once the friends list has loaded.",
      cancel: null,
    });
    expect(stepsShown(), "no steps").toBe(false);
    expect(block().textContent).not.toMatch(/lobby/i);
    // The design's "Start search", off, comes with the lobby (design/plan.md, stage 8).
    expect(
      block().querySelectorAll("button[data-action]:not(.hidden)")
    ).toHaveLength(0);
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(drawn()).toMatchObject({
      cap: "Аккаунт",
      title: "Нужен токен Steam",
      sentence: "Подключение доступно после загрузки списка друзей.",
    });
    expect(stepsShown(), "no steps in Russian either").toBe(false);
    expect(block().textContent).not.toMatch(/лобби/i);
    document.querySelector<HTMLElement>("#language-btn")?.click();
    // A join or the CS2 launch takes the block first, its steps with it.
    shell.push({ ...setup, joins: [friendJoin("waiting")], friends: [KOLYA] });
    expect(drawn().cap).toBe("Joining");
    expect(stepsShown(), "a join's steps").toBe(true);
    expect(drawn().steps).toEqual(["Waiting", "Connecting", "On the server"]);
    // Editing a working account is no setup: the block has nothing to say.
    shell.push({
      ...base,
      account: { ...base.account, panel: "editing" },
    });
    expect(drawn().shown).toBe(false);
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
    // Before it lands, the user's own server is where the user was: a pinned map's
    // finished match, from which the keeper's join starts.
    shell.push(
      snapshot({
        maps: {
          ...base,
          pinned: { label: "Dust II / Mirage", here: true, join: "connecting" },
          maps: [
            map({
              map: "de_dust2",
              label: "Dust II",
              pinned: true,
              here: true,
              rows: [server({ here: true, over: true, score: [8, 4] })],
            }),
          ],
        },
        joins: [
          {
            id: "maps-pinned",
            kind: "pinned",
            target: null,
            name: "Dust II / Mirage",
            status: "connecting",
          },
        ],
      })
    );
    expect(drawn().sentence, "not the server left behind").toBe(
      "Connecting to the server: Dust II / Mirage."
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
