// The update (07 §10; owner, 2026-12-15): the version at the rail's foot turns green while
// a version is on offer, and its tooltip names the phase and asks; a click on it updates at
// once (owner, 2026-12-16: no question), downloads again after a broken download, or looks
// for an update. The download's bar, the wait for the joins, the restart and the answer to
// the user's own check show in the footer in the CS2 state's place. The core decides every
// phase; the page keeps only the moment an answer to the user's own check shows.

import type { Shell, UpdateView } from "../contract";
import { byId, h, show } from "../dom";
import { t } from "../i18n";

/** How long the answer to the user's own check shows (07 U16, `CHECK_ANSWER_MS`). Display. */
export const CHECK_ANSWER_MS = 5000;

/** A size in the footer's MB: MiB, rounded (07 U12). */
export function megabytes(bytes: number): string {
  return String(Math.round(bytes / 1_048_576));
}

/** The download's progress: bytes once the total is known, else nothing (07 U12). */
export function progressText(view: UpdateView): string {
  if (view.total === null || view.total <= 0 || view.transferred === null)
    return "";
  return t("update.size", {
    transferred: megabytes(view.transferred),
    total: megabytes(view.total),
  });
}

/** The bar's fill, rounded down, in percent (07 U12). */
export function percent(view: UpdateView): number {
  if (view.total === null || view.total <= 0 || view.transferred === null)
    return 0;
  return Math.floor((view.transferred / view.total) * 100);
}

/** The phases with a version on offer: the version is green (owner, 2026-12-15). */
const OFFERED = new Set<UpdateView["phase"]>([
  "available",
  "failed",
  "downloading",
  "waiting",
  "ready",
  "installing",
]);

/**
 * The version's tooltip by phase: the offer and its question, what a click does, or the
 * step the update is at.
 */
export function versionTitle(view: UpdateView): string {
  const version = view.version ?? "";
  switch (view.phase) {
    case "off":
      return "";
    case "available":
      return t("update.available", { version });
    case "ready":
      return t("update.ready", { version });
    case "downloading":
      return t("update.downloading", { version });
    case "waiting":
      return t("update.waiting", { version });
    case "installing":
      return t("update.installing", { version });
    case "failed":
      return t("update.failedTitle", { version });
    case "idle":
      return t("update.checkTitle");
    case "checking":
      return t("update.checking");
  }
}

/** The phases in which a click on the version does nothing: a check or a version on its way. */
const BUSY = new Set<UpdateView["phase"]>([
  "checking",
  "downloading",
  "waiting",
  "installing",
]);

export class UpdateNotice {
  private view: UpdateView | null = null;
  private answer: { serial: number; value: string } | null = null;
  private answerSerial = 0;
  private answerTimer: ReturnType<typeof setTimeout> | null = null;
  private text = false;
  private readonly element = byId("update-notice");
  private readonly version = byId<HTMLButtonElement>("app-version");
  /** Told when the update's text comes or goes, so the footer gives way to it. */
  onText: (shown: boolean) => void = () => undefined;

  constructor(private readonly shell: Shell) {
    this.version.addEventListener("click", (event) => {
      this.clickVersion(event);
    });
  }

  update(view: UpdateView): void {
    const was = this.view;
    this.view = view;
    if (view.answer && view.answer.serial !== this.answerSerial) {
      this.answerSerial = view.answer.serial;
      this.answer = view.answer;
      if (this.answerTimer !== null) clearTimeout(this.answerTimer);
      this.answerTimer = setTimeout(() => {
        this.answer = null;
        this.draw();
      }, CHECK_ANSWER_MS);
    }
    if (
      was?.phase !== view.phase ||
      was.version !== view.version ||
      view.phase === "downloading"
    ) {
      this.draw();
    }
  }

  /**
   * A click on the version: the update at once while a version is on offer or downloaded,
   * or downloads again after one broke off, with no question (07 U7; owner, 2026-12-16);
   * otherwise a check (U3, U16), but not while one runs or a version is on its way in.
   */
  private clickVersion(event: MouseEvent): void {
    const phase = this.view?.phase;
    if (phase === "available" || phase === "ready" || phase === "failed") {
      // The second click of a double click starts no second update (07 U14).
      if (event.detail > 1) return;
      this.shell.send({ type: "installUpdate" });
    } else if (phase === "idle") {
      this.shell.send({ type: "checkForUpdate" });
    }
  }

  /** Draws the version and the footer's text, in the current language (07 U17). */
  draw(): void {
    const view = this.view;
    if (!view) return;
    this.version.disabled = view.phase === "off";
    this.version.classList.toggle("offered", OFFERED.has(view.phase));
    this.version.classList.toggle("busy", BUSY.has(view.phase));
    this.version.dataset.tipText = versionTitle(view);
    const version = view.version ?? "";
    let phase: string = view.phase;
    let parts: (HTMLElement | string)[] = [];
    if (view.phase === "downloading") {
      const fill = h("span", { class: "update-notice-fill" });
      fill.style.width = `${String(percent(view))}%`;
      const size =
        progressText(view) || t("update.percent", { percent: percent(view) });
      parts = [
        t("update.downloading", { version }),
        h("span", { class: "update-notice-bar", "aria-hidden": "true" }, fill),
        h("span", { class: "update-notice-size" }, size),
      ];
    } else if (view.phase === "waiting") {
      parts = [t("update.waiting", { version })];
    } else if (view.phase === "installing") {
      const fill = h("span", { class: "update-notice-fill" });
      fill.style.width = "100%";
      parts = [
        t("update.installing", { version }),
        h("span", { class: "update-notice-bar", "aria-hidden": "true" }, fill),
      ];
    } else if (view.phase === "checking") {
      parts = [t("update.checking")];
    } else if (this.answer && view.phase === "idle") {
      phase = this.answer.value;
      parts = [
        t(
          this.answer.value === "latest"
            ? "update.latest"
            : "update.checkFailed"
        ),
      ];
    }
    this.element.dataset.phase = phase;
    this.element.replaceChildren(
      ...parts.map((part) =>
        typeof part === "string"
          ? h("span", { class: "update-notice-text" }, part)
          : part
      )
    );
    const text = parts.length > 0;
    show(this.element, text);
    if (text !== this.text) {
      this.text = text;
      this.onText(text);
    }
  }
}
