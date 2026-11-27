// The footer's GSI indicator (05 §6) and the launch overlay (03 §3). The join bar became
// the state block (state.ts).

import type { GsiIndicator, LaunchView, Shell } from "../contract";
import { byId, h, setText, show } from "../dom";
import { t } from "../i18n";

const GSI_TITLES: Record<GsiIndicator, string> = {
  active: "gsi.active",
  waiting: "gsi.waiting",
  restart: "gsi.restart",
  otherAccount: "gsi.otherAccount",
  unavailable: "gsi.unavailable",
  error: "gsi.error",
};

const GSI_LABELS: Record<GsiIndicator, string> = {
  active: "gsi.label.active",
  waiting: "gsi.label.waiting",
  restart: "gsi.label.restart",
  otherAccount: "gsi.label.other-account",
  unavailable: "gsi.label.unavailable",
  error: "gsi.label.error",
};

/**
 * The footer's GSI indicator; "Waiting for CS2" offers the launch, and reads as busy while
 * the core asks whether CS2 runs (05 §6, §10.5).
 */
export class GsiStatus {
  private state: GsiIndicator = "waiting";
  private busy = false;
  private readonly element = byId("gsi-status");

  constructor(private readonly shell: Shell) {
    this.element.addEventListener("click", () => {
      this.launch();
    });
    // role="button" brings no keys of its own, so they act as on a real button: Enter on key
    // down, Space on key up. Neither key goes on to the page: Space would scroll it, and
    // Enter would press the Launch button the offer moves the keyboard to (05 §6).
    this.element.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      if (this.state !== "waiting") return;
      event.preventDefault();
      if (event.key === "Enter" && !event.repeat) this.launch();
    });
    this.element.addEventListener("keyup", (event) => {
      if (event.key === " ") this.launch();
    });
  }

  update(state: GsiIndicator, busy = false): void {
    this.state = state;
    this.busy = busy;
    this.draw();
  }

  /** Offers the launch, if the state still offers it. */
  private launch(): void {
    if (this.state === "waiting" && !this.busy) {
      this.shell.send({ type: "offerLaunch" });
    }
  }

  draw(): void {
    const launchable = this.state === "waiting";
    this.element.dataset.state =
      this.state === "otherAccount" ? "other-account" : this.state;
    setText(byId("gsi-status-label"), t(GSI_LABELS[this.state]));
    const title = t(GSI_TITLES[this.state]);
    this.element.title = launchable ? `${title} ${t("gsi.launchHint")}` : title;
    // Clickable text while it offers the launch; the other states are plain text, out of
    // the Tab order (05 §6).
    if (launchable) {
      this.element.setAttribute("role", "button");
      this.element.tabIndex = 0;
    } else {
      this.element.removeAttribute("role");
      this.element.removeAttribute("tabindex");
    }
    this.element.classList.toggle("busy", this.busy);
    this.element.setAttribute("aria-busy", String(this.busy));
  }
}

/** The overlay's texts for a phase (05 §10.4): the footer's own words when no join waits. */
function launchTexts(view: LaunchView): (key: string) => string {
  const base = "notifications.cs2Launch";
  const phase = {
    offer: "initial",
    launching: "launching",
    failed: "timeout",
    running: "running",
  }[view.phase];
  return (key: string) => {
    const own = ["title", "message", "hint"].includes(key);
    if (view.phase === "running") {
      return own
        ? t(`${base}.running.${key}`, { connected: t("gsi.label.active") })
        : t(`${base}.initial.${key}`);
    }
    if (view.phase === "offer" && !view.forJoin && own) {
      return t(`${base}.launchOnly.${key}`);
    }
    return t(`${base}.${phase}.${key}`);
  };
}

/**
 * The launch overlay (03 §3, 05 §10.4): the offer, the launch under way, the launch that
 * failed, or CS2 running already. The keyboard goes to its first button, and back to where
 * it was once the overlay goes (05 §10.5).
 */
export class LaunchOverlay {
  private view: LaunchView | null = null;
  private returnFocus: HTMLElement | null = null;
  private content: HTMLElement | null = null;
  private readonly element = byId("cs2-launch-notification");

  constructor(private readonly shell: Shell) {
    this.element.addEventListener("click", (event) => {
      const action = (event.target as HTMLElement).closest<HTMLElement>(
        "[data-action]"
      )?.dataset.action;
      if (action === "launch") this.shell.send({ type: "launch" });
      if (action === "close") this.shell.send({ type: "closeLaunch" });
    });
  }

  update(view: LaunchView | null): void {
    const phaseChanged = view?.phase !== this.view?.phase;
    // Snapshots come many times a second at times; one that changes nothing here leaves the
    // overlay as it is.
    if (!phaseChanged && view?.forJoin === this.view?.forJoin) return;
    const opening = view !== null && this.view === null;
    const closing = view === null && this.view !== null;
    if (opening) {
      const active = document.activeElement;
      this.returnFocus = active instanceof HTMLElement ? active : null;
    }
    this.view = view;
    this.draw();
    if (closing) {
      this.returnFocus?.focus();
      this.returnFocus = null;
    } else if (view && phaseChanged) {
      this.element
        .querySelector<HTMLButtonElement>("button:not([disabled])")
        ?.focus();
    }
  }

  /**
   * Draws the overlay in the current language. Its panel stays while the overlay is up, so
   * the panel's entrance plays once, not again with each phase or language switch.
   */
  draw(): void {
    const view = this.view;
    if (!view) {
      this.content = null;
      this.element.replaceChildren();
      show(this.element, false);
      return;
    }
    const focused = document.activeElement;
    const focusedAction =
      focused instanceof HTMLElement && this.element.contains(focused)
        ? focused.dataset.action
        : undefined;
    const text = launchTexts(view);
    const launching = view.phase === "launching";
    // 05 §10.5: with CS2 running there is nothing to launch, so Close stands alone.
    const launch =
      view.phase === "running"
        ? null
        : h(
            "button",
            {
              class: "action-btn btn-primary",
              "data-action": "launch",
              disabled: launching,
            },
            launching ? h("span", { class: "loading-spinner" }) : null,
            launching ? text("launchButtonLaunching") : text("launchButton")
          );
    if (!this.content) {
      this.content = h("div", { class: "cs2-launch-content" });
      this.element.replaceChildren(this.content);
    }
    this.content.dataset.phase = view.phase;
    this.content.replaceChildren(
      h("div", { class: "cs2-launch-title" }, text("title")),
      h("div", { class: "cs2-launch-message" }, text("message")),
      h(
        "div",
        { class: "cs2-launch-buttons" },
        launch,
        h(
          "button",
          { class: "action-btn cancel-btn", "data-action": "close" },
          text("closeButton")
        )
      ),
      h("div", { class: "cs2-launch-hint" }, text("hint"))
    );
    if (focusedAction) {
      this.content
        .querySelector<HTMLElement>(`[data-action="${focusedAction}"]`)
        ?.focus();
    }
    show(this.element, true);
  }
}
