// The notice (02 §17, 07 §6; design/components.md, "Notice"): one at a time, above the state
// block, on the window's ground with no box or stripe. A drawn icon in its tone, a line over
// one sentence, at the right its action and a square close. It tells the core's errors, the
// privacy warning and the page's own help cards; a new one replaces the one shown, and a
// language switch tells the shown one again (07 N5).

import type { Notification, Shell } from "../contract";
import { h, rich } from "../dom";
import { has, t } from "../i18n";
import { minutesLeft } from "./account";

export type HelpCard = "steamId" | "token";

type Shown =
  | { kind: "core"; notification: Notification }
  | { kind: "help"; card: HelpCard };

/** Red for errors, yellow for warnings, grey for information (design/components.md). */
export type Tone = "error" | "warning" | "info";

/** The drawn icons, one file each in ui/public/assets/icons-svg. */
export type Icon = "offline" | "warning" | "info";

/**
 * What a notice's button does: load the friends again; open the account for a new token,
 * for the key, or for the SteamID64; or open the user's privacy settings in Steam.
 */
export type ActionKind =
  "retry" | "newToken" | "enterKey" | "account" | "privacy";

export interface NoticeAction {
  kind: ActionKind;
  label: string;
  /** Join's look: the action is the way out (design/components.md, "Notice"). */
  join: boolean;
  /** A link's address; the click leaves through the shell's allow-list (07 C6). */
  href: string | null;
}

/** A notice as the user reads it. */
export interface Notice {
  /** The design's name for it, "privacy", "help", or "error" for every other error. */
  name: string;
  tone: Tone;
  icon: Icon;
  line: string;
  sentence: string | null;
  action: NoticeAction | null;
}

/**
 * The notices the design words anew (design/texts.md, "Notices"), by the key the core sends,
 * with their icon and tone: the friends list unanswered, an expired token, joins stopped by
 * a turned-down token, Steam's rate limit, all errors; and the token's last hour, a warning
 * (02 NT-2, stage 6). The privacy warning is a kind of its own.
 */
const DESIGNED = new Map<string, { icon: Icon; tone: Tone }>([
  ["notice.noConnection", { icon: "offline", tone: "error" }],
  ["notice.tokenExpired", { icon: "warning", tone: "error" }],
  ["notice.tokenRejected", { icon: "warning", tone: "error" }],
  ["notice.rateLimited", { icon: "warning", tone: "error" }],
  ["notice.tokenSoon", { icon: "warning", tone: "warning" }],
]);

/**
 * The action of every error that has one, by its key (02 NT-2; the design session's review
 * of stage 4): its label is the text's `action`. Retry loads; New token, Enter key and
 * Account open the account for editing. The rate limit and the other errors have none.
 */
const ACTIONS = new Map<string, ActionKind>([
  ["notice.noConnection", "retry"],
  ["errors.steamUnavailable", "retry"],
  ["errors.steamError", "retry"],
  ["notice.tokenExpired", "newToken"],
  ["notice.tokenSoon", "newToken"],
  ["notice.tokenRejected", "newToken"],
  ["errors.tokenRejected", "newToken"],
  ["joinBlocked.turnedDown", "newToken"],
  ["errors.keyRejected", "enterKey"],
  ["joinBlocked.steamId", "account"],
]);

/**
 * Whether a notice drops its action while the setup is on screen, the Account tab showing
 * it: New token would open what is already open, so the close stands alone (the design
 * session's review of stage 6, widened by the owner on 2026-11-28 to every notice with
 * New token). Elsewhere they keep it.
 */
function dropsActionWithSetup(key: string): boolean {
  return ACTIONS.get(key) === "newToken";
}

const CLOSE_ICON =
  "/assets/icons-svg/close_24dp_000000_FILL0_wght400_GRAD0_opsz24.svg";

const STEAM_ID64 = /^\d{17}$/;

/** A text of one or two parts: a line, and a sentence when the text has a second part. */
function words(
  key: string,
  params: Record<string, string>
): { line: string; sentence: string | null } {
  if (has(`${key}.line`))
    return {
      line: t(`${key}.line`, params),
      sentence: has(`${key}.sentence`) ? t(`${key}.sentence`, params) : null,
    };
  return { line: t(key, params).replace(/[:\s]+$/, ""), sentence: null };
}

function action(
  kind: ActionKind,
  key: string,
  href: string | null = null
): NoticeAction {
  return {
    kind,
    label: t(`${key}.action`),
    join: kind === "newToken",
    href,
  };
}

/**
 * The values a designed notice's words name: the minutes `notice.tokenSoon` counts down
 * from the expiry the core sends, at `now` (02 NT-2, EX-3).
 */
function designedParams(
  key: string,
  notification: Notification,
  now: number
): Record<string, string> {
  if (key !== "notice.tokenSoon") return {};
  const at = Number(notification.params.expiresAt);
  return {
    minutes: String(minutesLeft(Number.isFinite(at) ? at : null, now)),
  };
}

/**
 * The core's notification as a notice (02 NT-2, NT-6): a designed one by its key, else its
 * own text, red, with the warning sign; either with its key's action, if it has one, but
 * for New token while `setupShown`, the setup on screen. Several keys are one
 * line, joined, with no action (02 LD-3).
 */
export function coreNotice(
  notification: Notification,
  now: number = Date.now(),
  setupShown = false
): Notice {
  if (notification.kind === "privacy") {
    // 02 NT-6: the button opens the settings of a SteamID64 only.
    const id = notification.params.steamId ?? "";
    return {
      name: "privacy",
      tone: "info",
      icon: "info",
      ...words("notice.privacy", {}),
      action: STEAM_ID64.test(id)
        ? action(
            "privacy",
            "notice.privacy",
            `steam://openurl/https://steamcommunity.com/profiles/${id}/edit/settings/`
          )
        : null,
    };
  }
  const [first = ""] = notification.keys;
  const one = notification.keys.length === 1;
  const kind =
    one && !(setupShown && dropsActionWithSetup(first))
      ? ACTIONS.get(first)
      : undefined;
  const found = kind ? action(kind, first) : null;
  const designed = one ? DESIGNED.get(first) : undefined;
  if (designed) {
    return {
      name: first.replace(/^notice\./, ""),
      tone: designed.tone,
      icon: designed.icon,
      ...words(first, designedParams(first, notification, now)),
      action: found,
    };
  }
  const told = one
    ? words(first, notification.params)
    : {
        line: notification.keys
          .map((key) => words(key, notification.params).line)
          .join(". "),
        sentence: null,
      };
  return {
    name: "error",
    tone: "error",
    icon: "warning",
    ...told,
    action: found,
  };
}

/** A help card as a notice (02 NT-7): its title is the line; its ways follow under it. */
export function helpNotice(card: HelpCard): Notice {
  return {
    name: "help",
    tone: "info",
    icon: "info",
    line: t(card === "steamId" ? "help.steamId.title" : "help.apiKey.title"),
    sentence: null,
    action: null,
  };
}

function link(url: string, text: string, title: string): HTMLElement {
  return h("a", { href: url, class: "link-btn", title }, text);
}

/** One way of doing what the help explains: its name, the Steam link, paragraphs, points. */
function section(
  title: string,
  texts: string[],
  points: string[],
  linked?: HTMLElement
): HTMLElement {
  return h(
    "div",
    { class: "notice-section" },
    h("div", { class: "notice-section-title" }, title),
    linked ?? null,
    ...texts.map((text) => h("p", {}, ...rich(text))),
    points.length
      ? h("ul", {}, ...points.map((point) => h("li", {}, ...rich(point))))
      : null
  );
}

/**
 * The help's ways and closing note, under its line (02 NT-7; 07 N4): every link the app's
 * one link look. The token's way links the token page, the target of the tutorial's step 3.
 */
export function helpSections(card: HelpCard): Node[] {
  if (card === "steamId") {
    return [
      section(
        t("help.steamId.option1Title"),
        [t("help.steamId.option1Body")],
        [
          t("help.steamId.option1Bullet1"),
          t("help.steamId.option1Bullet2"),
          t("help.steamId.option1Bullet3"),
        ],
        link(
          "steam://url/SteamIDMyProfile",
          t("help.steamId.openProfileLinkText"),
          t("help.steamId.openProfileLinkTitle")
        )
      ),
      section(
        t("help.steamId.option2Title"),
        [t("help.steamId.option2Body")],
        []
      ),
      h("p", { class: "notice-note" }, t("help.steamId.note")),
    ];
  }
  return [
    section(
      t("help.apiKey.option1Title"),
      [t("help.apiKey.option1Body")],
      [
        t("help.apiKey.option1Bullet1"),
        t("help.apiKey.option1Bullet2"),
        t("help.apiKey.option1Bullet3"),
      ],
      link(
        "steam://openurl/https://store.steampowered.com/pointssummary/ajaxgetasyncconfig",
        t("help.apiKey.getTokenLinkText"),
        t("help.apiKey.getTokenLinkTitle")
      )
    ),
    section(
      t("help.apiKey.option2Title"),
      [t("help.apiKey.option2Body1"), t("help.apiKey.option2Body2")],
      [
        t("help.apiKey.option2Bullet1"),
        t("help.apiKey.option2Bullet2"),
        t("help.apiKey.option2Bullet3"),
      ],
      link(
        "steam://openurl/https://steamcommunity.com/dev/apikey",
        t("help.apiKey.getApiKeyLinkText"),
        t("help.apiKey.getApiKeyLinkTitle")
      )
    ),
    h(
      "p",
      { class: "notice-note" },
      `${t("help.apiKey.note1")} ${t("help.apiKey.note2")}`
    ),
  ];
}

export class Notifications {
  private shown: Shown | null = null;
  private lastSerial = 0;
  /** Whether the setup was on screen when the notice was drawn last. */
  private drawnWithSetup = false;

  /**
   * `editAccount` opens the Account tab with its setup for editing, as the tab's own New
   * token does. New token and Enter key put the keyboard in the token field: the setup has
   * one field for a token or a key (02 §2). Account, asked for when the SteamID64 is
   * missing, puts it in the SteamID64 field. `setupShown` tells whether the Account tab
   * shows its setup now, where New token is no action.
   */
  constructor(
    private readonly container: HTMLElement,
    private readonly shell: Shell,
    private readonly editAccount: (field?: "steamId") => void = () => undefined,
    private readonly setupShown: () => boolean = () => false,
    private readonly now: () => number = Date.now
  ) {}

  /** The core's notification, when a new one came or the shown one went (02 NT-4). */
  update(notification: Notification | null): void {
    if (notification && notification.serial !== this.lastSerial) {
      this.lastSerial = notification.serial;
      this.shown = { kind: "core", notification };
      this.draw();
    } else if (!notification && this.shown?.kind === "core") {
      this.shown = null;
      this.draw();
    }
  }

  /** A help card, in place of whatever shows (02 NT-7). */
  showHelp(card: HelpCard): void {
    this.shown = { kind: "help", card };
    this.draw();
  }

  /** The language changed: the same notice in the new language (02 NT-3, 07 N5). */
  redraw(): void {
    this.draw();
  }

  /**
   * The tab or the account's panel changed: a notice that drops its action while the setup
   * is on screen is drawn again once the setup came or went. Any other stays as drawn, so
   * the keyboard keeps its place in it.
   */
  refresh(): void {
    const shown = this.shown;
    if (
      shown?.kind === "core" &&
      shown.notification.keys.length === 1 &&
      dropsActionWithSetup(shown.notification.keys[0] ?? "") &&
      this.setupShown() !== this.drawnWithSetup
    )
      this.draw();
  }

  /** A minute passed (02 EX-3): `notice.tokenSoon` counts its minutes again. */
  tick(): void {
    const shown = this.shown;
    if (
      shown?.kind === "core" &&
      shown.notification.keys.length === 1 &&
      shown.notification.keys[0] === "notice.tokenSoon"
    )
      this.draw();
  }

  private close(): void {
    if (this.shown?.kind === "core")
      this.shell.send({ type: "dismissNotification" });
    this.shown = null;
    this.draw();
  }

  private act(kind: ActionKind): void {
    switch (kind) {
      case "retry":
        this.shell.send({ type: "load" });
        break;
      case "newToken":
      case "enterKey":
        this.editAccount();
        break;
      case "account":
        this.editAccount("steamId");
        break;
      case "privacy":
        // A link: the page's one click handler hands it to the shell (07 C6).
        break;
    }
  }

  private button(found: NoticeAction): HTMLElement {
    const className = `action-btn${found.join ? "" : " cancel-btn"} notice-action`;
    if (found.href !== null)
      return h("a", { href: found.href, class: className }, found.label);
    const button = h(
      "button",
      { type: "button", class: className },
      found.label
    );
    button.addEventListener("click", () => {
      this.act(found.kind);
    });
    return button;
  }

  private draw(): void {
    const shown = this.shown;
    if (!shown) {
      this.container.replaceChildren();
      this.container.classList.add("hidden");
      return;
    }
    this.drawnWithSetup = this.setupShown();
    const notice =
      shown.kind === "help"
        ? helpNotice(shown.card)
        : coreNotice(shown.notification, this.now(), this.drawnWithSetup);
    const close = h(
      "button",
      {
        type: "button",
        class: "icon-btn notice-close",
        title: t("notifications.closeButtonTitle"),
      },
      h("img", { src: CLOSE_ICON, alt: "", class: "icon-16" })
    );
    close.addEventListener("click", () => {
      this.close();
    });
    this.container.replaceChildren(
      h(
        "div",
        { class: `notice notice-${notice.tone}`, "data-kind": notice.name },
        h("span", {
          class: "notice-icon",
          "data-icon": notice.icon,
          "aria-hidden": "true",
        }),
        h(
          "div",
          { class: "notice-text" },
          h("span", { class: "notice-line" }, notice.line),
          notice.sentence === null
            ? null
            : h("span", { class: "notice-sentence" }, notice.sentence),
          shown.kind === "help"
            ? h("div", { class: "notice-more" }, ...helpSections(shown.card))
            : null
        ),
        notice.action ? this.button(notice.action) : null,
        close
      )
    );
    this.container.classList.remove("hidden");
  }
}
