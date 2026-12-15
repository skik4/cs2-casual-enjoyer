// The CS2 launch in the state block (05 §10.4; design/components.md, "State block"): each
// phase with its capital line, title, sign, sentence and buttons, in both languages; where
// the keyboard goes; the block going back to the join once the launch ends. And the
// footer's "Waiting for CS2" with its link "Launch CS2", which offers the launch (05 §6).

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { JoinStatus, JoinView, LaunchView } from "../contract";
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

// eslint-disable-next-line @typescript-eslint/no-unnecessary-type-parameters -- the caller names the element it expects
function element<T extends HTMLElement = HTMLElement>(selector: string): T {
  const found = document.querySelector<T>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
}

const visible = (found: Element | null): boolean =>
  found !== null && !found.classList.contains("hidden");

/** What the block shows, as the user reads it; buttons in their order, with their look. */
function drawn() {
  const block = element("#state-block");
  const text = (selector: string) =>
    block.querySelector(selector)?.textContent ?? null;
  return {
    shown: visible(block),
    cap: text(".state-cap"),
    icon:
      (["spinner", "warning"] as const).find((name) =>
        visible(block.querySelector(`.state-${name}`))
      ) ?? null,
    title: text(".state-title"),
    sentence: text(".state-sentence"),
    buttons: [
      ...block.querySelectorAll<HTMLButtonElement>(
        ".state-buttons button[data-action]"
      ),
    ]
      .filter(visible)
      .map(
        (button) =>
          `${button.textContent} (${button.classList.contains("cancel-btn") ? "grey" : "join"})`
      ),
    steps: visible(block.querySelector(".steps")),
  };
}

function button(action: string): HTMLButtonElement {
  return element<HTMLButtonElement>(
    `#state-block button[data-action=${action}]`
  );
}

const launch = (
  phase: LaunchView["phase"],
  forJoin = true
): Partial<ReturnType<typeof snapshot>> => ({ launch: { phase, forJoin } });

function friendJoin(status: JoinStatus): JoinView {
  return { id: ID, kind: "friend", target: ID, name: null, status };
}

const KOLYA = friend({ name: "Kolya", map: "Dust II", score: "2 : 2" });

describe("the CS2 launch in the state block", () => {
  let shell: FakeShell;

  beforeEach(() => {
    shell = mount();
  });

  // spec: 05 §10.4, 03 §3, 05 §10.5
  it("draws each phase: the capital line CS2, the title with its sign, the sentence and the buttons, with no steps", () => {
    const cases: [LaunchView, ReturnType<typeof drawn>][] = [
      [
        { phase: "offer", forJoin: true },
        {
          shown: true,
          cap: "CS2",
          icon: null,
          title: "CS2 is not running",
          sentence: "The join starts once CS2's main menu has loaded.",
          buttons: ["Close (grey)", "Launch CS2 (join)"],
          steps: false,
        },
      ],
      [
        { phase: "offer", forJoin: false },
        {
          shown: true,
          cap: "CS2",
          icon: null,
          title: "Launch CS2?",
          sentence: "CS2 starts through Steam, without joining anyone.",
          buttons: ["Close (grey)", "Launch CS2 (join)"],
          steps: false,
        },
      ],
      [
        { phase: "launching", forJoin: true },
        {
          shown: true,
          cap: "CS2",
          icon: "spinner",
          title: "Launching CS2",
          sentence: "Waiting for CS2's main menu.",
          buttons: ["Close (grey)"],
          steps: false,
        },
      ],
      [
        { phase: "failed", forJoin: true },
        {
          shown: true,
          cap: "CS2",
          icon: "warning",
          title: "CS2 did not start",
          sentence: "CS2's main menu did not load. Steam must be running.",
          buttons: ["Close (grey)", "Retry (join)"],
          steps: false,
        },
      ],
      [
        { phase: "running", forJoin: false },
        {
          shown: true,
          cap: "CS2",
          icon: null,
          title: "CS2 is already running",
          sentence:
            "Steam shows CS2 running. Waiting for the game to answer: it is usually still loading.",
          buttons: ["Close (grey)"],
          steps: false,
        },
      ],
    ];
    for (const [view, expected] of cases) {
      shell.push(snapshot({ launch: view }));
      expect(
        drawn(),
        `${view.phase}, for a join: ${String(view.forJoin)}`
      ).toEqual(expected);
    }
    // The overlay and its hints are gone.
    expect(document.querySelector("[class*=cs2-launch]")).toBeNull();
    expect(
      element(".state-spinner").classList.contains("loading-spinner")
    ).toBe(true);
  });

  // spec: 05 §10.4, 07 I2
  it("says the same in Russian, as the design words it, and redraws at a language switch", () => {
    shell.push(snapshot({ language: "ru", ...launch("launching") }));
    setLanguage("ru");
    const cases: [LaunchView, string, string, string[]][] = [
      [
        { phase: "offer", forJoin: true },
        "CS2 не запущен",
        "Подключение начнётся после загрузки главного меню CS2.",
        ["Закрыть (grey)", "Запустить CS2 (join)"],
      ],
      [
        { phase: "offer", forJoin: false },
        "Запустить CS2?",
        "CS2 запускается через Steam, без подключения к кому-либо.",
        ["Закрыть (grey)", "Запустить CS2 (join)"],
      ],
      [
        { phase: "launching", forJoin: true },
        "Запуск CS2",
        "Ожидание главного меню CS2.",
        ["Закрыть (grey)"],
      ],
      [
        { phase: "failed", forJoin: true },
        "CS2 не запустился",
        "Главное меню CS2 не загрузилось. Steam должен быть запущен.",
        ["Закрыть (grey)", "Повторить (join)"],
      ],
      [
        { phase: "running", forJoin: false },
        "CS2 уже запущен",
        "Steam показывает CS2 запущенным. Ожидание ответа игры: обычно она ещё загружается.",
        ["Закрыть (grey)"],
      ],
    ];
    for (const [view, title, sentence, buttons] of cases) {
      shell.push(snapshot({ language: "ru", launch: view }));
      const now = drawn();
      expect(now.cap, view.phase).toBe("CS2");
      expect(now.title, view.phase).toBe(title);
      expect(now.sentence, view.phase).toBe(sentence);
      expect(now.buttons, view.phase).toEqual(buttons);
    }
    // PR #16 item 4: a switch with a phase up draws it again in the other language.
    element("#language-btn").click();
    expect(drawn().title).toBe("CS2 is already running");
    expect(drawn().buttons).toEqual(["Close (grey)"]);
  });

  // spec: 03 §3, 05 §10.4, 05 §10.5
  it("answers the core with its buttons: Launch CS2 and Retry launch, Close closes, and a hidden button does nothing", () => {
    shell.push(snapshot(launch("offer")));
    button("launch").click();
    expect(shell.sent.at(-1)).toEqual({ type: "launch" });
    button("close").click();
    expect(shell.sent.at(-1)).toEqual({ type: "closeLaunch" });
    shell.push(snapshot(launch("failed")));
    button("launch").click();
    expect(shell.sent.at(-1)).toEqual({ type: "launch" });
    // CS2 running: Close stands alone, and the hidden Launch does nothing, even clicked
    // from code; neither does a join's Cancel the launch hides.
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "waiting" }],
        joins: [friendJoin("waiting")],
        ...launch("running", false),
      })
    );
    const sent = shell.sent.length;
    button("launch").click();
    button("cancel").click();
    expect(shell.sent.length).toBe(sent);
    button("close").click();
    expect(shell.sent.at(-1)).toEqual({ type: "closeLaunch" });
  });

  // spec: 03 §3, 03 §11
  it("takes the block from a join while a phase shows, and gives it back once the launch ends", () => {
    const joined = {
      friends: [{ ...KOLYA, join: "waiting" as const }],
      joins: [friendJoin("waiting")],
    };
    shell.push(snapshot(joined));
    expect(drawn().title).toBe("Kolya");
    // The footer's offer while a join runs: the launch takes the block.
    shell.push(snapshot({ ...joined, ...launch("offer", false) }));
    expect(drawn()).toMatchObject({
      cap: "CS2",
      title: "Launch CS2?",
      buttons: ["Close (grey)", "Launch CS2 (join)"],
      steps: false,
    });
    shell.push(snapshot(joined));
    expect(drawn()).toEqual({
      shown: true,
      cap: "Joining",
      icon: null,
      title: "Kolya",
      sentence: "Waiting for a free slot on the server: Dust II, 2 : 2.",
      buttons: ["Cancel (grey)"],
      steps: true,
    });
    // A join waiting for CS2: the launch reaches the menu and the join starts.
    shell.push(snapshot({ friends: [KOLYA], ...launch("launching") }));
    expect(drawn().icon).toBe("spinner");
    shell.push(snapshot(joined));
    expect(drawn().title).toBe("Kolya");
    expect(drawn().icon).toBeNull();
    // The launch was all the block had to say: the lobby is back.
    shell.push(snapshot(launch("running", false)));
    shell.push(snapshot());
    expect(drawn().cap, "the lobby is back").toBe("Lobby");
  });

  // spec: 03 §3, 05 §10.4
  it("Close drops the join that waited for CS2: no join starts, and the lobby is back", () => {
    shell.push(snapshot({ friends: [KOLYA] }));
    element("#friends .friend [data-action=join]").click();
    expect(shell.sent.at(-1)).toEqual({
      type: "join",
      target: { kind: "friend", id: ID },
    });
    // CS2 is closed: the core offers the launch for the join.
    shell.push(snapshot({ friends: [KOLYA], ...launch("offer") }));
    expect(drawn().title).toBe("CS2 is not running");
    button("close").click();
    expect(shell.sent.at(-1)).toEqual({ type: "closeLaunch" });
    // The core drops the join with the offer (core/src/app/joining.rs).
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(drawn().cap, "the lobby is back").toBe("Lobby");
    expect(
      element("#friends .friend [data-action=join]").textContent,
      "the row can be joined again"
    ).toBe("Join");
    expect(shell.sent.filter((input) => input.type === "join")).toHaveLength(1);
  });

  // spec: 05 §10.4, 05 §10.5
  it("gives the keyboard to the first enabled button as the block switches to a phase, and back once the launch ends", () => {
    shell.push(snapshot({ friends: [KOLYA] }));
    const join = element("#friends .friend [data-action=join]");
    join.focus();
    shell.push(snapshot({ friends: [KOLYA], ...launch("offer") }));
    expect(document.activeElement, "Close comes first").toBe(button("close"));
    // Launch pressed by the keyboard: its button goes, and Close keeps the keyboard.
    button("launch").focus();
    shell.push(snapshot({ friends: [KOLYA], ...launch("launching") }));
    expect(document.activeElement).toBe(button("close"));
    shell.push(snapshot({ friends: [KOLYA], ...launch("failed") }));
    expect(document.activeElement).toBe(button("close"));
    // A snapshot that changes no phase moves nothing.
    button("launch").focus();
    shell.push(snapshot({ friends: [KOLYA], ...launch("failed") }));
    expect(document.activeElement).toBe(button("launch"));
    // CS2's menu: the join starts, and the keyboard is back on its row, now Cancel.
    shell.push(
      snapshot({
        friends: [{ ...KOLYA, join: "waiting" }],
        joins: [friendJoin("waiting")],
      })
    );
    expect(document.activeElement).toBe(join);
    expect(join.textContent).toBe("Cancel");
  });

  // spec: 05 §10.4, 05 §10.5
  it("leaves the keyboard where the user took it: the block covers nothing", () => {
    shell.push(snapshot({ friends: [KOLYA] }));
    element("#friends .friend [data-action=join]").focus();
    shell.push(snapshot({ friends: [KOLYA], ...launch("offer") }));
    shell.push(snapshot({ friends: [KOLYA], ...launch("launching") }));
    const filter = element<HTMLInputElement>("#friend-filter-input");
    filter.focus();
    shell.push(snapshot({ friends: [KOLYA], ...launch("failed") }));
    expect(document.activeElement, "a later phase").toBe(filter);
    shell.push(snapshot({ friends: [KOLYA] }));
    expect(document.activeElement, "the launch's end").toBe(filter);
  });

  // spec: 07 L7, 05 §10.4
  it("stays the one live status region, its elements kept through the phases", () => {
    const block = element("#state-block");
    shell.push(snapshot(launch("offer")));
    const title = block.querySelector(".state-title");
    const close = button("close");
    for (const phase of ["launching", "failed", "running"] as const) {
      shell.push(snapshot(launch(phase)));
      expect(block.querySelector(".state-title"), phase).toBe(title);
      expect(button("close"), phase).toBe(close);
    }
    expect(block.getAttribute("role")).toBe("status");
    expect(block.getAttribute("aria-live")).toBe("polite");
    expect(document.querySelectorAll("[role=status][aria-live]")).toHaveLength(
      1
    );
  });
});

describe("the footer's GSI status", () => {
  let shell: FakeShell;

  beforeEach(() => {
    shell = mount();
  });

  const offers = () =>
    shell.sent.filter((input) => input.type === "offerLaunch").length;

  function key(target: HTMLElement, type: string, init: KeyboardEventInit) {
    const event = new KeyboardEvent(type, {
      bubbles: true,
      cancelable: true,
      ...init,
    });
    target.dispatchEvent(event);
    return event;
  }

  // spec: 05 §6, 07 L8
  it("follows Waiting for CS2 with the link Launch CS2, which offers the launch by click or key; no key reaches the page", () => {
    shell.push(snapshot({ gsi: "waiting" }));
    const status = element("#gsi-status");
    const link = element<HTMLButtonElement>("#gsi-launch-link");
    expect(element("#gsi-status-label").textContent).toBe("Waiting for CS2");
    expect(link.textContent).toBe("Launch CS2");
    expect(visible(link)).toBe(true);
    expect(link.tagName, "a control of its own").toBe("BUTTON");
    expect(link.classList.contains("link-btn"), "the app's link look").toBe(
      true
    );
    // The label itself is plain text: no button, out of the Tab order.
    expect(status.hasAttribute("role")).toBe(false);
    expect(status.hasAttribute("tabindex")).toBe(false);
    expect(status.title).toBe(
      "CS2 Game State Integration is set up and connects when CS2 starts."
    );
    status.click();
    expect(offers(), "the label offers nothing").toBe(0);
    link.click();
    expect(offers()).toBe(1);
    expect(key(link, "keydown", { key: "Enter" }).defaultPrevented).toBe(true);
    expect(offers()).toBe(2);
    expect(
      key(link, "keydown", { key: "Enter", repeat: true }).defaultPrevented
    ).toBe(true);
    expect(offers(), "no auto-repeat").toBe(2);
    expect(key(link, "keydown", { key: " " }).defaultPrevented).toBe(true);
    expect(offers(), "Space acts on key up").toBe(2);
    expect(key(link, "keyup", { key: " " }).defaultPrevented).toBe(true);
    expect(offers()).toBe(3);
  });

  // spec: 05 §6, 07 L8
  it("keeps every other state plain text, with no link to press", () => {
    for (const [state, label] of [
      ["active", "CS2 connected"],
      ["restart", "Restart CS2"],
      ["otherAccount", "CS2 on another account"],
      ["unavailable", "GSI off"],
      ["error", "GSI error"],
    ] as const) {
      shell.push(snapshot({ gsi: state }));
      const link = element<HTMLButtonElement>("#gsi-launch-link");
      expect(element("#gsi-status-label").textContent, state).toBe(label);
      expect(visible(link), state).toBe(false);
      expect(link.disabled, state).toBe(true);
      link.click();
      key(link, "keydown", { key: "Enter" });
      key(link, "keyup", { key: " " });
      expect(offers(), state).toBe(0);
    }
  });

  // spec: 05 §6, 07 I2
  it("says Ожидание CS2 and Запустить CS2 in Russian", () => {
    shell.push(snapshot({ gsi: "waiting", language: "ru" }));
    setLanguage("ru");
    expect(element("#gsi-status-label").textContent).toBe("Ожидание CS2");
    expect(element("#gsi-launch-link").textContent).toBe("Запустить CS2");
    shell.push(snapshot({ gsi: "restart", language: "ru" }));
    expect(element("#gsi-status-label").textContent).toBe(
      "Нужен перезапуск CS2"
    );
  });

  // spec: 05 §10.5, 05 §6
  it("reads as busy while the core asks whether CS2 runs, then opens the offer it answers with", () => {
    shell.push(snapshot({ gsi: "waiting", launchOfferBusy: true }));
    const link = element<HTMLButtonElement>("#gsi-launch-link");
    expect(link.getAttribute("aria-busy")).toBe("true");
    link.focus();
    link.click();
    expect(offers(), "a second press asks nothing").toBe(0);
    // CS2 runs already: Close alone takes the keyboard.
    shell.push(snapshot({ gsi: "waiting", ...launch("running", false) }));
    expect(link.getAttribute("aria-busy")).toBe("false");
    expect(drawn().title).toBe("CS2 is already running");
    expect(drawn().buttons).toEqual(["Close (grey)"]);
    expect(document.activeElement).toBe(button("close"));
    // Close: the offer goes, and the keyboard is back on the link.
    shell.push(snapshot({ gsi: "waiting" }));
    expect(drawn().cap, "the lobby is back").toBe("Lobby");
    expect(document.activeElement).toBe(link);
    link.click();
    expect(offers()).toBe(1);
  });
});
