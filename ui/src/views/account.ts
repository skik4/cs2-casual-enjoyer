// The Account tab (02 §2 to §5, §16; design/components.md, "Account tab" and "Setup"): the
// profile and its rows while the account works, the setup's three steps otherwise, with
// Close while it is edited. The token field never shows the saved credential: the core
// keeps it, and the placeholder names it (02 §2; owner's decision of 2026-11-07). The token's
// state is the core's answer (02 EX-2): the page words it and counts its minutes down.

import type { AccountView, Shell } from "../contract";
import { byId, setText, show } from "../dom";
import { t } from "../i18n";

/** "DD.MM, HH:MM" in local time, the same in both languages (02 EX-2). */
export function expiryDate(at: number): string {
  const date = new Date(at);
  const two = (value: number) => String(value).padStart(2, "0");
  return `${two(date.getDate())}.${two(date.getMonth() + 1)}, ${two(date.getHours())}:${two(date.getMinutes())}`;
}

/**
 * The whole minutes a token in its last hour has left, at least one (02 EX-2): the words
 * of the token line and of `notice.tokenSoon`, counted again at each minute's redraw
 * (02 EX-3). The core decides the last hour; this only counts it.
 */
export function minutesLeft(expiresAt: number | null, now: number): number {
  const left = (expiresAt ?? now) - now;
  return Math.max(1, Math.round(left / 60_000) || 0);
}

/** The token line's dot: green while valid, yellow in its last hour, red after (02 AP-7). */
export type DotTone = "green" | "yellow" | "red";

/** The token line (02 EX-2, RJ-3, AP-7): the core's state in words, and its dot. */
export function statusLine(
  account: AccountView,
  now: number
): { tone: DotTone; text: string } {
  switch (account.state) {
    case "turnedDown":
      return {
        tone: "red",
        text: t(
          account.kind === "key"
            ? "account.keyRejected"
            : "account.tokenRejected"
        ),
      };
    case "expired":
      return { tone: "red", text: t("account.tokenExpired") };
    case "warn":
      return {
        tone: "yellow",
        text: t("account.tokenExpiresIn", {
          minutes: minutesLeft(account.expiresAt, now),
        }),
      };
    case "ok":
      return {
        tone: "green",
        text:
          account.kind === "key"
            ? t("account.apiKey")
            : account.expiresAt === null
              ? ""
              : t("account.tokenValidUntil", {
                  date: expiryDate(account.expiresAt),
                }),
      };
  }
}

/**
 * The token field's placeholder (02 §2, 1.0): the saved credential, never its value; with
 * none saved, what the field takes (design/texts.md, "Setup"). It shows while the field is
 * empty, when the saved credential is the one in use, so the core's state tells whether
 * the saved token has expired.
 */
export function fieldPlaceholder(account: AccountView): string {
  if (account.savedKind === "key") return t("account.savedKey");
  if (account.savedKind === "token" && account.savedExpiresAt !== null) {
    return account.state === "expired"
      ? t("account.savedTokenExpired")
      : t("account.savedToken", { date: expiryDate(account.savedExpiresAt) });
  }
  return t("account.fieldPlaceholder");
}

/** A step of the setup: done, the current one, or still ahead. */
export type StepState = "done" | "current" | "ahead";

/**
 * The setup's three steps (design/components.md, "Setup"; 02 SI-3): the token page, done
 * once it was opened or a credential works; the field, done once it holds a token or key
 * that has not expired, or the saved one is such; the SteamID, done once it is valid. The
 * first step not done is the current one, blue; the done ones are green with a check.
 */
export function setupSteps(account: AccountView, opened: boolean): StepState[] {
  const credential =
    account.kind !== null &&
    account.tokenLook !== "invalid" &&
    (account.state === "ok" || account.state === "warn");
  const done = [credential || opened, credential, account.steamId !== null];
  const current = done.indexOf(false);
  return done.map((isDone, index) =>
    isDone ? "done" : index === current ? "current" : "ahead"
  );
}

const LOOK_CLASSES = ["valid-input", "invalid-input", "expired-token-input"];

function setLook(
  input: HTMLInputElement,
  look: AccountView["tokenLook"]
): void {
  input.classList.remove(...LOOK_CLASSES);
  if (look === "valid") input.classList.add("valid-input");
  if (look === "invalid") input.classList.add("invalid-input");
  if (look === "expired") input.classList.add("expired-token-input");
}

export class AccountTab {
  private account: AccountView | null = null;
  private steamIdFilled = false;
  private fillSerial = 0;
  /** "Open in Steam" was pressed: the token page's step is done (design, "Setup"). */
  private opened = false;
  /** The field that takes the keyboard once the setup shows (02 TF-2). */
  private focusWanted: HTMLInputElement | null = null;
  private readonly profile = byId("account-profile");
  private readonly setup = byId("account-setup");
  private readonly auth = byId<HTMLInputElement>("auth");
  private readonly steamId = byId<HTMLInputElement>("steam-id");
  private readonly load = byId<HTMLButtonElement>("update-friends-btn");
  private readonly refresh = byId<HTMLButtonElement>("refresh-friends-btn");

  constructor(
    private readonly shell: Shell,
    private readonly onHelp: (card: "steamId" | "token") => void,
    private readonly now: () => number = Date.now
  ) {
    // 02 TF-1: a paste replaces the field's whole value.
    this.auth.addEventListener("paste", (event) => {
      const text = event.clipboardData?.getData("text").trim();
      if (!text) return;
      event.preventDefault();
      this.auth.value = text;
      this.shell.send({ type: "tokenInput", text });
    });
    this.auth.addEventListener("input", () => {
      this.shell.send({ type: "tokenInput", text: this.auth.value });
    });
    // 02 SI-4: a profile link is read; any other paste goes on as usual.
    this.steamId.addEventListener("paste", (event) => {
      const text = event.clipboardData?.getData("text") ?? "";
      if (!text.toLowerCase().includes("steamcommunity.com")) return;
      event.preventDefault();
      this.shell.send({ type: "steamIdPaste", text });
    });
    this.steamId.addEventListener("input", () => {
      this.shell.send({ type: "steamIdInput", text: this.steamId.value });
    });
    // 02 §8: Load friends in the setup and Refresh friends in the profile run one load.
    for (const button of [this.load, this.refresh]) {
      button.addEventListener("click", () => {
        this.shell.send({ type: "load" });
      });
    }
    // 02 TF-2: the keyboard waits in the token field for the paste.
    byId("key-page-btn").addEventListener("click", () => {
      this.opened = true;
      this.auth.focus();
      this.draw();
    });
    // The credential row's New key or Enter key: one field takes a key or a token (02 §2).
    byId("credential-btn").addEventListener("click", () => {
      this.edit();
    });
    byId("account-close-btn").addEventListener("click", () => {
      this.shell.send({ type: "editAccount", open: false });
    });
    byId("steam-id-help").addEventListener("click", (event) => {
      event.preventDefault();
      this.onHelp("steamId");
    });
    byId("api-key-help").addEventListener("click", (event) => {
      event.preventDefault();
      this.onHelp("token");
    });
  }

  /**
   * Opens the setup for editing (02 AP-1, TF-2): the rows' New token and Enter key, and a
   * notice's New token, Enter key and Account (02 NT-2), once the page has opened the tab.
   * The keyboard goes to the token field, or to the SteamID64 field when a notice asks for
   * the SteamID64. The core opens the setup with its next snapshot; the field takes the
   * keyboard as soon as it shows.
   */
  edit(field: "auth" | "steamId" = "auth"): void {
    this.shell.send({ type: "editAccount", open: true });
    this.focusWanted = field === "steamId" ? this.steamId : this.auth;
    this.takeFocus();
  }

  private takeFocus(): void {
    const field = this.focusWanted;
    if (!field) return;
    field.focus();
    if (document.activeElement === field) this.focusWanted = null;
  }

  update(account: AccountView): void {
    this.account = account;
    if (!this.steamIdFilled && account.savedSteamId) {
      this.steamId.value = account.savedSteamId;
      this.steamIdFilled = true;
    }
    if (account.steamIdFill && account.steamIdFill.serial !== this.fillSerial) {
      this.fillSerial = account.steamIdFill.serial;
      this.steamId.value = account.steamIdFill.value;
    }
    this.draw();
    if (account.panel !== "working") this.takeFocus();
  }

  /** Redraws from the last facts: on a language switch, and every minute (02 EX-3). */
  draw(): void {
    const account = this.account;
    if (!account) return;
    const setup = account.panel !== "working";
    show(this.profile, !setup);
    show(this.setup, setup);
    show(byId("account-close-btn"), account.panel === "editing");
    this.drawSetup(account);
    this.drawProfile(account);
  }

  private drawSetup(account: AccountView): void {
    this.auth.placeholder = fieldPlaceholder(account);
    setLook(this.auth, account.tokenLook);
    setLook(this.steamId, account.steamIdLook);
    this.steamId.disabled = account.resolving;
    if (account.resolving) this.steamId.value = t("validation.vanityResolving");
    // 02 SI-3: the SteamID64 field is for a key alone; a token carries its account.
    show(byId("steamid-input-row"), account.kind === "key");
    const states = setupSteps(account, this.opened);
    this.setup
      .querySelectorAll<HTMLElement>(".account-step")
      .forEach((step, index) => {
        const state = states[index] ?? "ahead";
        step.dataset.state = state;
        const number = step.querySelector(".step-num");
        if (!number) return;
        number.className = `step-num ${state}`;
        setText(number, state === "done" ? "" : String(index + 1));
      });
    // 02 VA-3, LD-5: Load is off until the inputs are valid, and while a load runs.
    this.load.disabled = !account.loadEnabled;
    setText(
      this.load,
      account.loading
        ? t("index.updateFriendsButtonUpdating")
        : t("index.updateFriendsButton")
    );
  }

  private drawProfile(account: AccountView): void {
    this.refresh.disabled = !account.loadEnabled;
    setText(
      this.refresh,
      account.loading
        ? t("index.updateFriendsButtonUpdating")
        : t("account.refresh")
    );
    // 02 AP-5: the persona name once known, the SteamID64 until then.
    const name = account.name ?? account.steamId ?? "";
    setText(byId("account-name"), name);
    const avatar = byId("account-avatar");
    if (account.avatar) {
      const image =
        avatar.querySelector("img") ?? document.createElement("img");
      image.alt = "";
      // Fills the 56 px frame; without the class the picture keeps Steam's size and the
      // frame shows a crop of it.
      image.className = "account-avatar-img";
      if (image.getAttribute("src") !== account.avatar)
        image.setAttribute("src", account.avatar);
      image.onerror = () => {
        avatar.textContent = (name[0] ?? "?").toUpperCase();
      };
      if (!image.isConnected) avatar.replaceChildren(image);
    } else {
      avatar.textContent = (name[0] ?? "?").toUpperCase();
    }
    const line = statusLine(account, this.now());
    const status = byId("account-status");
    status.dataset.state = account.state;
    // 02 AP-7: no dot without words.
    show(status, line.text !== "");
    const dot = status.querySelector(".account-dot");
    if (dot) dot.className = `account-dot dot-${line.tone}`;
    setText(status.querySelector(".account-status-text"), line.text);
    // The credential's row names the credential in use: a token while one is, else the key
    // (02 §16, 1.0 of 2026-12-15).
    const token = account.kind === "token";
    setText(
      byId("credential-row-title"),
      t(token ? "account.tokenRow" : "account.keyRow")
    );
    setText(
      byId("credential-row-sub"),
      t(token ? "account.tokenRowSub" : "account.keyRowSub")
    );
    setText(
      byId("credential-btn"),
      t(token ? "account.enterKey" : "account.newKey")
    );
    // The SteamID row: a token carries it; with a key the row names the SteamID64, typed or
    // taken from Steam (02 SI-7).
    setText(
      byId("account-steamid"),
      account.kind === "key"
        ? account.steamId
          ? t("account.steamIdEntered", { steamid: account.steamId })
          : ""
        : t("account.steamIdFromTokenShort")
    );
  }
}
