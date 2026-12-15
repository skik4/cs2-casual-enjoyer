// The lobby on the page (09 LB-16; design/components.md, "State block", "Lobby maps"): what
// the state block says of it in each state (09 LB-3), with its steps and its button, and
// the row of chips, one per casual map. Its check boxes are in the Account tab's settings
// (02 AP-8).

import type { LobbyView, Place, Shell, Snapshot, ViewName } from "../contract";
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
          : state.at === "elsewhere" && state.here
            ? t("lobby.waitingElsewhere", {
                place,
                here: placeText(state.here),
              })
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
 * The row of chips (09 LB-1, LB-14): one per casual map in casual's order, on or off, then
 * the lobby's maps that left casual, off, with "not in casual". A click sends the map.
 */
export class LobbyMaps {
  private readonly row = byId("lobby-maps");
  private drawn = "";
  private snapshot: Snapshot | null = null;
  /** Settings shows no chips, as it shows no state block (02 §16). */
  private onSettings = false;

  constructor(private readonly shell: Shell) {
    this.row.addEventListener("click", (event) => {
      const chip = (event.target as HTMLElement).closest<HTMLButtonElement>(
        "button[data-lobby-map]"
      );
      const map = chip?.dataset.lobbyMap;
      if (map) this.shell.send({ type: "lobbyMap", map });
    });
  }

  /**
   * Draws the chips, in the setup too (design/screens/11-first-start.png); hidden with no
   * chip, before CS2's maps or any server is known.
   */
  draw(snapshot: Snapshot | null, force = false): void {
    this.snapshot = snapshot;
    const lobby = snapshot?.lobby ?? null;
    const shown = lobby !== null && lobby.chips.length > 0 && !this.onSettings;
    show(this.row, shown);
    if (!lobby || !shown) return;
    const model = JSON.stringify(lobby.chips);
    if (!force && model === this.drawn) return;
    this.drawn = model;
    const chips = this.row.querySelector(".lobby-chips");
    chips?.replaceChildren(
      ...lobby.chips.map((chip) =>
        h(
          "button",
          {
            type: "button",
            class: `chip${chip.on ? " on" : ""}${chip.gone ? " gone" : ""}`,
            "data-lobby-map": chip.map,
            "aria-pressed": String(chip.on),
          },
          chip.on
            ? h("span", { class: "chip-check", "aria-hidden": "true" })
            : null,
          chip.label,
          chip.gone
            ? h("span", { class: "chip-gone" }, t("lobby.mapGone"))
            : null
        )
      )
    );
  }

  /** The page changed: no chips on Settings. */
  setPage(page: ViewName): void {
    this.onSettings = page === "account";
    this.draw(this.snapshot);
  }
}
