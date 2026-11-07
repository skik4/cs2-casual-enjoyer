// The notification area (02 §17): the core's errors, information and the privacy warning,
// and the page's own help cards. A new one replaces the one shown; a language switch tells
// the shown one again (NT-3).

import type { Notification, Shell } from "../contract";
import { h, rich } from "../dom";
import { t } from "../i18n";

export type HelpCard = "steamId" | "token";

type Shown =
  | { kind: "core"; notification: Notification }
  | { kind: "help"; card: HelpCard };

const CLOSE_ICON =
  "/assets/icons-svg/close_24dp_000000_FILL0_wght400_GRAD0_opsz24.svg";

/** The words of a core notification: its keys in the current language, joined (02 LD-3). */
export function notificationText(notification: Notification): string {
  return notification.keys
    .map((key) => t(key, notification.params).replace(/[:\s]+$/, ""))
    .join(". ");
}

function link(url: string, text: string, title: string): HTMLElement {
  return h("a", { href: url, class: "link-btn", title }, text);
}

function section(
  title: string,
  texts: string[],
  points: string[],
  linked?: HTMLElement
): HTMLElement {
  return h(
    "div",
    { class: "notification-section" },
    h("div", { class: "notification-section-title" }, title),
    linked ?? null,
    ...texts.map((text) =>
      h("p", { class: "notification-text" }, ...rich(text))
    ),
    points.length
      ? h(
          "ul",
          { class: "notification-list" },
          ...points.map((point) => h("li", {}, ...rich(point)))
        )
      : null
  );
}

/** The help cards (02 NT-7): a title in words, every link the app's one link look. */
export function helpCard(card: HelpCard): Node[] {
  if (card === "steamId") {
    return [
      h("div", { class: "notification-main-text" }, t("help.steamId.title")),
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
      h("div", { class: "note" }, t("help.steamId.note")),
    ];
  }
  return [
    h("div", { class: "notification-main-text" }, t("help.apiKey.title")),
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
      "div",
      { class: "note" },
      `${t("help.apiKey.note1")} ${t("help.apiKey.note2")}`
    ),
  ];
}

/** The privacy warning (02 NT-6): a link to the settings only for a SteamID64. */
export function privacyWarning(steamId: string | undefined): Node[] {
  const valid = /^\d{17}$/.test(steamId ?? "");
  return [
    h(
      "div",
      { class: "notification-main-text" },
      t("notifications.privacy.warningMain")
    ),
    valid
      ? h(
          "div",
          { class: "notification-section" },
          link(
            `steam://openurl/https://steamcommunity.com/profiles/${steamId ?? ""}/edit/settings/`,
            t("notifications.privacy.linkText"),
            t("notifications.privacy.linkTitle")
          )
        )
      : null,
    h("div", { class: "note" }, t("notifications.privacy.note")),
  ].filter((node): node is HTMLDivElement => node !== null);
}

export class Notifications {
  private shown: Shown | null = null;
  private lastSerial = 0;

  constructor(
    private readonly container: HTMLElement,
    private readonly shell: Shell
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

  /** The language changed: the same notification in the new language (02 NT-3). */
  redraw(): void {
    this.draw();
  }

  private close(): void {
    if (this.shown?.kind === "core")
      this.shell.send({ type: "dismissNotification" });
    this.shown = null;
    this.draw();
  }

  private draw(): void {
    const shown = this.shown;
    if (!shown) {
      this.container.replaceChildren();
      this.container.classList.add("hidden");
      return;
    }
    let kind: string;
    let body: Node[];
    if (shown.kind === "help") {
      kind = "info";
      body = helpCard(shown.card);
    } else if (shown.notification.kind === "privacy") {
      kind = "error";
      body = privacyWarning(shown.notification.params.steamId);
    } else {
      kind = shown.notification.kind;
      body = [
        h(
          "div",
          { class: "notification-main-text" },
          notificationText(shown.notification)
        ),
      ];
    }
    const close = h(
      "button",
      {
        type: "button",
        class: "icon-btn notification-close-btn",
        title: t("notifications.closeButtonTitle"),
      },
      h("img", { src: CLOSE_ICON, alt: "", class: "icon-16" })
    );
    close.addEventListener("click", () => {
      this.close();
    });
    this.container.replaceChildren(
      h("div", { class: "notification-header" }, close),
      h("div", { class: `notification-content ${kind}` }, ...body)
    );
    this.container.classList.remove("hidden");
  }
}
