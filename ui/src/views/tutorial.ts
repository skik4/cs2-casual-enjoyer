// The tutorial (07 §5): a floating card through ten steps, the control it speaks of
// glowing, a made-up friend from step 7 on. The core pauses the friends refresh while it
// runs and remembers once it is finished or skipped (07 T2, T7; owner's decision of
// 2026-11-07).

import type { FriendRow, JoinStatus, Shell, ViewName } from "../contract";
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
  map: "Dust II",
  score: "7 : 0",
  status: null,
  join: null,
  inLobby: false,
  lobbyServer: false,
};

/** The step 9 row's cycle, one state each (07 T5). Display only. */
export const CYCLE_MS = 1200;

/** How long the copy's answer shows on the last step (07 T6). Display only. */
export const COPY_FEEDBACK_MS = 2000;

/** The page of releases the last step copies (07 T6). */
export const RELEASES_URL =
  "https://github.com/skik4/cs2-casual-enjoyer/releases";

const STEP_COUNT = 10;

/** What each step points at (07 §5, table); none centres the card. */
const TARGETS: (string | null)[] = [
  null,
  "#api-key-help",
  // Step 3: the token page's link in the help notice's first way (02 NT-7)
  "#notifications a[href*='ajaxgetasyncconfig']",
  "#auth",
  "#update-friends-btn",
  "#friend-filter-input",
  "#friends",
  "#friends .friend:first-child [data-action=join]",
  // Step 9: the row's second line, where its label was (07 §5); the row's status words
  // went with the state block (03 §11)
  "#friends .friend:first-child .game-line",
  null,
];

/**
 * The tab each step shows (07 T1): the Account tab for the first five, whose targets are in
 * its setup, the Friends tab from the nickname filter on.
 */
export const STEP_VIEWS: ViewName[] = [
  "account",
  "account",
  "account",
  "account",
  "account",
  "friends",
  "friends",
  "friends",
  "friends",
  "friends",
];

/** Where the card goes (07 T3): below, above, right, left, else centred. */
export function placeCard(
  target: DOMRect | null,
  card: { width: number; height: number },
  view: { width: number; height: number },
  forceAbove = false
): { left: number; top: number } {
  const margin = 20;
  const gap = 10;
  const centred = {
    left: (view.width - card.width) / 2,
    top: (view.height - card.height) / 2,
  };
  if (!target) return centred;
  const clampX = (x: number) =>
    Math.min(Math.max(x, margin), view.width - card.width - margin);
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
  if (left >= margin) return { left, top: clampY(target.top) };
  return { left: x, top: centred.top };
}

export class Tutorial {
  private step = -1;
  private card: HTMLElement | null = null;
  private highlighted: Element | null = null;
  private cycle: ReturnType<typeof setInterval> | null = null;
  private readonly startedListeners = new Set<(running: boolean) => void>();

  constructor(
    private readonly shell: Shell,
    private readonly lists: Lists,
    private readonly showHelp: () => void,
    private readonly showView: (view: ViewName) => void
  ) {
    lists.onRowClick = () => this.rowClick();
    document.addEventListener("keydown", (event) => {
      this.key(event);
    });
    document.addEventListener(
      "click",
      (event) => {
        if (
          this.step === 1 &&
          (event.target as HTMLElement).closest("#api-key-help")
        ) {
          // 07 T6: the help link opens the help and goes on.
          setTimeout(() => {
            this.go(2);
          }, 0);
        }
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
   * Starts at the first step, on the Account tab, where its first steps point; a start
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
    this.stopCycle();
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
    const leaving = this.step;
    this.step = step;
    this.stopCycle();
    if (leaving === 2 && step !== 2)
      document
        .querySelector<HTMLElement>("#notifications .notice-close")
        ?.click();
    this.showView(STEP_VIEWS[step] ?? "friends");
    if (step === 2) this.showHelp();
    // 07 T5: the made-up friend heads the list from step 7 on.
    this.lists.lead = step >= 6 ? [{ ...MOCK_FRIEND }] : [];
    this.lists.draw();
    if (step === 8) this.startCycle();
    this.drawCard();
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
        { class: "tutorial-header" },
        h(
          "h3",
          { class: "tutorial-title" },
          t(`tutorial.step${String(number)}Title`)
        ),
        h(
          "div",
          { class: "tutorial-progress" },
          h(
            "span",
            { class: "tutorial-step-counter" },
            t("tutorial.stepCounter", { current: number, total: STEP_COUNT })
          ),
          h("div", { class: "tutorial-progress-bar" }, fill)
        )
      ),
      h("div", { class: "tutorial-content" }, ...this.content(number)),
      h(
        "div",
        { class: "tutorial-controls" },
        skip,
        h("div", { class: "tutorial-nav-buttons" }, previous, next)
      )
    );
    this.card?.remove();
    this.card = h("div", { class: "tutorial-overlay" }, modal);
    document.body.append(this.card);
    this.highlight();
    this.place();
  }

  private content(number: number): Node[] {
    const note = (...keys: string[]) =>
      h(
        "div",
        { class: "tutorial-note" },
        ...keys.flatMap((key, index) => [index > 0 ? h("br") : "", t(key)])
      );
    switch (number) {
      case 1:
        return [...rich(t("tutorial.step1Content")), note("tutorial.keyHint")];
      case 9:
        return [
          ...rich(t("tutorial.step9ContentTop")),
          note(
            "tutorial.step9ContentNote1",
            "tutorial.step9ContentNote2",
            "tutorial.step9ContentNote3"
          ),
        ];
      case 10: {
        const copy = h(
          "button",
          { type: "button", class: "link-btn" },
          t("tutorial.githubReleases")
        );
        copy.addEventListener("click", () => {
          void this.copyReleases(copy);
        });
        return [
          ...rich(t("tutorial.step10ContentTop")),
          note("tutorial.step10ContentNote1", "tutorial.step10ContentNote2"),
          h("div", { class: "tutorial-center" }, copy),
        ];
      }
      default:
        return rich(t(`tutorial.step${String(number)}Content`));
    }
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

  private target(): Element | null {
    const selector = TARGETS[this.step];
    return selector ? document.querySelector(selector) : null;
  }

  /** 07 T4: the target glows, except step 9's second line. */
  private highlight(): void {
    this.unhighlight();
    const target = this.target();
    if (target && this.step !== 8) {
      target.classList.add("tutorial-highlight");
      this.highlighted = target;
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
    const spot = placeCard(
      target?.getBoundingClientRect() ?? null,
      { width: rect.width || 504, height: rect.height || 240 },
      { width: window.innerWidth, height: window.innerHeight },
      this.step === 6
    );
    modal.style.left = `${String(spot.left)}px`;
    modal.style.top = `${String(spot.top)}px`;
  }

  /** 07 T5: on step 9 the made-up row cycles: Cancel, then Join off on the same server. */
  private startCycle(): void {
    const states: JoinStatus[] = ["waiting", "connecting", "joined"];
    let index = 0;
    const show = () => {
      this.lists.lead = [
        { ...MOCK_FRIEND, join: states[index % states.length] ?? null },
      ];
      this.lists.draw();
      index += 1;
    };
    show();
    this.cycle = setInterval(show, CYCLE_MS);
  }

  private stopCycle(): void {
    if (this.cycle !== null) clearInterval(this.cycle);
    this.cycle = null;
  }

  /** 07 T6: a Join click goes on at step 8; on steps 7, 9 and 10 list clicks do nothing. */
  private rowClick(): boolean {
    if (this.step === 7) {
      this.go(8);
      return true;
    }
    return this.step === 6 || this.step === 8 || this.step === 9;
  }

  /** Enter goes on, Backspace back, Esc skips, except while typing in a field. */
  private key(event: KeyboardEvent): void {
    if (!this.running) return;
    const typing =
      event.target instanceof Element &&
      event.target.closest("input, textarea") !== null;
    if (typing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      this.go(this.step + 1);
    } else if (event.key === "Backspace") {
      event.preventDefault();
      this.go(this.step - 1);
    } else if (event.key === "Escape") {
      event.preventDefault();
      this.stop();
    }
  }
}
