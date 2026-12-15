import { describe, expect, it } from "vitest";

import {
  fieldPlaceholder,
  minutesLeft,
  setupSteps,
  statusLine,
} from "../views/account";
import { filterRows, tabCount } from "../views/lists";
import { emptyText, serverTitle, statusText } from "../views/maps";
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
        title: "",
      });
      // 09 LB-9: a row's own join keeps its Cancel while the search runs.
      expect(rowLook(status, null, sameServer(), true).button).toBe("cancel");
    }
  });

  // spec: 09 LB-9
  it("is Join off on every row while the lobby searches, saying why in its tooltip", () => {
    const look = rowLook(null, null, sameServer(), true);
    expect(look).toEqual({ button: "blocked", reason: null });
    expect(buttonLook(look)).toEqual({
      text: "Join",
      className: "action-btn",
      disabled: true,
      title: "Joins from the lists are off while the lobby searches",
    });
    // A row's own reason still says why first.
    expect(rowLook(null, matchOver(), sameServer(), true).button).toBe("off");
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
      title: "",
    });
    expect(rowLook(null, null, sameServer())).toEqual({
      button: "join",
      reason: null,
    });
    expect(buttonLook(rowLook(null, null, sameServer())).disabled).toBe(false);
  });
});
describe("the Account tab's words", () => {
  const account = snapshot().account;
  const now = 1_762_500_000_000;

  // spec: 02 EX-2, 02 RJ-3, 02 AP-7
  it("words the core's state of the token, and colours its dot green, yellow or red", () => {
    expect(
      statusLine({ ...account, state: "ok", expiresAt: now + 2 * HOUR }, now)
        .tone
    ).toBe("green");
    expect(
      statusLine(
        { ...account, state: "warn", expiresAt: now + 10 * 60_000 },
        now
      )
    ).toEqual({ tone: "yellow", text: "Token expires in 10 min" });
    expect(
      statusLine({ ...account, state: "warn", expiresAt: now + 10_000 }, now)
        .text
    ).toBe("Token expires in 1 min");
    expect(
      statusLine({ ...account, state: "expired", expiresAt: now }, now)
    ).toEqual({ tone: "red", text: "Token expired, get a new one" });
    expect(statusLine({ ...account, state: "turnedDown" }, now)).toEqual({
      tone: "red",
      text: "Steam turned the token down, get a new one",
    });
    expect(
      statusLine({ ...account, kind: "key", expiresAt: null }, now)
    ).toEqual({ tone: "green", text: "Steam Web API key" });
    // The page never decides the state: an hour's expiry the core calls ok stays ok.
    expect(
      statusLine({ ...account, state: "ok", expiresAt: now + 60_000 }, now).tone
    ).toBe("green");
  });

  // spec: 02 EX-2, 02 EX-3
  it("counts whole minutes, at least one", () => {
    expect(minutesLeft(now + 59 * 60_000 + 40_000, now)).toBe(60);
    expect(minutesLeft(now + 90_000, now)).toBe(2);
    expect(minutesLeft(now + 1, now)).toBe(1);
    expect(minutesLeft(now - 1, now)).toBe(1);
    expect(minutesLeft(null, now)).toBe(1);
  });

  // spec: 02 §2
  it("names the saved credential in the field, never its value, and with none what the field takes", () => {
    expect(fieldPlaceholder({ ...account, savedKind: "key" })).toBe(
      "API key saved. Paste another one to replace it."
    );
    expect(fieldPlaceholder({ ...account, state: "expired" })).toBe(
      "The saved token has expired. Paste a new one."
    );
    expect(fieldPlaceholder({ ...account, savedKind: null })).toBe(
      "The token page's contents"
    );
  });

  // spec: 02 SI-3, 02 VA-3
  it("marks the setup's steps done, current or ahead", () => {
    const none = {
      ...account,
      kind: null,
      steamId: null,
      savedKind: null,
      expiresAt: null,
    };
    expect(setupSteps(none, false)).toEqual(["current", "ahead", "ahead"]);
    expect(setupSteps(none, true)).toEqual(["done", "current", "ahead"]);
    expect(setupSteps({ ...account, tokenLook: "valid" }, false)).toEqual([
      "done",
      "done",
      "done",
    ]);
    expect(
      setupSteps({ ...account, kind: "key", steamId: null }, false)
    ).toEqual(["done", "done", "current"]);
    expect(
      setupSteps({ ...account, state: "expired" }, false),
      "yesterday's token: its account is known"
    ).toEqual(["current", "ahead", "done"]);
    expect(
      setupSteps({ ...account, tokenLook: "invalid", steamId: null }, false)
    ).toEqual(["current", "ahead", "ahead"]);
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

describe("the Servers tab", () => {
  const maps = snapshot().maps;

  // spec: 04 §10.2
  it("says when it last looked and how many it asked about", () => {
    expect(statusText(maps)).toBe("");
    expect(statusText({ ...maps, refreshing: true })).toBe("searching…");
    const at = new Date(2026, 10, 7, 21, 5, 3).getTime();
    expect(statusText({ ...maps, lastRoundAt: at, polled: 1234 })).toBe(
      "updated 21:05:03 · players searched: 1,234"
    );
  });

  // spec: 04 §10.2
  it("explains an empty list by the first reason that applies", () => {
    expect(emptyText({ ...maps, hasCredential: false })).toMatch(
      /^A Steam Web API token or key and SteamID64 are needed first/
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
      friends: [],
      lobbyServer: false,
      excluded: false,
      notPrime: false,
      join: null,
    };
    expect(serverTitle(server)).toBe("Round 5 · 3 : 1");
    expect(serverTitle({ ...server, over: true, score: [8, 4] })).toBe(
      "Final score 8 : 4"
    );
    expect(serverTitle({ ...server, score: null })).toBe("No score yet");
  });
});
