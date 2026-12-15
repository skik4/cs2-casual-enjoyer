// The custom friends on Settings and their window (02 §15, CF-1 to CF-8).

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { CustomOutcome, CustomView } from "../contract";
import { setLanguage } from "../i18n";
import { FakeShell, snapshot } from "./fixtures";

const A = "76561198000000003";
const B = "76561198000000004";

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

function el(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
}

function shown(selector: string): boolean {
  return !el(selector).closest(".hidden");
}

function custom(over: Partial<CustomView> = {}) {
  return snapshot({
    custom: { usable: true, friends: [], outcome: null, ...over },
  });
}

function outcome(over: Partial<CustomOutcome>): CustomOutcome {
  return {
    serial: 1,
    resolving: 0,
    added: 0,
    own: 0,
    listed: 0,
    unreadable: 0,
    noKey: 0,
    notFound: 0,
    failed: 0,
    back: [],
    ...over,
  };
}

const two = [
  { steamId: A, name: "grambsie", avatar: null },
  { steamId: B, name: null, avatar: null },
];

describe("the custom friends", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    ({ shell, app } = mount());
    app.showView("account");
  });

  afterEach(() => {
    document.body.innerHTML = "";
  });

  // spec: 02 CF-1
  it("are shown off with the reason before an account is saved, and Edit is off with an empty list", () => {
    shell.push(custom({ usable: false }));
    expect((el("#custom-input") as HTMLInputElement).disabled).toBe(true);
    expect((el("#custom-add") as HTMLButtonElement).disabled).toBe(true);
    expect((el("#custom-edit") as HTMLButtonElement).disabled).toBe(true);
    expect(el("#custom-line").textContent).toBe(
      "Friends are added once the account has loaded."
    );
    expect(el("#custom-edit").title).toBe(
      "Friends are added once the account has loaded."
    );
    shell.push(custom());
    expect((el("#custom-input") as HTMLInputElement).disabled).toBe(false);
    expect((el("#custom-edit") as HTMLButtonElement).disabled).toBe(true);
    expect(el("#custom-edit").title).toBe("The list is empty.");
    expect(el("#custom-line").textContent).toBe(
      "For a friends list Steam keeps private: the people added here count as friends."
    );
    shell.push(custom({ friends: two }));
    expect((el("#custom-edit") as HTMLButtonElement).disabled).toBe(false);
    el("#language-btn").click();
    expect(el("#custom-section .section-head").textContent).toBe("Свои друзья");
    expect(el("#custom-add").textContent.trim()).toBe("Добавить");
    expect(el("#custom-edit").textContent.trim()).toBe("Изменить");
  });

  // spec: 02 CF-2, 02 CF-3
  it("sends the field's text on Add or Enter, keeps pasted lines apart and puts back what was not added", () => {
    shell.push(custom());
    const input = el("#custom-input") as HTMLInputElement;
    input.value = `  ${A}  `;
    el("#custom-add").click();
    expect(shell.sent.at(-1)).toEqual({ type: "customFriendsAdd", text: A });
    expect(input.value).toBe("");
    input.value = B;
    input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
    expect(shell.sent.at(-1)).toEqual({ type: "customFriendsAdd", text: B });
    // Lines pasted into the one-line field stay apart.
    const paste = new Event("paste", { cancelable: true });
    Object.assign(paste, {
      clipboardData: { getData: () => `${A}\r${B}\n${A}` },
    });
    input.dispatchEvent(paste);
    expect(paste.defaultPrevented).toBe(true);
    expect(input.value).toBe(`${A} ${B} ${A}`);
    input.value = "";
    // Still reading a link: nothing goes back yet.
    shell.push(
      custom({ outcome: outcome({ added: 1, resolving: 1, back: ["junk"] }) })
    );
    expect(input.value).toBe("");
    expect(el("#custom-line").textContent).toBe(
      "Added: 1. Reading profile links…"
    );
    // Final: what was not added goes back, once.
    const final = outcome({
      added: 2,
      listed: 1,
      own: 1,
      unreadable: 1,
      noKey: 1,
      notFound: 1,
      failed: 1,
      back: ["junk", "https://steamcommunity.com/id/x"],
    });
    shell.push(custom({ outcome: final }));
    expect(input.value).toBe("junk https://steamcommunity.com/id/x");
    expect(el("#custom-line").textContent).toBe(
      "Added: 2. Already friends: 1. The account's own profile is not added. Not a SteamID64 or a profile link: 1. Links with /id/ need a Steam Web API key: 1. No such profile: 1. Steam did not answer: 1. What was not added stays in the field."
    );
    input.value = "";
    shell.push(custom({ outcome: final }));
    // The same add fills the field once.
    expect(input.value).toBe("");
  });

  // spec: 02 CF-7
  it("opens a window with a box per friend, selects all, removes the checked and closes with Done, Esc or the shade", () => {
    shell.push(custom({ friends: two }));
    expect(shown("#custom-window")).toBe(false);
    el("#custom-edit").click();
    expect(shown("#custom-window")).toBe(true);
    expect(shown("#custom-shade")).toBe(true);
    const rows = () => [
      ...document.querySelectorAll<HTMLElement>("#custom-list .custom-friend"),
    ];
    expect(rows().map((row) => row.textContent)).toEqual(["grambsie", B]);
    expect(document.activeElement).toBe(rows()[0]);
    expect((el("#custom-remove") as HTMLButtonElement).disabled).toBe(true);
    expect(el("#custom-all").textContent).toBe("Select all");
    rows()[1]?.click();
    expect(rows()[1]?.getAttribute("aria-checked")).toBe("true");
    expect(el("#custom-count").textContent).toBe("Checked: 1");
    el("#custom-all").click();
    expect(
      rows().every((row) => row.getAttribute("aria-checked") === "true")
    ).toBe(true);
    expect(el("#custom-all").textContent).toBe("Clear selection");
    el("#custom-all").click();
    expect(el("#custom-count").textContent).toBe("Checked: 0");
    rows()[0]?.click();
    el("#custom-remove").click();
    // Remove turned off: the keyboard stays in the window, on Done.
    expect(document.activeElement).toBe(el("#custom-done"));
    expect(shell.sent.at(-1)).toEqual({
      type: "customFriendsRemove",
      ids: [A],
    });
    // The core answers: the row goes, the window stays.
    shell.push(custom({ friends: [{ steamId: B, name: null, avatar: null }] }));
    expect(rows()).toHaveLength(1);
    expect(el("#custom-count").textContent).toBe("Checked: 0");
    // Esc, then the shade, then Done close it; the keyboard goes back to Edit.
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    expect(shown("#custom-window")).toBe(false);
    expect(document.activeElement).toBe(el("#custom-edit"));
    el("#custom-edit").click();
    el("#custom-shade").click();
    expect(shown("#custom-window")).toBe(false);
    el("#custom-edit").click();
    el("#custom-done").click();
    expect(shown("#custom-window")).toBe(false);
    // A selection does not outlive the window.
    el("#custom-edit").click();
    expect(rows()[0]?.getAttribute("aria-checked")).toBe("false");
    // The list emptied: the window closes by itself.
    shell.push(custom({ friends: [] }));
    expect(shown("#custom-window")).toBe(false);
  });

  // spec: 02 CF-7
  it("keeps Tab inside the window both ways, from outside too", () => {
    shell.push(custom({ friends: two }));
    el("#custom-edit").click();
    const tab = (shiftKey: boolean) => {
      const event = new KeyboardEvent("keydown", {
        key: "Tab",
        shiftKey,
        cancelable: true,
      });
      document.dispatchEvent(event);
      return event.defaultPrevented;
    };
    // The first control is Select all, over the rows.
    const first = el("#custom-all");
    el("#custom-done").focus();
    expect(tab(false)).toBe(true);
    expect(document.activeElement).toBe(first);
    expect(tab(true)).toBe(true);
    expect(document.activeElement).toBe(el("#custom-done"));
    el("#custom-input").focus();
    expect(tab(false)).toBe(true);
    expect(document.activeElement).toBe(first);
  });

  // spec: 02 CF-8
  it("sends nothing and keeps the field's text while the tutorial runs", () => {
    shell.push(custom());
    app.tutorial.start();
    const input = el("#custom-input") as HTMLInputElement;
    input.value = A;
    const before = shell.sent.length;
    el("#custom-add").click();
    expect(
      shell.sent.slice(before).some((sent) => sent.type === "customFriendsAdd")
    ).toBe(false);
    expect(input.value).toBe(A);
  });
});
