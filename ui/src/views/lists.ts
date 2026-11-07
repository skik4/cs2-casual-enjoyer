// The Friends and Fake Friends tabs (02 §12 to §15): ordered by name, filtered, counted;
// one click handler per list serves every row (02 JC-1).

import type { FriendRow, Shell, Snapshot } from "../contract";
import { byId, show } from "../dom";
import { t } from "../i18n";
import { byName, renderRows } from "./rows";

/** The window for the confirming second click of a remove (02 FF-8). */
export const REMOVE_CONFIRM_MS = 3000;

/** The filter: a trimmed, case-insensitive part of the name (02 FL-4). */
export function filterRows(rows: FriendRow[], filter: string): FriendRow[] {
  const needle = filter.trim().toLowerCase();
  return needle
    ? rows.filter((row) => row.name.toLowerCase().includes(needle))
    : rows;
}

/** A tab's count: blank for none (02 FL-5). */
export function tabCount(count: number): string {
  return count > 0 ? String(count) : "";
}

export class Lists {
  private snapshot: Snapshot | null = null;
  private readonly friends = byId("friends");
  private readonly fakeFriends = byId("fake-friends");
  private readonly filter = byId<HTMLInputElement>("friend-filter-input");
  private readonly fakeInput = byId<HTMLInputElement>("fake-friend-steamid");
  private readonly fakeError = byId("fake-friend-error");
  private errorSerial = 0;
  /** Extra rows that lead the Friends tab, as the tutorial's made-up friend (02 FL-1). */
  lead: FriendRow[] = [];
  /** Asked first on a Join or Cancel; true when the click is taken (02 JC-3). */
  onRowClick: (id: string) => boolean = () => false;

  constructor(private readonly shell: Shell) {
    this.friends.addEventListener("click", (event) => {
      this.click(event);
    });
    this.fakeFriends.addEventListener("click", (event) => {
      this.click(event);
    });
    this.filter.addEventListener("input", () => {
      this.draw();
    });
    byId("add-fake-friend-btn").addEventListener("click", () => {
      this.add();
    });
    this.fakeInput.addEventListener("keydown", (event) => {
      if (event.key === "Enter") this.add();
    });
    // 02 FF-2: the next input clears the error.
    this.fakeInput.addEventListener("input", () => {
      this.showError(null);
    });
  }

  update(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    const error = snapshot.fakeFriendError;
    if (error && error.serial !== this.errorSerial) {
      this.errorSerial = error.serial;
      this.showError(error.value);
    }
    this.draw();
  }

  draw(): void {
    const snapshot = this.snapshot;
    if (!snapshot) return;
    const friends = [...this.lead, ...[...snapshot.friends].sort(byName)];
    renderRows(this.friends, filterRows(friends, this.filter.value), false);
    show(byId("friends-empty"), friends.length === 0 && snapshot.friendsLoaded);
    byId("tab-count-friends").textContent = tabCount(friends.length);

    const fake = [...snapshot.fakeFriends].sort(byName);
    renderRows(this.fakeFriends, fake, true);
    show(byId("fake-friends-empty"), fake.length === 0);
    byId("tab-count-fake").textContent = tabCount(fake.length);
  }

  private showError(key: string | null): void {
    this.fakeError.textContent = key ? t(key) : "";
    show(this.fakeError, key !== null);
    this.fakeInput.classList.toggle("invalid-input", key !== null);
  }

  private add(): void {
    this.shell.send({ type: "addFakeFriend", text: this.fakeInput.value });
    if (/^\s*\d{17}\s*$/.test(this.fakeInput.value)) this.fakeInput.value = "";
  }

  private click(event: Event): void {
    const target = event.target as HTMLElement;
    const button = target.closest<HTMLButtonElement>("button[data-action]");
    const row = target.closest<HTMLElement>(".friend");
    const id = row?.dataset.id;
    if (!button || !id || button.disabled) return;
    if (button.dataset.action === "remove") {
      this.remove(button, id);
      return;
    }
    if (this.onRowClick(id)) return;
    if (button.dataset.running === "1") this.shell.send({ type: "cancel", id });
    else this.shell.send({ type: "join", target: { kind: "friend", id } });
  }

  /** The first click asks, a second within 3 s removes (02 FF-8). */
  private remove(button: HTMLButtonElement, id: string): void {
    if (button.dataset.confirming) {
      this.shell.send({ type: "removeFakeFriend", id });
      return;
    }
    button.dataset.confirming = "1";
    const icon = [...button.childNodes];
    button.classList.add("confirming");
    button.textContent = t("friends.confirmRemove");
    setTimeout(() => {
      delete button.dataset.confirming;
      button.classList.remove("confirming");
      button.replaceChildren(...icon);
    }, REMOVE_CONFIRM_MS);
  }
}
