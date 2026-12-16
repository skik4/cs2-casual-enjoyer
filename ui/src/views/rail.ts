// The side rail's tooltips (07 L7; design/components.md, "Side rail" and "Tooltip"): each
// item names itself on hover and on keyboard focus, in Steam's button grey beside the
// rail. The page items, the tutorial, the language and the logos have no words of their
// own, so the same name is their accessible name; the version keeps its number as its name,
// and its tooltip says what a click does.

import { byId } from "../dom";
import { t } from "../i18n";

/** A rail element's tooltip: a text set by the page, else its key in the current language. */
export function tipText(element: HTMLElement): string {
  return element.dataset.tipText ?? t(element.dataset.tip ?? "");
}

/** Whether the keyboard put the focus there, not a click. */
function byKeyboard(element: HTMLElement): boolean {
  try {
    return element.matches(":focus-visible");
  } catch {
    // A page without the selector: the focus counts as the keyboard's.
    return true;
  }
}

export class RailTips {
  private readonly tip = byId("rail-tip");
  private readonly items: HTMLElement[];
  /** The element whose tooltip shows, if any. */
  private shown: HTMLElement | null = null;
  /**
   * The item last clicked: its tooltip stays away until the mouse leaves it (07 L7; owner,
   * 2026-12-16, the version alone from 2026-12-15).
   */
  private clicked: HTMLElement | null = null;
  /** The clicked item's text then: a new text, a phase of the update, shows again. */
  private clickedText = "";
  /** The item under the mouse, if any. */
  private hovered: HTMLElement | null = null;

  constructor() {
    const rail = this.tip.parentElement;
    this.items = rail
      ? [...rail.querySelectorAll<HTMLElement>("[data-tip], [data-tip-text]")]
      : [];
    for (const item of this.items) {
      item.addEventListener("mouseenter", () => {
        this.hovered = item;
        this.show(item);
      });
      item.addEventListener("focus", () => {
        this.show(item);
      });
      item.addEventListener("mouseleave", () => {
        if (this.hovered === item) this.hovered = null;
        if (this.clicked === item) this.clicked = null;
        this.hide(item);
      });
      item.addEventListener("click", () => {
        this.clicked = item;
        this.clickedText = tipText(item);
        this.hide(item);
      });
      item.addEventListener("blur", () => {
        // The keyboard coming back later shows it again (07 L7).
        if (this.clicked === item && this.hovered !== item) this.clicked = null;
        this.hide(item);
      });
    }
  }

  /** Every item's name, and the tooltip on screen, in the current language. */
  draw(): void {
    // The version, clicked, whose phase changed meanwhile shows its new text: a check that
    // found a version puts the offer and its question under the mouse (owner, 2026-12-16).
    // Another item only changes its language, and stays hidden.
    const clicked = this.clicked;
    if (clicked && tipText(clicked) !== this.clickedText) {
      if (clicked.id === "app-version") {
        this.clicked = null;
        if (this.hovered === clicked) this.show(clicked);
      } else {
        this.clickedText = tipText(clicked);
      }
    }
    for (const item of this.items) {
      if (item.id === "app-version") continue;
      const name = tipText(item);
      if (item.getAttribute("aria-label") !== name)
        item.setAttribute("aria-label", name);
    }
    if (this.shown) this.place(this.shown);
  }

  /** Shows the item's tooltip; one with no text, the version of a development run, has none. */
  private show(item: HTMLElement): void {
    if (!tipText(item) || this.clicked === item) return;
    if (this.shown && this.shown !== item)
      this.shown.removeAttribute("aria-describedby");
    this.shown = item;
    this.place(item);
    item.setAttribute("aria-describedby", "rail-tip");
    this.tip.classList.remove("hidden");
  }

  /**
   * Hides the tooltip, unless another item took it meanwhile; the mouse leaving an item
   * gives the tooltip back to the item the keyboard is on.
   */
  private hide(item: HTMLElement): void {
    item.removeAttribute("aria-describedby");
    if (this.shown !== item) return;
    this.shown = null;
    this.tip.classList.add("hidden");
    const focused = document.activeElement;
    if (
      focused instanceof HTMLElement &&
      focused !== item &&
      this.items.includes(focused) &&
      byKeyboard(focused)
    )
      this.show(focused);
  }

  /** The tooltip's text, centred on the item's height; gone with its text. */
  private place(item: HTMLElement): void {
    const text = tipText(item);
    if (!text) {
      this.hide(item);
      return;
    }
    if (this.tip.textContent !== text) this.tip.textContent = text;
    const box = item.getBoundingClientRect();
    this.tip.style.top = `${String(box.top + box.height / 2)}px`;
  }
}
