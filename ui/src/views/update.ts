// The footer's update notice (07 §10): the offer, the question, the download's bar, the
// wait for the joins, the restart; and the version, a click on which looks for an update.
// The core decides every phase; the page keeps only the question and the moment an answer
// to the user's own check shows.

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

export class UpdateNotice {
  private view: UpdateView | null = null;
  private asking = false;
  private answer: { serial: number; value: string } | null = null;
  private answerSerial = 0;
  private answerTimer: ReturnType<typeof setTimeout> | null = null;
  private readonly element = byId("update-notice");
  private readonly version = byId<HTMLButtonElement>("app-version");

  constructor(private readonly shell: Shell) {
    this.version.addEventListener("click", () => {
      this.shell.send({ type: "checkForUpdate" });
    });
    this.element.addEventListener("click", (event) => {
      const action = (event.target as HTMLElement).closest<HTMLElement>(
        "[data-action]"
      )?.dataset.action;
      if (action) this.act(action, event);
    });
    this.element.addEventListener("keydown", (event) => {
      // 07 U14: Escape answers No, with the keyboard back on Install.
      if (event.key === "Escape" && this.asking) this.unask();
    });
  }

  update(view: UpdateView): void {
    const was = this.view;
    this.view = view;
    // 07 U15: an offer that goes away takes its question with it.
    if (!["available", "ready"].includes(view.phase)) this.asking = false;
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

  private act(action: string, event: Event): void {
    if (action === "install") {
      // 07 U7: a version downloaded asks again; Retry downloads with no question.
      this.asking = true;
      this.draw();
      this.element.querySelector<HTMLElement>("[data-action=no]")?.focus();
    } else if (action === "retry") {
      this.shell.send({ type: "installUpdate" });
    } else if (action === "yes") {
      // 07 U14: the second click of a double click on Install is no Yes.
      if ((event as MouseEvent).detail > 1) return;
      this.asking = false;
      this.shell.send({ type: "installUpdate" });
    } else if (action === "no") {
      this.unask();
    }
  }

  private unask(): void {
    this.asking = false;
    this.draw();
    this.element.querySelector<HTMLElement>("[data-action=install]")?.focus();
  }

  /** Draws the notice and the version, in the current language (07 U17). */
  draw(): void {
    const view = this.view;
    if (!view) return;
    this.version.disabled = view.phase === "off";
    this.version.title = view.phase === "off" ? "" : t("update.checkTitle");
    const version = view.version ?? "";
    const link = (action: string, text: string, title?: string) =>
      h(
        "button",
        {
          type: "button",
          class: "link-btn update-notice-link",
          "data-action": action,
          title,
        },
        text
      );
    let phase: string = view.phase;
    let parts: (HTMLElement | string)[] = [];
    if (this.asking && (view.phase === "available" || view.phase === "ready")) {
      phase = "confirm";
      parts = [
        t("update.confirm", { version }),
        link("yes", t("update.yes")),
        link("no", t("update.no")),
      ];
    } else if (view.phase === "available") {
      parts = [
        t("update.available", { version }),
        link("install", t("update.install"), t("update.installTitle")),
      ];
    } else if (view.phase === "ready") {
      parts = [
        t("update.ready", { version }),
        link("install", t("update.install"), t("update.installTitle")),
      ];
    } else if (view.phase === "failed") {
      parts = [
        t("update.failed", { version }),
        link("retry", t("update.retry")),
      ];
    } else if (view.phase === "downloading") {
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
    } else if (this.answer) {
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
    show(this.element, parts.length > 0);
  }
}
