// The notice (02 §17, 07 §6; design/components.md, "Notice"; design/texts.md, "Notices"):
// one at a time above the state block, a drawn icon in its tone, a line over one sentence,
// its action and a square close. Each kind as the user reads it, in both languages; what
// its action does; replacement by the next; close; a language switch.

import { beforeEach, describe, expect, it } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { Notification } from "../contract";
import { setLanguage } from "../i18n";
import { FakeShell, ID, friend, snapshot } from "./fixtures";

const USER = "76561198000000001";
const SETTINGS = `steam://openurl/https://steamcommunity.com/profiles/${USER}/edit/settings/`;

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

function area(): HTMLElement {
  const found = document.getElementById("notifications");
  if (!found) throw new Error("#notifications is not on the page");
  return found;
}

/** What the notice area shows, as the user reads it; the action with its look. */
function drawn() {
  const notice = area().querySelector<HTMLElement>(".notice");
  const text = (selector: string) =>
    notice?.querySelector(`:scope > .notice-text > ${selector}`)?.textContent ??
    null;
  const action = notice?.querySelector<HTMLElement>(".notice-action") ?? null;
  const close = notice?.querySelector<HTMLElement>(".notice-close") ?? null;
  return {
    shown: !area().classList.contains("hidden") && notice !== null,
    kind: notice?.dataset.kind ?? null,
    tone: notice
      ? (["error", "warning", "info"].find((tone) =>
          notice.classList.contains(`notice-${tone}`)
        ) ?? null)
      : null,
    icon:
      notice?.querySelector<HTMLElement>(".notice-icon")?.dataset.icon ?? null,
    line: text(".notice-line"),
    sentence: text(".notice-sentence"),
    action: action
      ? `${action.textContent} (${action.classList.contains("cancel-btn") ? "grey" : "join"})`
      : null,
    close: close
      ? `${close.tagName} ${close.className} "${close.title}"`
      : null,
  };
}

let serial = 0;
function error(
  keys: string[],
  params: Record<string, string> = {}
): { notification: Notification } {
  serial += 1;
  return { notification: { serial, kind: "error", keys, params } };
}

function privacy(steamId = USER): { notification: Notification } {
  serial += 1;
  return {
    notification: {
      serial,
      kind: "privacy",
      keys: ["notice.privacy"],
      params: { steamId },
    },
  };
}

const CLOSE = `BUTTON icon-btn notice-close "Close"`;

describe("the notice", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    ({ shell, app } = mount());
  });

  // spec: 02 §17, 07 N1, 07 N2, 02 NT-1, 02 NT-2, 02 NT-6
  it("draws each kind of the design: its icon in its tone, the line, the sentence, its action and a square close", () => {
    const cases: [
      ReturnType<typeof error>,
      Partial<ReturnType<typeof drawn>>,
    ][] = [
      [
        error(["notice.noConnection"]),
        {
          kind: "noConnection",
          tone: "error",
          icon: "offline",
          line: "No connection to Steam",
          sentence: "The friends list did not load: Steam did not answer.",
          action: "Retry (grey)",
        },
      ],
      [
        error(["notice.tokenExpired"]),
        {
          kind: "tokenExpired",
          tone: "error",
          icon: "warning",
          line: "Steam token expired",
          sentence: "Joins and the lobby are off until a new token.",
          action: "New token (join)",
        },
      ],
      [
        error(["notice.tokenRejected"]),
        {
          kind: "tokenRejected",
          tone: "error",
          icon: "warning",
          line: "Steam turned the token down",
          sentence: "Joins stopped. A new token is needed.",
          action: "New token (join)",
        },
      ],
      [
        error(["notice.rateLimited"]),
        {
          kind: "rateLimited",
          tone: "error",
          icon: "warning",
          line: "Steam asks to wait",
          sentence: "Too many requests. Retrying a bit later.",
          action: null,
        },
      ],
      [
        privacy(),
        {
          kind: "privacy",
          tone: "info",
          icon: "info",
          line: "Steam returned no friends list",
          sentence: "The list may be hidden by privacy settings.",
          action: "Privacy (grey)",
        },
      ],
    ];
    for (const [given, expected] of cases) {
      shell.push(snapshot(given));
      expect(drawn(), expected.kind ?? "").toEqual({
        shown: true,
        close: CLOSE,
        ...expected,
      });
    }
    // 02 smell 27: the privacy notice no longer asks for an "Update Friend List" click.
    expect(area().textContent).not.toMatch(/Update Friend List/);
  });

  // spec: 02 §17, 07 N3, 07 I9
  it("says each kind in Russian as the design words it", () => {
    setLanguage("ru");
    const cases: [ReturnType<typeof error>, string, string, string | null][] = [
      [
        error(["notice.noConnection"]),
        "Нет связи со Steam",
        "Список друзей не загружен: Steam не ответил.",
        "Повторить (grey)",
      ],
      [
        error(["notice.tokenExpired"]),
        "Токен Steam истёк",
        "Подключение и лобби недоступны до нового токена.",
        "Новый токен (join)",
      ],
      [
        error(["notice.tokenRejected"]),
        "Steam отклонил токен",
        "Подключение остановлено. Нужен новый токен.",
        "Новый токен (join)",
      ],
      [
        error(["notice.rateLimited"]),
        "Steam просит подождать",
        "Слишком много запросов. Повтор — чуть позже.",
        null,
      ],
      [
        privacy(),
        "Steam не вернул список друзей",
        "Возможно, список скрыт настройками приватности.",
        "Приватность (grey)",
      ],
    ];
    for (const [given, line, sentence, action] of cases) {
      shell.push(snapshot({ ...given, language: "ru" }));
      expect(drawn()).toMatchObject({ line, sentence, action });
      expect(drawn().close).toBe(`BUTTON icon-btn notice-close "Закрыть"`);
    }
  });

  // spec: 02 NT-2, 07 N3, 02 LD-3
  it("tells every other error by its key: two parts as a line over a sentence, one part as a line, red, with no action", () => {
    const told = (
      keys: string[],
      params: Record<string, string> = {}
    ): Partial<ReturnType<typeof drawn>> => {
      shell.push(snapshot(error(keys, params)));
      const { kind, tone, icon, line, sentence, action } = drawn();
      return { kind, tone, icon, line, sentence, action };
    };
    const red = { kind: "error", tone: "error", icon: "warning", action: null };
    expect(told(["errors.steamError"], { status: "418" })).toEqual({
      ...red,
      line: "Steam answered with error 418",
      sentence: "Try again later.",
    });
    expect(told(["errors.tokenRejected"])).toEqual({
      ...red,
      line: "Steam turned the token down",
      sentence: "Get a new one.",
    });
    expect(told(["errors.noFriendsFound"])).toEqual({
      ...red,
      line: "No friends found in your friends list.",
      sentence: null,
    });
    expect(
      told(["validation.validSteamIdRequired", "validation.validAuthRequired"])
    ).toEqual({
      ...red,
      line: "Valid SteamID64 is required. Valid API Key or Token is required",
      sentence: null,
    });
    expect(told(["validation.vanityError"]).line).toBe(
      "Error resolving the profile link"
    );
    // The error's own words, as text, never as markup.
    expect(
      told(["errors.unexpected"], { message: "<img src=x onerror=alert(1)>" })
    ).toEqual({
      ...red,
      line: "Something went wrong",
      sentence: "<img src=x onerror=alert(1)>",
    });
    expect(area().querySelector("img[src=x]")).toBeNull();
  });

  // spec: 02 NT-6, 07 N3, 07 C6
  it("opens the user's privacy settings only for a SteamID64, through the shell", () => {
    shell.push(snapshot(privacy()));
    const button = area().querySelector<HTMLAnchorElement>(".notice-action");
    expect(button?.getAttribute("href")).toBe(SETTINGS);
    button?.click();
    expect(shell.opened).toEqual([SETTINGS]);
    shell.push(snapshot(privacy("123")));
    expect(drawn()).toMatchObject({ kind: "privacy", action: null });
  });

  // spec: 02 §17, 02 LD-1, 02 AP-1
  it("retries the friends list, and opens the account for a new token", () => {
    shell.push(snapshot(error(["notice.noConnection"])));
    area().querySelector<HTMLElement>(".notice-action")?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "load" });
    for (const key of ["notice.tokenExpired", "notice.tokenRejected"]) {
      shell.push(snapshot(error([key])));
      area().querySelector<HTMLElement>(".notice-action")?.click();
      expect(shell.sent.at(-1), key).toEqual({
        type: "editAccount",
        open: true,
      });
      expect(document.activeElement?.id, key).toBe("auth");
    }
  });

  // spec: 02 NT-1, 07 N1, 07 N2
  it("is hidden while there is none, and its close hides it, telling the core of its own", () => {
    // Empty, the area is out of the column (`#notifications:empty`, style.test.ts).
    expect(area().childNodes).toHaveLength(0);
    const shown = error(["notice.noConnection"]);
    shell.push(snapshot(shown));
    expect(drawn().shown).toBe(true);
    area().querySelector<HTMLElement>(".notice-close")?.click();
    expect(shell.sent.at(-1)).toEqual({ type: "dismissNotification" });
    expect(area().classList.contains("hidden")).toBe(true);
    expect(area().childElementCount).toBe(0);
    // The same notification in the next snapshot, before the core drops it, stays closed.
    shell.push(snapshot(shown));
    expect(drawn().shown).toBe(false);
    // A help is the page's own: its close tells the core nothing.
    app.notifications.showHelp("token");
    const sent = shell.sent.length;
    area().querySelector<HTMLElement>(".notice-close")?.click();
    expect(shell.sent).toHaveLength(sent);
    expect(drawn().shown).toBe(false);
  });

  // spec: 07 §6, 02 §17, 02 NT-4
  it("shows one at a time: the next replaces the one shown, a help and an error alike", () => {
    shell.push(snapshot(error(["notice.noConnection"])));
    shell.push(snapshot(error(["notice.rateLimited"])));
    expect(area().querySelectorAll(".notice")).toHaveLength(1);
    expect(drawn().kind).toBe("rateLimited");
    app.notifications.showHelp("token");
    expect(area().querySelectorAll(".notice")).toHaveLength(1);
    expect(drawn().kind).toBe("help");
    shell.push(snapshot(privacy()));
    expect(area().querySelectorAll(".notice")).toHaveLength(1);
    expect(drawn().kind).toBe("privacy");
    // The core drops its notification once the friends list loads.
    shell.push(snapshot({ notification: null }));
    expect(drawn().shown).toBe(false);
  });

  // spec: 07 N5, 02 NT-3, 07 I6
  it("is told again in the new language at a switch, its action and close with it", () => {
    shell.push(snapshot(error(["notice.tokenRejected"])));
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(drawn()).toMatchObject({
      kind: "tokenRejected",
      line: "Steam отклонил токен",
      sentence: "Подключение остановлено. Нужен новый токен.",
      action: "Новый токен (join)",
      close: `BUTTON icon-btn notice-close "Закрыть"`,
    });
    app.notifications.showHelp("steamId");
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(drawn().line).toBe("How to Get Your SteamID64");
  });

  // spec: 02 NT-7, 07 N4
  it("draws a help as an info notice: its title the line, its ways under it, its links the app's one link look", () => {
    app.notifications.showHelp("token");
    expect(drawn()).toEqual({
      shown: true,
      kind: "help",
      tone: "info",
      icon: "info",
      line: "How to Get Your Steam API Token or Key",
      sentence: null,
      action: null,
      close: CLOSE,
    });
    const links = [
      ...area().querySelectorAll<HTMLAnchorElement>(".notice-more a"),
    ];
    expect(links.map((link) => link.getAttribute("href"))).toEqual([
      "steam://openurl/https://store.steampowered.com/pointssummary/ajaxgetasyncconfig",
      "steam://openurl/https://steamcommunity.com/dev/apikey",
    ]);
    for (const link of links) expect(link.className).toBe("link-btn");
    expect(
      [...area().querySelectorAll(".notice-section-title")].map(
        (title) => title.textContent
      )
    ).toEqual(["Option 1: Token (Recommended)", "Option 2: API Key"]);
    app.notifications.showHelp("steamId");
    expect(area().querySelector(".notice-more a")?.getAttribute("href")).toBe(
      "steam://url/SteamIDMyProfile"
    );
    // No template sets a look of its own: the stylesheet alone does.
    expect(area().querySelector("[style]")).toBeNull();
  });

  // spec: 07 §2, 03 §11
  it("stands above the state block, a join's block staying as it is", () => {
    shell.push(
      snapshot({
        ...error(["notice.rateLimited"]),
        friends: [friend({ join: "waiting" })],
        joins: [
          { id: ID, kind: "friend", target: ID, name: null, status: "waiting" },
        ],
      })
    );
    const block = document.getElementById("state-block");
    expect(block?.classList.contains("hidden")).toBe(false);
    expect(area().nextElementSibling).toBe(block);
    expect(drawn().kind).toBe("rateLimited");
  });
});
