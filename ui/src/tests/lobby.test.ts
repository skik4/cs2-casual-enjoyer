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
      ...block.querySelectorAll<HTMLButtonElement>(
        ".state-buttons button[data-action]"
      ),
    ]
      .filter(visible)
      .map(
        (button) => `${button.textContent}${button.disabled ? " (off)" : ""}`
      ),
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
  it("is set up with its maps and members and Start search, its check box gone to the settings", () => {
    shell.push(withLobby());
    expect(drawn()).toEqual({
      cap: "Lobby",
      title: "Dust II",
      sentence: "Members: Misha and Kolya. Only Dust II servers are searched.",
      classes: ["step", "step", "step"],
      buttons: ["Start search"],
    });
    expect(
      element("#state-block").querySelector(".state-top [role=checkbox]")
    ).toBeNull();
    element("#state-block button[data-action=lobbyStart]").click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyStart" });
    // Without members, the lone sentence; without a map, or beside a plain join, Start is
    // off (09 LB-1, LB-9).
    shell.push(withLobby({ members: [], canStart: false, maps: [] }));
    expect(drawn()).toMatchObject({
      sentence: "No members: any  server with a free slot.",
      buttons: ["Start search (off)"],
    });
  });

  // spec: 09 LB-3, 09 LB-8, 09 LB-13, 09 LB-16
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
        "Lobby server: Dust II, 3 : 1, full. Moving once a slot opens.",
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
  it("gives the block to a plain join, which says nothing of the lobby", () => {
    shell.push(
      withLobby(
        { canStart: false },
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
      sentence: "Waiting for a free slot on the server: Dust II, 3 : 1.",
      buttons: ["Cancel"],
    });
  });

  // spec: 09 LB-9
  it("turns Join off on every row while the search runs, the tooltip saying why", () => {
    const other = "76561198000000099";
    shell.push(
      withLobby(
        { ...RUNNING, state: { kind: "waitingNoServer" } },
        {
          friends: [
            friend({ name: "Kolya" }),
            friend({ steamId: other, name: "Misha", lobbyServer: true }),
          ],
        }
      )
    );
    const joins = [
      ...document.querySelectorAll<HTMLButtonElement>(
        "#friends [data-action=join]"
      ),
    ];
    expect(joins.map((join) => [join.disabled, join.title])).toEqual([
      [true, "Joins from the lists are off while the lobby searches"],
      [true, "Joins from the lists are off while the lobby searches"],
    ]);
    joins[0]?.click();
    expect(shell.sent.some((input) => input.type === "join")).toBe(false);
    // The names stay in the main colour, and the lobby server is still named.
    expect(document.querySelectorAll("#friends .friend.off").length).toBe(0);
    expect(
      element("#friends .friend:last-child .game-line .row-reason").textContent
    ).toBe("lobby server");

    // Stopped: Join again.
    shell.push(withLobby({}, { friends: [friend({ name: "Kolya" })] }));
    const join = button("#friends [data-action=join]");
    expect([join.disabled, join.title]).toEqual([false, ""]);

    // In Russian, after the language button.
    shell.push(
      withLobby(
        { ...RUNNING, state: { kind: "waitingNoServer" } },
        { friends: [friend({ name: "Kolya" })] }
      )
    );
    element("#language-btn").click();
    expect(button("#friends [data-action=join]").title).toBe(
      "Подключение из списков недоступно, пока идёт поиск лобби"
    );
  });
});

describe("the search's settings", () => {
  /** The rows as the user reads them: label, sentence, checked. */
  function settings() {
    return [
      ...document.querySelectorAll<HTMLElement>("#settings .setting-row"),
    ].map((row) => [
      row.querySelector(".setting-label")?.textContent,
      row.querySelector(".setting-sub")?.textContent,
      row.getAttribute("aria-checked"),
    ]);
  }

  // spec: 02 AP-8, 09 LB-8, 09 LB-6, 04 §8.4
  it("lists the three check boxes with their sentences, checked as the core says", () => {
    shell.push(withLobby());
    expect(element("#settings").closest("#account-view")).not.toBeNull();
    // Settings' section "Search" (owner, 2026-12-15).
    expect(element("#settings .section-head").textContent.trim()).toBe(
      "Search"
    );
    expect(settings()).toEqual([
      [
        "Pause in the menu",
        "After leaving a match for the main menu, the lobby's search joins nothing until the next casual match or Start search.",
        "false",
      ],
      [
        "Prime only",
        "Lists and joins by map only servers where a player with a sign of Prime is seen. No proof that the server is all Prime.",
        "false",
      ],
      [
        "Wait on another server",
        "While the lobby server is full, the search plays on another server of a lobby map and moves over once a slot opens.",
        "true",
      ],
    ]);
    for (const box of document.querySelectorAll("#settings .setting-row"))
      expect(box.getAttribute("role")).toBe("checkbox");
    // Neither the Servers tab nor the state block keeps the lobby's check box; the
    // block's "Not Prime" belongs to the current or last server (04 §8.6).
    expect(document.querySelector(".view-tools [role=checkbox]")).toBeNull();
    expect(
      document.querySelector("#state-block .state-top [role=checkbox]")
    ).toBeNull();
  });

  // spec: 02 AP-8, 09 LB-8
  it("asks the core to turn a box over, and follows what the core answers", () => {
    shell.push(withLobby());
    element("#setting-pause-in-menu").click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyPauseInMenu", on: true });
    expect(element("#setting-pause-in-menu").getAttribute("aria-checked")).toBe(
      "false"
    );
    element("#setting-prime-only").click();
    expect(shell.sent.at(-1)).toEqual({ type: "setPrimeOnly", on: true });
    element("#setting-wait-elsewhere").click();
    expect(shell.sent.at(-1)).toEqual({
      type: "lobbyWaitElsewhere",
      on: false,
    });

    const answered = withLobby({ pauseInMenu: true, waitElsewhere: false });
    shell.push({ ...answered, maps: { ...answered.maps, primeOnly: true } });
    expect(settings().map((row) => row[2])).toEqual(["true", "true", "false"]);
    element("#setting-pause-in-menu").click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyPauseInMenu", on: false });
  });

  // spec: 02 AP-8, 07 I2
  it("speaks Russian, impersonally", () => {
    shell.push(withLobby({}, { language: "ru" }));
    expect(element("#settings .section-head").textContent.trim()).toBe("Поиск");
    expect(settings().map((row) => row[0])).toEqual([
      "Пауза в меню",
      "Только Prime",
      "Ждать на другом сервере",
    ]);
    expect(settings()[0]?.[1]).toBe(
      "Если выйти из матча в главное меню, поиск лобби никуда не подключает до следующего матча в обычке или до кнопки «Начать поиск»."
    );
  });
});

describe("the lobby's maps", () => {
  const CHIPS = [
    { map: "de_cbble", label: "Cobblestone", on: false, gone: false },
    { map: "de_dust2", label: "Dust II", on: true, gone: false },
    { map: "de_thera", label: "Thera", on: false, gone: true },
  ];

  function link(): HTMLButtonElement {
    return button("#state-block [data-action=editMaps]");
  }

  function boxes(): HTMLButtonElement[] {
    return [
      ...document.querySelectorAll<HTMLButtonElement>(
        "#lobby-maps-grid [data-lobby-map]"
      ),
    ];
  }

  // spec: 09 LB-16, 09 LB-1
  it("opens the lobby maps window from Change maps, saves each tick at once, and closes back to the link", () => {
    shell.push(withLobby({ chips: CHIPS }));
    expect(visible(link())).toBe(true);
    expect(link().textContent).toBe("Change maps");
    expect(visible(document.getElementById("lobby-maps"))).toBe(false);
    link().focus();
    link().click();
    expect(visible(document.getElementById("lobby-maps"))).toBe(true);
    expect(visible(document.getElementById("lobby-maps-shade"))).toBe(true);
    expect(element("#lobby-maps-title").textContent).toBe("Lobby maps");
    expect(element(".lobby-maps-hint").textContent).toBe(
      "Only servers of the checked maps are searched. With no map checked, the search does not start."
    );
    expect(
      boxes().map((box) => [box.textContent, box.getAttribute("aria-checked")])
    ).toEqual([
      ["Cobblestone", "false"],
      ["Dust II", "true"],
      ["Theranot in casual", "true"],
    ]);
    // The keyboard goes into the window.
    expect(document.activeElement).toBe(boxes()[0]);
    boxes()[0]?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyMap", map: "de_cbble" });
    // Done closes it, the keyboard back on the link.
    element("#lobby-maps-done").click();
    expect(visible(document.getElementById("lobby-maps"))).toBe(false);
    expect(document.activeElement).toBe(link());
    // Tab goes round the window's own controls: Done, then the first map again.
    link().click();
    element("#lobby-maps-done").focus();
    const tab = new KeyboardEvent("keydown", {
      key: "Tab",
      bubbles: true,
      cancelable: true,
    });
    document.activeElement?.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(boxes()[0]);
    // Shift+Tab from the first map goes round to Done.
    document.activeElement?.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Tab",
        shiftKey: true,
        bubbles: true,
      })
    );
    expect(document.activeElement).toBe(element("#lobby-maps-done"));
    // With the keyboard outside the window, Tab brings it back in.
    (document.activeElement as HTMLElement | null)?.blur();
    document.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Tab", bubbles: true })
    );
    expect(document.activeElement).toBe(boxes()[0]);
    // Esc, wherever the focus is, and a click on the dimmed window close it too.
    (document.activeElement as HTMLElement | null)?.blur();
    document.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true })
    );
    expect(visible(document.getElementById("lobby-maps"))).toBe(false);
    link().click();
    element("#lobby-maps-shade").click();
    expect(visible(document.getElementById("lobby-maps"))).toBe(false);
  });

  // spec: 09 LB-16
  it("unchecks every map of the lobby with Uncheck all, the gone ones too", () => {
    shell.push(withLobby({ chips: CHIPS }));
    link().click();
    const before = shell.sent.length;
    element("#lobby-maps-clear").click();
    // One input, not a toggle per map from a snapshot that may be old.
    expect(shell.sent.slice(before)).toEqual([{ type: "lobbyClearMaps" }]);
  });

  // spec: 09 LB-16
  it("checks every casual map with Check all, beside Uncheck all", () => {
    shell.push(withLobby({ chips: CHIPS }));
    link().click();
    expect(element("#lobby-maps-all").textContent.trim()).toBe("Check all");
    expect(element("#lobby-maps-all").nextElementSibling?.id).toBe(
      "lobby-maps-clear"
    );
    const before = shell.sent.length;
    element("#lobby-maps-all").click();
    // One input, as Uncheck all.
    expect(shell.sent.slice(before)).toEqual([{ type: "lobbyCheckAllMaps" }]);
    element("#language-btn").click();
    expect(element("#lobby-maps-all").textContent.trim()).toBe("Отметить все");
  });

  // spec: 09 LB-16
  it("closes with its link when a join, the CS2 launch or the setup takes the block", () => {
    // The setup turns the link off: the window closes, the keyboard leaves it.
    shell.push(withLobby({ chips: CHIPS }));
    link().click();
    expect(visible(document.getElementById("lobby-maps"))).toBe(true);
    const base = snapshot();
    shell.push(
      withLobby(
        { chips: CHIPS },
        { account: { ...base.account, panel: "setup" } }
      )
    );
    expect(visible(document.getElementById("lobby-maps"))).toBe(false);
    expect(
      document.getElementById("lobby-maps")?.contains(document.activeElement)
    ).toBe(false);
    // The launch takes the block: the window closes and the launch has the keyboard.
    shell.push(withLobby({ chips: CHIPS }));
    link().click();
    expect(visible(document.getElementById("lobby-maps"))).toBe(true);
    shell.push(
      withLobby(
        { chips: CHIPS },
        { launch: { phase: "offer", forJoin: false } }
      )
    );
    expect(visible(document.getElementById("lobby-maps"))).toBe(false);
    expect(visible(document.getElementById("lobby-maps-shade"))).toBe(false);
    // The launch's first button has the keyboard, not a box of the hidden window.
    expect(document.activeElement?.getAttribute("data-action")).toBe("close");
  });

  // spec: 09 LB-14
  it("puts a map that left the rotation after the others, checked, with not in casual, and a click takes it out", () => {
    shell.push(withLobby({ chips: CHIPS }));
    link().click();
    const gone = boxes()[2];
    expect(gone?.classList.contains("gone")).toBe(true);
    expect(gone?.querySelector(".lobby-map-gone")?.textContent).toBe(
      "not in casual"
    );
    gone?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyMap", map: "de_thera" });
  });

  // spec: 09 LB-16
  it("has Change maps in the lobby's states, off with its reason before the key or any map, and no chips row", () => {
    /** The link as the user meets it: shown, followed, and why not. */
    const state = () => [visible(link()), !link().disabled, link().title];
    // Before any map is known there is nothing to choose from: shown off (09 LB-16).
    shell.push(withLobby({ chips: [] }));
    expect(state(), "with no map to choose from").toEqual([
      true,
      false,
      "Casual's maps are not known yet.",
    ]);
    shell.push(withLobby({ chips: CHIPS }));
    expect(state()).toEqual([true, true, ""]);
    expect(document.querySelector(".lobby-chips, .chip")).toBeNull();
    shell.push(withLobby({ chips: CHIPS, running: true }));
    expect(visible(link()), "while the search runs").toBe(true);
    // A plain join, the CS2 launch and the setup have no link.
    shell.push(
      withLobby(
        { chips: CHIPS },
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
    expect(visible(link()), "during a join").toBe(false);
    shell.push(
      withLobby(
        { chips: CHIPS },
        { launch: { phase: "offer", forJoin: false } }
      )
    );
    expect(visible(link()), "during the CS2 launch").toBe(false);
    const base = snapshot();
    shell.push(
      withLobby(
        { chips: CHIPS },
        { account: { ...base.account, panel: "setup" } }
      )
    );
    expect(state(), "before the key").toEqual([
      true,
      false,
      "The lobby's maps are chosen once the friends list has loaded.",
    ]);
  });

  // spec: 09 LB-16, 07 I2
  it("speaks Russian in the window", () => {
    shell.push(withLobby({ chips: [] }, { language: "ru" }));
    expect(link().title).toBe("Карты обычки пока не известны.");
    const base = snapshot();
    shell.push(
      withLobby(
        { chips: CHIPS },
        { language: "ru", account: { ...base.account, panel: "setup" } }
      )
    );
    expect(link().title).toBe(
      "Карты лобби выбираются после загрузки списка друзей."
    );
    shell.push(withLobby({ chips: CHIPS }, { language: "ru" }));
    expect(link().textContent).toBe("Изменить карты");
    link().click();
    expect(element("#lobby-maps-title").textContent).toBe("Карты лобби");
    expect(element(".lobby-maps-hint").textContent).toBe(
      "Поиск идёт только по серверам выбранных карт. Без выбранной карты поиск не начинается."
    );
    expect(element("#lobby-maps-clear").textContent).toBe("Снять все");
    expect(element("#lobby-maps-done").textContent).toBe("Готово");
    expect(boxes()[2]?.textContent).toBe("Theraнет в обычке");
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
    // The friend's word follows where they play with no dot (02 §13).
    const line = () =>
      [...element("#friends .friend .game-line").children]
        .map((part) => part.textContent)
        .join(" ");
    expect(line()).toBe("Dust II·3 : 1 lobby server");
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
    expect(line()).toBe("Not in CS2 not in casual");

    shell.push(snapshot({ friends: [friend()] }));
    element("#language-btn").click();
    expect(square.title).toBe("Добавить в лобби");
    expect(square.classList.contains("on")).toBe(false);
  });
});
