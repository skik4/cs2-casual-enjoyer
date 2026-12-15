// The current or last server in the footer (04 §7.7, §8.6; design/components.md,
// "Footer"): after the CS2 state, its label, the map and score, the check box "Not Prime"
// and the link Exclude or Return. It moved there from under the state block's steps on
// 2026-12-15, so it shows on every page.

import type { PlaceView, Shell } from "../contract";
import { byId, setText, show } from "../dom";
import { t } from "../i18n";
import { placeName } from "./state";

export class FooterPlace {
  private place: PlaceView | null = null;
  /** Whether the label shows: not while the update's text takes the CS2 state's place. */
  private labelled = true;
  private readonly line = byId("footer-place");

  constructor(private readonly shell: Shell) {
    this.line.addEventListener("click", (event) => {
      const button = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-action]"
      );
      const shown = this.place;
      if (!button || button.disabled || !shown) return;
      if (button.dataset.action === "notPrime")
        this.shell.send({
          type: "notPrime",
          server: shown.server,
          on: !shown.notPrime,
        });
      else if (button.dataset.action === "exclude")
        this.shell.send({
          type: "excludeServer",
          server: shown.server,
          on: !shown.excluded,
        });
    });
  }

  update(place: PlaceView | null): void {
    this.place = place;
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
    const exclude = this.button("exclude");
    if (exclude) {
      setText(exclude, t(view.excluded ? "common.return" : "place.exclude"));
      const title = t(
        view.excluded ? "place.returnTitle" : "place.excludeTitle"
      );
      if (exclude.title !== title) exclude.title = title;
    }
  }

  private button(action: string): HTMLButtonElement | null {
    return this.line.querySelector<HTMLButtonElement>(
      `button[data-action=${action}]`
    );
  }
}
