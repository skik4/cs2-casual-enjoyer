// The whole page on a fake shell: snapshots in, what the user does out.

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import { setLanguage } from "../i18n";
import { FakeShell, ID, friend, snapshot } from "./fixtures";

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

function click(selector: string): void {
  const element = document.querySelector<HTMLElement>(selector);
  if (!element) throw new Error(`${selector} is not on the page`);
  element.click();
}

describe("the page", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    ({ shell, app } = mount());
  });

  // spec: 02 FL-1, 02 JC-1, 02 JC-2
  it("lists the friends of the snapshot, and Join on a row starts that friend's join", () => {
    shell.push(snapshot({ friends: [friend()] }));
    expect(document.querySelectorAll("#friends .friend")).toHaveLength(1);
    expect(document.querySelector("#friends .personaname")?.textContent).toBe(
      "Gabe"
    );
    click("#friends .friend [data-action=join]");
    expect(shell.sent.at(-1)).toEqual({
      type: "join",
      target: { kind: "friend", id: ID },
    });
  });

  // spec: 02 RW-8, 02 JC-2
  it("keeps a row in place when its join starts, and its Cancel cancels", () => {
    shell.push(snapshot({ friends: [friend()] }));
    const row = document.querySelector("#friends .friend");
    shell.push(snapshot({ friends: [friend({ join: "waiting" })] }));
    expect(document.querySelector("#friends .friend")).toBe(row);
    expect(
      document.querySelector("#friends [data-action=join]")?.textContent
    ).toBe("Cancel");
    click("#friends .friend [data-action=join]");
    expect(shell.sent.at(-1)).toEqual({ type: "cancel", id: ID });
  });

  // spec: 02 RW-4
  it("shows what Steam says as text, never as markup", () => {
    shell.push(
      snapshot({ friends: [friend({ name: "<img src=x onerror=alert(1)>" })] })
    );
    expect(document.querySelector("#friends img[src=x]")).toBeNull();
    expect(document.querySelector("#friends .personaname")?.textContent).toBe(
      "<img src=x onerror=alert(1)>"
    );
  });

  // spec: 02 AP-1, 02 §2
  it("shows the setup on the Account tab while the account cannot work, its token field empty", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        account: { ...base.account, panel: "setup", savedKind: "key" },
      })
    );
    expect(
      document.getElementById("account-setup")?.classList.contains("hidden")
    ).toBe(false);
    expect(
      document.getElementById("account-profile")?.classList.contains("hidden")
    ).toBe(true);
    expect(app.currentView()).toBe("account");
    const auth = document.getElementById("auth") as HTMLInputElement;
    expect(auth.value).toBe("");
    expect(auth.placeholder).toBe(
      "API key saved. Paste another one to replace it."
    );
  });

  // spec: 07 I2, 02 FL-7
  it("switches the language at once and says so to the core", () => {
    shell.push(
      snapshot({ friends: [friend({ casual: false, map: null, score: null })] })
    );
    click("#language-btn");
    expect(shell.sent.at(-1)).toEqual({ type: "setLanguage", language: "ru" });
    expect(document.getElementById("maps-name")?.textContent.trim()).toBe(
      "Серверы"
    );
    expect(
      document
        .querySelector(".view-tab[data-view=maps]")
        ?.getAttribute("aria-label")
    ).toBe("Серверы");
    expect(document.querySelector("#friends .game-text")?.textContent).toBe(
      "Не в CS2"
    );
  });

  // spec: 07 C6
  it("sends every link through the shell, never navigating", () => {
    click("#key-page-btn");
    expect(shell.opened).toEqual([
      "steam://openurl/https://steamcommunity.com/dev/apikey",
    ]);
  });

  // spec: 07 L4, 07 L6, 04 §6.1, 07 L7
  it("tells the core which page is open, with each page's tool in its own head", () => {
    app.showView("maps");
    expect(shell.sent.at(-1)).toEqual({ type: "setView", view: "maps" });
    expect(
      document.getElementById("maps-view")?.classList.contains("hidden")
    ).toBe(false);
    // The nickname filter heads Friends, the status line Servers; Settings has none.
    const tool = (id: string) =>
      document.getElementById(id)?.closest(".page-head")?.parentElement?.id;
    expect(tool("friend-filter-input")).toBe("friends-view");
    expect(tool("map-finder-status")).toBe("maps-view");
    expect(
      document.querySelector("#account-view .page-head .page-tool")
    ).toBeNull();
    expect(document.querySelector("[data-tool-for]")).toBeNull();
    click(".view-tab[data-view=account]");
    expect(shell.sent.at(-1)).toEqual({ type: "setView", view: "account" });
    expect(
      [...document.querySelectorAll<HTMLElement>(".view-tab")].map((tab) =>
        tab.getAttribute("aria-selected")
      )
    ).toEqual(["false", "false", "true"]);
    expect(
      document.querySelector(".view-tab.active")?.getAttribute("data-view")
    ).toBe("account");
    expect(
      document.getElementById("account-view")?.classList.contains("hidden")
    ).toBe(false);
  });

  // spec: 07 L4, 07 L5, 02 §15, 02 §16
  it("has three pages on the rail, Friends, Servers and Settings, and no fake friends anywhere", () => {
    shell.push(snapshot({ friends: [friend()] }));
    const tabs = [...document.querySelectorAll<HTMLElement>(".view-tab")].map(
      (tab) => [
        tab.dataset.view,
        tab.getAttribute("aria-label"),
        tab.querySelector(".rail-icon")?.getAttribute("data-icon"),
        tab.querySelector(".tab-count")?.textContent ?? null,
      ]
    );
    // The Servers page and Settings keep the core's names for their views, "maps" and
    // "account" (04 §6.1); Settings has no count.
    expect(tabs).toEqual([
      ["friends", "Friends", "friends", "1"],
      ["maps", "Servers", "servers", ""],
      ["account", "Settings", "settings", null],
    ]);
    expect(document.getElementById("view-tabs")?.getAttribute("role")).toBe(
      "tablist"
    );
    expect(document.getElementById("page-count-friends")?.textContent).toBe(
      "1"
    );
    expect(document.querySelectorAll(".app-view")).toHaveLength(3);
    // 0.9's account bar and panel above the tabs are gone (02 §16).
    expect(document.getElementById("account-bar")).toBeNull();
    expect(document.getElementById("account-panel")).toBeNull();
    expect(document.getElementById("account-edit-btn")).toBeNull();
    expect(
      document.querySelectorAll("#friends .friend button[data-action=join]")
    ).toHaveLength(1);
    expect(document.body.innerHTML).not.toMatch(/fake/i);
  });

  // spec: 07 L7, 07 L11
  it("names each rail item in a tooltip on hover and on focus, and by its accessible name, and hides it at a click", () => {
    shell.push(snapshot({ friends: [friend()] }));
    const tip = () => {
      const element = document.getElementById("rail-tip");
      return element?.classList.contains("hidden")
        ? null
        : element?.textContent;
    };
    const items = [
      ...document.querySelectorAll<HTMLElement>(".rail [data-tip]"),
    ];
    const names: (string | null | undefined)[] = [];
    for (const item of items) {
      item.dispatchEvent(new MouseEvent("mouseenter"));
      names.push(tip());
      expect(item.getAttribute("aria-label")).toBe(tip());
      expect(item.getAttribute("aria-describedby")).toBe("rail-tip");
      item.dispatchEvent(new MouseEvent("mouseleave"));
      expect(tip()).toBeNull();
    }
    expect(names).toEqual([
      "Friends",
      "Servers",
      "Settings",
      "Show Tutorial",
      "Switch Language",
      "Open the author's Steam profile",
      "Open the author's GitHub profile",
    ]);
    // Keyboard focus shows it as well, and the language switch renames it at once.
    const settings = document.querySelector<HTMLElement>(
      ".view-tab[data-view=account]"
    );
    settings?.focus();
    expect(tip()).toBe("Settings");
    click("#language-btn");
    settings?.focus();
    expect(tip()).toBe("Настройки");
    settings?.blur();
    expect(tip()).toBeNull();
    // A click hides any item's tooltip until the mouse leaves it (owner, 2026-12-16).
    for (const item of items) {
      item.dispatchEvent(new MouseEvent("mouseenter"));
      item.focus();
      item.dispatchEvent(new MouseEvent("click"));
      expect(tip(), item.dataset.tip).toBeNull();
      item.dispatchEvent(new FocusEvent("focus"));
      expect(tip(), item.dataset.tip).toBeNull();
      item.dispatchEvent(new MouseEvent("mouseleave"));
      item.blur();
      item.dispatchEvent(new MouseEvent("mouseenter"));
      expect(tip(), item.dataset.tip).not.toBeNull();
      item.dispatchEvent(new MouseEvent("mouseleave"));
    }
    // A click from the keyboard, with the mouse away: back on it later, it names itself.
    const friends = items[0];
    friends?.focus();
    friends?.dispatchEvent(new MouseEvent("click"));
    expect(tip()).toBeNull();
    friends?.blur();
    friends?.focus();
    expect(tip()).toBe("Friends");
    friends?.blur();
  });

  // spec: 07 L1, 07 L3
  it("puts each page's head over its list, which scrolls alone; Settings scrolls whole", () => {
    for (const view of ["friends-view", "maps-view"]) {
      const children = [...(document.getElementById(view)?.children ?? [])];
      expect(
        children.map((child) => child.className),
        view
      ).toEqual(["page-head", "page-list"]);
    }
    const settings = document.getElementById("account-view");
    expect(settings?.classList.contains("settings-page")).toBe(true);
    expect(settings?.querySelector(".page-list")).toBeNull();
    // The page's parts follow the notice and the state block.
    const container = document.querySelector(".container");
    expect([...(container?.children ?? [])].map((child) => child.id)).toEqual([
      "notifications",
      "state-block",
      "friends-view",
      "maps-view",
      "account-view",
    ]);
  });

  // spec: 02 FL-6, 09 LB-11
  it("with no friend in casual, says so and that the lobby works without friends", () => {
    shell.push(snapshot({ friends: [] }));
    const empty = document.getElementById("friends-empty");
    expect(empty?.classList.contains("hidden")).toBe(false);
    const parts = () =>
      [".empty-title", ".empty-sub"].map(
        (selector) => empty?.querySelector(selector)?.textContent
      );
    expect(empty?.querySelector(".empty-icon")).not.toBeNull();
    expect(parts()).toEqual([
      "No friends in casual",
      "The lobby works without friends too: it searches the lobby maps.",
    ]);
    click("#language-btn");
    expect(parts()).toEqual([
      "Друзей в casual нет",
      "Лобби работает и без друзей: поиск идёт по картам лобби.",
    ]);
  });

  // spec: 02 AP-6
  it("fits the account's picture to the profile's frame", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        account: { ...base.account, avatar: "data:image/gif;base64,R0lGOD" },
      })
    );
    expect(
      document
        .querySelector("#account-avatar img")
        ?.classList.contains("account-avatar-img")
    ).toBe(true);
  });

  // spec: 04 §10.4
  it("opens a map row into its servers", () => {
    const base = snapshot();
    const server = {
      server: "90071992547409921",
      score: [3, 1] as [number, number],
      rounds: 4,
      over: false,
      here: false,
      primePlayers: 1,
      check: null,
      friends: [],
      lobbyServer: false,
      excluded: false,
      notPrime: false,
      join: null,
    };
    shell.push(
      snapshot({
        maps: {
          ...base.maps,
          maps: [
            {
              map: "de_dust2",
              label: "Dust II",
              servers: 1,
              primeServers: 1,
              here: false,
              join: null,
              rows: [server],
            },
          ],
        },
      })
    );
    expect(document.querySelectorAll(".server-row")).toHaveLength(0);
    click(".map-row .friend-info");
    expect(document.querySelectorAll(".server-row")).toHaveLength(1);
    click(".server-row button[data-kind=server]");
    expect(shell.sent.at(-1)).toEqual({
      type: "join",
      target: {
        kind: "server",
        server: "90071992547409921",
        map: "de_dust2",
        label: "Dust II 3 : 1",
      },
    });
  });
});
