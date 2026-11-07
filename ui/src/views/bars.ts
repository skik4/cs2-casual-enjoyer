// The join bar (03 §11; owner's decision of 2026-11-07: every join on its own line, each
// with its Cancel), the footer's GSI indicator (05 §6), and the launch overlay (03 §3).

import type {
  GsiIndicator,
  JoinView,
  LaunchView,
  Shell,
  Snapshot,
} from "../contract";
import { byId, h, show } from "../dom";
import { t } from "../i18n";

/** The name of a join (03 §11): its own, the friend's row, the map, else its id. */
export function joinName(join: JoinView, snapshot: Snapshot): string {
  if (join.name) return join.name;
  if (join.kind === "friend") {
    const row = [...snapshot.friends, ...snapshot.fakeFriends].find(
      (r) => r.steamId === join.target
    );
    if (row) return row.name;
  }
  if (join.kind === "pinned" && snapshot.maps.pinned)
    return snapshot.maps.pinned.label;
  return join.target ?? join.id;
}

export class JoinBar {
  private readonly bar = byId("join-bar");

  constructor(private readonly shell: Shell) {
    this.bar.addEventListener("click", (event) => {
      const button = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-id]"
      );
      const id = button?.dataset.id;
      if (id) this.shell.send({ type: "cancel", id });
    });
  }

  update(snapshot: Snapshot): void {
    const lines = snapshot.joins.map((join) =>
      h(
        "div",
        { class: "join-bar", "data-status": join.status },
        h("span", { class: "join-bar-spinner", "aria-hidden": "true" }),
        h(
          "div",
          { class: "join-bar-text" },
          h(
            "span",
            { class: "join-bar-title" },
            t("joinBar.title", { name: joinName(join, snapshot) })
          ),
          h("span", { class: "join-bar-detail" }, t(`joinBar.${join.status}`))
        ),
        join.status === "joined"
          ? null
          : h(
              "button",
              { class: "action-btn cancel-btn", "data-id": join.id },
              t("common.cancel")
            )
      )
    );
    this.bar.replaceChildren(...lines);
    show(this.bar, lines.length > 0);
  }
}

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
  private readonly element = byId<HTMLButtonElement>("gsi-status");

  constructor(private readonly shell: Shell) {
    this.element.addEventListener("click", () => {
      if (this.state === "waiting" && !this.busy) {
        this.shell.send({ type: "offerLaunch" });
      }
    });
  }

  update(state: GsiIndicator, busy = false): void {
    this.state = state;
    this.busy = busy;
    this.draw();
  }

  draw(): void {
    this.element.dataset.state =
      this.state === "otherAccount" ? "other-account" : this.state;
    byId("gsi-status-label").textContent = t(GSI_LABELS[this.state]);
    const title = t(GSI_TITLES[this.state]);
    this.element.title =
      this.state === "waiting" ? `${title} ${t("gsi.launchHint")}` : title;
    this.element.classList.toggle("clickable", this.state === "waiting");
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
    const opening = view !== null && this.view === null;
    const closing = view === null && this.view !== null;
    const phaseChanged = view?.phase !== this.view?.phase;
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

  draw(): void {
    const view = this.view;
    if (!view) {
      this.element.replaceChildren();
      show(this.element, false);
      return;
    }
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
    this.element.replaceChildren(
      h(
        "div",
        { class: "cs2-launch-content", "data-phase": view.phase },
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
      )
    );
    show(this.element, true);
  }
}
