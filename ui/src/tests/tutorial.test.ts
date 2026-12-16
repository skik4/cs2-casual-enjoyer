import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import { setLanguage } from "../i18n";
import {
  MOCK_FRIEND,
  MOCK_JOIN_PHASE_MS,
  placeCard,
  roomScroll,
} from "../views/tutorial";
import { FakeShell, friend, snapshot } from "./fixtures";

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

/** A lobby set up on two maps, with a member, so every lobby step has its target. */
const LOBBY = {
  ...snapshot().lobby,
  chips: [
    { map: "de_cbble", label: "Cobblestone", on: false, gone: false },
    { map: "de_dust2", label: "Dust II", on: true, gone: false },
  ],
  maps: ["Dust II"],
  members: ["Misha"],
  canStart: true,
};

/** A target by its id, else its action, else its first class. */
function targetName(target: Element): string | null {
  if (target.id !== "") return target.id;
  return (
    target.getAttribute("data-action") ?? target.className.split(" ")[0] ?? null
  );
}

function counter(): string | null | undefined {
  return document.querySelector(".tutorial-step-counter")?.textContent;
}

function el(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
}

function key(name: string): void {
  document.dispatchEvent(
    new KeyboardEvent("keydown", { key: name, bubbles: true })
  );
}

describe("the tutorial's card", () => {
  const card = { width: 504, height: 200 };
  const view = { width: 850, height: 900 };

  // spec: 07 T3
  it("scrolls the target's page to make room under or over a target the card would cover, as far as the page goes", () => {
    const page = { top: 40, scrollTop: 100, scrollMax: 300 };
    // A Settings section of 240 under a card of 334, in a window 800 high.
    const section = { top: 312, bottom: 552 };
    expect(roomScroll(section, 334, 800, page)).toBe(116);
    // A fraction short scrolls a whole pixel.
    expect(roomScroll({ top: 295.5, bottom: 535.56 }, 334.75, 900, page)).toBe(
      1
    );
    // No room to scroll down: up, so the card fits over it.
    expect(
      roomScroll({ top: 300, bottom: 540 }, 334, 800, {
        ...page,
        scrollMax: 150,
      })
    ).toBe(-64);
    // A card that fits already leaves the page as it is.
    expect(roomScroll({ top: 60, bottom: 90 }, 334, 800, page)).toBe(0);
    expect(roomScroll({ top: 600, bottom: 630 }, 334, 800, page)).toBe(0);
    // Not so far that the top of a zone's ring goes under the page's edge.
    expect(
      roomScroll({ top: 258, bottom: 650 }, 334, 800, {
        top: 40,
        scrollTop: 0,
        scrollMax: 300,
      })
    ).toBe(0);
    // Neither way has room: nothing.
    expect(
      roomScroll(section, 334, 800, { top: 40, scrollTop: 0, scrollMax: 50 })
    ).toBe(0);
  });

  // spec: 07 T3
  it("goes below its target, else above, else beside, and centres with none", () => {
    const at = (top: number, left = 300) => new DOMRect(left, top, 100, 30);
    expect(placeCard(at(100), card, view).top).toBe(140);
    expect(placeCard(at(800), card, view).top).toBe(590);
    expect(placeCard(at(300), card, view, true).top).toBe(90);
    expect(placeCard(null, card, view)).toEqual({ left: 173, top: 350 });
    const tall = { width: 504, height: 880 };
    expect(
      placeCard(new DOMRect(20, 400, 100, 30), { ...tall, width: 200 }, view)
        .left
    ).toBe(130);
    // A target near the side rail: the card keeps 20 from the rail, not from the edge.
    const link = new DOMRect(134, 48, 83, 19);
    expect(placeCard(link, card, view).left).toBe(20);
    expect(placeCard(link, card, view, false, 56)).toEqual({
      left: 76,
      top: 77,
    });
    // Beside, to the left, only where the rail leaves room: else centred.
    const narrow = { width: 200, height: 880 };
    const right = new DOMRect(620, 400, 100, 30);
    expect(placeCard(right, narrow, { width: 850, height: 900 }).left).toBe(
      410
    );
    expect(
      placeCard(right, narrow, { width: 850, height: 900 }, false, 400).left
    ).toBe(570);
  });
});

describe("the tutorial", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    ({ shell, app } = mount());
  });

  afterEach(() => {
    app.tutorial.stop();
  });

  // spec: 07 T2, 07 T7
  it("starts by itself until it was finished or skipped, and tells the core", () => {
    shell.push(snapshot({ tutorialDone: false }));
    expect(counter()).toBe("1 of 14");
    expect(shell.sent).toContainEqual({ type: "tutorial", running: true });
  });

  // spec: 07 T2
  it("does not start by itself once done", () => {
    shell.push(snapshot({ tutorialDone: true }));
    expect(counter()).toBeUndefined();
  });

  // spec: 07 T1, 07 T8, 07 §5
  it("walks with the arrows, leaves Enter and Backspace to the page, stops with Esc, and a second start does nothing", () => {
    shell.push(snapshot());
    app.tutorial.start();
    app.tutorial.start();
    expect(
      shell.sent.filter((input) => input.type === "tutorial")
    ).toHaveLength(1);
    key("ArrowRight");
    expect(counter()).toBe("2 of 14");
    key("ArrowLeft");
    expect(counter()).toBe("1 of 14");
    // Enter and Backspace are no longer the tutorial's: Enter reaches the page.
    const enter = new KeyboardEvent("keydown", {
      key: "Enter",
      bubbles: true,
      cancelable: true,
    });
    document.dispatchEvent(enter);
    expect(enter.defaultPrevented).toBe(false);
    expect(counter()).toBe("1 of 14");
    key("ArrowRight");
    key("Backspace");
    expect(counter()).toBe("2 of 14");
    // A held arrow walks one step; Alt with an arrow is the browser's.
    for (const init of [{ repeat: true }, { altKey: true }])
      document.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "ArrowLeft",
          bubbles: true,
          ...init,
        })
      );
    expect(counter()).toBe("2 of 14");
    key("ArrowLeft");
    expect(counter()).toBe("1 of 14");
    // Typing in a field keeps its keys.
    const field = document.querySelector<HTMLInputElement>("input");
    expect(field).not.toBeNull();
    field?.dispatchEvent(
      new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true })
    );
    expect(counter()).toBe("1 of 14");
    key("Escape");
    expect(counter()).toBeUndefined();
    expect(
      shell.sent.filter((input) => input.type === "tutorial").at(-1)
    ).toEqual({ type: "tutorial", running: false });
  });

  // spec: 07 T1, 07 T4, 07 T8, 07 §5
  it("walks the fourteen steps on their tabs, outlining each target, and leaves Friends at its end", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    // The core opens the setup for editing, as the start asks it to (07 T1).
    const base = snapshot();
    shell.push(
      snapshot({ lobby: LOBBY, account: { ...base.account, panel: "editing" } })
    );
    const steps: [string, string, string | null][] = [];
    for (let step = 1; step <= 14; step += 1) {
      const target = document.querySelector(".tutorial-highlight");
      steps.push([
        document.querySelector(".tutorial-title")?.textContent ?? "",
        app.currentView(),
        target ? targetName(target) : null,
      ]);
      if (step < 14) key("ArrowRight");
    }
    expect(steps).toEqual([
      ["Casual Enjoyer", "account", null],
      ["Steam API key", "account", "account-steps"],
      ["Friends", "account", "update-friends-btn"],
      ["Join", "friends", "join"],
      ["The lobby", "friends", "lobby"],
      ["Lobby maps", "friends", "editMaps"],
      ["Start search", "friends", "lobbyStart"],
      ["Join on a lobby map", "friends", "joinOnMaps"],
      ["Steps", "friends", "steps"],
      ["Error dialogs", "friends", null],
      ["Search settings", "account", "settings"],
      ["Player sources", "account", "sources-section"],
      ["Custom friends", "account", "custom-section"],
      ["Done", "friends", null],
    ]);
    expect(
      [...document.querySelectorAll(".tutorial-controls button")].map(
        (button) => button.textContent
      )
    ).toEqual(["Skip", "Back", "Done"]);
    // The keys line: each key a cap, the arrows drawn and named, then its word.
    expect(
      [...document.querySelectorAll(".tutorial-keys > span")].map(
        (part) =>
          part.querySelector("[role=img]")?.getAttribute("aria-label") ??
          part.textContent
      )
    ).toEqual(["Left arrow", "back", "Right arrow", "next", "Esc", "skip"]);
    expect(document.querySelectorAll(".tutorial-keys .key-cap")).toHaveLength(
      3
    );
    // The last step names the question mark at the rail's foot.
    expect(document.querySelector(".tutorial-content")?.textContent).toContain(
      "You can open the tutorial again from the question mark at the foot of the side rail."
    );
    // Enter on the last step no longer finishes; the right arrow does (07 T8).
    key("Enter");
    expect(counter()).toBe("14 of 14");
    key("ArrowRight");
    expect(counter()).toBeUndefined();
    expect(app.currentView()).toBe("friends");
  });

  // spec: 07 T8, 02 AP-1
  it("leaves Settings open at its end while the account still needs its setup", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        account: { ...base.account, panel: "setup" },
        tutorialDone: false,
      })
    );
    expect(counter()).toBe("1 of 14");
    for (let step = 1; step <= 3; step += 1) key("ArrowRight");
    expect(app.currentView()).toBe("friends");
    key("Escape");
    expect(app.currentView()).toBe("account");
  });

  // spec: 07 §5, 09 LB-16
  it("points step 6 at Change maps shown off on a first start, before the key", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        lobby: LOBBY,
        account: { ...base.account, panel: "setup" },
        tutorialDone: false,
      })
    );
    expect(counter()).toBe("1 of 14");
    for (let step = 1; step < 6; step += 1) key("ArrowRight");
    expect(counter()).toBe("6 of 14");
    const target = document.querySelector<HTMLButtonElement>(
      ".tutorial-highlight"
    );
    expect(target ? targetName(target) : null).toBe("editMaps");
    expect(target?.disabled).toBe(true);
    expect(target?.title).toBe(
      "The lobby's maps are chosen once the friends list has loaded."
    );
  });

  // spec: 07 T5, 07 T6, 02 JC-3
  it("puts the made-up friend first on steps 4 and 5, where Join and the square go on and reach nobody", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    for (let step = 1; step < 4; step += 1) key("ArrowRight");
    expect(counter()).toBe("4 of 14");
    const first = () =>
      document.querySelector("#friends .friend")?.getAttribute("data-id");
    expect(first()).toBe(MOCK_FRIEND.steamId);
    const sent = shell.sent.length;
    document
      .querySelector<HTMLElement>("#friends .friend [data-action=join]")
      ?.click();
    expect(counter()).toBe("5 of 14");
    document
      .querySelector<HTMLElement>("#friends .friend [data-action=lobby]")
      ?.click();
    expect(counter()).toBe("6 of 14");
    expect(
      shell.sent.slice(sent).filter((input) => input.type !== "setView")
    ).toEqual([]);
    expect(first(), "gone after step 5").toBeUndefined();
    key("ArrowLeft");
    expect(first()).toBe(MOCK_FRIEND.steamId);
  });

  // spec: 07 T6, 07 §5, 09 LB-16
  it("lets no click on the lobby's controls reach the core, and goes on from the step's target", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    for (let step = 1; step < 6; step += 1) key("ArrowRight");
    expect(counter()).toBe("6 of 14");
    const sent = shell.sent.length;
    // Step 6 names the link it points at (07 §5).
    expect(document.querySelector(".tutorial-content")?.textContent).toBe(
      "Servers are searched only on the checked maps, and you all end up on one server of one of them. Choose the maps with “Change maps”."
    );
    const link = () =>
      document.querySelector<HTMLElement>(
        "#state-block [data-action=editMaps]"
      );
    link()?.click();
    expect(counter(), "Change maps is the step's target").toBe("7 of 14");
    // It goes on and opens nothing while the tutorial runs.
    expect(
      document.getElementById("lobby-maps")?.classList.contains("hidden")
    ).toBe(true);
    document
      .querySelector<HTMLElement>("#state-block [data-action=lobbyStart]")
      ?.click();
    expect(counter()).toBe("8 of 14");
    document
      .querySelector<HTMLElement>(
        "#friends .friend:first-child [data-action=joinOnMaps]"
      )
      ?.click();
    expect(counter()).toBe("9 of 14");
    // The settings are no step's target here, and reach the core no more than they do.
    document.querySelector<HTMLElement>("#setting-wait-elsewhere")?.click();
    document.querySelector<HTMLElement>("#setting-pause-in-menu")?.click();
    document.querySelector<HTMLElement>("#setting-prime-only")?.click();
    link()?.click();
    document.querySelector<HTMLElement>("[data-lobby-map=de_cbble]")?.click();
    expect(counter(), "not the step's target: nothing").toBe("9 of 14");
    expect(
      document.getElementById("lobby-maps")?.classList.contains("hidden")
    ).toBe(true);
    expect(
      shell.sent.slice(sent).filter((input) => input.type !== "setView")
    ).toEqual([]);
    key("Escape");
    // After the tutorial, Change maps opens the window, and a tick reaches the core.
    app.showView("friends");
    link()?.click();
    expect(
      document.getElementById("lobby-maps")?.classList.contains("hidden")
    ).toBe(false);
    document.querySelector<HTMLElement>("[data-lobby-map=de_cbble]")?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "lobbyMap", map: "de_cbble" });
  });

  // spec: 07 T4, 07 T6, 07 §5, 09 LB-16
  it("keeps every lobby click from the core on any step, Stop and real squares too, and the Join outline through a redraw", () => {
    const real = friend({ inLobby: false });
    shell.push(
      snapshot({
        friends: [real],
        lobby: { ...LOBBY, running: true, state: { kind: "waitingNoServer" } },
      })
    );
    app.tutorial.start();
    key("ArrowRight");
    expect(counter()).toBe("2 of 14");
    const sent = shell.sent.length;
    document
      .querySelector<HTMLElement>(
        `#friends .friend[data-id='${real.steamId}'] [data-action=lobby]`
      )
      ?.click();
    document
      .querySelector<HTMLElement>("#state-block [data-action=lobbyStop]")
      ?.click();
    expect(
      shell.sent.slice(sent).filter((input) => input.type !== "setView")
    ).toEqual([]);
    expect(counter()).toBe("2 of 14");

    key("ArrowRight");
    key("ArrowRight");
    expect(counter()).toBe("4 of 14");
    const join = () =>
      document.querySelector(
        `#friends .friend[data-id='${MOCK_FRIEND.steamId}'] [data-action=join]`
      );
    expect(join()?.classList.contains("tutorial-highlight")).toBe(true);
    shell.push(snapshot({ friends: [real], lobby: LOBBY }));
    expect(
      join()?.classList.contains("tutorial-highlight"),
      "after a snapshot"
    ).toBe(true);
    // On step 4 the square is not the step's target: nothing moves.
    document
      .querySelector<HTMLElement>(
        `#friends .friend[data-id='${MOCK_FRIEND.steamId}'] [data-action=lobby]`
      )
      ?.click();
    expect(counter()).toBe("4 of 14");
  });

  // spec: 07 §5, 07 T5, 07 T6, 02 JC-4
  it("puts the made-up friend first on step 8, where the map square goes on and reaches nobody", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    for (let step = 1; step < 8; step += 1) key("ArrowRight");
    expect(counter()).toBe("8 of 14");
    const square = document.querySelector<HTMLButtonElement>(
      "#friends .friend:first-child [data-action=joinOnMaps]"
    );
    expect(square?.closest(".friend")?.getAttribute("data-id")).toBe(
      MOCK_FRIEND.steamId
    );
    expect(square?.classList.contains("tutorial-highlight")).toBe(true);
    const lines = (
      document.querySelector(".tutorial-content")?.innerHTML ?? ""
    ).split("<br>");
    expect(lines).toEqual([
      "The button joins you to a friend once they play one of the lobby maps on Valve's servers. Until then the join waits with no time limit, the button lit and Join showing Cancel. The maps are those checked at the click.",
      "It joins once, as Join does; to stay together match after match, the friend needs the app and the lobby too.",
    ]);
    const sent = shell.sent.length;
    square?.click();
    expect(counter()).toBe("9 of 14");
    expect(
      shell.sent.slice(sent).filter((input) => input.type !== "setView")
    ).toEqual([]);
    expect(
      document.querySelector("#friends .friend")?.getAttribute("data-id"),
      "gone after step 8"
    ).not.toBe(MOCK_FRIEND.steamId);
  });

  // spec: 07 §5, 02 JC-4
  it("points step 8 at the map square shown off on a first start", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        account: { ...base.account, panel: "setup" },
        tutorialDone: false,
      })
    );
    for (let step = 1; step < 8; step += 1) key("ArrowRight");
    expect(counter()).toBe("8 of 14");
    const square = document.querySelector<HTMLButtonElement>(
      ".tutorial-highlight"
    );
    expect(square ? targetName(square) : null).toBe("joinOnMaps");
    expect(square?.disabled).toBe(true);
    expect(square?.title).toBe("No lobby map is checked");
    square?.click();
    expect(counter()).toBe("8 of 14");
    key("ArrowRight");
    expect(counter()).toBe("9 of 14");
  });

  // spec: 07 §5, 09 LB-2
  it("says the lobby is for friends who all run the app, how its server is chosen, and points step 3 at Refresh once friends are loaded", () => {
    shell.push(snapshot({ lobby: LOBBY, friends: [friend()] }));
    app.tutorial.start();
    key("ArrowRight");
    key("ArrowRight");
    expect(counter()).toBe("3 of 14");
    expect(document.querySelector(".tutorial-highlight")?.id).toBe(
      "refresh-friends-btn"
    );
    key("ArrowRight");
    key("ArrowRight");
    const content = () =>
      (document.querySelector(".tutorial-content")?.innerHTML ?? "").split(
        "<br>"
      );
    expect(content()).toEqual([
      "The button adds a friend to your lobby; a second click takes them out.",
      "The lobby gets you all onto one server of the lobby maps and, after each match, looks for it again. It is meant for friends who all run the app: each adds the others to their lobby and checks the same maps, and every app finds the same server by the same rule, without talking to the others.",
      "A friend without the app counts where they play but never moves by themselves. For such a friend there is the button with the map, a couple of steps on.",
    ]);
    key("ArrowRight");
    key("ArrowRight");
    expect(content()).toEqual([
      "The lobby server is the server on a lobby map with the most lobby members, you included. Between servers with as many members, a move goes only to one with a lower server id in Steam, so the apps meet rather than swap.",
      '"Start search" takes you there, waits for a slot, and follows the lobby server as members move. "Stop" ends the search.',
    ]);
  });

  // spec: 07 T5, 07 §5
  it("shows a made-up join to the made-up friend in the state block on step 9, its steps in turn, until the step is left", () => {
    vi.useFakeTimers();
    try {
      shell.push(snapshot({ lobby: LOBBY }));
      app.tutorial.start();
      for (let step = 1; step < 9; step += 1) key("ArrowRight");
      expect(counter()).toBe("9 of 14");
      const block = el("#state-block");
      const look = () => ({
        status: block.dataset.status,
        title: block.querySelector(".state-title")?.textContent,
        sentence: block.querySelector(".state-sentence")?.textContent,
        steps: [...block.querySelectorAll(".steps > .step")].map(
          (step) => step.className
        ),
        cancel: !block
          .querySelector("[data-action=cancel]")
          ?.classList.contains("hidden"),
      });
      const seen = [look()];
      for (let turn = 0; turn < 3; turn += 1) {
        vi.advanceTimersByTime(MOCK_JOIN_PHASE_MS);
        seen.push(look());
      }
      expect(seen.map((each) => each.status)).toEqual([
        "waiting",
        "connecting",
        "joined",
        "waiting",
      ]);
      expect(seen[0]?.title).toBe(MOCK_FRIEND.name);
      expect(seen.map((each) => each.sentence)).toEqual([
        "Waiting for a free slot on the server: Dust II, 7 : 0.",
        "Connecting to the server: Dust II, 7 : 0.",
        "On the server: Dust II, 7 : 0.",
        "Waiting for a free slot on the server: Dust II, 7 : 0.",
      ]);
      expect(seen.map((each) => each.steps)).toEqual([
        ["step step-red", "step", "step"],
        ["step step-done", "step step-yellow", "step"],
        ["step step-done", "step step-done", "step step-green"],
        ["step step-red", "step", "step"],
      ]);
      expect(seen.map((each) => each.cancel)).toEqual([
        true,
        true,
        false,
        true,
      ]);
      // Its target stays outlined as the phases change, and the block reads nothing out.
      expect(el("#state-block .steps").classList).toContain(
        "tutorial-highlight"
      );
      expect(block.getAttribute("aria-live")).toBe("off");
      // Its Cancel cancels nothing.
      const sent = shell.sent.length;
      el("#state-block [data-action=cancel]").click();
      expect(shell.sent.slice(sent)).toEqual([]);
      // Left, the block shows the lobby again, and nothing goes round any more.
      key("ArrowRight");
      expect(block.dataset.status).toBe("lobby");
      expect(block.getAttribute("aria-live")).toBe("polite");
      vi.advanceTimersByTime(MOCK_JOIN_PHASE_MS * 3);
      expect(block.dataset.status).toBe("lobby");
      // Back on it, it starts over; the end of the tutorial ends it too.
      key("ArrowLeft");
      expect(block.dataset.status).toBe("waiting");
      app.tutorial.stop();
      expect(block.dataset.status).toBe("lobby");
      vi.advanceTimersByTime(MOCK_JOIN_PHASE_MS);
      expect(block.dataset.status).toBe("lobby");
    } finally {
      vi.useRealTimers();
    }
  });

  // spec: 07 T1, 07 §5, 02 AP-8, 04 §4, 02 CF-1
  it("shows the settings after the joins: the search's check boxes, the player sources and the custom friends, a box's click doing nothing", () => {
    shell.push(snapshot({ lobby: { ...LOBBY, members: [] } }));
    app.tutorial.start();
    for (let step = 1; step < 11; step += 1) key("ArrowRight");
    const seen: [string, string, string | undefined][] = [];
    for (let step = 11; step <= 13; step += 1) {
      seen.push([
        counter() ?? "",
        app.currentView(),
        document.querySelector(".tutorial-highlight")?.id,
      ]);
      if (step < 13) key("ArrowRight");
    }
    expect(seen).toEqual([
      ["11 of 14", "account", "settings"],
      ["12 of 14", "account", "sources-section"],
      ["13 of 14", "account", "custom-section"],
    ]);
    // Each check box is named, all on by default.
    key("ArrowLeft");
    key("ArrowLeft");
    const bold = [...document.querySelectorAll(".tutorial-content strong")].map(
      (each) => each.textContent
    );
    expect(bold).toEqual([
      "Pause in the menu",
      "Prime only",
      "Wait on another server",
    ]);
    expect(document.querySelector(".tutorial-content")?.textContent).toContain(
      "all on by default"
    );
    // A box in the outlined zone is not the target: it neither goes on nor reaches the core.
    const sent = shell.sent.length;
    document.querySelector<HTMLElement>("#setting-prime-only")?.click();
    expect(counter()).toBe("11 of 14");
    expect(shell.sent.slice(sent)).toEqual([]);
    // The player sources: what they are for and each source named.
    key("ArrowRight");
    const sources = document.querySelector(".tutorial-content")?.textContent;
    expect(sources).toContain("Steam shows no list of casual servers");
    expect(
      [...document.querySelectorAll(".tutorial-content strong")].map(
        (each) => each.textContent
      )
    ).toEqual(["Pool", "Friends of pool players", "Friends of friends"]);
    key("ArrowRight");
    expect(document.querySelector(".tutorial-content")?.textContent).toContain(
      "If your friends list on Steam is private"
    );
    key("ArrowRight");
    expect(app.currentView()).toBe("friends");
  });

  // spec: 07 §5
  it("keeps the keyboard on the card's button from step to step", () => {
    shell.push(snapshot());
    app.tutorial.start();
    const controls = () => [
      ...document.querySelectorAll<HTMLButtonElement>(
        ".tutorial-controls button"
      ),
    ];
    controls()[2]?.focus();
    controls()[2]?.click();
    expect(counter()).toBe("2 of 14");
    expect(document.activeElement).toBe(controls()[2]);
    // Back on step 2 leads to step 1, where Back is off: the keyboard goes to Next.
    controls()[1]?.focus();
    controls()[1]?.click();
    expect(counter()).toBe("1 of 14");
    expect(document.activeElement).toBe(controls()[2]);
  });

  // spec: 07 §5
  it("walks a first key step by step and says where friends come from without a public list", () => {
    shell.push(snapshot());
    app.tutorial.start();
    key("ArrowRight");
    expect(counter()).toBe("2 of 14");
    const content = () => document.querySelector(".tutorial-content");
    const lines = () =>
      (content()?.innerHTML ?? "")
        .split("<br>")
        .map((line) => line.replace(/<[^>]+>/g, ""));
    expect(lines()).toEqual([
      "You make the key once, and it does not expire.",
      '1. "Open in Steam" opens the API key page in the Steam client.',
      "2. Type any name as the domain, such as localhost, and accept the terms: the key is registered.",
      "3. Steam may ask you to confirm in the Steam Mobile app (Steam Guard).",
      "4. On the page with the key, press Ctrl+A and Ctrl+C, then Ctrl+V in the field: the app finds the key itself.",
      "The key stays on your computer only, encrypted by Windows for your Windows account, and goes only to the official Steam Web API.",
    ]);
    expect(
      [...(content()?.querySelectorAll("strong") ?? [])].map(
        (bold) => bold.textContent
      )
    ).toEqual(["localhost", "Ctrl+A", "Ctrl+C", "Ctrl+V"]);
    key("ArrowRight");
    expect(lines()).toEqual([
      '"Load friends" gets your friends list from Steam, with what each friend plays.',
      "With a key, your friends list must be public at least while it loads; you can make it private again afterwards, until the next load.",
      'If your list is private, add friends by hand under "Custom friends" below, by SteamID64 or profile link.',
    ]);
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(content()?.textContent).toContain(
      "Если список закрыт, добавь друзей вручную в разделе «Свои друзья» ниже, по SteamID64 или ссылке на профиль."
    );
  });

  // spec: 07 T9, 07 §5
  it("shows the current step again in the new language", () => {
    shell.push(snapshot());
    app.tutorial.start();
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(counter()).toBe("1 из 14");
    expect(document.querySelector(".tutorial-content")?.textContent).toBe(
      "Короткий обзор: откуда берутся твои друзья, как подключиться к другу, как лобби собирает вас на одном сервере и что есть в настройках."
    );
    // The keys' words and the arrows' names in Russian; the last step names the rail's foot.
    expect(
      [...document.querySelectorAll(".tutorial-keys > span")].map(
        (part) =>
          part.querySelector("[role=img]")?.getAttribute("aria-label") ??
          part.textContent
      )
    ).toEqual([
      "Стрелка влево",
      "назад",
      "Стрелка вправо",
      "дальше",
      "Esc",
      "пропустить",
    ]);
    for (let step = 1; step < 14; step += 1) key("ArrowRight");
    expect(document.querySelector(".tutorial-content")?.textContent).toContain(
      "Обучение можно открыть снова — знаком вопроса внизу боковой панели."
    );
  });
});
