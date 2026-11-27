import { describe, expect, it } from "vitest";

import { savedPlaceholder, statusLine } from "../views/account";
import { filterRows, tabCount } from "../views/lists";
import { emptyText, serverTitle, statusText } from "../views/maps";
import { notificationText, privacyWarning } from "../views/notifications";
import { buttonLook, matchOver, rowLook, sameServer } from "../views/rows";
import { joinName } from "../views/state";
import { friend, snapshot } from "./fixtures";

const HOUR = 60 * 60 * 1000;

describe("a row's one button", () => {
  // spec: 03 §11, 04 §10.6, 02 §14
  it("cancels while its join runs, with no word, whatever the row says", () => {
    for (const status of ["waiting", "connecting", "missing"] as const) {
      const look = rowLook(status, sameServer(), sameServer());
      expect(look, status).toEqual({ button: "cancel", reason: null });
      expect(buttonLook(look)).toEqual({
        text: "Cancel",
        className: "action-btn cancel-btn",
        disabled: false,
      });
    }
  });

  // spec: 03 §11, 02 RW-7, 04 §10.5, 04 §10.6
  it("is Join off with its reason once joined or where it cannot be joined, else Join", () => {
    expect(rowLook("joined", null, sameServer())).toEqual({
      button: "off",
      reason: { text: "same server", here: true },
    });
    expect(rowLook(null, matchOver(), sameServer())).toEqual({
      button: "off",
      reason: { text: "match over", here: false },
    });
    expect(buttonLook(rowLook(null, matchOver(), sameServer()))).toEqual({
      text: "Join",
      className: "action-btn",
      disabled: true,
    });
    expect(rowLook(null, null, sameServer())).toEqual({
      button: "join",
      reason: null,
    });
    expect(buttonLook(rowLook(null, null, sameServer())).disabled).toBe(false);
  });
});
describe("the account bar", () => {
  const account = snapshot().account;
  const now = 1_762_500_000_000;

  // spec: 02 EX-2, 02 RJ-3
  it("calls the token valid, expiring in its last hour, expired, or turned down", () => {
    expect(
      statusLine({ ...account, expiresAt: now + 2 * HOUR }, now).state
    ).toBe("ok");
    expect(
      statusLine({ ...account, expiresAt: now + 10 * 60_000 }, now)
    ).toEqual({
      state: "warn",
      text: "Token expires in 10 min",
    });
    expect(statusLine({ ...account, expiresAt: now + 10_000 }, now).text).toBe(
      "Token expires in 1 min"
    );
    expect(statusLine({ ...account, expiresAt: now }, now).state).toBe(
      "expired"
    );
    expect(statusLine({ ...account, state: "turnedDown" }, now)).toEqual({
      state: "expired",
      text: "Steam turned the token down, get a new one",
    });
    expect(
      statusLine({ ...account, kind: "key", expiresAt: null }, now).text
    ).toBe("Steam Web API key");
  });

  // spec: 02 §2
  it("names the saved credential in the field, never its value", () => {
    expect(savedPlaceholder({ ...account, savedKind: "key" }, now)).toBe(
      "API key saved. Paste another one to replace it."
    );
    expect(savedPlaceholder({ ...account, savedExpiresAt: now - 1 }, now)).toBe(
      "The saved token has expired. Paste a new one."
    );
    expect(savedPlaceholder({ ...account, savedKind: null }, now)).toBe("");
  });
});

describe("the lists", () => {
  // spec: 02 FL-4, 02 FL-5, 07 L5
  it("filter by a part of the name, and count nothing as blank", () => {
    const rows = [
      friend({ name: "Gabe" }),
      friend({ steamId: "2", name: "Robin" }),
    ];
    expect(filterRows(rows, " gab ").map((row) => row.name)).toEqual(["Gabe"]);
    expect(filterRows(rows, "")).toHaveLength(2);
    expect(tabCount(0)).toBe("");
    expect(tabCount(3)).toBe("3");
  });

  // spec: 03 §11
  it("name a join after itself, its row, or its id", () => {
    const base = snapshot({ friends: [friend({ name: "Gabe" })] });
    expect(
      joinName(
        {
          id: "x",
          kind: "friend",
          target: friend().steamId,
          name: null,
          status: "waiting",
        },
        base
      )
    ).toBe("Gabe");
    expect(
      joinName(
        {
          id: "map-de_dust2",
          kind: "map",
          target: "de_dust2",
          name: "Dust II",
          status: "waiting",
        },
        base
      )
    ).toBe("Dust II");
  });
});

describe("the Maps tab", () => {
  const maps = snapshot().maps;

  // spec: 04 §10.2
  it("says when it last looked and how many it asked about", () => {
    expect(statusText(maps)).toBe("");
    expect(statusText({ ...maps, refreshing: true })).toBe("searching…");
    const at = new Date(2026, 10, 7, 21, 5, 3).getTime();
    expect(statusText({ ...maps, lastRoundAt: at, polled: 1234 })).toBe(
      "updated 21:05:03 · searching 1,234 players"
    );
  });

  // spec: 04 §10.2
  it("explains an empty list by the first reason that applies", () => {
    expect(emptyText({ ...maps, hasCredential: false })).toMatch(
      /^Enter your Steam/
    );
    expect(emptyText({ ...maps, hiddenByPrimeOnly: true })).toMatch(
      /Prime only/
    );
    expect(emptyText(maps)).toMatch(/^Looking for players/);
    expect(emptyText({ ...maps, lastRoundAt: 1 })).toMatch(/^Nobody found/);
  });

  // spec: 04 §10.5
  it("titles a server by its round, its final score, or none", () => {
    const server = {
      server: "1",
      score: [3, 1] as [number, number],
      rounds: 4,
      over: false,
      here: false,
      primePlayers: 0,
      check: null,
      join: null,
    };
    expect(serverTitle(server)).toBe("Round 5 · 3 : 1");
    expect(serverTitle({ ...server, over: true, score: [8, 4] })).toBe(
      "Final score 8 : 4"
    );
    expect(serverTitle({ ...server, score: null })).toBe("No score yet");
  });
});

describe("notifications", () => {
  // spec: 02 LD-3, 02 NT-2
  it("tell an error by its keys in the current language", () => {
    expect(
      notificationText({
        serial: 1,
        kind: "error",
        keys: [
          "validation.validSteamIdRequired",
          "validation.validAuthRequired",
        ],
        params: {},
      })
    ).toBe("Valid SteamID64 is required. Valid API Key or Token is required");
    expect(
      notificationText({
        serial: 2,
        kind: "error",
        keys: ["errors.steamError"],
        params: { status: "418" },
      })
    ).toBe("Steam answered with error 418, try again later.");
  });

  // spec: 02 NT-6
  it("link the privacy settings only for a SteamID64", () => {
    const linked = (id: string | undefined) =>
      privacyWarning(id).some(
        (node) => (node as HTMLElement).querySelector("a") !== null
      );
    expect(linked("76561198000000001")).toBe(true);
    expect(linked("123")).toBe(false);
    expect(linked(undefined)).toBe(false);
  });
});
