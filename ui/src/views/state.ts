// The state block (03 §11; 09 LB-3; design/components.md, "State block" and "Steps"): what
// the app does now, above the page's head on Friends and Servers. It shows, in this order
// of precedence:
//
// - the CS2 launch while one of its phases shows (05 §10.4): the capital line "CS2", a
//   title, a sentence and its buttons, with no steps;
// - a plain join while one runs or shows that it joined: "Joining", the target's name, one
//   sentence by status, the three steps and Cancel. With several joins it shows the one
//   started last, and every running row keeps its own Cancel (owner's answer of
//   2026-11-27). While a plain join runs the search cannot start (09 LB-9);
// - otherwise the lobby: "Lobby", its maps or its state, the sentence, the steps, Start
//   search or Stop (09 LB-3, LB-16). While the account cannot work yet (02 AP-1) it says
//   "Steam token needed", with Start search off.

import type {
  FriendRow,
  JoinStatus,
  JoinView,
  LaunchView,
  MapRow,
  PlaceView,
  Shell,
  Snapshot,
  ViewName,
} from "../contract";
import { byId, setText, show } from "../dom";
import { t, tPlural } from "../i18n";
import { type LobbyLook, joinNames, lobbyLook, noTokenLook } from "./lobby";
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
    case "waitingMap":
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

/** The name of a join (03 §11): its own, the friend's row, else its id. */
export function joinName(join: JoinView, snapshot: Snapshot): string {
  if (join.name) return join.name;
  if (join.kind === "friend") {
    const row = snapshot.friends.find((r) => r.steamId === join.target);
    if (row) return row.name;
  }
  return join.target ?? join.id;
}

/** "Dust II, 2 : 2", or the map alone while its score is not known. */
function place(map: string, score: string | null): string {
  return score ? `${map}, ${score}` : map;
}

/** The current or last server's map and score: "Dust II, 3 : 1" (04 §7.7). */
export function placeName(view: PlaceView): string {
  return place(view.label, view.score ? scoreText(view.score) : null);
}

/** The map row a map join aims at (04 §11.1). */
function targetMaps(join: JoinView, snapshot: Snapshot): MapRow[] {
  return snapshot.maps.maps.filter(
    (map) => join.kind === "map" && map.map === join.target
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

/** How many servers a map lists (04 §10.4). */
function serverCount(join: JoinView, snapshot: Snapshot): number {
  return targetMaps(join, snapshot).reduce((sum, map) => sum + map.servers, 0);
}

/** The block's sentence for a join, by its status (design/texts.md, `joinState.*`). */
export function joinSentence(join: JoinView, snapshot: Snapshot): string {
  const name = joinName(join, snapshot);
  const byMap = join.kind === "map";
  switch (join.status) {
    case "waitingMap":
      return t("joinState.waitingMap", {
        name,
        maps: joinNames(join.maps ?? []),
      });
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

/** How the block draws a phase of the CS2 launch (05 §10.4; design/texts.md). */
export interface LaunchLook {
  /** The group of its title and sentence, under `cs2Launch`. */
  texts: string;
  /** The drawn sign before the title. */
  icon: "spinner" | "warning" | null;
  /** The key of the button in Join's look after Close; none when Close stands alone. */
  launch: string | null;
}

/**
 * A launch phase in the block (design/components.md, "State block"): the offer with Close
 * and Launch CS2, in the footer's own words when no join waits; the launch under way with
 * the spinner and Close; the launch that failed with the warning sign, Close and Retry; CS2
 * running already with Close alone (05 §10.5).
 */
export function launchLook(view: LaunchView): LaunchLook {
  switch (view.phase) {
    case "offer":
      return {
        texts: view.forJoin ? "cs2Launch.initial" : "cs2Launch.launchOnly",
        icon: null,
        launch: "cs2Launch.launch",
      };
    case "launching":
      return { texts: "cs2Launch.launching", icon: "spinner", launch: null };
    case "failed":
      return {
        texts: "cs2Launch.timeout",
        icon: "warning",
        launch: "cs2Launch.retry",
      };
    case "running":
      return { texts: "cs2Launch.running", icon: null, launch: null };
  }
}

type Action =
  "cancel" | "close" | "launch" | "lobbyStart" | "lobbyStop" | "editMaps";

export class StateBlock {
  private snapshot: Snapshot | null = null;
  /** The launch phase drawn last: the keyboard moves when it changes (05 §10.4). */
  private phase: LaunchView["phase"] | null = null;
  /** Where the keyboard was before the launch took the block (05 §10.5). */
  private returnFocus: HTMLElement | null = null;
  private readonly block = byId("state-block");
  /** The tutorial's made-up join and its friend's row, shown over the rest (07 T5). */
  private tutorialJoin: { join: JoinView; row: FriendRow } | null = null;
  /** The page on screen: the block is not on Settings. */
  private page: ViewName = "friends";
  /** "Change maps" was clicked: the lobby maps window opens, the link given to return to. */
  onEditMaps: (link: HTMLElement) => void = () => undefined;
  /** "Change maps" can be followed or not; the window it opened goes with it (09 LB-16). */
  onMapsLink: (usable: boolean) => void = () => undefined;

  constructor(private readonly shell: Shell) {
    this.block.addEventListener("click", (event) => {
      const button = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-action]"
      );
      // A button the state does not show does nothing, even clicked from code (05 §10.5).
      if (!button || button.disabled || button.classList.contains("hidden"))
        return;
      const launch = this.snapshot?.launch ?? null;
      const id = button.dataset.id;
      switch (button.dataset.action as Action) {
        case "cancel":
          // The tutorial's made-up join has nothing to cancel (07 T5).
          if (!launch && id && !this.tutorialJoin)
            this.shell.send({ type: "cancel", id });
          break;
        case "close":
          if (launch) this.shell.send({ type: "closeLaunch" });
          break;
        case "launch":
          if (launch?.phase === "offer" || launch?.phase === "failed")
            this.shell.send({ type: "launch" });
          break;
        case "lobbyStart":
          this.shell.send({ type: "lobbyStart" });
          break;
        case "lobbyStop":
          this.shell.send({ type: "lobbyStop" });
          break;
        case "editMaps":
          this.onEditMaps(button);
          break;
      }
    });
  }

  /**
   * Draws a snapshot, and moves the keyboard as the launch comes and goes (05 §10.4,
   * §10.5): when the block switches to a launch phase, its first enabled button takes the
   * keyboard; when the launch ends, the keyboard returns to where it was. The block covers
   * nothing, so the user may work elsewhere meanwhile: a later phase moves the keyboard
   * only while it is in the block, or nowhere because its button went, and so does the
   * return.
   */
  update(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    const before = this.phase;
    const after = snapshot.launch?.phase ?? null;
    if (before === null && after !== null) {
      const active = document.activeElement;
      this.returnFocus =
        active instanceof HTMLElement && active !== document.body
          ? active
          : null;
    }
    const here = this.keyboardHere();
    this.phase = after;
    this.draw();
    if (after === before) return;
    if (after !== null) {
      if (before === null || here) this.firstButton()?.focus();
      return;
    }
    const back = this.returnFocus;
    this.returnFocus = null;
    if (here && back?.isConnected) back.focus();
  }

  /**
   * The tutorial's made-up join, or none (07 T5): it takes the block over a join or the
   * lobby, though not over the CS2 launch. The block reads out nothing meanwhile: its
   * phases go round, and the card speaks for the step.
   */
  showTutorialJoin(join: JoinView | null, row: FriendRow): void {
    this.tutorialJoin = join ? { join, row } : null;
    this.block.setAttribute("aria-live", join ? "off" : "polite");
    this.draw();
  }

  /** The page changed: the block shows on Friends and Servers (owner, 2026-12-15). */
  setPage(page: ViewName): void {
    this.page = page;
    this.draw();
  }

  /** Whether the keyboard is in the block, or nowhere. */
  private keyboardHere(): boolean {
    const active = document.activeElement;
    return (
      active === null || active === document.body || this.block.contains(active)
    );
  }

  /** The block's first enabled button, in its order: Close before Launch CS2. */
  private firstButton(): HTMLButtonElement | null {
    return this.block.querySelector<HTMLButtonElement>(
      ".state-buttons button[data-action]:not(.hidden):not([disabled])"
    );
  }

  /**
   * Draws the block in the current language. Its elements stay and only their texts and
   * classes change, so the live region reads out what changed and nothing else (07 L7).
   * A launch phase takes the block; otherwise it shows the join, or goes.
   */
  draw(): void {
    const snapshot = this.snapshot;
    // Not on Settings (design/components.md, "State block"), but for the CS2 launch the
    // footer's Launch CS2 opened there: the user just asked for it.
    show(
      this.block,
      snapshot !== null && (this.page !== "account" || snapshot.launch !== null)
    );
    if (!snapshot) return;
    const launch = snapshot.launch;
    const mock = launch ? null : this.tutorialJoin;
    const join = launch ? null : shownJoin(snapshot);
    if (launch) this.drawLaunch(launch);
    else if (mock)
      this.drawJoin(mock.join, {
        ...snapshot,
        friends: [mock.row, ...snapshot.friends],
      });
    else if (join) this.drawJoin(join, snapshot);
    else if (snapshot.account.panel === "setup")
      this.drawLobby("noToken", noTokenLook(), t("lobby.mapsNeedFriends"));
    else
      this.drawLobby(
        "lobby",
        lobbyLook(snapshot.lobby),
        snapshot.lobby.chips.length > 0 ? null : t("lobby.mapsUnknown")
      );
  }

  /** The lobby, or the account that cannot work yet (09 LB-3; 02 AP-1). */
  private drawLobby(
    status: string,
    look: LobbyLook,
    mapsOff: string | null
  ): void {
    delete this.block.dataset.phase;
    this.block.dataset.status = status;
    this.texts(look.cap, look.title, look.sentence);
    this.icon(null);
    this.steps(look.step);
    this.label("cancel", null);
    this.label("close", null);
    this.label("launch", null);
    this.label("lobbyStart", look.button === "stop" ? null : t("lobby.start"));
    this.label("lobbyStop", look.button === "start" ? null : t("lobby.stop"));
    // "Change maps" in the lobby's states; off with its reason before the key, and before
    // any map is known to choose from (09 LB-16: show but block).
    this.mapsLink(true, mapsOff);
    const start = this.button("lobbyStart");
    if (start && start.disabled !== !look.startEnabled)
      start.disabled = !look.startEnabled;
  }

  /** The steps: the current one by its tone, those before it done, none before a start. */
  private steps(step: LobbyLook["step"]): void {
    const steps = this.block.querySelector<HTMLElement>(".steps");
    if (steps) show(steps, true);
    this.block
      .querySelectorAll<HTMLElement>(".steps > .step")
      .forEach((element, index) => {
        const current = step?.current ?? -1;
        let className = "step";
        if (index < current) className = "step step-done";
        else if (step && index === current)
          className = "step step-" + step.tone;
        if (element.className !== className) element.className = className;
        if (index === current) element.setAttribute("aria-current", "step");
        else element.removeAttribute("aria-current");
        setText(element, t(STEP_KEYS[index] ?? ""));
      });
  }

  /** The lobby's own controls go while a join or the launch takes the block. */
  private hideLobby(): void {
    this.label("lobbyStart", null);
    this.label("lobbyStop", null);
    this.mapsLink(false);
  }

  /**
   * "Change maps" after the capital line, its words from the page's texts: shown or not,
   * and off with the reason in its tooltip.
   */
  private mapsLink(shown: boolean, off: string | null = null): void {
    const link = this.button("editMaps");
    if (link) {
      show(link, shown);
      if (link.disabled !== (off !== null)) link.disabled = off !== null;
      if (link.title !== (off ?? "")) link.title = off ?? "";
    }
    this.onMapsLink(shown && off === null);
  }

  private drawJoin(join: JoinView, snapshot: Snapshot): void {
    delete this.block.dataset.phase;
    this.block.dataset.status = join.status;
    this.texts(
      t("joinState.cap"),
      joinName(join, snapshot),
      joinSentence(join, snapshot)
    );
    this.icon(null);
    const { current } = joinStep(join.status);
    const steps = this.block.querySelector<HTMLElement>(".steps");
    if (steps) show(steps, true);
    this.block
      .querySelectorAll<HTMLElement>(".steps > .step")
      .forEach((step, index) => {
        const className = stepClass(index, join.status);
        if (step.className !== className) step.className = className;
        if (index === current) step.setAttribute("aria-current", "step");
        else step.removeAttribute("aria-current");
        setText(step, t(STEP_KEYS[index] ?? ""));
      });
    const cancel = this.button("cancel");
    if (cancel) cancel.dataset.id = join.id;
    this.label("cancel", join.status === "joined" ? null : t("common.cancel"));
    this.label("close", null);
    this.label("launch", null);
    this.hideLobby();
  }

  private drawLaunch(view: LaunchView): void {
    const look = launchLook(view);
    delete this.block.dataset.status;
    this.block.dataset.phase = view.phase;
    this.texts(
      t("cs2Launch.cap"),
      t(`${look.texts}.title`),
      t(`${look.texts}.sentence`)
    );
    this.icon(look.icon);
    const steps = this.block.querySelector<HTMLElement>(".steps");
    if (steps) show(steps, false);
    this.label("cancel", null);
    this.label("close", t("common.close"));
    this.label("launch", look.launch ? t(look.launch) : null);
    this.hideLobby();
  }

  private texts(cap: string, title: string, sentence: string): void {
    setText(this.block.querySelector(".state-cap"), cap);
    setText(this.block.querySelector(".state-title"), title);
    setText(this.block.querySelector(".state-sentence"), sentence);
  }

  /** The drawn sign before the title: the spinner, the warning sign, or none. */
  private icon(icon: LaunchLook["icon"]): void {
    for (const [name, selector] of [
      ["spinner", ".state-spinner"],
      ["warning", ".state-warning"],
    ] as const) {
      const element = this.block.querySelector<HTMLElement>(selector);
      if (element) show(element, icon === name);
    }
  }

  private button(action: Action): HTMLButtonElement | null {
    return this.block.querySelector<HTMLButtonElement>(
      `button[data-action=${action}]`
    );
  }

  /** Shows a button with its text, or hides it when the state has none. */
  private label(action: Action, text: string | null): void {
    const button = this.button(action);
    if (!button) return;
    if (text !== null) setText(button, text);
    show(button, text !== null);
  }
}
