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
          sentence:
            "Joins and the lobby are off until an API key or a new token.",
          action: "Enter key (join)",
        },
      ],
      [
        error(["notice.tokenRejected"]),
        {
          kind: "tokenRejected",
          tone: "error",
          icon: "warning",
          line: "Steam turned the token down",
          sentence: "Joins stopped. An API key or a new token is needed.",
          action: "Enter key (join)",
        },
      ],
      [
        error(["notice.rateLimited"]),
        {
          kind: "rateLimited",
          tone: "error",
          icon: "warning",
          line: "Steam asks to wait",
          sentence: "Too many requests at once. The friends list did not load.",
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
          sentence:
            "The list is hidden. It only has to be open for the load; then it can be hidden again.",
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
    // The close's sign is the title bar's own cross, at the same size.
    const cross = area().querySelector(".notice-close img");
    const windowCross = document.querySelector("#window-close img");
    expect(cross?.getAttribute("src")).toBe(windowCross?.getAttribute("src"));
    expect(cross?.className).toBe(windowCross?.className);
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
        "Подключение и лобби недоступны до ключа API или нового токена.",
        "Ввести ключ (join)",
      ],
      [
        error(["notice.tokenRejected"]),
        "Steam отклонил токен",
        "Подключение остановлено. Нужен ключ API или новый токен.",
        "Ввести ключ (join)",
      ],
      [
        error(["notice.rateLimited"]),
        "Steam просит подождать",
        "Слишком много запросов сразу. Список друзей не загружен.",
        null,
      ],
      [
        privacy(),
        "Steam не вернул список друзей",
        "Список закрыт. Открыть его нужно только на время загрузки, потом можно снова закрыть.",
        "Приватность (grey)",
      ],
    ];
    for (const [given, line, sentence, action] of cases) {
      shell.push(snapshot({ ...given, language: "ru" }));
      expect(drawn()).toMatchObject({ line, sentence, action });
      expect(drawn().close).toBe(`BUTTON icon-btn notice-close "Закрыть"`);
    }
  });

  // spec: 02 NT-2, 07 N3, 02 LD-3, 02 LD-7
  it("tells every other error by its key: two parts as a line over a sentence, one part as a line, red with the warning sign", () => {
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
      sentence: "The friends list did not load.",
      action: "Retry (grey)",
    });
    expect(told(["errors.steamUnavailable"])).toEqual({
      ...red,
      line: "Steam is unavailable right now",
      sentence: "The friends list did not load.",
      action: "Retry (grey)",
    });
    expect(told(["errors.tokenRejected"])).toEqual({
      ...red,
      line: "Steam turned the token down",
      sentence: "An API key or a new token is needed.",
      action: "Enter key (join)",
    });
    expect(told(["errors.keyRejected"])).toEqual({
      ...red,
      line: "Steam turned the key down",
      sentence: "The key needs checking.",
      action: "Enter key (grey)",
    });
    expect(told(["joinBlocked.steamId"])).toEqual({
      ...red,
      line: "SteamID64 needed",
      sentence: "An API key does not name the account.",
      action: "Settings (grey)",
    });
    expect(told(["joinBlocked.turnedDown"])).toEqual({
      ...red,
      line: "Steam turned the token or key down",
      sentence: "A new one is needed first.",
      action: "Enter key (join)",
    });
    expect(told(["validation.vanityNotResolved"])).toEqual({
      ...red,
      line: "The profile link did not resolve",
      sentence: "The SteamID64 is entered by hand then.",
    });
    // One line each, with no sentence and no action.
    for (const [key, line] of [
      ["joinBlocked.credential", "A Steam token or API key is needed first."],
      ["errors.pleaseEnterSteamIdAndApiKey", "SteamID64 and API key needed"],
      [
        "validation.vanityNeedsAuth",
        "Profile links are read with a token or key",
      ],
      ["errors.noFriendsFound", "The friends list is empty."],
    ] as const)
      expect(told([key]), key).toEqual({ ...red, line, sentence: null });
    expect(
      told(["validation.validSteamIdRequired", "validation.validAuthRequired"])
    ).toEqual({
      ...red,
      line: "A valid SteamID64 is needed. A valid API key or token is needed",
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

  // spec: 02 NT-2, 07 N3, 07 I9
  it("says the other errors in Russian, their actions with them", () => {
    setLanguage("ru");
    const cases: [string[], Record<string, string>, string, string | null][] = [
      [
        ["errors.steamError"],
        { status: "503" },
        "Steam ответил ошибкой 503",
        "Повторить (grey)",
      ],
      [
        ["errors.tokenRejected"],
        {},
        "Steam отклонил токен",
        "Ввести ключ (join)",
      ],
      [["errors.keyRejected"], {}, "Steam отклонил ключ", "Ввести ключ (grey)"],
      [["joinBlocked.steamId"], {}, "Нужен SteamID64", "Настройки (grey)"],
      [
        ["joinBlocked.turnedDown"],
        {},
        "Steam отклонил токен или ключ",
        "Ввести ключ (join)",
      ],
      [
        ["joinBlocked.credential"],
        {},
        "Сначала нужен токен Steam или ключ API.",
        null,
      ],
      [["errors.noFriendsFound"], {}, "Список друзей пуст.", null],
      [
        ["validation.validSteamIdRequired", "validation.validAuthRequired"],
        {},
        "Нужен правильный SteamID64. Нужен правильный ключ API или токен",
        null,
      ],
    ];
    for (const [keys, params, line, action] of cases) {
      shell.push(snapshot({ ...error(keys, params), language: "ru" }));
      expect(drawn(), keys.join()).toMatchObject({ line, action });
    }
    const sentences: [string, string][] = [
      ["errors.steamUnavailable", "Список друзей не загружен."],
      ["errors.tokenRejected", "Нужен ключ API или новый токен."],
      ["errors.keyRejected", "Ключ нужно проверить."],
      ["joinBlocked.steamId", "Ключ API не указывает аккаунт."],
      ["joinBlocked.turnedDown", "Сначала нужен новый."],
      ["validation.vanityNotResolved", "SteamID64 тогда вводится вручную."],
    ];
    for (const [key, sentence] of sentences) {
      shell.push(snapshot({ ...error([key]), language: "ru" }));
      expect(drawn().sentence, key).toBe(sentence);
    }
  });

  // spec: 02 §17, 02 NT-2, 02 LD-1, 02 AP-1, 02 TF-2
  it("retries the friends list, and opens the account for a new token, the key or the SteamID64", () => {
    const load = { type: "load" };
    const edit = { type: "editAccount", open: true };
    const cases: [string, Record<string, string>, string, object][] = [
      ["notice.noConnection", {}, "Retry (grey)", load],
      ["errors.steamUnavailable", {}, "Retry (grey)", load],
      ["errors.steamError", { status: "503" }, "Retry (grey)", load],
      ["notice.tokenExpired", {}, "Enter key (join)", edit],
      ["notice.tokenRejected", {}, "Enter key (join)", edit],
      ["errors.tokenRejected", {}, "Enter key (join)", edit],
      ["joinBlocked.turnedDown", {}, "Enter key (join)", edit],
      // The panel has one field for a token or a key: Enter key takes the keyboard there.
      ["errors.keyRejected", {}, "Enter key (grey)", edit],
      ["joinBlocked.steamId", {}, "Settings (grey)", edit],
    ];
    for (const [key, params, label, message] of cases) {
      (document.activeElement as HTMLElement | null)?.blur();
      shell.push(snapshot(error([key], params)));
      expect(drawn().action, key).toBe(label);
      area().querySelector<HTMLElement>(".notice-action")?.click();
      expect(shell.sent.at(-1), key).toEqual(message);
      // The missing SteamID64's Account goes to that field; the rest to the token field.
      const field = key === "joinBlocked.steamId" ? "steam-id" : "auth";
      expect(document.activeElement?.id === field, key).toBe(message === edit);
      // The account is on Settings now (02 §16).
      if (message === edit) expect(app.currentView(), key).toBe("account");
      app.showView("friends");
    }
    // The rate limit has no action: nothing is retried behind the user's back.
    shell.push(snapshot(error(["notice.rateLimited"])));
    expect(drawn().action).toBeNull();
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
      sentence: "Подключение остановлено. Нужен ключ API или новый токен.",
      action: "Ввести ключ (join)",
      close: `BUTTON icon-btn notice-close "Закрыть"`,
    });
    app.notifications.showHelp("steamId");
    document.querySelector<HTMLElement>("#language-btn")?.click();
    expect(drawn().line).toBe("SteamID64: where to find it");
  });

  // spec: 02 NT-7, 07 N4
  it("draws a help as an info notice: its title the line, its ways under it, its links the app's one link look", () => {
    app.notifications.showHelp("token");
    expect(drawn()).toEqual({
      shown: true,
      kind: "help",
      tone: "info",
      icon: "info",
      line: "Steam Web API key: how to get one",
      sentence: null,
      action: null,
      close: CLOSE,
    });
    const links = [
      ...area().querySelectorAll<HTMLAnchorElement>(".notice-more a"),
    ];
    expect(links.map((link) => link.getAttribute("href"))).toEqual([
      "steam://openurl/https://steamcommunity.com/dev/apikey",
    ]);
    for (const link of links) expect(link.className).toBe("link-btn");
    expect(
      [...area().querySelectorAll(".notice-section-title")].map(
        (title) => title.textContent
      )
    ).toEqual(["Steam Web API key (recommended)", "Token"]);
    app.notifications.showHelp("steamId");
    expect(area().querySelector(".notice-more a")?.getAttribute("href")).toBe(
      "steam://url/SteamIDMyProfile"
    );
    // No template sets a look of its own: the stylesheet alone does.
    expect(area().querySelector("[style]")).toBeNull();
  });

  // spec: 02 NT-7, 07 N4, 02 SI-5, 07 I9, 07 I7
  it("words the helps as the design session did, in both languages", () => {
    /** The help as read: its line, each way's name, each link's text and tooltip. */
    const help = (card: "steamId" | "token") => {
      app.notifications.showHelp(card);
      return {
        line: drawn().line,
        ways: [...area().querySelectorAll(".notice-section-title")].map(
          (title) => title.textContent
        ),
        links: [
          ...area().querySelectorAll<HTMLAnchorElement>(".notice-more a"),
        ].map((link) => `${link.textContent} / ${link.title}`),
        text: area().querySelector(".notice-more")?.textContent ?? "",
        bold: [...area().querySelectorAll(".notice-more strong")].map(
          (bold) => bold.textContent
        ),
      };
    };
    const token = help("token");
    expect(token).toMatchObject({
      line: "Steam Web API key: how to get one",
      ways: ["Steam Web API key (recommended)", "Token"],
      links: [
        "Open the API key page in Steam / Opens the API key page in the Steam client.",
      ],
      bold: ["localhost", "Ctrl+A", "Ctrl+C", "Ctrl+V", "SteamID64"],
    });
    // 02 SI-7 and smell 28: the SteamID64 comes from Steam, and the link explains another.
    expect(token.text).toContain(
      "A key does not name the account, so the SteamID64 is taken from Steam on this computer. Another one is entered by hand: the «SteamID64» link next to its field explains where to find it."
    );
    expect(token.text).not.toMatch(/field label/);
    // 02 NT-7 (1.0): the token stays, with no link, since Steam's pages show none.
    expect(token.text).toContain(
      "Steam's pages stopped showing the token in December 2026. The field still takes one"
    );
    expect(token.text).toContain(
      "The key and the token are kept on this computer only, encrypted by Windows for this Windows user. Every request goes to the official Steam Web API only."
    );
    expect(help("steamId")).toMatchObject({
      line: "SteamID64: where to find it",
      ways: ["From the profile link (recommended)", "By hand"],
      links: [
        "Open the profile in Steam / Opens the signed-in account's profile in the Steam client.",
      ],
      bold: ["SteamID64", "SteamID64"],
    });
    setLanguage("ru");
    expect(help("token")).toMatchObject({
      line: "Ключ Steam Web API: как получить",
      ways: ["Ключ Steam Web API (рекомендуется)", "Токен"],
      links: [
        "Открыть страницу ключа API в Steam / Открывает страницу ключа API в клиенте Steam.",
      ],
    });
    expect(help("token").text).toContain(
      "ссылка «SteamID64» рядом с его полем объясняет, где его взять."
    );
    const steamId = help("steamId");
    expect(steamId).toMatchObject({
      line: "SteamID64: где взять",
      ways: ["По ссылке на профиль (рекомендуется)", "Вручную"],
      links: [
        "Открыть профиль в Steam / Открывает профиль текущего аккаунта в клиенте Steam.",
      ],
    });
    expect(steamId.text).toContain(
      "SteamID64 указывает аккаунт в запросах к Steam Web API."
    );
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
