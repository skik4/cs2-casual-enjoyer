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

  // spec: 03 §11
  it("lists every running join in the bar, each with its own Cancel", () => {
    shell.push(
      snapshot({
        joins: [
          {
            id: ID,
            kind: "friend",
            target: ID,
            name: "Gabe",
            status: "waiting",
          },
          {
            id: "map-de_dust2",
            kind: "map",
            target: "de_dust2",
            name: "Dust II",
            status: "connecting",
          },
        ],
      })
    );
    const lines = document.querySelectorAll("#join-bar .join-bar");
    expect(lines).toHaveLength(2);
    expect(lines[1]?.querySelector(".join-bar-title")?.textContent).toBe(
      "Joining Dust II"
    );
    click("#join-bar button[data-id='map-de_dust2']");
    expect(shell.sent.at(-1)).toEqual({ type: "cancel", id: "map-de_dust2" });
  });

  // spec: 02 AP-1, 02 §2
  it("forces the panel while the account cannot work, its token field empty", () => {
    const base = snapshot();
    shell.push(
      snapshot({
        account: { ...base.account, panel: "setup", savedKind: "key" },
      })
    );
    expect(
      document.getElementById("account-panel")?.classList.contains("hidden")
    ).toBe(false);
    expect(
      document.getElementById("account-bar")?.classList.contains("hidden")
    ).toBe(true);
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
    ).toBe("Карты");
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

  // spec: 07 L4, 07 L6, 04 §6.1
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
      document.getElementById("map-finder-status")?.classList.contains("hidden")
    ).toBe(false);
  });

  // spec: 07 L4, 02 §15
  it("has two tabs, Friends and Maps, and no fake friends anywhere", () => {
    const tabs = [...document.querySelectorAll<HTMLElement>(".view-tab")].map(
      (tab) => tab.dataset.view
    );
    expect(tabs).toEqual(["friends", "maps"]);
    expect(document.querySelectorAll(".app-view")).toHaveLength(2);
    shell.push(snapshot({ friends: [friend()] }));
    expect(
      document.querySelectorAll("#friends .friend button[data-action]")
    ).toHaveLength(1);
    expect(document.body.innerHTML).not.toMatch(/fake/i);
  });

  // spec: 03 §3, 07 I2
  it("re-renders the launch overlay in the new language, with the overlay up (PR #16 item 4)", () => {
    shell.push(snapshot({ launch: { phase: "launching", forJoin: true } }));
    expect(document.querySelector(".cs2-launch-title")?.textContent).toBe(
      "Launching CS2..."
    );
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(document.querySelector(".cs2-launch-title")?.textContent).toBe(
      "Запуск CS2..."
    );
    expect(document.querySelector("[data-action=launch]")?.textContent).toBe(
      "Запуск..."
    );
  });

  // spec: 05 §10.5, 05 §10.4
  it("says CS2 runs already with Close alone, and the footer reads as busy while it asks", () => {
    shell.push(snapshot({ gsi: "waiting", launchOfferBusy: true }));
    const footer = document.getElementById("gsi-status");
    expect(footer?.classList.contains("busy")).toBe(true);
    const sent = shell.sent.length;
    footer?.click();
    expect(shell.sent.length, "a second press asks nothing").toBe(sent);
    shell.push(snapshot({ launch: { phase: "running", forJoin: false } }));
    expect(document.querySelector(".cs2-launch-title")?.textContent).toBe(
      "CS2 Is Already Running"
    );
    expect(document.querySelector(".cs2-launch-hint")?.textContent).toContain(
      "CS2 connected"
    );
    expect(document.querySelector("[data-action=launch]")).toBeNull();
    expect(document.activeElement?.getAttribute("data-action")).toBe("close");
    shell.push(snapshot({ launch: { phase: "offer", forJoin: false } }));
    expect(document.querySelector(".cs2-launch-title")?.textContent).toBe(
      "Launch CS2?"
    );
  });

  // spec: 05 §6
  it("offers the launch from the footer's text while waiting for CS2 alone, by click or key", () => {
    shell.push(snapshot({ gsi: "waiting" }));
    const footer = document.getElementById("gsi-status");
    if (!footer) throw new Error("no footer status");
    const offers = () =>
      shell.sent.filter((input) => input.type === "offerLaunch").length;
    const key = (type: string, init: KeyboardEventInit) => {
      const event = new KeyboardEvent(type, {
        bubbles: true,
        cancelable: true,
        ...init,
      });
      footer.dispatchEvent(event);
      return event;
    };
    expect(footer.tagName, "text, not a button").toBe("SPAN");
    expect(footer.getAttribute("role")).toBe("button");
    expect(footer.tabIndex).toBe(0);
    footer.click();
    expect(offers()).toBe(1);
    key("keydown", { key: "Enter" });
    expect(offers()).toBe(2);
    key("keydown", { key: "Enter", repeat: true });
    expect(offers(), "no auto-repeat").toBe(2);
    expect(key("keydown", { key: " " }).defaultPrevented).toBe(true);
    expect(offers(), "Space acts on key up").toBe(2);
    key("keyup", { key: " " });
    expect(offers()).toBe(3);
    shell.push(snapshot({ gsi: "active" }));
    expect(footer.hasAttribute("role")).toBe(false);
    expect(footer.hasAttribute("tabindex")).toBe(false);
    footer.click();
    expect(key("keydown", { key: "Enter" }).defaultPrevented).toBe(false);
    key("keyup", { key: " " });
    expect(offers(), "plain text answers nothing").toBe(3);
  });

  // spec: 02 AP-4
  it("fits the account's picture to the bar's frame", () => {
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

  // spec: 03 §3
  it("keeps the launch overlay's panel through snapshots and phases, so it shows up once", () => {
    shell.push(snapshot({ launch: { phase: "offer", forJoin: false } }));
    const panel = document.querySelector(".cs2-launch-content");
    const title = document.querySelector(".cs2-launch-title");
    shell.push(snapshot({ launch: { phase: "offer", forJoin: false } }));
    shell.push(
      snapshot({ launch: { phase: "offer", forJoin: false }, gsi: "active" })
    );
    expect(document.querySelector(".cs2-launch-content")).toBe(panel);
    expect(document.querySelector(".cs2-launch-title")).toBe(title);
    shell.push(snapshot({ launch: { phase: "launching", forJoin: false } }));
    expect(document.querySelector(".cs2-launch-content")).toBe(panel);
    expect(panel?.getAttribute("data-phase")).toBe("launching");
    shell.push(snapshot());
    expect(document.querySelector(".cs2-launch-content")).toBeNull();
  });

  // spec: 03 §11
  it("keeps each join's line through snapshots, so its spinner turns on", () => {
    const join = {
      id: ID,
      kind: "friend" as const,
      target: ID,
      name: "Gabe",
      status: "waiting" as const,
    };
    shell.push(snapshot({ joins: [join] }));
    const line = document.querySelector("#join-bar .join-bar");
    shell.push(snapshot({ joins: [{ ...join, status: "connecting" }] }));
    expect(document.querySelector("#join-bar .join-bar")).toBe(line);
    expect(line?.querySelector(".join-bar-detail")?.textContent).toBe(
      "Connect sent, waiting for CS2"
    );
    shell.push(snapshot({ joins: [{ ...join, status: "joined" }] }));
    expect(line?.querySelector("button")?.classList.contains("hidden")).toBe(
      true
    );
    shell.push(snapshot());
    expect(
      document.getElementById("join-bar")?.classList.contains("hidden")
    ).toBe(true);
  });

  // spec: 03 §3
  it("shows the launch overlay the core asks for, and its buttons answer it", () => {
    shell.push(snapshot({ launch: { phase: "offer", forJoin: true } }));
    expect(document.querySelector(".cs2-launch-title")?.textContent).toBe(
      "Launch CS2 First"
    );
    click("[data-action=launch]");
    expect(shell.sent.at(-1)).toEqual({ type: "launch" });
    shell.push(snapshot({ launch: { phase: "launching", forJoin: true } }));
    expect(
      document.querySelector<HTMLButtonElement>("[data-action=launch]")
        ?.disabled
    ).toBe(true);
    click("[data-action=close]");
    expect(shell.sent.at(-1)).toEqual({ type: "closeLaunch" });
  });

  // spec: 04 §10.4, 04 §12.1
  it("opens a map row into its servers, and pins it", () => {
    const base = snapshot();
    const server = {
      server: "90071992547409921",
      score: [3, 1] as [number, number],
      rounds: 4,
      over: false,
      free: true,
      here: false,
      primePlayers: 1,
      check: null,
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
              free: 1,
              primeServers: 1,
              here: false,
              pinned: false,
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
    click("[data-pin]");
    expect(shell.sent.at(-1)).toEqual({ type: "togglePin", map: "de_dust2" });
  });
});
