// The lobby on the page (09 LB-16; design/components.md, "State block", "Lobby maps
// window"): what the state block says of it in each state (09 LB-3), with its steps and its
// button, and the window where its maps are checked. Its check boxes are in the settings
// (02 AP-8).

import type { LobbyView, Place, Shell } from "../contract";
import { byId, h, show } from "../dom";
import { t } from "../i18n";
import type { StepTone } from "./state";

/** What the state block draws of the lobby. */
export interface LobbyLook {
  cap: string;
  title: string;
  sentence: string;
  /** The current step and its tone; none before the search, or while it is quiet. */
  step: { current: number; tone: StepTone } | null;
  /** Start search; Stop while the search runs; both while it is quiet (09 LB-8). */
  button: "start" | "stop" | "both";
  /** Start search may be clicked. */
  startEnabled: boolean;
}

/** "Миша, Коля и Дима": names joined, "и" / "and" before the last (design/texts.md). */
export function joinNames(names: string[]): string {
  if (names.length <= 1) return names.join("");
  return `${names.slice(0, -1).join(", ")} ${t("lobby.and")} ${names.at(-1) ?? ""}`;
}

/** "Dust II, 3 : 1", or the map alone while its score is not known. */
export function placeText(place: Place): string {
  return place.score ? `${place.map}, ${place.score}` : place.map;
}

/** The lobby's maps, joined by ", ". */
function mapsText(lobby: LobbyView): string {
  return lobby.maps.join(", ");
}

/** The capital line: "Лобби" before the search, then with its maps (design/texts.md). */
function cap(lobby: LobbyView): string {
  if (!lobby.running) return t("lobby.cap");
  const maps = mapsText(lobby);
  return lobby.members.length === 0
    ? t("lobby.capAlone", { maps })
    : t("lobby.capMaps", { maps });
}

const WAITING = { current: 0, tone: "red" } as const;
const CONNECTING = { current: 1, tone: "yellow" } as const;
const ON_SERVER = { current: 2, tone: "green" } as const;

/** The lobby in the state block, by its state (09 LB-3, LB-8). */
export function lobbyLook(lobby: LobbyView): LobbyLook {
  const maps = mapsText(lobby);
  const names = joinNames(lobby.members);
  const base = {
    cap: cap(lobby),
    button: lobby.running ? ("stop" as const) : ("start" as const),
    startEnabled: lobby.canStart,
  };
  const state = lobby.state;
  switch (state.kind) {
    case "setUp":
      return {
        ...base,
        title: maps,
        sentence:
          lobby.members.length > 0
            ? t("lobby.idle", { names, maps })
            : t("lobby.idleAlone", { maps }),
        step: null,
      };
    case "quiet":
      return {
        ...base,
        button: "both",
        title: t("lobby.quiet"),
        sentence: t("lobby.quietSub"),
        step: null,
      };
    case "waitingNoServer":
      return {
        ...base,
        title: t("lobby.waiting"),
        sentence: t("lobby.waitingNoServer", { maps }),
        step: WAITING,
      };
    case "waitingFull": {
      const place = placeText(state.server);
      const members = joinNames(state.members);
      const sentence =
        state.at === "menu"
          ? t("lobby.waitingMenu", { place, names: members })
          : state.at === "elsewhere"
            ? // The server the user plays on meanwhile is in the footer (04 §7.7).
              t("lobby.waitingElsewhere", { place })
            : t("lobby.waitingHere", { place, names: members });
      return { ...base, title: t("lobby.waiting"), sentence, step: WAITING };
    }
    case "connecting":
      return {
        ...base,
        title: t("lobby.connecting"),
        sentence: state.server
          ? t("lobby.connectingSub", { place: placeText(state.server) })
          : t("lobby.connectingMaps", { maps }),
        step: CONNECTING,
      };
    case "isHere": {
      const place = state.othersPlace ? placeText(state.othersPlace) : maps;
      const others = joinNames(state.others);
      return {
        ...base,
        title: t("lobby.isHere"),
        sentence:
          state.here.length > 0
            ? t("lobby.isHereSub", {
                names: joinNames(state.here),
                others,
                place,
              })
            : t("lobby.isHereSubAlone", { others, place }),
        step: ON_SERVER,
      };
    }
    case "together":
      return {
        ...base,
        title: t("lobby.together"),
        sentence: t("lobby.togetherSub", { place: placeText(state.server) }),
        step: ON_SERVER,
      };
    case "over":
      return {
        ...base,
        title: t("lobby.over"),
        sentence: t("lobby.overSub", { maps }),
        step: WAITING,
      };
    case "alone":
      return {
        ...base,
        title: t("lobby.alone", { map: state.server.map }),
        sentence: t("lobby.aloneSub", {
          place: placeText(state.server),
          maps,
        }),
        step: ON_SERVER,
      };
  }
}

/**
 * The account cannot work yet (02 AP-1): "Steam token needed" under "Lobby", the three
 * steps not reached, and Start search off (design/components.md, "State block").
 */
export function noTokenLook(): LobbyLook {
  return {
    cap: t("lobby.cap"),
    title: t("lobby.noToken"),
    sentence: t("lobby.noTokenSub"),
    step: null,
    button: "start",
    startEnabled: false,
  };
}

/**
 * The lobby maps window (09 LB-16; design/components.md, "Lobby maps window"): opened by
 * "Change maps" in the state block's capital line, over the dimmed window. One check box
 * per casual map in three columns, then the maps that left the rotation (LB-14), the hint,
 * "Check all", "Uncheck all" and "Done". Each tick goes to the core at once and is drawn as the core
 * answers. Done, Escape and a click on the dimmed window close it, and the keyboard goes
 * back to the link.
 */
export class LobbyMaps {
  private readonly shade = byId("lobby-maps-shade");
  private readonly window = byId("lobby-maps");
  private readonly grid = byId("lobby-maps-grid");
  private lobby: LobbyView | null = null;
  private drawn = "";
  /** Where the keyboard goes when the window closes: the link that opened it. */
  private opener: HTMLElement | null = null;

  constructor(private readonly shell: Shell) {
    this.grid.addEventListener("click", (event) => {
      const box = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-lobby-map]"
      );
      const map = box?.dataset.lobbyMap;
      if (map) this.shell.send({ type: "lobbyMap", map });
    });
    byId("lobby-maps-all").addEventListener("click", () => {
      // Every map the window lists as casual's goes in: one input, as Uncheck all.
      this.shell.send({ type: "lobbyCheckAllMaps" });
    });
    byId("lobby-maps-clear").addEventListener("click", () => {
      // Every map of the lobby goes, those that left the rotation too (LB-14): one input,
      // so a second click before the next snapshot checks nothing again.
      this.shell.send({ type: "lobbyClearMaps" });
    });
    byId("lobby-maps-done").addEventListener("click", () => {
      this.close();
    });
    this.shade.addEventListener("click", () => {
      this.close();
    });
    // While open, the window has the keyboard: Escape closes it wherever the focus is, and
    // Tab goes round its own controls, as the page behind is dimmed (aria-modal).
    document.addEventListener(
      "keydown",
      (event) => {
        this.key(event);
      },
      true
    );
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

  open(opener: HTMLElement | null): void {
    this.opener = opener;
    show(this.shade, true);
    show(this.window, true);
    this.draw(this.lobby, true);
    (
      this.grid.querySelector<HTMLElement>("button") ?? byId("lobby-maps-done")
    ).focus();
  }

  /**
   * Closes the window; the keyboard goes back to the link, or, when the link went or turned
   * off with the lobby's state (a join, the CS2 launch, the setup), it leaves the hidden
   * window.
   */
  close(): void {
    if (!this.isOpen()) return;
    const inside = this.window.contains(document.activeElement);
    show(this.shade, false);
    show(this.window, false);
    const back = this.opener;
    this.opener = null;
    const usable =
      back?.isConnected &&
      !back.closest(".hidden") &&
      !(back instanceof HTMLButtonElement && back.disabled);
    if (usable) back.focus();
    else if (inside) (document.activeElement as HTMLElement | null)?.blur();
  }

  /** Draws the maps as the core has them; `force` after a language switch. */
  draw(lobby: LobbyView | null, force = false): void {
    this.lobby = lobby;
    if (!lobby) return;
    const model = JSON.stringify(lobby.chips);
    if (!force && model === this.drawn) return;
    this.drawn = model;
    const focused = (document.activeElement as HTMLElement | null)?.dataset
      .lobbyMap;
    this.grid.replaceChildren(
      ...lobby.chips.map((chip) =>
        h(
          "button",
          {
            type: "button",
            class: `check-box lobby-map${chip.gone ? " gone" : ""}`,
            role: "checkbox",
            // A map that left the rotation is still among the lobby's maps (LB-14).
            "aria-checked": String(chip.on || chip.gone),
            "data-lobby-map": chip.map,
          },
          h("span", { class: "check-box-mark", "aria-hidden": "true" }),
          chip.label,
          chip.gone
            ? h("span", { class: "lobby-map-gone" }, t("lobby.mapGone"))
            : null
        )
      )
    );
    // The box the keyboard was on keeps it across the redraw.
    if (focused)
      [...this.grid.querySelectorAll<HTMLElement>("[data-lobby-map]")]
        .find((box) => box.dataset.lobbyMap === focused)
        ?.focus();
  }
}
