// The Account tab's settings (02 AP-8; owner, 2026-11-29): the app's three check boxes,
// each a row with its sentence, checked as the core's snapshot says. A click asks the core
// to turn the box over; nothing changes on the page until the core answers.

import type { PageInput, Shell, Snapshot } from "../contract";
import { byId } from "../dom";

/** Each box: its element, how the snapshot checks it, and what a click sends. */
const BOXES: {
  id: string;
  checked: (snapshot: Snapshot) => boolean;
  input: (on: boolean) => PageInput;
}[] = [
  {
    id: "setting-pause-in-menu",
    checked: (snapshot) => snapshot.lobby.pauseInMenu,
    input: (on) => ({ type: "lobbyPauseInMenu", on }),
  },
  {
    id: "setting-prime-only",
    checked: (snapshot) => snapshot.maps.primeOnly,
    input: (on) => ({ type: "setPrimeOnly", on }),
  },
  {
    id: "setting-wait-elsewhere",
    checked: (snapshot) => snapshot.lobby.waitElsewhere,
    input: (on) => ({ type: "lobbyWaitElsewhere", on }),
  },
];

export class Settings {
  private snapshot: Snapshot | null = null;

  constructor(private readonly shell: Shell) {
    for (const box of BOXES) {
      byId(box.id).addEventListener("click", () => {
        const snapshot = this.snapshot;
        if (snapshot) this.shell.send(box.input(!box.checked(snapshot)));
      });
    }
  }

  update(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    for (const box of BOXES) {
      const checked = String(box.checked(snapshot));
      const element = byId(box.id);
      if (element.getAttribute("aria-checked") !== checked)
        element.setAttribute("aria-checked", checked);
    }
  }
}
