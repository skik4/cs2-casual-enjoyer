// The current or last server in the footer (04 §7.7, §8.6; design/components.md,
// "Footer"): after the CS2 state, its label, the map and score, the check box "Not Prime"
// and the link Exclude or Return. It moved there from under the state block's steps on
// 2026-12-15, so it shows on every page. After Exclude it asks "Start a new search?" in the
// link's place, while the lobby's search may start or runs (owner, 2026-12-16).

import type { PlaceView, Shell } from "../contract";
import { byId, setText, show } from "../dom";
import { t } from "../i18n";
import { placeName } from "./state";

export class FooterPlace {
  private place: PlaceView | null = null;
  /** Whether the label shows: not while the update's text takes the CS2 state's place. */
  private labelled = true;
  /** The lobby's search may start, or runs: the question after Exclude may be asked. */
  private searchable = false;
  /** The server just excluded, while the question about it is asked. */
  private asking: string | null = null;
  /** A snapshot has shown the server asked about excluded. */
  private askedSeen = false;
  private readonly line = byId("footer-place");

  constructor(private readonly shell: Shell) {
    this.line.addEventListener("click", (event) => {
      const button = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-action]"
      );
      const shown = this.place;
      if (!button || button.disabled || !shown) return;
      const action = button.dataset.action;
      if (action === "notPrime")
        this.shell.send({
          type: "notPrime",
          server: shown.server,
          on: !shown.notPrime,
        });
      else if (action === "exclude") {
        this.shell.send({
          type: "excludeServer",
          server: shown.server,
          on: !shown.excluded,
        });
        if (!shown.excluded && this.searchable) {
          this.asking = shown.server;
          this.askedSeen = false;
          this.draw();
          this.button("newSearch")?.focus();
        }
      } else if (action === "newSearch") {
        this.shell.send({ type: "newSearch", server: shown.server });
        this.answered(true);
      } else if (action === "keep") this.answered(true);
    });
  }

  /** `searchable`: the lobby's search may start, or runs. */
  update(place: PlaceView | null, searchable: boolean): void {
    this.place = place;
    this.searchable = searchable;
    if (this.asking !== null) {
      if (place?.server === this.asking && place.excluded)
        this.askedSeen = true;
      // The question goes with its server, with no search to start, or once the server is
      // back through its row's Return.
      if (
        place?.server !== this.asking ||
        !searchable ||
        (this.askedSeen && !place.excluded)
      )
        // The keyboard on Yes or No goes to Return, not to the page.
        this.answered(
          this.line
            .querySelector(".footer-place-ask")
            ?.contains(document.activeElement) ?? false
        );
    }
    this.draw();
  }

  /** The update's text came or went: the label gives way to it (owner, 2026-12-15). */
  setLabelled(labelled: boolean): void {
    if (this.labelled === labelled) return;
    this.labelled = labelled;
    this.draw();
  }

  /** Draws the line in the current language, or hides it with no server to show. */
  draw(): void {
    const view = this.place;
    show(this.line, view !== null);
    if (!view) return;
    const cap = this.line.querySelector<HTMLElement>(".footer-place-cap");
    if (cap) {
      setText(cap, t(view.kind === "current" ? "place.current" : "place.last"));
      show(cap, this.labelled);
    }
    setText(this.line.querySelector(".footer-place-name"), placeName(view));
    const check = this.button("notPrime");
    if (check) {
      const on = String(view.notPrime);
      if (check.getAttribute("aria-checked") !== on)
        check.setAttribute("aria-checked", on);
      setText(check.querySelector(".footer-place-check"), t("place.notPrime"));
      const title = t("place.notPrimeTitle");
      if (check.title !== title) check.title = title;
    }
    const asking = this.asking !== null;
    const ask = this.line.querySelector<HTMLElement>(".footer-place-ask");
    if (ask) {
      show(ask, asking);
      setText(ask.querySelector(".footer-place-question"), t("place.ask"));
      this.label("newSearch", "place.yes", "place.yesTitle");
      this.label("keep", "place.no", "place.noTitle");
    }
    const exclude = this.button("exclude");
    if (exclude) {
      show(exclude, !asking);
      setText(
        exclude,
        t(view.excluded || asking ? "common.return" : "place.exclude")
      );
      const title = t(
        view.excluded || asking ? "place.returnTitle" : "place.excludeTitle"
      );
      if (exclude.title !== title) exclude.title = title;
    }
  }

  /** The answer: the link Return comes back, with the keyboard on it after a click. */
  private answered(focus: boolean): void {
    this.asking = null;
    this.askedSeen = false;
    this.draw();
    if (focus) this.button("exclude")?.focus();
  }

  private label(action: string, text: string, title: string): void {
    const button = this.button(action);
    if (!button) return;
    setText(button, t(text));
    const tip = t(title);
    if (button.title !== tip) button.title = tip;
  }

  private button(action: string): HTMLButtonElement | null {
    return this.line.querySelector<HTMLButtonElement>(
      `button[data-action=${action}]`
    );
  }
}
