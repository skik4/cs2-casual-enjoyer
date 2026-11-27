// The state block (03 §11; design/components.md, "State block" and "Steps"): what the app
// does now, under the title bar. For a join it shows the capital line "Joining", the
// target's name, one sentence by status, the three steps and Cancel, none once joined.
//
// Until the lobby exists (design/plan.md, stage 8), the block has nothing to say between
// joins: it shows while a join runs or shows that it joined, and is hidden otherwise. With
// several joins it shows the one started last, and every running row keeps its own Cancel
// (owner's answer of 2026-11-27). A join stays in the snapshot as long as its JOINED
// display lasts (03 §4.3), so the block goes once the core drops it.

import type {
  JoinStatus,
  JoinView,
  MapRow,
  Shell,
  Snapshot,
} from "../contract";
import { byId, setText, show } from "../dom";
import { t, tPlural } from "../i18n";
import { scoreText } from "./maps";

/** The colour of the current step's line: waiting, connecting, on the server. */
export type StepTone = "red" | "yellow" | "green";

/** The three steps, the same for a join and for the lobby (design/README.md). */
export const STEP_KEYS = [
  "steps.waiting",
  "steps.connecting",
  "steps.onServer",
] as const;

/**
 * The step a join stands on, and its line's colour (03 §11): waiting and missing on
 * "Waiting" in red, connecting on "Connecting" in yellow, joined on "On the server" in
 * green. "Missing" differs from "waiting" only in the sentence.
 */
export function joinStep(status: JoinStatus): {
  current: number;
  tone: StepTone;
} {
  switch (status) {
    case "waiting":
    case "missing":
      return { current: 0, tone: "red" };
    case "connecting":
      return { current: 1, tone: "yellow" };
    case "joined":
      return { current: 2, tone: "green" };
  }
}

/** A step's class: done steps grey, the current one by its tone, the rest not reached. */
export function stepClass(index: number, status: JoinStatus): string {
  const { current, tone } = joinStep(status);
  if (index < current) return "step step-done";
  if (index === current) return `step step-${tone}`;
  return "step";
}

/** The join the block shows: the one started last, as the core lists them in order. */
export function shownJoin(snapshot: Snapshot): JoinView | null {
  return snapshot.joins.at(-1) ?? null;
}

/** The name of a join (03 §11): its own, the friend's row, the pins, else its id. */
export function joinName(join: JoinView, snapshot: Snapshot): string {
  if (join.name) return join.name;
  if (join.kind === "friend") {
    const row = snapshot.friends.find((r) => r.steamId === join.target);
    if (row) return row.name;
  }
  if (join.kind === "pinned" && snapshot.maps.pinned)
    return snapshot.maps.pinned.label;
  return join.target ?? join.id;
}

/** "Dust II, 2 : 2", or the map alone while its score is not known. */
function place(map: string, score: string | null): string {
  return score ? `${map}, ${score}` : map;
}

/** The map rows a map or pinned-maps join aims at (04 §11.1, §12.2). */
function targetMaps(join: JoinView, snapshot: Snapshot): MapRow[] {
  return snapshot.maps.maps.filter((map) =>
    join.kind === "map" ? map.map === join.target : map.pinned
  );
}

/**
 * Where a join's server is, as its rows tell it (design/texts.md, "{map}, {score}"):
 * the friend's map and score; the server row's; for a map or the pinned maps, the user's
 * own server once the join has landed there. Else the join's name. Before it lands, the
 * user's own server is where the user was, not where the join goes.
 */
export function joinPlace(join: JoinView, snapshot: Snapshot): string {
  if (join.kind === "friend") {
    const row = snapshot.friends.find((r) => r.steamId === join.target);
    if (row?.map) return place(row.map, row.score);
  } else if (join.kind === "server") {
    for (const map of snapshot.maps.maps) {
      const server = map.rows.find((row) => row.server === join.target);
      if (server)
        return place(map.label, server.score ? scoreText(server.score) : null);
    }
  } else if (join.status === "joined") {
    for (const map of targetMaps(join, snapshot)) {
      const server = map.rows.find((row) => row.here);
      if (server)
        return place(map.label, server.score ? scoreText(server.score) : null);
    }
  }
  return joinName(join, snapshot);
}

/** How many servers a map or the pinned maps list (04 §10.4). */
function serverCount(join: JoinView, snapshot: Snapshot): number {
  return targetMaps(join, snapshot).reduce((sum, map) => sum + map.servers, 0);
}

/** The block's sentence for a join, by its status (design/texts.md, `joinState.*`). */
export function joinSentence(join: JoinView, snapshot: Snapshot): string {
  const name = joinName(join, snapshot);
  const byMap = join.kind === "map" || join.kind === "pinned";
  switch (join.status) {
    case "missing":
      return join.kind === "friend"
        ? t("joinState.missing", { name })
        : t("joinState.missingServer");
    case "waiting": {
      const count = byMap ? serverCount(join, snapshot) : 0;
      // Exactly one server reads without a number (design review of 2026-11-27).
      if (count === 1) return t("joinState.mapOne", { map: name });
      if (count > 0) return tPlural("joinState.map", count, { map: name });
      return t("joinState.waiting", { place: joinPlace(join, snapshot) });
    }
    case "connecting":
      return t("joinState.connecting", { place: joinPlace(join, snapshot) });
    case "joined":
      return t("joinState.joined", { place: joinPlace(join, snapshot) });
  }
}

export class StateBlock {
  private snapshot: Snapshot | null = null;
  private readonly block = byId("state-block");

  constructor(private readonly shell: Shell) {
    this.block.addEventListener("click", (event) => {
      const button = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-action=cancel]"
      );
      const id = button?.dataset.id;
      if (id && !button.disabled) this.shell.send({ type: "cancel", id });
    });
  }

  update(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    this.draw();
  }

  /**
   * Draws the block in the current language. Its elements stay and only their texts and
   * classes change, so the live region reads out what changed and nothing else (07 L7).
   */
  draw(): void {
    const snapshot = this.snapshot;
    const join = snapshot ? shownJoin(snapshot) : null;
    show(this.block, join !== null);
    if (!snapshot || !join) return;
    this.block.dataset.status = join.status;
    setText(this.block.querySelector(".state-cap"), t("joinState.cap"));
    setText(this.block.querySelector(".state-title"), joinName(join, snapshot));
    setText(
      this.block.querySelector(".state-sentence"),
      joinSentence(join, snapshot)
    );
    const { current } = joinStep(join.status);
    this.block
      .querySelectorAll<HTMLElement>(".steps > .step")
      .forEach((step, index) => {
        const className = stepClass(index, join.status);
        if (step.className !== className) step.className = className;
        if (index === current) step.setAttribute("aria-current", "step");
        else step.removeAttribute("aria-current");
        setText(step, t(STEP_KEYS[index] ?? ""));
      });
    const cancel = this.block.querySelector<HTMLButtonElement>(
      "button[data-action=cancel]"
    );
    if (cancel) {
      setText(cancel, t("common.cancel"));
      cancel.dataset.id = join.id;
      show(cancel, join.status !== "joined");
    }
  }
}
