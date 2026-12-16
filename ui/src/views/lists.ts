// The Friends tab (02 §12 to §14): ordered by name, filtered, counted; one click handler
// serves every row (02 JC-1).

import type { FriendRow, Shell, Snapshot } from "../contract";
import { byId, show } from "../dom";
import { byName, renderRows } from "./rows";

/** The filter: a trimmed, case-insensitive part of the name (02 FL-4). */
export function filterRows(rows: FriendRow[], filter: string): FriendRow[] {
  const needle = filter.trim().toLowerCase();
  return needle
    ? rows.filter((row) => row.name.toLowerCase().includes(needle))
    : rows;
}

/** A page's count: blank for none (02 FL-5). */
export function tabCount(count: number): string {
  return count > 0 ? String(count) : "";
}

export class Lists {
  private snapshot: Snapshot | null = null;
  private readonly friends = byId("friends");
  private readonly filter = byId<HTMLInputElement>("friend-filter-input");
  /** Extra rows that lead the Friends tab, as the tutorial's made-up friend (02 FL-1). */
  lead: FriendRow[] = [];
  /**
   * Asked first on a row's button, Join, Cancel or the in-lobby square, with its action;
   * true when the click is taken (02 JC-3, 07 §5).
   */
  onRowClick: (id: string, action: string) => boolean = () => false;

  constructor(private readonly shell: Shell) {
    this.friends.addEventListener("click", (event) => {
      this.click(event);
    });
    this.filter.addEventListener("input", () => {
      this.draw();
    });
  }

  update(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    this.draw();
  }

  draw(): void {
    const snapshot = this.snapshot;
    if (!snapshot) return;
    // 02 FL-2 (1.0): friends in casual first, then those outside it, each by name.
    const friends = [
      ...this.lead,
      ...[...snapshot.friends].sort(
        (a, b) => Number(b.casual) - Number(a.casual) || byName(a, b)
      ),
    ];
    // 09 LB-9: Join is off on every row while the search runs; the tutorial's made-up
    // friend keeps its Join, whose click reaches no core.
    const searching = snapshot.lobby.running && this.lead.length === 0;
    renderRows(
      this.friends,
      filterRows(friends, this.filter.value),
      searching,
      snapshot.lobby.maps
    );
    show(byId("friends-empty"), friends.length === 0 && snapshot.friendsLoaded);
    // The count on the rail's item and in the page's head (07 L5).
    const count = tabCount(friends.filter((row) => row.casual).length);
    byId("tab-count-friends").textContent = count;
    byId("page-count-friends").textContent = count;
  }

  private click(event: Event): void {
    const target = event.target as HTMLElement;
    const button = target.closest<HTMLButtonElement>("button[data-action]");
    const row = target.closest<HTMLElement>(".friend");
    const id = row?.dataset.id;
    if (!button || !id || button.disabled) return;
    if (this.onRowClick(id, button.dataset.action ?? "")) return;
    if (button.dataset.action === "lobby")
      this.shell.send({ type: "lobbyMember", id });
    else if (button.dataset.running === "1")
      this.shell.send({ type: "cancel", id });
    else if (button.dataset.action === "joinOnMaps")
      this.shell.send({ type: "join", target: { kind: "friendOnMaps", id } });
    else this.shell.send({ type: "join", target: { kind: "friend", id } });
  }
}
