/* global KeyboardEvent */
// The scenes the stand renders of the app's page, each named after the design's screen it
// is compared with (design/screens). A scene is the core's snapshot, the tab to show, and
// an optional step on the drawn page. People, avatars and scores are invented, as in the
// design's renders.
import { friend, snapshot } from "../../../ui/src/tests/fixtures.ts";

const RU = { language: "ru", gsi: "active" };

/** Casual's 13 maps of CS2 1.42.0.1, in its group order (05 §2.1). */
const CASUAL = [
  ["de_cbble", "Cobblestone"],
  ["de_inferno", "Inferno"],
  ["de_mirage", "Mirage"],
  ["de_dust2", "Dust II"],
  ["de_anubis", "Anubis"],
  ["de_nuke", "Nuke"],
  ["de_cache", "Cache"],
  ["de_vertigo", "Vertigo"],
  ["de_ancient_night", "Ancient"],
  ["de_train", "Train"],
  ["de_overpass", "Overpass"],
  ["cs_office", "Office"],
  ["cs_italy", "Italy"],
];

const MISHA = "76561198000000011";
const KOLYA = "76561198000000012";

const people = [
  [MISHA, "Миша", "Dust II", "3 : 1"],
  [KOLYA, "Коля", "Dust II", "2 : 2"],
  ["76561198000000013", "Дима", "Mirage", "5 : 6"],
  ["76561198000000014", "Лёша", "Inferno", "1 : 0"],
  ["76561198000000015", "Таня", "Nuke", "0 : 0"],
];

function friends(members = [MISHA, KOLYA], over = {}) {
  return [
    ...people.map(([steamId, name, map, score]) =>
      friend({
        steamId,
        name,
        map,
        score,
        inLobby: members.includes(steamId),
        ...(over[steamId] ?? {}),
      })
    ),
    friend({
      steamId: "76561198000000016",
      name: "Саша",
      map: "Anubis",
      score: "4 : 2",
      here: true,
    }),
  ];
}

/** The lobby on Dust II with Миша and Коля, set up or in a state. */
function lobby(over = {}) {
  return {
    chips: CASUAL.map(([map, label]) => ({
      map,
      label,
      on: map === "de_dust2",
      gone: false,
    })),
    maps: ["Dust II"],
    members: ["Миша", "Коля"],
    waitElsewhere: true,
    running: false,
    canStart: true,
    state: { kind: "setUp" },
    stoppedByJoin: false,
    ...over,
  };
}

const DUST = { map: "Dust II", score: "3 : 1" };

/** The lobby set up, with the user's current or last server on Dust II. */
function withPlace(over) {
  const base = snapshot({ ...RU, friends: friends(), lobby: lobby() });
  return {
    ...base,
    maps: {
      ...base.maps,
      place: {
        kind: "current",
        server: "90071992547409921",
        label: "Dust II",
        score: null,
        excluded: false,
        notPrime: false,
        mayLeave: true,
        ...over,
      },
    },
  };
}

export const SCENES = {
  "01-idle": {
    snapshot: () => snapshot({ ...RU, friends: friends(), lobby: lobby() }),
  },
  "02-wait": {
    snapshot: () =>
      snapshot({
        ...RU,
        friends: friends(),
        lobby: lobby({
          running: true,
          waitElsewhere: false,
          state: {
            kind: "waitingFull",
            server: DUST,
            members: ["Миша", "Коля"],
            at: "menu",
            here: null,
          },
        }),
      }),
  },
  "03-any": {
    snapshot: () =>
      snapshot({
        ...RU,
        friends: friends(),
        lobby: lobby({
          running: true,
          state: {
            kind: "waitingFull",
            server: DUST,
            members: ["Миша", "Коля"],
            at: "elsewhere",
            here: { map: "Dust II", score: "1 : 4" },
          },
        }),
      }),
  },
  "04-together": {
    snapshot: () =>
      snapshot({
        ...RU,
        friends: friends(undefined, {
          [MISHA]: { lobbyServer: true, here: true },
          [KOLYA]: { lobbyServer: true, here: true, score: "3 : 1" },
        }),
        lobby: lobby({
          running: true,
          state: {
            kind: "together",
            server: { map: "Dust II", score: "7 : 5" },
          },
        }),
      }),
  },
  "06-join": {
    snapshot: () =>
      snapshot({
        ...RU,
        friends: friends(undefined, { [KOLYA]: { join: "waiting" } }),
        lobby: lobby({ stoppedByJoin: true }),
        joins: [
          {
            id: KOLYA,
            kind: "friend",
            target: KOLYA,
            name: "Коля",
            status: "waiting",
          },
        ],
      }),
  },
  "09-settings": {
    snapshot: () => snapshot({ ...RU, friends: friends(), lobby: lobby() }),
    view: "account",
  },
  // The lobby maps window over the dimmed window (09 LB-16), Dust II and Mirage checked,
  // and Agency, which left the rotation (LB-14).
  "10-maps-window": {
    snapshot: () =>
      snapshot({
        ...RU,
        friends: friends(),
        lobby: lobby({
          chips: [
            ...CASUAL.map(([map, label]) => ({
              map,
              label,
              on: map === "de_dust2" || map === "de_mirage",
              gone: false,
            })),
            { map: "de_agency", label: "Agency", on: false, gone: true },
          ],
        }),
      }),
    after: (document) => {
      document.querySelector("#state-block [data-action=editMaps]")?.click();
    },
  },
  "11-first-start": {
    snapshot: () =>
      snapshot({
        ...RU,
        gsi: "waiting",
        friendsLoaded: false,
        lobby: lobby({ members: [] }),
        account: {
          ...snapshot().account,
          panel: "setup",
          steamId: null,
          savedSteamId: null,
          name: null,
          kind: null,
          expiresAt: null,
          savedKind: null,
          savedExpiresAt: null,
          steamIdLook: "empty",
          loadEnabled: false,
        },
      }),
  },
  "12-empty": {
    snapshot: () => snapshot({ ...RU, lobby: lobby({ members: [] }) }),
  },
  // The current or last server in the footer (04 §7.7, §8.6). The design draws it in many
  // screens' footers; these scenes have no screen of their own.
  "place-current": {
    snapshot: () => withPlace({ kind: "current", score: [7, 5] }),
  },
  "place-last": {
    snapshot: () =>
      withPlace({
        kind: "last",
        score: null,
        excluded: true,
        notPrime: true,
        mayLeave: false,
      }),
  },
  "16-tutorial": {
    snapshot: () => snapshot({ ...RU, friends: friends(), lobby: lobby() }),
    // The tutorial from its button, on to step 6, the lobby's maps.
    after: (document) => {
      document.getElementById("tutorial-btn")?.click();
      for (let step = 1; step < 6; step += 1)
        document.dispatchEvent(
          new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true })
        );
    },
  },
};
