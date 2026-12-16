// The tutorial (07 §5; design/plan.md, stage 9): a floating card through fourteen steps, the
// control it speaks of outlined, a made-up friend on steps 4, 5 and 8. The core pauses the
// friends refresh while it runs and remembers once it is finished or skipped (07 T2, T7;
// owner's decision of 2026-11-07). Clicks on the lobby's controls tell the core nothing
// while it runs; a click on the step's own target goes on.

import type {
  FriendRow,
  JoinStatus,
  JoinView,
  Shell,
  ViewName,
} from "../contract";
import { h, rich } from "../dom";
import { t } from "../i18n";
import type { Lists } from "./lists";

/** A real public Steam profile, in casual on Dust II at 7 : 0 (07 T5). */
export const MOCK_FRIEND: FriendRow = {
  steamId: "76561197960287930",
  name: "Rabscuttle",
  avatar:
    "https://avatars.steamstatic.com/c5d56249ee5d28a07db4ac9f7f60af961fab5426_full.jpg",
  placeholder: false,
  casual: true,
  here: false,
  community: false,
  map: "Dust II",
  score: "7 : 0",
  status: null,
  join: null,
  joinOnMaps: false,
  inLobby: false,
  lobbyServer: false,
};

/**
 * Step 9's made-up join to the made-up friend, which the state block shows going through
 * its steps in turn (07 T5; owner, 2026-12-16).
 */
export const MOCK_JOIN: JoinView = {
  id: "tutorial",
  kind: "friend",
  target: MOCK_FRIEND.steamId,
  name: MOCK_FRIEND.name,
  status: "waiting",
};

/** The phases it goes through, over and over while the step shows. */
export const MOCK_JOIN_PHASES: JoinStatus[] = [
  "waiting",
  "connecting",
  "joined",
];

/**
 * How long each phase shows: 0.9.7's 1.2 s (07 T5). Display only: nothing waits on it, it
 * only paces a made-up join that no signal drives.
 */
export const MOCK_JOIN_PHASE_MS = 1200;

/** The step whose target is the state block's steps, where the made-up join shows. */
const MOCK_JOIN_STEP = 8;

/** How long the copy's answer shows on the last step (07 T6). Display only. */
export const COPY_FEEDBACK_MS = 2000;

/** The page of releases the last step copies (07 T6). */
export const RELEASES_URL =
  "https://github.com/skik4/cs2-casual-enjoyer/releases";

const STEP_COUNT = 14;

/**
 * What each step points at (07 §5, stage 9's table): the first selector that finds a shown
 * element; none centres the card.
 */
const TARGETS: string[][] = [
  [],
  ["#account-setup .account-steps"],
  // Load friends, or Refresh friends once they are loaded.
  ["#update-friends-btn", "#refresh-friends-btn"],
  ["#friends .friend:first-child [data-action=join]"],
  ["#friends .friend:first-child [data-action=lobby]"],
  // "Change maps", which opens the lobby maps window (09 LB-16).
  ["#state-block [data-action=editMaps]"],
  ["#state-block [data-action=lobbyStart]"],
  // The made-up friend's map square (02 JC-4; owner, 2026-12-16).
  ["#friends .friend:first-child [data-action=joinOnMaps]"],
  ["#state-block .steps"],
  [],
  // Settings after the joins (owner, 2026-12-16): the Search section's check boxes
  // (02 AP-8), the player sources (04 §4), the custom friends (02 §15).
  ["#settings"],
  ["#sources-section"],
  ["#custom-section"],
  [],
];

/**
 * The steps with the made-up friend heading the list (07 T5): Join, the lobby's square and
 * the map square.
 */
const MOCK_STEPS = new Set([3, 4, 7]);

/**
 * The lobby's controls, whose clicks tell the core nothing while the tutorial runs (07 §5,
 * stage 9): the maps' boxes, the squares, Start search, Stop, and the settings' check
 * boxes; and "Change maps", which opens nothing meanwhile (07 §5, 2026-12-15).
 */
const LOBBY_CONTROLS =
  "[data-lobby-map], #state-block [data-action^=lobby], #state-block [data-action=editMaps], #settings .setting-row";

/**
 * The page each step shows (07 T1): Settings for the first three, whose targets are in its
 * setup, Friends from Join on, Settings again for its search, player sources and custom
 * friends after the joins (owner, 2026-12-16), Friends for the end. The core still names
 * Settings `account`.
 */
export const STEP_VIEWS: ViewName[] = [
  "account",
  "account",
  "account",
  "friends",
  "friends",
  "friends",
  "friends",
  "friends",
  "friends",
  "friends",
  "account",
  "account",
  "account",
  "friends",
];

/**
 * The keys line (design/components.md, "Tutorial card"): each key a drawn cap, the arrows
 * drawn and Esc in letters, then its word; no typed arrow signs (07 V12).
 */
function keysLine(): HTMLElement {
  const cap = (content: Node | string) =>
    h("span", { class: "key-cap" }, content);
  // The arrows are named for screen readers, as Esc reads itself.
  const arrow = (side: "Left" | "Right") =>
    h("span", {
      class: `key-arrow key-arrow-${side.toLowerCase()}`,
      role: "img",
      "aria-label": t(`tutorial.key${side}`),
    });
  const word = (key: string) => h("span", { class: "key-word" }, t(key));
  return h(
    "div",
    { class: "tutorial-keys" },
    cap(arrow("Left")),
    word("tutorial.keyBack"),
    cap(arrow("Right")),
    word("tutorial.keyNext"),
    cap("Esc"),
    word("tutorial.keySkip")
  );
}

/** The card's room from the window's edges, and its gap from the target (07 T3). */
const CARD_MARGIN = 20;
const CARD_GAP = 10;

/** The room a zone's ring takes outside it: 2 px wide, 3 px away (07 T4; tutorial.css). */
const RING_ROOM = 6;

/**
 * How far to scroll the target's page so the card fits under or over the target, when
 * neither fits as it stands (owner, 2026-12-16: a Settings section stood under its card):
 * positive scrolls down, negative up, 0 leaves it. Under is tried first, as placeCard does;
 * a scroll that the page has no room for, or that would take the target's top, with its
 * ring, out of the page, is not made.
 */
export function roomScroll(
  target: { top: number; bottom: number },
  card: number,
  view: number,
  page: { top: number; scrollTop: number; scrollMax: number }
): number {
  // Whole pixels, rounded up: a page scrolls by whole pixels, and a fraction short of
  // the room still leaves the card centred over the target.
  const below = Math.ceil(
    target.bottom + CARD_GAP + card - (view - CARD_MARGIN)
  );
  const above = Math.ceil(CARD_MARGIN + card + CARD_GAP - target.top);
  if (below <= 0 || above <= 0) return 0;
  if (
    below <= page.scrollMax - page.scrollTop &&
    target.top - below >= page.top + RING_ROOM
  )
    return below;
  if (above <= page.scrollTop) return -above;
  return 0;
}

/**
 * Where the card goes (07 T3): below, above, right, left, else centred. `rail` is the side
 * rail's width: the card keeps its margin from the rail, not from the window's edge, as the
 * rail is drawn over it (owner, 2026-12-15).
 */
export function placeCard(
  target: DOMRect | null,
  card: { width: number; height: number },
  view: { width: number; height: number },
  forceAbove = false,
  rail = 0
): { left: number; top: number } {
  const margin = CARD_MARGIN;
  const gap = CARD_GAP;
  const centred = {
    left: (view.width - card.width) / 2,
    top: (view.height - card.height) / 2,
  };
  if (!target) return centred;
  const clampX = (x: number) =>
    Math.min(Math.max(x, rail + margin), view.width - card.width - margin);
  const clampY = (y: number) =>
    Math.min(Math.max(y, margin), view.height - card.height - margin);
  const below = target.bottom + gap;
  const above = target.top - gap - card.height;
  const x = clampX(target.left + target.width / 2 - card.width / 2);
  if (!forceAbove && below + card.height <= view.height - margin)
    return { left: x, top: below };
  if (above >= margin) return { left: x, top: above };
  const right = target.right + gap;
  if (right + card.width <= view.width - margin)
    return { left: right, top: clampY(target.top) };
  const left = target.left - gap - card.width;
  if (left >= rail + margin) return { left, top: clampY(target.top) };
  return { left: x, top: centred.top };
}

export class Tutorial {
  private step = -1;
  private card: HTMLElement | null = null;
  private highlighted: Element | null = null;
  private readonly startedListeners = new Set<(running: boolean) => void>();
  /** The made-up join's timer while step 9 shows. */
  private phaseTimer: ReturnType<typeof setInterval> | null = null;
  /** Shows a made-up join in the state block, or none (07 T5). */
  onMockJoin: (join: JoinView | null, row: FriendRow) => void = () => undefined;

  constructor(
    private readonly shell: Shell,
    private readonly lists: Lists,
    private readonly showView: (view: ViewName) => void
  ) {
    lists.onRowClick = (_, action) => this.rowClick(action);
    document.addEventListener("keydown", (event) => {
      this.key(event);
    });
    document.addEventListener(
      "click",
      (event) => {
        this.lobbyClick(event);
      },
      true
    );
    window.addEventListener("resize", () => {
      this.place();
    });
  }

  get running(): boolean {
    return this.step >= 0;
  }

  /**
   * Starts at the first step, on Settings, where its first steps point; a start
   * while running does nothing (07 T1).
   */
  start(): void {
    if (this.running) return;
    this.shell.send({ type: "tutorial", running: true });
    for (const listener of this.startedListeners) listener(true);
    this.go(0);
  }

  /** Stops, finished or skipped (07 T8). */
  stop(): void {
    if (!this.running) return;
    this.step = -1;
    this.mockJoin(false);
    this.unhighlight();
    this.card?.remove();
    this.card = null;
    this.lists.lead = [];
    this.lists.draw();
    this.shell.send({ type: "tutorial", running: false });
    for (const listener of this.startedListeners) listener(false);
  }

  onRunning(listener: (running: boolean) => void): void {
    this.startedListeners.add(listener);
  }

  /** Shows the current step again in the new language (07 T9). */
  redraw(): void {
    if (this.running) this.go(this.step);
  }

  private go(step: number): void {
    if (step < 0) return;
    if (step >= STEP_COUNT) {
      this.stop();
      return;
    }
    this.step = step;
    this.showView(STEP_VIEWS[step] ?? "friends");
    // 07 T5: the made-up friend heads the list on steps 4, 5 and 8.
    this.lists.lead = MOCK_STEPS.has(step) ? [{ ...MOCK_FRIEND }] : [];
    this.lists.draw();
    this.mockJoin(step === MOCK_JOIN_STEP);
    this.drawCard();
  }

  /**
   * 07 T5: on step 9 the state block shows a made-up join to the made-up friend, its
   * phases in turn, waiting, connecting, on the server, and again, until the step is left.
   */
  private mockJoin(on: boolean): void {
    if (this.phaseTimer !== null) clearInterval(this.phaseTimer);
    this.phaseTimer = null;
    if (!on) {
      this.onMockJoin(null, MOCK_FRIEND);
      return;
    }
    let phase = 0;
    const draw = () => {
      this.onMockJoin(
        { ...MOCK_JOIN, status: MOCK_JOIN_PHASES[phase] ?? "waiting" },
        MOCK_FRIEND
      );
    };
    draw();
    this.phaseTimer = setInterval(() => {
      phase = (phase + 1) % MOCK_JOIN_PHASES.length;
      draw();
    }, MOCK_JOIN_PHASE_MS);
  }

  private drawCard(): void {
    const step = this.step;
    const number = step + 1;
    const fill = h("div", { class: "tutorial-progress-fill" });
    fill.style.width = `${String((number / STEP_COUNT) * 100)}%`;
    const skip = h(
      "button",
      { class: "tutorial-btn tutorial-btn-secondary" },
      t("common.skipTutorial")
    );
    const previous = h(
      "button",
      { class: "tutorial-btn tutorial-btn-secondary", disabled: step === 0 },
      t("common.previous")
    );
    const next = h(
      "button",
      { class: "tutorial-btn tutorial-btn-primary" },
      t(step === STEP_COUNT - 1 ? "common.finish" : "common.next")
    );
    skip.addEventListener("click", () => {
      this.stop();
    });
    previous.addEventListener("click", () => {
      this.go(this.step - 1);
    });
    next.addEventListener("click", () => {
      this.go(this.step + 1);
    });
    const modal = h(
      "div",
      { class: "tutorial-modal" },
      h(
        "div",
        { class: "tutorial-progress" },
        h(
          "span",
          { class: "tutorial-step-counter" },
          t("tutorial.stepCounter", { current: number, total: STEP_COUNT })
        ),
        h("div", { class: "tutorial-progress-bar" }, fill)
      ),
      h(
        "h3",
        { class: "tutorial-title" },
        t(`tutorial.step${String(number)}Title`)
      ),
      h("div", { class: "tutorial-content" }, ...this.content(number)),
      keysLine(),
      h("div", { class: "tutorial-controls" }, skip, previous, next)
    );
    // The keyboard stays on the same button of the new card, or on Next where Back went
    // off: Enter presses the focused button now (07 §5, 2026-12-15).
    const buttons = [skip, previous, next];
    const focused = this.card
      ? [...this.card.querySelectorAll(".tutorial-controls button")].findIndex(
          (button) => button === document.activeElement
        )
      : -1;
    this.card?.remove();
    this.card = h("div", { class: "tutorial-overlay" }, modal);
    document.body.append(this.card);
    const again = buttons[focused];
    if (again) (again.disabled ? next : again).focus();
    this.highlight();
    this.place();
  }

  private content(number: number): Node[] {
    const text = rich(t(`tutorial.step${String(number)}Content`));
    if (number !== STEP_COUNT) return text;
    const copy = h(
      "button",
      { type: "button", class: "link-btn" },
      t("tutorial.githubReleases")
    );
    copy.addEventListener("click", () => {
      void this.copyReleases(copy);
    });
    return [...text, h("div", { class: "tutorial-center" }, copy)];
  }

  /** 07 T6: the releases page's address goes to the clipboard, and the button says so. */
  private async copyReleases(button: HTMLElement): Promise<void> {
    let copied = true;
    try {
      await navigator.clipboard.writeText(RELEASES_URL);
    } catch {
      copied = false;
    }
    button.textContent = t(
      copied ? "tutorial.linkCopied" : "tutorial.copyFailed"
    );
    button.classList.add(copied ? "copied" : "copy-failed");
    setTimeout(() => {
      button.textContent = t("tutorial.githubReleases");
      button.classList.remove("copied", "copy-failed");
    }, COPY_FEEDBACK_MS);
  }

  /** The step's target: the first of its selectors that finds a shown element. */
  private target(): Element | null {
    for (const selector of TARGETS[this.step] ?? []) {
      const found = document.querySelector(selector);
      if (found && !found.closest(".hidden")) return found;
    }
    return null;
  }

  /** 07 T4: the target is outlined. */
  private highlight(): void {
    this.unhighlight();
    const target = this.target();
    if (target) {
      target.classList.add("tutorial-highlight");
      this.highlighted = target;
      // A section low on Settings comes into view (owner, 2026-12-16). The tests' page,
      // jsdom, has no scrollIntoView.
      (target as Partial<Pick<Element, "scrollIntoView">>).scrollIntoView?.({
        block: "nearest",
      });
    }
  }

  private unhighlight(): void {
    this.highlighted?.classList.remove("tutorial-highlight");
    this.highlighted = null;
  }

  private place(): void {
    const modal = this.card?.querySelector<HTMLElement>(".tutorial-modal");
    if (!modal) return;
    const target = this.target();
    const rect = modal.getBoundingClientRect();
    const page = target?.closest(".app-view");
    if (target && page) {
      const box = page.getBoundingClientRect();
      page.scrollTop += roomScroll(
        target.getBoundingClientRect(),
        rect.height || 240,
        window.innerHeight,
        {
          top: box.top,
          scrollTop: page.scrollTop,
          scrollMax: page.scrollHeight - page.clientHeight,
        }
      );
    }
    const spot = placeCard(
      target?.getBoundingClientRect() ?? null,
      { width: rect.width || 504, height: rect.height || 240 },
      { width: window.innerWidth, height: window.innerHeight },
      false,
      document.querySelector(".rail")?.getBoundingClientRect().right ?? 0
    );
    modal.style.left = `${String(spot.left)}px`;
    modal.style.top = `${String(spot.top)}px`;
  }

  /**
   * 07 T6, stage 9: on step 4 a Join click goes on, on step 5 the square's click goes on,
   * on step 8 the map square's;
   * an in-lobby square never reaches the core while the tutorial runs, and from step 4 on
   * nothing else in the list does either.
   */
  private rowClick(action: string): boolean {
    if (!this.running) return false;
    if (
      (this.step === 3 && action === "join") ||
      (this.step === 4 && action === "lobby") ||
      (this.step === 7 && action === "joinOnMaps")
    ) {
      this.go(this.step + 1);
      return true;
    }
    return action === "lobby" || this.step >= 3;
  }

  /**
   * The lobby's controls tell the core nothing while the tutorial runs; a click on the
   * step's own target goes on (07 §5, stage 9).
   */
  private lobbyClick(event: Event): void {
    if (!this.running || !(event.target instanceof Element)) return;
    const control = event.target.closest(LOBBY_CONTROLS);
    if (!control) return;
    event.preventDefault();
    event.stopPropagation();
    const target = this.target();
    // Only the target itself goes on: a check box inside an outlined zone, such as the
    // Search section, does nothing (owner, 2026-12-16).
    if (target === control) this.go(this.step + 1);
  }

  /**
   * The right arrow goes on, finishing on the last step, the left arrow goes back, and Esc
   * skips, except while typing in a field (07 §5, 2026-12-15). Enter and Backspace are left
   * to the page: Enter presses the focused button.
   */
  private key(event: KeyboardEvent): void {
    if (!this.running) return;
    // A held key walks one step, not the whole tutorial to its end; Alt with an arrow is
    // the browser's back and forward, not the tutorial's.
    if (event.repeat || event.altKey || event.ctrlKey || event.metaKey) return;
    const typing =
      event.target instanceof Element &&
      event.target.closest("input, textarea") !== null;
    if (typing) return;
    if (event.key === "ArrowRight") {
      event.preventDefault();
      this.go(this.step + 1);
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      this.go(this.step - 1);
    } else if (event.key === "Escape") {
      event.preventDefault();
      this.stop();
    }
  }
}
