// The account panel and bar (02 §2 to §5, §16). The token field never shows the saved
// credential: the core keeps it, and the placeholder names it (02 §2; owner's decision of
// 2026-11-07).

import type { AccountView, Shell } from "../contract";
import { byId, show } from "../dom";
import { t } from "../i18n";

/** From this long before its expiry the bar calls a token expiring (02 EX-2). */
const EXPIRY_WARNING_MS = 60 * 60 * 1000;

/** "DD.MM, HH:MM" in local time, the same in both languages (02 EX-2). */
export function expiryDate(at: number): string {
  const date = new Date(at);
  const two = (value: number) => String(value).padStart(2, "0");
  return `${two(date.getDate())}.${two(date.getMonth() + 1)}, ${two(date.getHours())}:${two(date.getMinutes())}`;
}

/** The bar's status line (02 EX-2, RJ-3): its state and its words, at `now`. */
export function statusLine(
  account: AccountView,
  now: number
): { state: string; text: string } {
  if (account.state === "turnedDown") {
    return {
      state: "expired",
      text: t(
        account.kind === "key" ? "account.keyRejected" : "account.tokenRejected"
      ),
    };
  }
  if (account.kind === "key" || account.expiresAt === null) {
    return {
      state: "ok",
      text: account.kind === "key" ? t("account.apiKey") : "",
    };
  }
  const left = account.expiresAt - now;
  if (left <= 0) return { state: "expired", text: t("account.tokenExpired") };
  if (left < EXPIRY_WARNING_MS) {
    return {
      state: "warn",
      text: t("account.tokenExpiresIn", {
        minutes: Math.max(1, Math.round(left / 60_000)),
      }),
    };
  }
  return {
    state: "ok",
    text: t("account.tokenValidUntil", { date: expiryDate(account.expiresAt) }),
  };
}

/** The token field's placeholder: the saved credential, never its value (02 §2, 1.0). */
export function savedPlaceholder(account: AccountView, now: number): string {
  if (account.savedKind === "key") return t("account.savedKey");
  if (account.savedKind === "token" && account.savedExpiresAt !== null) {
    return account.savedExpiresAt <= now
      ? t("account.savedTokenExpired")
      : t("account.savedToken", { date: expiryDate(account.savedExpiresAt) });
  }
  return "";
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

export class AccountPanel {
  private account: AccountView | null = null;
  private steamIdFilled = false;
  private fillSerial = 0;
  private readonly bar = byId("account-bar");
  private readonly panel = byId("account-panel");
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
    this.load.addEventListener("click", () => {
      this.shell.send({ type: "load" });
    });
    this.refresh.addEventListener("click", () => {
      this.shell.send({ type: "load" });
    });
    // 02 TF-2: the keyboard waits in the token field for the paste.
    byId("token-page-btn").addEventListener("click", () => {
      this.auth.focus();
    });
    byId("account-edit-btn").addEventListener("click", () => {
      this.edit();
    });
    byId("account-close-btn").addEventListener("click", () => {
      this.shell.send({ type: "editAccount", open: false });
    });
    byId("account-status").addEventListener("click", () => {
      if (this.account && statusLine(this.account, this.now()).state !== "ok") {
        this.shell.send({ type: "editAccount", open: true });
      }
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
   * Opens the panel for editing (02 AP-1, TF-2): the Account button, and a notice's New
   * token, Enter key and Account (02 NT-2). The keyboard goes to the token field, or to the
   * SteamID64 field when a notice asks for the SteamID64.
   */
  edit(field: "auth" | "steamId" = "auth"): void {
    this.shell.send({ type: "editAccount", open: true });
    (field === "steamId" ? this.steamId : this.auth).focus();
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
  }

  /** Redraws from the last facts: on a language switch, and every minute (02 EX-3). */
  draw(): void {
    const account = this.account;
    if (!account) return;
    const now = this.now();
    show(this.panel, account.panel !== "working");
    show(this.bar, account.panel === "working");
    show(byId("account-close-btn"), account.panel === "editing");

    this.auth.placeholder = savedPlaceholder(account, now);
    setLook(this.auth, account.tokenLook);
    setLook(this.steamId, account.steamIdLook);
    this.steamId.disabled = account.resolving;
    if (account.resolving) this.steamId.value = t("validation.vanityResolving");

    const fromToken = account.kind === "token" && account.steamId !== null;
    byId("steamid-step-title").textContent = fromToken
      ? t("account.steamIdFromToken", { steamid: account.steamId ?? "" })
      : account.kind === "key"
        ? t("account.steamIdForKey")
        : t("account.steamIdPending");
    show(byId("steamid-input-row"), account.kind === "key");
    const number = byId("steamid-step-num");
    const done = account.steamId !== null;
    number.classList.toggle("done", done);
    number.textContent = done ? "" : "3";

    this.load.disabled = !account.loadEnabled;
    this.load.textContent = account.loading
      ? t("index.updateFriendsButtonUpdating")
      : t("index.updateFriendsButton");
    this.refresh.classList.toggle("busy", account.loading);
    this.refresh.disabled = account.loading;

    const name = account.name ?? account.steamId ?? "";
    byId("account-name").textContent = name;
    const avatar = byId("account-avatar");
    if (account.avatar) {
      const image =
        avatar.querySelector("img") ?? document.createElement("img");
      image.alt = "";
      // Fills the 30 px frame; without the class the picture keeps Steam's size and the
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
    const line = statusLine(account, now);
    const status = byId("account-status");
    status.dataset.state = line.state;
    status.textContent = line.text;
    status.classList.toggle("clickable", line.state !== "ok");
  }
}
