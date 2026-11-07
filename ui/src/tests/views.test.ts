import { describe, expect, it } from "vitest";

import { savedPlaceholder, statusLine } from "../views/account";
import { joinName } from "../views/bars";
import { filterRows, tabCount } from "../views/lists";
import { emptyText, serverTitle, statusText } from "../views/maps";
import { notificationText, privacyWarning } from "../views/notifications";
import { joinButtonLook, statusLabel } from "../views/rows";
import { friend, snapshot } from "./fixtures";

const HOUR = 60 * 60 * 1000;

describe("a row's label and button", () => {
  // spec: 03 §11, 02 RW-5
  it("show a running join first, with Cancel", () => {
    const facts = { free: true, casual: true };
    expect(statusLabel("connecting", facts)).toEqual({
      kind: "busy",
      text: "connecting…",
    });
    expect(statusLabel("waiting", facts).text).toBe("waiting for a slot");
    expect(statusLabel("missing", facts)).toEqual({
      kind: "missing",
      text: "not in casual",
    });
    expect(statusLabel("joined", facts)).toEqual({
      kind: "done",
      text: "on the server",
    });
    for (const status of ["connecting", "waiting", "missing"] as const) {
      expect(joinButtonLook(status, facts)).toEqual({
        text: "Cancel",
        className: "action-btn cancel-btn",
        disabled: false,
      });
    }
    expect(joinButtonLook("joined", facts).disabled).toBe(true);
  });

  // spec: 02 RW-7, 04 §10.5, 04 §10.6
  it("block a row where the user is or whose match is over, and wait on a full one", () => {
    expect(
      joinButtonLook(null, { free: true, casual: true, here: true }).disabled
    ).toBe(true);
    expect(
      joinButtonLook(null, { free: true, casual: true, over: true }).disabled
    ).toBe(true);
    expect(
      statusLabel(null, { free: true, casual: true, over: true }).text
    ).toBe("match over");
    expect(joinButtonLook(null, { free: false, casual: true }).text).toBe(
      "Wait for a slot"
    );
    expect(joinButtonLook(null, { free: false, casual: false })).toEqual({
      text: "Join",
      className: "action-btn",
      disabled: false,
    });
    expect(
      statusLabel(null, { free: false, casual: false, idleText: "" }).kind
    ).toBe("none");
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
      free: true,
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
