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

/** The footer's GSI indicator; "Waiting for CS2" offers the launch (05 §6). */
export class GsiStatus {
  private state: GsiIndicator = "waiting";
  private readonly element = byId<HTMLButtonElement>("gsi-status");

  constructor(private readonly shell: Shell) {
    this.element.addEventListener("click", () => {
      if (this.state === "waiting") this.shell.send({ type: "offerLaunch" });
    });
  }

  update(state: GsiIndicator): void {
    this.state = state;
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
  }
}

/** The launch overlay (03 §3): the offer, the launch under way, or the launch that failed. */
export class LaunchOverlay {
  private view: LaunchView | null = null;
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
    this.view = view;
    this.draw();
  }

  draw(): void {
    const view = this.view;
    if (!view) {
      this.element.replaceChildren();
      show(this.element, false);
      return;
    }
    const base = "notifications.cs2Launch";
    const phase =
      view.phase === "offer"
        ? "initial"
        : view.phase === "launching"
          ? "launching"
          : "timeout";
    const text = (key: string) =>
      view.phase === "offer" &&
      !view.forJoin &&
      ["title", "message", "hint"].includes(key)
        ? t(`${base}.launchOnly.${key}`)
        : t(`${base}.${phase}.${key}`);
    const launching = view.phase === "launching";
    const launch = h(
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
        { class: "cs2-launch-content", "data-phase": phase },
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
