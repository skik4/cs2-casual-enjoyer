// The Account tab (02 §16; design/components.md, "Account tab" and "Setup"): the profile in
// each state of the token, its rows, the setup's three steps, editing with Close, the first
// start, and the account opened for editing from a notice; the token's last hour as a
// notice (02 NT-2); both languages.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import page from "../../index.html?raw";
import { App } from "../app";
import type { AccountView, Notification, Snapshot } from "../contract";
import { setLanguage } from "../i18n";
import { FakeShell, snapshot } from "./fixtures";

const NOW = new Date(2026, 10, 27, 12, 0, 0).getTime();
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const USER = "76561190000000001";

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

function element(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`${selector} is not on the page`);
  return found;
}

function shown(selector: string): boolean {
  return !element(selector).closest(".hidden");
}

function text(selector: string): string | null {
  return element(selector).textContent;
}

/** A working account with an invented name, its token valid for `left` ms. */
function account(over: Partial<AccountView> = {}): AccountView {
  return {
    ...snapshot().account,
    steamId: USER,
    savedSteamId: USER,
    name: "Player",
    expiresAt: NOW + 10 * HOUR,
    savedExpiresAt: NOW + 10 * HOUR,
    ...over,
  };
}

function with_(over: Partial<AccountView>, rest: Partial<Snapshot> = {}) {
  return snapshot({ account: account(over), ...rest });
}

/** The setup's steps as drawn: each number's state and what it shows. */
function steps(): string[] {
  return [...document.querySelectorAll<HTMLElement>(".account-step")].map(
    (step) => {
      const number = step.querySelector(".step-num");
      return `${step.dataset.state ?? ""} ${number?.className ?? ""} "${number?.textContent ?? ""}"`;
    }
  );
}

/** The profile's rows, as the user reads them: title, sentence, button. */
function rows(): string[] {
  return [...document.querySelectorAll<HTMLElement>(".account-row")].map(
    (row) => {
      const button = row.querySelector("button");
      return [
        row.querySelector(".personaname")?.textContent,
        row.querySelector(".game-line")?.textContent,
        button ? `[${button.textContent.trim()}]` : "",
      ]
        .join(" / ")
        .replace(/ \/ $/, "");
    }
  );
}

let serial = 100;
function notice(keys: string[], params: Record<string, string> = {}) {
  serial += 1;
  const notification: Notification = { serial, kind: "error", keys, params };
  return { notification };
}

function drawnNotice() {
  const notice = document.querySelector<HTMLElement>("#notifications .notice");
  if (!notice) return null;
  const action = notice.querySelector<HTMLElement>(".notice-action");
  return {
    kind: notice.dataset.kind,
    tone: ["error", "warning", "info"].find((tone) =>
      notice.classList.contains(`notice-${tone}`)
    ),
    icon: notice.querySelector<HTMLElement>(".notice-icon")?.dataset.icon,
    line: notice.querySelector(".notice-line")?.textContent,
    sentence: notice.querySelector(".notice-sentence")?.textContent,
    action: action
      ? `${action.textContent} (${action.classList.contains("cancel-btn") ? "grey" : "join"})`
      : null,
  };
}

describe("the Account tab", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(NOW);
    ({ shell, app } = mount());
  });

  afterEach(() => {
    app.tutorial.stop();
    vi.useRealTimers();
  });

  // spec: 02 AP-1, 02 AP-5, 02 AP-6, 02 AP-7, 02 EX-2, 02 RJ-3
  it("shows the profile while the account works: picture, name, the token line with its dot, Refresh friends", () => {
    shell.push(with_({}));
    app.showView("account");
    expect(shown("#account-profile")).toBe(true);
    expect(shown("#account-setup")).toBe(false);
    expect(text("#account-name")).toBe("Player");
    expect(text("#account-avatar")).toBe("P");
    expect(text("#refresh-friends-btn")?.trim()).toBe("Refresh friends");
    const line = () => ({
      dot: element("#account-status .account-dot").className,
      text: text("#account-status .account-status-text"),
    });
    expect(line()).toEqual({
      dot: "account-dot dot-green",
      text: "Token valid until 27.11, 22:00",
    });
    shell.push(with_({ state: "warn", expiresAt: NOW + 25 * MINUTE }));
    expect(line()).toEqual({
      dot: "account-dot dot-yellow",
      text: "Token expires in 25 min",
    });
    shell.push(with_({ state: "expired", expiresAt: NOW }));
    expect(line()).toEqual({
      dot: "account-dot dot-red",
      text: "Token expired",
    });
    shell.push(with_({ state: "turnedDown" }));
    expect(line()).toEqual({
      dot: "account-dot dot-red",
      text: "Steam turned the token down",
    });
    shell.push(with_({ kind: "key", expiresAt: null, state: "ok" }));
    expect(line()).toEqual({
      dot: "account-dot dot-green",
      text: "Steam Web API key",
    });
    // 02 AP-5: the SteamID64 until Steam names the account.
    shell.push(with_({ name: null }));
    expect(text("#account-name")).toBe(USER);
  });

  // spec: 02 EX-3, 02 EX-2
  it("counts the last hour's minutes down every minute, the state the core's", () => {
    shell.push(with_({ state: "warn", expiresAt: NOW + 30 * MINUTE }));
    expect(text("#account-status .account-status-text")).toBe(
      "Token expires in 30 min"
    );
    vi.setSystemTime(NOW + 10 * MINUTE);
    app.tick();
    expect(text("#account-status .account-status-text")).toBe(
      "Token expires in 20 min"
    );
    expect(element("#account-status .account-dot").className).toBe(
      "account-dot dot-yellow"
    );
  });

  // spec: 02 §16, 02 SI-1, 02 SI-3, 02 SI-7, 02 NT-2, 02 TF-2, 02 LD-5, 02 AP-4
  it("lists the credential and the SteamID, each with its sentence and one long button or none", () => {
    // A token in use: its row offers the key, which does not expire.
    shell.push(with_({}));
    expect(rows()).toEqual([
      "Steam token / Lasts about a day. A Steam Web API key does not expire. / [Enter key]",
      "SteamID / Taken from the token",
    ]);
    for (const button of document.querySelectorAll(".account-row button"))
      expect(button.className).toBe("action-btn cancel-btn");
    // A key in use: its row, and the SteamID64 alone, typed or taken from Steam.
    shell.push(with_({ kind: "key", expiresAt: null }));
    expect(rows()).toEqual([
      "Steam Web API key / Does not expire. It comes from the key page in Steam. / [New key]",
      `SteamID / ${USER}`,
    ]);
    // Refresh friends loads, as Load friends does (02 §8).
    element("#refresh-friends-btn").click();
    expect(shell.sent.at(-1)).toEqual({ type: "load" });
    shell.push(with_({ loading: true, loadEnabled: false }));
    expect(element("#refresh-friends-btn").hasAttribute("disabled")).toBe(true);
    // The ellipsis sign, as "Checking for updates…" writes it.
    expect(text("#refresh-friends-btn")).toBe("Loading…");
    shell.push(
      with_({ panel: "setup", loading: true, loadEnabled: false, kind: null })
    );
    expect(text("#update-friends-btn")).toBe("Loading…");
  });

  // spec: 02 SI-7, 02 SI-4
  it("puts the steamid the core fills into the field", () => {
    const fresh = {
      panel: "setup",
      kind: "key",
      expiresAt: null,
      steamId: null,
      savedSteamId: null,
    } as const;
    shell.push(with_(fresh));
    const field = element("#steam-id") as HTMLInputElement;
    expect(field.value).toBe("");
    const filled = "76561190000000004";
    shell.push(
      with_({
        ...fresh,
        steamId: filled,
        steamIdFill: { serial: 7, value: filled },
      })
    );
    expect(field.value).toBe(filled);
    // The same fill again leaves what the user typed since.
    field.value = "7656";
    shell.push(
      with_({
        ...fresh,
        steamId: null,
        steamIdFill: { serial: 7, value: filled },
      })
    );
    expect(field.value).toBe("7656");
  });

  // spec: 02 AP-1, 02 TF-2, 02 NT-2
  it("opens its setup for editing from a row, the keyboard in the token field, and Close brings the profile back", () => {
    shell.push(with_({}));
    app.showView("account");
    expect(shown("#account-close-btn")).toBe(false);
    element("#credential-btn").click();
    expect(shell.sent.at(-1)).toEqual({ type: "editAccount", open: true });
    shell.push(with_({ panel: "editing" }));
    expect(shown("#account-setup")).toBe(true);
    expect(shown("#account-profile")).toBe(false);
    expect(document.activeElement?.id).toBe("auth");
    expect(shown("#account-close-btn")).toBe(true);
    expect(text("#account-close-btn")?.trim()).toBe("Close");
    element("#account-close-btn").click();
    expect(shell.sent.at(-1)).toEqual({ type: "editAccount", open: false });
    shell.push(with_({}));
    expect(shown("#account-profile")).toBe(true);
    (document.activeElement as HTMLElement | null)?.blur();
    shell.push(with_({ kind: "key", expiresAt: null }));
    element("#credential-btn").click();
    expect(shell.sent.at(-1)).toEqual({ type: "editAccount", open: true });
    expect(document.activeElement?.id, "one field for a token or a key").toBe(
      "auth"
    );
    // The setup the app forces has no Close (02 AP-1).
    shell.push(with_({ panel: "setup" }));
    expect(shown("#account-close-btn")).toBe(false);
  });

  // spec: 02 NT-2, 02 AP-1, 02 TF-2, 07 L4
  it("opens from a notice's New token, Enter key or Account on the Account tab, the keyboard in the token or SteamID64 field", () => {
    for (const [key, field] of [
      ["notice.tokenExpired", "auth"],
      ["errors.keyRejected", "auth"],
      ["joinBlocked.steamId", "steam-id"],
    ] as const) {
      app.showView("friends");
      (document.activeElement as HTMLElement | null)?.blur();
      shell.push(with_({ kind: "key", expiresAt: null }, notice([key])));
      element("#notifications .notice-action").click();
      expect(app.currentView(), key).toBe("account");
      expect(shell.sent.at(-1), key).toEqual({
        type: "editAccount",
        open: true,
      });
      shell.push(with_({ kind: "key", expiresAt: null, panel: "editing" }));
      expect(document.activeElement?.id, key).toBe(field);
    }
  });

  // spec: 02 AP-3, 02 SI-3, 02 VA-3, 02 TF-2, 02 NT-7
  it("draws the setup's three steps: the current one blue, the done ones green with a check, Load friends off until valid", () => {
    const empty = {
      panel: "setup" as const,
      steamId: null,
      savedSteamId: null,
      name: null,
      kind: null,
      expiresAt: null,
      savedKind: null,
      savedExpiresAt: null,
      tokenLook: "empty" as const,
      steamIdLook: "empty" as const,
      loadEnabled: false,
    };
    shell.push(with_(empty));
    expect(steps()).toEqual([
      'current step-num current "1"',
      'ahead step-num ahead "2"',
      'ahead step-num ahead "3"',
    ]);
    const auth = element("#auth") as HTMLInputElement;
    expect(auth.placeholder).toBe("The API key page's contents");
    expect(element("#update-friends-btn").hasAttribute("disabled")).toBe(true);
    expect(text("#update-friends-btn")?.trim()).toBe("Load friends");
    expect(shown("#steamid-input-row"), "no SteamID64 field for a token").toBe(
      false
    );
    // Open in Steam: the page's step is done, and the keyboard waits in the field.
    element("#key-page-btn").click();
    expect(document.activeElement).toBe(auth);
    expect(steps()[0]).toBe('done step-num done ""');
    expect(steps()[1]).toBe('current step-num current "2"');
    // A valid token pasted: its account is read from it, and Load is on.
    shell.push(
      with_({
        ...empty,
        kind: "token",
        expiresAt: NOW + 20 * HOUR,
        steamId: USER,
        tokenLook: "valid",
        loadEnabled: true,
      })
    );
    expect(steps()).toEqual([
      'done step-num done ""',
      'done step-num done ""',
      'done step-num done ""',
    ]);
    expect(element("#update-friends-btn").hasAttribute("disabled")).toBe(false);
    expect(element("#update-friends-btn").className).toBe("action-btn");
    element("#update-friends-btn").click();
    expect(shell.sent.at(-1)).toEqual({ type: "load" });
    // A key: the SteamID64 field shows, and its step waits for it.
    shell.push(
      with_({
        ...empty,
        kind: "key",
        tokenLook: "valid",
        steamIdLook: "invalid",
      })
    );
    expect(shown("#steamid-input-row")).toBe(true);
    expect(steps()[2]).toBe('current step-num current "3"');
    expect(
      element("#steam-id").classList.contains("invalid-input"),
      "VA-4"
    ).toBe(true);
    // An invalid text in the field: red, and nothing is done.
    shell.push(with_({ ...empty, tokenLook: "invalid" }));
    expect(auth.classList.contains("invalid-input")).toBe(true);
    // The help link opens the token help as a notice (02 NT-7).
    element("#api-key-help").click();
    expect(
      document
        .querySelector("#notifications .notice")
        ?.getAttribute("data-kind")
    ).toBe("help");
  });

  // spec: 07 L4, 02 AP-1, 02 ST-3
  it("opens at a start whose account cannot work yet, the first start and yesterday's token; Friends at every other start", () => {
    shell.push(
      with_(
        {
          panel: "setup",
          kind: null,
          steamId: null,
          savedKind: null,
          savedExpiresAt: null,
          loadEnabled: false,
        },
        { friendsLoaded: false, tutorialDone: true }
      )
    );
    expect(app.currentView()).toBe("account");
    expect(shown("#account-setup")).toBe(true);
    // Settings has no state block; Friends and Servers say the key is needed.
    expect(shown("#state-block")).toBe(false);
    app.showView("maps");
    expect(shown("#state-block")).toBe(true);
    expect(text("#state-block .state-title")).toBe("Steam API key needed");
    app.showView("account");
    // Later snapshots leave the tab where the user puts it.
    app.showView("friends");
    shell.push(with_({}));
    expect(app.currentView()).toBe("friends");

    ({ shell, app } = mount());
    shell.push(with_({ panel: "setup", state: "expired", expiresAt: NOW }));
    expect(app.currentView(), "yesterday's token").toBe("account");
    expect((element("#auth") as HTMLInputElement).placeholder).toBe(
      "The saved token has expired. An API key replaces it."
    );

    ({ shell, app } = mount());
    shell.push(with_({}));
    expect(app.currentView(), "the tab is not stored").toBe("friends");
    expect(
      shell.sent.some((input) => input.type === "setView"),
      "nothing to tell the core: it starts on Friends"
    ).toBe(false);
  });

  // spec: 07 I2, 02 §16
  it("speaks Russian, impersonally", () => {
    shell.push(with_({}, { language: "ru" }));
    expect(rows()).toEqual([
      "Токен Steam / Действует около суток. Ключ Steam Web API не истекает. / [Ввести ключ]",
      "SteamID / Берётся из токена",
    ]);
    expect(text("#refresh-friends-btn")).toBe("Обновить друзей");
    expect(text("#account-status .account-status-text")).toBe(
      "Токен действует до 27.11, 22:00"
    );
    expect(text("#settings-name")).toBe("Настройки");
    expect(
      document
        .querySelector(".view-tab[data-view=account]")
        ?.getAttribute("aria-label")
    ).toBe("Настройки");
    expect(text("#account-view .section-head")).toBe("Аккаунт");
    shell.push(with_({ kind: "key", expiresAt: null }, { language: "ru" }));
    expect(rows()).toEqual([
      "Ключ Steam Web API / Не истекает. Берётся со страницы ключа в Steam. / [Новый ключ]",
      `SteamID / ${USER}`,
    ]);
    shell.push(
      with_({ loading: true, loadEnabled: false }, { language: "ru" })
    );
    expect(text("#refresh-friends-btn")).toBe("Загрузка…");
    shell.push(
      with_(
        { panel: "setup", loading: true, loadEnabled: false, kind: null },
        { language: "ru" }
      )
    );
    expect(text("#update-friends-btn")).toBe("Загрузка…");
    shell.push(with_({ state: "turnedDown" }, { language: "ru" }));
    expect(text("#account-status .account-status-text")).toBe(
      "Steam отклонил токен"
    );
    shell.push(
      with_(
        { panel: "setup", savedKind: null, kind: null, steamId: null },
        { language: "ru" }
      )
    );
    expect(
      [...document.querySelectorAll(".account-step")].map((step) => [
        step.querySelector(".step-title")?.textContent,
        step.querySelector(".step-hint")?.textContent,
      ])
    ).toEqual([
      [
        "Страница ключа API в Steam",
        "Один раз: там регистрируется ключ, домен — любое имя, например localhost.",
      ],
      [
        "Всё содержимое страницы — в это поле",
        "Ctrl+A и Ctrl+C на странице, затем Ctrl+V здесь.",
      ],
      [
        "SteamID",
        "Берётся из Steam на этом компьютере или из токена. Другой SteamID64 вводится вручную.",
      ],
    ]);
    expect(text("#key-page-btn")).toBe("Открыть в Steam");
    expect(text("#api-key-help")).toBe("Ключ API: как получить");
    expect(text("#update-friends-btn")).toBe("Загрузить друзей");
    expect((element("#auth") as HTMLInputElement).placeholder).toBe(
      "Содержимое страницы ключа API"
    );
    // No "ты" or "вы" in what the tab says (design/README.md, "Plain, impersonal copy").
    const said = element("#account-view").textContent;
    expect(said).not.toMatch(
      /(^|[^а-яё])(ты|твой|твоя|вы|ваш|ваша)([^а-яё]|$)/i
    );
  });

  // spec: 02 §16, 04 §10.3, 07 L4
  it("puts the account, the custom friends, the search and the player sources on Settings, each under its head", () => {
    shell.push(with_({}));
    app.showView("account");
    expect(text("#settings-name")).toBe("Settings");
    const sections = [
      ...document.querySelectorAll<HTMLElement>(
        "#account-view > .settings-section"
      ),
    ];
    // The account, the custom friends (02 CF-1), the search's check boxes, the sources, then
    // the key while one is needed.
    expect(
      sections.map(
        (section) => section.querySelector(".section-head")?.textContent
      )
    ).toEqual([
      "Account",
      "Custom friends",
      "Search",
      "Player sources",
      "Steam Web API key",
    ]);
    expect(sections[0]?.querySelector("#account-status")).not.toBeNull();
    expect(sections[1]?.id).toBe("custom-section");
    expect(
      sections[2]?.querySelector("#setting-wait-elsewhere")
    ).not.toBeNull();
    expect(sections[3]?.querySelector("#map-sources")).not.toBeNull();
    expect(sections[4]?.id).toBe("fof-key-section");
    // The page scrolls whole and has no state block.
    expect(shown("#state-block")).toBe(false);
  });
});

describe("the token's last hour", () => {
  let shell: FakeShell;
  let app: App;

  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(NOW);
    ({ shell, app } = mount());
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  // spec: 02 NT-2, 02 EX-2, 02 EX-3, 07 N1
  it("is a yellow notice whose minutes count down, New token in Join's look, and the expiry's notice takes its place", () => {
    const expiresAt = NOW + 45 * MINUTE;
    const soon = notice(["notice.tokenSoon"], {
      expiresAt: String(expiresAt),
    });
    shell.push(with_({ state: "warn", expiresAt }, soon));
    expect(drawnNotice()).toEqual({
      kind: "tokenSoon",
      tone: "warning",
      icon: "warning",
      line: "Token expires in 45 min",
      sentence: "A Steam Web API key does not expire.",
      action: "Enter key (join)",
    });
    vi.setSystemTime(NOW + 30 * MINUTE);
    app.tick();
    expect(drawnNotice()?.line).toBe("Token expires in 15 min");
    // The same notice in the next snapshot is not drawn anew.
    shell.push(with_({ state: "warn", expiresAt }, soon));
    expect(drawnNotice()?.line).toBe("Token expires in 15 min");
    setLanguage("ru");
    expect(drawnNotice()).toMatchObject({
      line: "Токен истекает через 15 мин",
      sentence: "Ключ Steam Web API не истекает.",
      action: "Ввести ключ (join)",
    });
    setLanguage("en");
    // At the expiry the core sends its notice in its place.
    vi.setSystemTime(expiresAt);
    shell.push(
      with_(
        { state: "expired", expiresAt, panel: "setup" },
        notice(["notice.tokenExpired"])
      )
    );
    expect(drawnNotice()).toMatchObject({
      kind: "tokenExpired",
      tone: "error",
      line: "Steam token expired",
    });
  });

  // spec: 02 NT-2, 07 N3, 02 AP-1, 02 NT-1, 07 N5
  it("tells the expiry with no New token while the setup is on screen, its close alone, and with New token elsewhere", () => {
    const expired = notice(["notice.tokenExpired"]);
    const setup = {
      state: "expired" as const,
      expiresAt: NOW,
      panel: "setup" as const,
    };
    const closeShown = () =>
      document.querySelector("#notifications .notice .notice-close") !== null;
    // The start opens Friends; the token expires there.
    shell.push(with_({}));
    shell.push(with_(setup, expired));
    expect(app.currentView()).toBe("friends");
    expect(drawnNotice()?.action).toBe("Enter key (join)");
    // On the Account tab the setup is on screen: New token would open what is open.
    app.showView("account");
    expect(drawnNotice()).toMatchObject({
      kind: "tokenExpired",
      line: "Steam token expired",
      sentence: "Joins and the lobby are off until an API key or a new token.",
      action: null,
    });
    expect(closeShown(), "its close stays").toBe(true);
    // The same notice in the next snapshot, and in the other language, alike.
    shell.push(with_(setup, expired));
    expect(drawnNotice()?.action).toBeNull();
    setLanguage("ru");
    expect(drawnNotice()).toMatchObject({
      line: "Токен Steam истёк",
      sentence:
        "Подключение и лобби недоступны до ключа API или нового токена.",
      action: null,
    });
    expect(closeShown()).toBe(true);
    // Away from the setup the action is back.
    app.showView("friends");
    expect(drawnNotice()?.action).toBe("Ввести ключ (join)");
    setLanguage("en");
    // New token opens the setup, and goes once the setup shows.
    element("#notifications .notice-action").click();
    expect(app.currentView()).toBe("account");
    expect(shell.sent.at(-1)).toEqual({ type: "editAccount", open: true });
    expect(drawnNotice()?.action).toBeNull();
    // The Account tab's profile is no setup: the action stays there.
    shell.push(with_({}, expired));
    expect(drawnNotice()?.action).toBe("Enter key (join)");
    shell.push(with_({ panel: "editing" }, expired));
    expect(drawnNotice()?.action, "the setup opened for editing").toBeNull();
    // The close still tells the core.
    element("#notifications .notice-close").click();
    expect(shell.sent.at(-1)).toEqual({ type: "dismissNotification" });
    expect(drawnNotice()).toBeNull();
  });

  // spec: 02 NT-2, 07 N3
  it.each([
    "notice.tokenSoon",
    "notice.tokenRejected",
    "errors.tokenRejected",
    "joinBlocked.turnedDown",
  ])(
    "drops New token from %s while the setup is on screen, and keeps it elsewhere",
    (key) => {
      const setup = { state: "turnedDown" as const, panel: "setup" as const };
      shell.push(with_({}));
      const shown = notice([key], { expiresAt: String(NOW + 20 * MINUTE) });
      shell.push(with_(setup, shown));
      expect(drawnNotice()?.action).toBe("Enter key (join)");
      app.showView("account");
      expect(drawnNotice()?.action).toBeNull();
      expect(
        document.querySelector("#notifications .notice .notice-close"),
        "its close stays"
      ).not.toBeNull();
      app.showView("friends");
      expect(drawnNotice()?.action).toBe("Enter key (join)");
    }
  );

  // spec: 02 NT-2, 02 NT-1, 02 TF-2
  it("opens the Account tab for a new token, and its close tells the core", () => {
    const expiresAt = NOW + 20 * MINUTE;
    const soon = notice(["notice.tokenSoon"], {
      expiresAt: String(expiresAt),
    });
    shell.push(with_({ state: "warn", expiresAt }, soon));
    element("#notifications .notice-action").click();
    expect(app.currentView()).toBe("account");
    expect(shell.sent.at(-1)).toEqual({ type: "editAccount", open: true });
    element("#notifications .notice-close").click();
    expect(shell.sent.at(-1)).toEqual({ type: "dismissNotification" });
    expect(drawnNotice()).toBeNull();
  });
});
