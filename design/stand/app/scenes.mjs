// The scenes the stand renders of the app's page, each named after the design's screen it
// is compared with (design/screens). A scene is the core's snapshot, the tab to show, and
// an optional step on the drawn page. People, avatars and scores are invented, as in the
// design's renders.
import { friend, snapshot } from "../../../ui/src/tests/fixtures.ts";

const RU = { language: "ru", gsi: "active" };

const people = [
  ["76561198000000011", "Миша", "Dust II", "3 : 1"],
  ["76561198000000012", "Коля", "Dust II", "2 : 2"],
  ["76561198000000013", "Дима", "Mirage", "5 : 6"],
  ["76561198000000014", "Лёша", "Inferno", "1 : 0"],
  ["76561198000000015", "Таня", "Nuke", "0 : 0"],
];

function friends() {
  return [
    ...people.map(([steamId, name, map, score]) =>
      friend({ steamId, name, map, score })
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

export const SCENES = {
  "friends-list": {
    snapshot: () => snapshot({ ...RU, friends: friends() }),
  },
  "06-join": {
    snapshot: () =>
      snapshot({
        ...RU,
        friends: friends().map((row) =>
          row.name === "Миша" ? { ...row, join: "waiting" } : row
        ),
        joins: [
          {
            id: "friend-76561198000000011",
            kind: "friend",
            target: "76561198000000011",
            name: "Миша",
            status: "waiting",
          },
        ],
      }),
  },
  "10-account": {
    snapshot: () => snapshot({ ...RU, friends: friends() }),
    view: "account",
  },
  "11-first-start": {
    snapshot: () =>
      snapshot({
        ...RU,
        gsi: "waiting",
        friendsLoaded: false,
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
    snapshot: () => snapshot({ ...RU }),
  },
};
