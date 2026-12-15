// The custom friends (02 §15, CF-1 to CF-8; owner, 2026-12-15): on Settings a field, Add
// and Edit, and a line under them; Edit opens a window built as the lobby maps window
// (09 LB-16), where the checked friends are removed. The core keeps the list; the page keeps
// only which rows are checked.

import type { CustomOutcome, CustomView, Shell } from "../contract";
import { byId, h, setText, show } from "../dom";
import { t } from "../i18n";
import { PLACEHOLDER_AVATAR } from "./rows";

/** The outcome line of an add (CF-3): each count that is not zero, by reason. */
export function outcomeText(outcome: CustomOutcome): string {
  const parts: string[] = [];
  const count = (key: string, n: number): void => {
    if (n > 0) parts.push(t(key, { count: n }));
  };
  count("custom.added", outcome.added);
  count("custom.listed", outcome.listed);
  if (outcome.own > 0) parts.push(t("custom.own"));
  count("custom.unreadable", outcome.unreadable);
  count("custom.noKey", outcome.noKey);
  count("custom.notFound", outcome.notFound);
  count("custom.failed", outcome.failed);
  if (outcome.resolving > 0) parts.push(t("custom.resolving"));
  else if (outcome.back.length > 0) parts.push(t("custom.back"));
  return parts.join(" ");
}

export class CustomFriends {
  private readonly input = byId<HTMLInputElement>("custom-input");
  private readonly add = byId<HTMLButtonElement>("custom-add");
  private readonly edit = byId<HTMLButtonElement>("custom-edit");
  private readonly line = byId("custom-line");
  private readonly shade = byId("custom-shade");
  private readonly window = byId("custom-window");
  private readonly list = byId("custom-list");
  private readonly all = byId<HTMLButtonElement>("custom-all");
  private readonly count = byId("custom-count");
  private readonly remove = byId<HTMLButtonElement>("custom-remove");
  private view: CustomView | null = null;
  /** The serial of the last add whose leftovers went back into the field. */
  private filled = 0;
  private readonly checked = new Set<string>();
  private drawn = "";
  /** While the tutorial runs, Add sends nothing and the field keeps its text (CF-8). */
  tutorial = false;

  constructor(private readonly shell: Shell) {
    this.add.addEventListener("click", () => {
      this.send();
    });
    this.input.addEventListener("keydown", (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        this.send();
      }
    });
    // A list pasted from lines keeps its entries apart: a one-line field would join them.
    this.input.addEventListener("paste", (event) => {
      const text = event.clipboardData?.getData("text/plain");
      if (!text || !/[\r\n]/.test(text)) return;
      event.preventDefault();
      const { selectionStart, selectionEnd, value } = this.input;
      const start = selectionStart ?? value.length;
      const pasted = text.split(/\r\n|\r|\n/).join(" ");
      this.input.value =
        value.slice(0, start) + pasted + value.slice(selectionEnd ?? start);
      const at = start + pasted.length;
      this.input.setSelectionRange(at, at);
    });
    this.edit.addEventListener("click", () => {
      this.open();
    });
    this.list.addEventListener("click", (event) => {
      const box = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-custom-id]"
      );
      const id = box?.dataset.customId;
      if (!id) return;
      if (this.checked.has(id)) this.checked.delete(id);
      else this.checked.add(id);
      this.drawWindow(true);
    });
    this.all.addEventListener("click", () => {
      const ids = this.view?.friends.map((friend) => friend.steamId) ?? [];
      const every = ids.length > 0 && ids.every((id) => this.checked.has(id));
      this.checked.clear();
      if (!every) for (const id of ids) this.checked.add(id);
      this.drawWindow(true);
    });
    this.remove.addEventListener("click", () => {
      if (this.checked.size === 0) return;
      this.shell.send({ type: "customFriendsRemove", ids: [...this.checked] });
      this.checked.clear();
      this.drawWindow(true);
      // Remove turned off under the keyboard: it goes on to Done.
      byId("custom-done").focus();
    });
    byId("custom-done").addEventListener("click", () => {
      this.close();
    });
    this.shade.addEventListener("click", () => {
      this.close();
    });
    document.addEventListener(
      "keydown",
      (event) => {
        this.key(event);
      },
      true
    );
  }

  private send(): void {
    if (this.add.disabled || this.tutorial) return;
    const text = this.input.value.trim();
    if (!text) return;
    this.shell.send({ type: "customFriendsAdd", text });
    this.input.value = "";
  }

  update(view: CustomView): void {
    this.view = view;
    const outcome = view.outcome;
    // What was not added goes back into the field once the add is final (CF-3).
    if (outcome?.resolving === 0 && outcome.serial > this.filled) {
      this.filled = outcome.serial;
      if (outcome.back.length > 0) {
        const kept = this.input.value.trim();
        this.input.value = [...outcome.back, ...(kept ? [kept] : [])].join(" ");
      }
    }
    this.draw();
  }

  /** Draws the section and the window; after a language switch too. */
  draw(): void {
    const view = this.view;
    if (!view) return;
    const usable = view.usable;
    this.input.disabled = !usable;
    this.add.disabled = !usable;
    const empty = view.friends.length === 0;
    this.edit.disabled = !usable || empty;
    this.edit.title = !usable
      ? t("custom.needsAccount")
      : empty
        ? t("custom.empty")
        : "";
    this.add.title = usable ? "" : t("custom.needsAccount");
    setText(
      this.line,
      !usable
        ? t("custom.needsAccount")
        : view.outcome
          ? outcomeText(view.outcome)
          : t("custom.sub")
    );
    // Rows that left the list are no longer checked; the window closes once it is empty.
    const ids = new Set(view.friends.map((friend) => friend.steamId));
    for (const id of [...this.checked])
      if (!ids.has(id)) this.checked.delete(id);
    if (empty || !usable) this.close();
    else this.drawWindow();
  }

  private key(event: KeyboardEvent): void {
    if (!this.isOpen()) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      this.close();
      return;
    }
    if (event.key !== "Tab") return;
    const controls = [
      ...this.window.querySelectorAll<HTMLElement>("button:not(:disabled)"),
    ];
    const first = controls[0];
    const last = controls.at(-1);
    if (!first || !last) return;
    const inside = this.window.contains(document.activeElement);
    if (event.shiftKey && (!inside || document.activeElement === first)) {
      event.preventDefault();
      last.focus();
    } else if (
      !event.shiftKey &&
      (!inside || document.activeElement === last)
    ) {
      event.preventDefault();
      first.focus();
    }
  }

  isOpen(): boolean {
    return !this.window.classList.contains("hidden");
  }

  open(): void {
    if (this.edit.disabled) return;
    this.checked.clear();
    show(this.shade, true);
    show(this.window, true);
    this.drawWindow(true);
    (
      this.list.querySelector<HTMLElement>("button") ?? byId("custom-done")
    ).focus();
  }

  /** Closes the window; the keyboard goes back to Edit while it can take it. */
  close(): void {
    if (!this.isOpen()) return;
    const inside = this.window.contains(document.activeElement);
    show(this.shade, false);
    show(this.window, false);
    this.checked.clear();
    if (!this.edit.disabled && !this.edit.closest(".hidden")) this.edit.focus();
    else if (inside) (document.activeElement as HTMLElement | null)?.blur();
  }

  private drawWindow(force = false): void {
    const view = this.view;
    if (!view || !this.isOpen()) return;
    const every =
      view.friends.length > 0 &&
      view.friends.every((friend) => this.checked.has(friend.steamId));
    setText(this.all, t(every ? "custom.clearSelection" : "custom.selectAll"));
    setText(this.count, t("custom.checked", { count: this.checked.size }));
    this.remove.disabled = this.checked.size === 0;
    const model = JSON.stringify([view.friends, [...this.checked]]);
    if (!force && model === this.drawn) return;
    this.drawn = model;
    const focused = (document.activeElement as HTMLElement | null)?.dataset
      .customId;
    this.list.replaceChildren(
      ...view.friends.map((friend) =>
        h(
          "button",
          {
            type: "button",
            class: "check-box custom-friend",
            role: "checkbox",
            "aria-checked": String(this.checked.has(friend.steamId)),
            "data-custom-id": friend.steamId,
          },
          h("span", { class: "check-box-mark", "aria-hidden": "true" }),
          h("img", {
            class: "custom-avatar",
            alt: "",
            src: friend.avatar ?? PLACEHOLDER_AVATAR,
          }),
          h("span", { class: "custom-name" }, friend.name ?? friend.steamId)
        )
      )
    );
    if (focused)
      [...this.list.querySelectorAll<HTMLElement>("[data-custom-id]")]
        .find((box) => box.dataset.customId === focused)
        ?.focus();
  }

  /** The language changed: the section and the window in the new one. */
  redraw(): void {
    this.draw();
    this.drawWindow(true);
  }
}
