// The UI checklist of PR #16 as end-to-end tests (docs/test-plan.md, 5): the built app,
// driven through tauri-driver and msedgedriver, with Steam played from a file and no network.
//
// Every run is a check run (CLAUDE.md, "Safety"): the window stays hidden, the data folder
// is the test's own, nothing is written outside it, no link opens, and CS2 must be closed.
//
// Build first: npm run build:ui, then
// cargo build -p casual-enjoyer --features custom-protocol,e2e
// Run: npm run e2e

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, before, describe, it } from "node:test";

import { Session, waitFor } from "./webdriver.mjs";

const ROOT = join(import.meta.dirname, "..");
const APP = join(ROOT, "target", "debug", "casual-enjoyer.exe");
const DRIVER = join(homedir(), ".cargo", "bin", "tauri-driver.exe");
const PORT = 4444;
const BASE = `http://127.0.0.1:${String(PORT)}`;

const USER = "76561198000000001";
const FRIEND = "76561198000000002";
const MOCK_FRIEND = "76561197960287930";

/** Friends rounds come every 3 s (02 AR-3); two missed beats and a margin show a pause. */
const QUIET_MS = 2 * 3000 + 1000;

/** The WebView2 runtime's version: msedgedriver must be the same one. */
function webView2Version() {
  const out = execFileSync("reg", [
    "query",
    "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    "/v",
    "pv",
  ]).toString();
  const version = /pv\s+REG_SZ\s+(\S+)/.exec(out)?.[1];
  assert.ok(version, "WebView2's version");
  return version;
}

function nativeDriver() {
  const version = webView2Version();
  const path = join(
    process.env.LOCALAPPDATA ?? "",
    "cs2-casual-enjoyer-dev",
    "msedgedriver",
    version,
    "msedgedriver.exe"
  );
  assert.ok(
    existsSync(path),
    `msedgedriver ${version} is missing: fetch it for WebView2 ${version}`
  );
  return path;
}

function cs2Running() {
  return execFileSync("tasklist", ["/FI", "IMAGENAME eq cs2.exe", "/NH"])
    .toString()
    .toLowerCase()
    .includes("cs2.exe");
}

/** A web API token of the test user, valid for ten hours; Steam never sees it. */
function token() {
  const payload = Buffer.from(
    JSON.stringify({ sub: USER, exp: Math.floor(Date.now() / 1000) + 36000 })
  ).toString("base64url");
  return `eyJhbGciOiJub25lIn0.${payload}.c2lnbmF0dXJl`;
}

/** Rich presence in the shape Steam sends it: one `"rp"` block of KeyValues text (06 §10.2). */
const kv = (pairs) =>
  `"rp"\n{\n${Object.entries(pairs)
    .map(([key, value]) => `\t"${key}"\t\t"${value}"\n`)
    .join("")}}\n`;

const user = (inCs2) =>
  inCs2
    ? {
        persona_name: "Owner",
        game_id: "730",
        rich_presence_kv: kv({ "game:state": "lobby" }),
      }
    : { persona_name: "Owner" };

const friendInCasual = {
  persona_name: "Gabe",
  game_id: "730",
  rich_presence_kv: kv({
    status: "Casual Dust II [ 3 : 1 ]",
    "game:state": "game",
    "game:map": "de_dust2",
    "game:score": "[ 3 : 1 ]",
    connect: "+gcconnect0A1B2C3D4E5F60718293A4B5",
    "game:mode": "casual",
  }),
  game_server_steam_id: "90071992547409921",
};

/** Starts the app on its own data folder, with Steam as `scenario` says. */
async function launch(scenario) {
  const dir = mkdtempSync(join(tmpdir(), "casual-enjoyer-e2e-"));
  const data = join(dir, "data");
  mkdirSync(data);
  const steam = join(dir, "steam.json");
  writeFileSync(steam, JSON.stringify(scenario));
  const driver = spawn(
    DRIVER,
    ["--port", String(PORT), "--native-driver", nativeDriver()],
    {
      env: {
        ...process.env,
        CASUAL_ENJOYER_DATA_DIR: data,
        CASUAL_ENJOYER_HIDDEN: "1",
        CASUAL_ENJOYER_E2E_STEAM: steam,
      },
      stdio: "ignore",
    }
  );
  await waitFor(
    () => fetch(`${BASE}/status`).then((response) => response.ok),
    "tauri-driver"
  );
  const session = await Session.start(BASE, APP);
  await waitFor(
    () =>
      session.run(
        "return document.readyState === 'complete' && !!document.querySelector('#account-view');"
      ),
    "the page"
  );
  return {
    session,
    data,
    /** The friends rounds Steam has heard: presence asked for the user and one friend. */
    rounds: () => {
      const log = join(data, "steam-requests.log");
      return existsSync(log)
        ? readFileSync(log, "utf8")
            .split("\n")
            .filter((line) => line === "GetPlayerLinkDetails 2").length
        : 0;
    },
    async close() {
      await session.end();
      // Only what this run started, by its id: the app and msedgedriver are its children.
      // Never by name: the owner's 0.9 is Casual-Enjoyer.exe too.
      try {
        execFileSync("taskkill", ["/PID", String(driver.pid), "/T", "/F"], {
          stdio: "ignore",
        });
      } catch {
        // Already gone.
      }
      try {
        rmSync(dir, { recursive: true, force: true });
      } catch {
        // WebView2 may hold its folder a moment longer; the temp folder is the OS's to clear.
      }
    },
  };
}

/** Skips the first start's tutorial, pastes a token and loads the friends (02 ST-3). */
async function signIn(app) {
  await waitFor(
    () => app.session.count(".tutorial-modal"),
    "the first start's tutorial"
  );
  await app.session.click(".tutorial-controls > .tutorial-btn-secondary");
  await waitFor(
    async () => (await app.session.count(".tutorial-modal")) === 0,
    "the tutorial gone"
  );
  await app.session.paste("#auth", token());
  await app.session.click("#update-friends-btn");
  await waitFor(
    async () => (await app.session.count("#friends .friend")) === 1,
    "the friend's row"
  );
}

/** A post from CS2 in its menu, to the app's GSI endpoint, with the token of `gsi.json`. */
async function postMenu(data) {
  const gsi = JSON.parse(readFileSync(join(data, "gsi.json"), "utf8"));
  const response = await fetch(`http://127.0.0.1:${String(gsi.port)}/`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      auth: { token: gsi.token },
      provider: { steamid: USER },
      player: { steamid: USER, activity: "menu" },
    }),
  });
  assert.equal(response.status, 200);
}

describe("the PR #16 checklist", () => {
  before(() => {
    assert.ok(!cs2Running(), "CS2 must be closed for a check run");
    assert.ok(
      existsSync(APP),
      "build the app with --features custom-protocol,e2e first"
    );
    assert.ok(existsSync(DRIVER), "install tauri-driver first");
  });

  let app;
  afterEach(async () => {
    await app?.close();
    app = undefined;
  });

  // spec: 03 §11, 03 §8, 09 LB-3
  it("1. Cancel from the state block ends the attempt and repaints its row", async () => {
    app = await launch({
      accounts: { [USER]: user(true), [FRIEND]: friendInCasual },
      friends: [FRIEND],
    });
    await signIn(app);
    await app.session.click("#friends .friend [data-action=join]");
    await waitFor(
      () => app.session.shown("#state-block"),
      "the join in the state block"
    );
    assert.equal(
      await app.session.text("#friends .friend [data-action=join]"),
      "Cancel"
    );
    await app.session.click("#state-block button[data-action=cancel]");
    // The block shows the lobby again once the join is gone (09 LB-3).
    await waitFor(
      async () =>
        (await app.session.text("#state-block .state-cap")) === "Lobby",
      "the lobby back in the block"
    );
    assert.equal(
      await app.session.text("#friends .friend [data-action=join]"),
      "Join"
    );
  });

  // spec: 03 §3, 05 §10.2, 05 §10.4, 07 I2
  it("2 and 4. The launch in the state block: Close starts nothing; Launch waits for the menu; a language switch redraws it", async () => {
    app = await launch({
      accounts: { [USER]: user(false), [FRIEND]: friendInCasual },
      friends: [FRIEND],
    });
    await signIn(app);
    const title = () => app.session.text("#state-block .state-title");
    const cap = () => app.session.text("#state-block .state-cap");
    await app.session.click("#friends .friend [data-action=join]");
    await waitFor(
      async () => (await title()) === "CS2 is not running",
      "the launch offer"
    );
    assert.equal(await cap(), "CS2");
    await app.session.click("#state-block [data-action=close]");
    await waitFor(
      async () => (await cap()) === "Lobby",
      "the offer gone, with no join: the lobby back"
    );

    await app.session.click("#friends .friend [data-action=join]");
    await waitFor(
      async () => (await title()) === "CS2 is not running",
      "the launch offer again"
    );
    await app.session.click("#language-btn");
    await waitFor(
      async () => (await title()) === "CS2 не запущен",
      "the offer in Russian"
    );
    await app.session.click("#language-btn");
    await waitFor(
      async () => (await title()) === "CS2 is not running",
      "the offer in English"
    );
    await app.session.click("#state-block [data-action=launch]");
    await waitFor(
      async () => (await title()) === "Launching CS2",
      "the launch under way"
    );
    await postMenu(app.data);
    await waitFor(
      async () => (await cap()) === "Joining",
      "the join started at the menu"
    );
    assert.equal(await app.session.shown("#state-block"), true);
  });

  // spec: 07 T7, 07 T8, 07 T5
  it("3. The tutorial runs on mock data, pauses the friends refresh, and restores it", async () => {
    app = await launch({
      accounts: { [USER]: user(true), [FRIEND]: friendInCasual },
      friends: [FRIEND],
    });
    await signIn(app);
    await waitFor(() => app.rounds() >= 1, "the friends refresh");
    await app.session.click("#tutorial-btn");
    await waitFor(
      async () =>
        (await app.session.text(".tutorial-step-counter")) === "1 of 11",
      "step 1"
    );
    for (let step = 2; step <= 11; step += 1) {
      await app.session.click(".tutorial-btn-primary");
      await waitFor(
        async () =>
          (await app.session.text(".tutorial-step-counter")) ===
          `${String(step)} of 11`,
        `step ${String(step)}`
      );
      if (step === 4) {
        assert.equal(
          await app.session.count(`#friends .friend[data-id='${MOCK_FRIEND}']`),
          1,
          "the made-up friend"
        );
      }
    }
    const before = app.rounds();
    await new Promise((resolve) => setTimeout(resolve, QUIET_MS));
    assert.equal(app.rounds(), before, "no round while the tutorial runs");
    await app.session.click(".tutorial-btn-primary");
    await waitFor(
      async () => (await app.session.count(".tutorial-modal")) === 0,
      "the tutorial finished"
    );
    assert.equal(
      await app.session.count(`#friends .friend[data-id='${MOCK_FRIEND}']`),
      0,
      "the made-up friend gone"
    );
    await waitFor(() => app.rounds() > before, "the refresh back");
  });
});
