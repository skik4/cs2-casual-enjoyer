// The lobby on the page (09 LB-16; design/components.md, "State block", "Lobby maps",
// "Friend row"): each state in the state block with its step and sentence in both
// languages, Start search and Stop, the check box, the chips, and the in-lobby square.

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { LobbyState, LobbyView, Snapshot } from "../contract";
import { setLanguage } from "../i18n";
import { joinNames } from "../views/lobby";
import { FakeShell, ID, friend, snapshot } from "./fixtures";

let shell: FakeShell;

function mount(): FakeShell {
  const parsed = new DOMParser().parseFromString(page, "text/html");
  for (const script of parsed.querySelectorAll("script")) script.remove();
  document.body.innerHTML = parsed.body.innerHTML;
  setLanguage("en");
  const next = new FakeShell();
  const app = new App(next);
  void next.onSnapshot((snap) => {
    app.render(snap);
  });
  return next;
}

function element(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`no ${selector}`);
  return found;
}

function button(selector: string): HTMLButtonElement {
  const found = element(selector);
  if (!(found instanceof HTMLButtonElement))
    throw new Error(`${selector} is no button`);
  return found;
}

function visible(node: Element | null): boolean {
  return node !== null && !node.classList.contains("hidden");
}

/** The block as the user reads it. */
function drawn() {
  const block = element("#state-block");
  const text = (selector: string) =>
    block.querySelector(selector)?.textContent ?? null;
  const steps = [...block.querySelectorAll<HTMLElement>(".steps > .step")];
  return {
    cap: text(".state-cap"),
    title: text(".state-title"),
    sentence: text(".state-sentence"),
    classes: steps.map((step) => step.className),
    buttons: [
      ...block.querySelectorAll<HTMLButtonElement>("button[data-action]"),
    ]
      .filter(visible)
      .map(
        (button) => `${button.textContent}${button.disabled ? " (off)" : ""}`
      ),
    check: visible(document.getElementById("lobby-wait-elsewhere"))
      ? element("#lobby-wait-elsewhere").getAttribute("aria-checked")
      : null,
  };
}

function lobby(over: Partial<LobbyView> = {}): LobbyView {
  return {
    ...snapshot().lobby,
    chips: [
      { map: "de_cbble", label: "Cobblestone", on: false, gone: false },
      { map: "de_dust2", label: "Dust II", on: true, gone: false },
    ],
    maps: ["Dust II"],
    members: ["Misha", "Kolya"],
    canStart: true,
    ...over,
  };
}

function withLobby(
  over: Partial<LobbyView> = {},
  rest: Partial<Snapshot> = {}
): Snapshot {
  return snapshot({ lobby: lobby(over), ...rest });
}

const DUST = { map: "Dust II", score: "3 : 1" };
const RUNNING = { running: true };

beforeEach(() => {
  shell = mount();
});

describe("the lobby's block", () => {
  // spec: 09 LB-1, 09 LB-3, 09 LB-16
  it("is set up with its maps and members, Start search, and the check box with members", () => {
    shell.push(withLobby());
    expect(drawn()).toEqual({
      cap: "Lobby",
      title: "Dust II",
      sentence: "Members: Misha and Kolya. Only Dust II servers are searched.",
      classes: ["step", "step", "step"],
      buttons: ["Start search"],
      check: "true",
    });
    element("#state-block button[data-action=lobbyStart]").click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyStart" });
    element("#lobby-wait-elsewhere").click();
    expect(shell.sent.at(-1)).toEqual({
      type: "lobbyWaitElsewhere",
      on: false,
    });
    // Without members: no check box, the lone sentence; without a map, Start is off.
    shell.push(withLobby({ members: [], canStart: false, maps: [] }));
    expect(drawn()).toMatchObject({
      sentence: "No members: any  server with a free slot.",
      buttons: ["Start search (off)"],
      check: null,
    });
  });

  // spec: 09 LB-3, 09 LB-8, 09 LB-13
  it("draws each state of the search with its step, its sentence and Stop", () => {
    const states: [LobbyState, string, string, string[]][] = [
      [
        { kind: "waitingNoServer" },
        "Waiting for a slot",
        "No lobby member is on Dust II: any Dust II server with a free slot will do.",
        ["step step-red", "step", "step"],
      ],
      [
        {
          kind: "waitingFull",
          server: DUST,
          members: ["Misha"],
          at: "menu",
          here: null,
        },
        "Waiting for a slot",
        "Lobby server: Dust II, 3 : 1, with Misha. It is full; waiting in the main menu.",
        ["step step-red", "step", "step"],
      ],
      [
        {
          kind: "waitingFull",
          server: DUST,
          members: ["Misha"],
          at: "elsewhere",
          here: { map: "Mirage", score: "1 : 4" },
        },
        "Waiting for a slot",
        "Lobby server: Dust II, 3 : 1, full. Meanwhile on another server: Mirage, 1 : 4. Moving once a slot opens.",
        ["step step-red", "step", "step"],
      ],
      [
        { kind: "connecting", server: DUST },
        "Connecting",
        "Moving to the lobby server: Dust II, 3 : 1. If it has no slot after all, the current server stays.",
        ["step step-done", "step step-yellow", "step"],
      ],
      [
        {
          kind: "isHere",
          server: DUST,
          here: ["Misha"],
          others: ["Kolya"],
          othersPlace: { map: "Dust II", score: "2 : 2" },
        },
        "This server is the lobby server",
        "Misha here too. Kolya on another server: Dust II, 2 : 2.",
        ["step step-done", "step step-done", "step step-green"],
      ],
      [
        { kind: "together", server: DUST },
        "Everyone on one server",
        "Dust II, 3 : 1. After the match the search starts again; if the server itself changes to a lobby map, it stops.",
        ["step step-done", "step step-done", "step step-green"],
      ],
      [
        { kind: "over" },
        "Match over",
        "Waiting for a slot on a Dust II server. If the server itself changes to a lobby map, the search stops.",
        ["step step-red", "step", "step"],
      ],
      [
        { kind: "quiet" },
        "Paused in the menu",
        "The search resumes at the next casual match, or now with Start search.",
        ["step", "step", "step"],
      ],
    ];
    for (const [state, title, sentence, classes] of states) {
      shell.push(withLobby({ ...RUNNING, state }));
      expect(drawn(), state.kind).toMatchObject({
        cap: "Lobby · Dust II",
        title,
        sentence,
        classes,
        // A quiet search starts again at Start search (09 LB-8).
        buttons: state.kind === "quiet" ? ["Stop", "Start search"] : ["Stop"],
      });
    }
    element("#state-block button[data-action=lobbyStop]").click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyStop" });
  });

  // spec: 09 LB-11, 09 LB-3
  it("says a lobby without friends in its capital line, alone on a lobby map", () => {
    shell.push(
      withLobby({
        ...RUNNING,
        members: [],
        maps: ["Dust II", "Mirage"],
        state: { kind: "alone", server: { map: "Dust II", score: "5 : 3" } },
      })
    );
    expect(drawn()).toMatchObject({
      cap: "Lobby without friends · Dust II, Mirage",
      title: "On Dust II",
      sentence:
        "Dust II, 5 : 3. After the match a Dust II, Mirage server is searched; if the server itself changes to one, it stops.",
      check: null,
    });
  });

  // spec: 09 LB-3, 07 I2
  it("says it in Russian as the design words it", () => {
    shell.push(
      withLobby(
        {
          ...RUNNING,
          members: ["Миша", "Коля"],
          state: {
            kind: "waitingFull",
            server: DUST,
            members: ["Миша", "Коля"],
            at: "menu",
            here: null,
          },
        },
        { language: "ru" }
      )
    );
    expect(drawn()).toMatchObject({
      cap: "Лобби · Dust II",
      title: "Ожидание места",
      sentence:
        "Сервер лобби: Dust II, 3 : 1, участники Миша и Коля. Мест нет; ожидание в главном меню.",
      buttons: ["Остановить"],
    });
    expect(joinNames(["Миша", "Коля", "Дима"])).toBe("Миша, Коля и Дима");
  });

  // spec: 09 LB-9
  it("gives the block to a plain join, which says the lobby stopped and kept its settings", () => {
    shell.push(
      withLobby(
        { stoppedByJoin: true },
        {
          friends: [friend({ name: "Kolya", join: "waiting" })],
          joins: [
            {
              id: ID,
              kind: "friend",
              target: ID,
              name: null,
              status: "waiting",
            },
          ],
        }
      )
    );
    expect(drawn()).toMatchObject({
      cap: "Joining",
      sentence:
        "Waiting for a free slot on the server: Dust II, 3 : 1. The lobby is stopped; its settings are kept.",
      buttons: ["Cancel"],
      check: null,
    });
  });
});

describe("the lobby's maps", () => {
  // spec: 09 LB-1, 09 LB-14
  it("has a chip per casual map, the chosen ones checked, and the gone ones marked", () => {
    shell.push(
      withLobby({
        chips: [
          { map: "de_cbble", label: "Cobblestone", on: false, gone: false },
          { map: "de_dust2", label: "Dust II", on: true, gone: false },
          { map: "de_thera", label: "Thera", on: false, gone: true },
        ],
      })
    );
    expect(visible(document.getElementById("lobby-maps"))).toBe(true);
    expect(element(".lobby-maps-label").textContent).toBe("Lobby maps");
    const chips = [...document.querySelectorAll<HTMLButtonElement>(".chip")];
    expect(
      chips.map((chip) => [
        chip.textContent,
        chip.getAttribute("aria-pressed"),
        chip.querySelector(".chip-check") !== null,
      ])
    ).toEqual([
      ["Cobblestone", "false", false],
      ["Dust II", "true", true],
      ["Theranot in casual", "false", false],
    ]);
    chips[0]?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyMap", map: "de_cbble" });
    chips[2]?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyMap", map: "de_thera" });
  });
});

describe("a friend's row in the lobby", () => {
  // spec: 09 LB-1, 09 LB-10, 09 LB-16
  it("has the in-lobby square, says lobby server, and keeps a member out of casual with Join off", () => {
    shell.push(
      snapshot({
        friends: [friend({ inLobby: true, lobbyServer: true })],
      })
    );
    const square = button("#friends .friend [data-action=lobby]");
    expect([
      square.className,
      square.getAttribute("aria-pressed"),
      square.title,
    ]).toEqual([
      "icon-btn lobby-btn on",
      "true",
      "In the lobby. Click to take out",
    ]);
    const line = () => element("#friends .friend .game-line").textContent;
    expect(line()).toBe("Dust II3 : 1·lobby server");
    square.click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyMember", id: ID });

    shell.push(
      snapshot({
        friends: [
          friend({
            inLobby: true,
            casual: false,
            map: null,
            score: null,
            status: null,
          }),
        ],
      })
    );
    const join = button("#friends .friend [data-action=join]");
    expect(join.disabled).toBe(true);
    expect(line()).toBe("Not in CS2·not in casual");

    shell.push(snapshot({ friends: [friend()] }));
    element("#language-btn").click();
    expect(square.title).toBe("Добавить в лобби");
    expect(square.classList.contains("on")).toBe(false);
  });
});
