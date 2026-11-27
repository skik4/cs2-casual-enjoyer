import { afterEach, beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import { setLanguage } from "../i18n";
import { MOCK_FRIEND, placeCard } from "../views/tutorial";
import { FakeShell, snapshot } from "./fixtures";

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
    expect(counter()).toBe("1 of 10");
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
    expect(counter()).toBe("2 of 10");
    key("Backspace");
    expect(counter()).toBe("1 of 10");
    key("Escape");
    expect(counter()).toBeUndefined();
    expect(
      shell.sent.filter((input) => input.type === "tutorial").at(-1)
    ).toEqual({ type: "tutorial", running: false });
  });

  // spec: 07 T1, 07 T8, 07 §5
  it("opens the Account tab for the steps that point into its setup, Friends from the filter on, and leaves Friends at its end", () => {
    shell.push(snapshot());
    app.tutorial.start();
    const views: string[] = [];
    const targets: (string | null)[] = [];
    for (let step = 1; step <= 10; step += 1) {
      views.push(app.currentView());
      targets.push(
        document.querySelector(".tutorial-highlight")?.closest(".app-view")
          ?.id ?? null
      );
      if (step < 10) key("Enter");
    }
    expect(views).toEqual([
      "account",
      "account",
      "account",
      "account",
      "account",
      "friends",
      "friends",
      "friends",
      "friends",
      "friends",
    ]);
    // Steps 2, 4 and 5 point at the setup's help link, token field and Load friends; 3 at
    // the help notice's link, above the tabs; 6 at the filter beside them.
    expect(targets.slice(1, 5)).toEqual([
      "account-view",
      null,
      "account-view",
      "account-view",
    ]);
    expect(document.querySelector("#api-key-help")).not.toBeNull();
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
    expect(counter()).toBe("1 of 10");
    key("Enter");
    key("Enter");
    key("Enter");
    key("Enter");
    key("Enter");
    expect(app.currentView()).toBe("friends");
    key("Escape");
    expect(app.currentView()).toBe("account");
  });

  // spec: 07 T5, 07 T6, 02 JC-3
  it("puts the made-up friend first from step 7, and a Join on step 8 goes on, joining nobody", () => {
    shell.push(snapshot());
    app.tutorial.start();
    for (let step = 1; step < 7; step += 1) key("Enter");
    expect(counter()).toBe("7 of 10");
    expect(
      document.querySelector("#friends .friend")?.getAttribute("data-id")
    ).toBe(MOCK_FRIEND.steamId);
    key("Enter");
    const sent = shell.sent.length;
    document
      .querySelector<HTMLElement>("#friends .friend [data-action=join]")
      ?.click();
    expect(counter()).toBe("9 of 10");
    expect(shell.sent.slice(sent).some((input) => input.type === "join")).toBe(
      false
    );
    expect(
      document.querySelector("#friends .friend [data-action=join]")?.textContent
    ).toBe("Cancel");
    key("Backspace");
    key("Backspace");
    key("Backspace");
    expect(
      document.querySelector(
        `#friends .friend[data-id='${MOCK_FRIEND.steamId}']`
      )
    ).toBeNull();
  });

  // spec: 07 T4, 07 T6, 02 NT-7
  it("opens the token help on step 3 and points at its token page link; leaving the step closes it", () => {
    shell.push(snapshot());
    app.tutorial.start();
    key("Enter");
    key("Enter");
    expect(counter()).toBe("3 of 10");
    const target = document.querySelector(
      "#notifications a[href*='ajaxgetasyncconfig']"
    );
    expect(target).not.toBeNull();
    expect(target?.closest(".notice")?.getAttribute("data-kind")).toBe("help");
    expect(target?.classList.contains("tutorial-highlight")).toBe(true);
    key("Enter");
    expect(counter()).toBe("4 of 10");
    expect(document.querySelector("#notifications .notice")).toBeNull();
  });

  // spec: 07 T9
  it("shows the current step again in the new language", () => {
    shell.push(snapshot());
    app.tutorial.start();
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(counter()).toBe("1 из 10");
  });
});
