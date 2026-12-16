// The footer's GSI indicator (05 §6). The join bar became the state block, and the CS2
// launch overlay its launch phases (state.ts).

import type { GsiIndicator, Shell } from "../contract";
import { byId, setText, show } from "../dom";
import { t } from "../i18n";

const GSI_TITLES: Record<GsiIndicator, string> = {
  active: "gsi.active",
  waiting: "gsi.waiting",
  restart: "gsi.restart",
  otherAccount: "gsi.otherAccount",
  unavailable: "gsi.unavailable",
  error: "gsi.error",
};

const GSI_LABELS: Record<GsiIndicator, string> = {
  active: "gsi.label.active",
  waiting: "gsi.label.waiting",
  restart: "gsi.label.restart",
  otherAccount: "gsi.label.other-account",
  unavailable: "gsi.label.unavailable",
  error: "gsi.label.error",
};

/**
 * The footer's GSI indicator: a dot and a label, plain text in every state. "Waiting for
 * CS2" is followed by the link "Launch CS2", which offers the launch and reads as busy
 * while the core asks whether CS2 runs (05 §6, §10.5).
 */
export class GsiStatus {
  private state: GsiIndicator = "waiting";
  private busy = false;
  private readonly element = byId("gsi-status");
  private readonly link = byId<HTMLButtonElement>("gsi-launch-link");

  constructor(private readonly shell: Shell) {
    this.link.addEventListener("click", () => {
      this.launch();
    });
    // The keys act as on a real button, and by hand, so that neither goes on to the page:
    // Enter on key down without auto-repeat, Space on key up. Space would scroll the page,
    // and Enter would press the button the offer moves the keyboard to (05 §6).
    this.link.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      if (event.key === "Enter" && !event.repeat) this.launch();
    });
    this.link.addEventListener("keyup", (event) => {
      if (event.key !== " ") return;
      event.preventDefault();
      this.launch();
    });
  }

  update(state: GsiIndicator, busy = false): void {
    this.state = state;
    this.busy = busy;
    this.draw();
  }

  /** Launches CS2 through the core, which first asks whether it runs (05 §10.5). */
  private launch(): void {
    if (this.state === "waiting" && !this.busy) {
      this.shell.send({ type: "offerLaunch" });
    }
  }

  draw(): void {
    const launchable = this.state === "waiting";
    this.element.dataset.state =
      this.state === "otherAccount" ? "other-account" : this.state;
    setText(byId("gsi-status-label"), t(GSI_LABELS[this.state]));
    this.element.title = t(GSI_TITLES[this.state]);
    // The link follows the label while it offers the launch; in the other states it goes,
    // and the label stays plain text (05 §6).
    setText(this.link, t("gsi.launchLink"));
    show(this.link, launchable);
    this.link.disabled = !launchable;
    this.link.classList.toggle("busy", this.busy);
    this.link.setAttribute("aria-busy", String(this.busy));
  }
}
