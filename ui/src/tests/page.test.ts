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
    expect(
      document.querySelector(".view-tab[data-view=maps] span")?.textContent
    ).toBe("Серверы");
    expect(document.querySelector("#friends .game-text")?.textContent).toBe(
      "Не в CS2"
    );
  });

  // spec: 07 C6
  it("sends every link through the shell, never navigating", () => {
    click("#token-page-btn");
    expect(shell.opened).toEqual([
      "steam://openurl/https://store.steampowered.com/pointssummary/ajaxgetasyncconfig",
    ]);
  });

  // spec: 07 L4, 07 L6, 04 §6.1, 07 L7
  it("tells the core which tab is open, and shows each tab's tool with it alone", () => {
    app.showView("maps");
    expect(shell.sent.at(-1)).toEqual({ type: "setView", view: "maps" });
    expect(
      document.getElementById("maps-view")?.classList.contains("hidden")
    ).toBe(false);
    expect(
      document
        .getElementById("friend-filter-input")
        ?.classList.contains("hidden")
    ).toBe(true);
    expect(
      document.getElementById("maps-prime-only")?.classList.contains("hidden")
    ).toBe(false);
    app.showView("friends");
    expect(
      document.getElementById("maps-prime-only")?.classList.contains("hidden")
    ).toBe(true);
    expect(
      document
        .getElementById("friend-filter-input")
        ?.classList.contains("hidden")
    ).toBe(false);
    // The Account tab has no tool beside the tabs (design/components.md, "Tabs").
    click(".view-tab[data-view=account]");
    expect(shell.sent.at(-1)).toEqual({ type: "setView", view: "account" });
    expect(
      [...document.querySelectorAll<HTMLElement>(".view-tab")].map((tab) =>
        tab.getAttribute("aria-selected")
      )
    ).toEqual(["false", "false", "true"]);
    expect(
      [...document.querySelectorAll<HTMLElement>("[data-tool-for]")].filter(
        (tool) => !tool.classList.contains("hidden")
      )
    ).toEqual([]);
    expect(
      document.getElementById("account-view")?.classList.contains("hidden")
    ).toBe(false);
  });

  // spec: 07 L4, 02 §15, 02 §16
  it("has three tabs, Friends, Servers and Account, and no fake friends anywhere", () => {
    const tabs = [...document.querySelectorAll<HTMLElement>(".view-tab")].map(
      (tab) => [tab.dataset.view, tab.querySelector("span")?.textContent]
    );
    // The Servers tab keeps the core's name for its view, "maps" (04 §6.1).
    expect(tabs).toEqual([
      ["friends", "Friends"],
      ["maps", "Servers"],
      ["account", "Account"],
    ]);
    expect(document.querySelectorAll(".app-view")).toHaveLength(3);
    // 0.9's account bar and panel above the tabs are gone (02 §16).
    expect(document.getElementById("account-bar")).toBeNull();
    expect(document.getElementById("account-panel")).toBeNull();
    expect(document.getElementById("account-edit-btn")).toBeNull();
    shell.push(snapshot({ friends: [friend()] }));
    expect(
      document.querySelectorAll("#friends .friend button[data-action=join]")
    ).toHaveLength(1);
    expect(document.body.innerHTML).not.toMatch(/fake/i);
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
