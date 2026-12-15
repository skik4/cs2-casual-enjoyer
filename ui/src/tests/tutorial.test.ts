import { afterEach, beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import { setLanguage } from "../i18n";
import { MOCK_FRIEND, placeCard } from "../views/tutorial";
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

function key(name: string): void {
  document.dispatchEvent(
    new KeyboardEvent("keydown", { key: name, bubbles: true })
  );
}

describe("the tutorial's card", () => {
  const card = { width: 504, height: 200 };
  const view = { width: 850, height: 900 };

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
    expect(counter()).toBe("1 of 11");
    expect(shell.sent).toContainEqual({ type: "tutorial", running: true });
  });

  // spec: 07 T2
  it("does not start by itself once done", () => {
    shell.push(snapshot({ tutorialDone: true }));
    expect(counter()).toBeUndefined();
  });

  // spec: 07 T1, 07 T8, 07 §5
  it("walks with Enter and Backspace, stops with Esc, and a second start does nothing", () => {
    shell.push(snapshot());
    app.tutorial.start();
    app.tutorial.start();
    expect(
      shell.sent.filter((input) => input.type === "tutorial")
    ).toHaveLength(1);
    key("Enter");
    expect(counter()).toBe("2 of 11");
    key("Backspace");
    expect(counter()).toBe("1 of 11");
    key("Escape");
    expect(counter()).toBeUndefined();
    expect(
      shell.sent.filter((input) => input.type === "tutorial").at(-1)
    ).toEqual({ type: "tutorial", running: false });
  });

  // spec: 07 T1, 07 T4, 07 T8, 07 §5
  it("walks the eleven steps on their tabs, outlining each target, and leaves Friends at its end", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    // The core opens the setup for editing, as the start asks it to (07 T1).
    const base = snapshot();
    shell.push(
      snapshot({ lobby: LOBBY, account: { ...base.account, panel: "editing" } })
    );
    const steps: [string, string, string | null][] = [];
    for (let step = 1; step <= 11; step += 1) {
      const target = document.querySelector(".tutorial-highlight");
      steps.push([
        document.querySelector(".tutorial-title")?.textContent ?? "",
        app.currentView(),
        target ? targetName(target) : null,
      ]);
      if (step < 11) key("Enter");
    }
    expect(steps).toEqual([
      ["Casual Enjoyer", "account", null],
      ["Steam API key", "account", "account-steps"],
      ["Friends", "account", "update-friends-btn"],
      ["Join", "friends", "join"],
      ["The lobby", "friends", "lobby"],
      ["Lobby maps", "friends", "editMaps"],
      ["Start search", "friends", "lobbyStart"],
      ["Wait on another server", "account", "setting-wait-elsewhere"],
      ["Steps", "friends", "steps"],
      ["Error dialogs", "friends", null],
      ["Done", "friends", null],
    ]);
    expect(
      [...document.querySelectorAll(".tutorial-controls button")].map(
        (button) => button.textContent
      )
    ).toEqual(["Skip", "Back", "Done"]);
    expect(document.querySelector(".tutorial-keys")?.textContent).toBe(
      "Enter: next, Backspace: back, Esc: skip."
    );
    key("Escape");
    expect(app.currentView()).toBe("friends");
  });

  // spec: 07 T8, 02 AP-1
  it("leaves the Account tab open at its end while the account still needs its setup", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        account: { ...base.account, panel: "setup" },
        tutorialDone: false,
      })
    );
    expect(counter()).toBe("1 of 11");
    for (let step = 1; step <= 3; step += 1) key("Enter");
    expect(app.currentView()).toBe("friends");
    key("Escape");
    expect(app.currentView()).toBe("account");
  });

  // spec: 07 T5, 07 T6, 02 JC-3
  it("puts the made-up friend first on steps 4 and 5, where Join and the square go on and reach nobody", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    for (let step = 1; step < 4; step += 1) key("Enter");
    expect(counter()).toBe("4 of 11");
    const first = () =>
      document.querySelector("#friends .friend")?.getAttribute("data-id");
    expect(first()).toBe(MOCK_FRIEND.steamId);
    const sent = shell.sent.length;
    document
      .querySelector<HTMLElement>("#friends .friend [data-action=join]")
      ?.click();
    expect(counter()).toBe("5 of 11");
    document
      .querySelector<HTMLElement>("#friends .friend [data-action=lobby]")
      ?.click();
    expect(counter()).toBe("6 of 11");
    expect(
      shell.sent.slice(sent).filter((input) => input.type !== "setView")
    ).toEqual([]);
    expect(first(), "gone after step 5").toBeUndefined();
    key("Backspace");
    expect(first()).toBe(MOCK_FRIEND.steamId);
  });

  // spec: 07 T6, 07 §5, 09 LB-16
  it("lets no click on the lobby's controls reach the core, and goes on from the step's target", () => {
    shell.push(snapshot({ lobby: LOBBY }));
    app.tutorial.start();
    for (let step = 1; step < 6; step += 1) key("Enter");
    expect(counter()).toBe("6 of 11");
    const sent = shell.sent.length;
    // Step 6 names the link it points at (07 §5).
    expect(document.querySelector(".tutorial-content")?.textContent).toBe(
      "Only the checked maps are searched for a server. Lobby members end up on one server of one of these maps. The maps are chosen through “Change maps”."
    );
    const link = () =>
      document.querySelector<HTMLElement>(
        "#state-block [data-action=editMaps]"
      );
    link()?.click();
    expect(counter(), "Change maps is the step's target").toBe("7 of 11");
    // It goes on and opens nothing while the tutorial runs.
    expect(
      document.getElementById("lobby-maps")?.classList.contains("hidden")
    ).toBe(true);
    document
      .querySelector<HTMLElement>("#state-block [data-action=lobbyStart]")
      ?.click();
    expect(counter()).toBe("8 of 11");
    document.querySelector<HTMLElement>("#setting-wait-elsewhere")?.click();
    expect(counter()).toBe("9 of 11");
    // The other settings are no step's target, and reach the core no more than it does.
    document.querySelector<HTMLElement>("#setting-pause-in-menu")?.click();
    document.querySelector<HTMLElement>("#setting-prime-only")?.click();
    link()?.click();
    document.querySelector<HTMLElement>("[data-lobby-map=de_cbble]")?.click();
    expect(counter(), "not the step's target: nothing").toBe("9 of 11");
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
    key("Enter");
    expect(counter()).toBe("2 of 11");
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
    expect(counter()).toBe("2 of 11");

    key("Enter");
    key("Enter");
    expect(counter()).toBe("4 of 11");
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
    expect(counter()).toBe("4 of 11");
  });

  // spec: 07 T1, 07 §5, 02 AP-8
  it("shows step 8's check box on the Account tab, members or none", () => {
    shell.push(snapshot({ lobby: { ...LOBBY, members: [] } }));
    app.tutorial.start();
    for (let step = 1; step < 8; step += 1) key("Enter");
    expect(counter()).toBe("8 of 11");
    expect(app.currentView()).toBe("account");
    expect(document.querySelector(".tutorial-highlight")?.id).toBe(
      "setting-wait-elsewhere"
    );
    key("Enter");
    expect(app.currentView()).toBe("friends");
  });

  // spec: 07 T9
  it("shows the current step again in the new language", () => {
    shell.push(snapshot());
    app.tutorial.start();
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(counter()).toBe("1 из 11");
    expect(document.querySelector(".tutorial-content")?.textContent).toBe(
      "Короткий обзор окна."
    );
  });
});
