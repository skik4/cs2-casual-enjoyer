// Renders the app's page, scene by scene (scenes.mjs), as the design's renders are drawn:
// 850 wide at scale 2, with headless Edge on a temporary profile, every host name
// unresolvable, no window. The page comes from Vite on 127.0.0.1, with the shell faked: no
// core, no Tauri, nothing sent. The real app window is never opened.
//
// Usage: node design/stand/app/render.mjs [id prefix] [--out <folder>]
// Writes <out>/<scene>.png, by default into casual-enjoyer-stand under the temp folder,
// never into the repository, and prints each file with its size.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const run = promisify(execFile);
const here = path.dirname(fileURLToPath(import.meta.url));
const EDGE = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
const WIDTH = 850;
// The app's window, app/tauri.conf.json: a scene shorter than this is drawn this tall.
const WINDOW_HEIGHT = 900;

const args = process.argv.slice(2);
const outAt = args.indexOf("--out");
const out =
  outAt >= 0
    ? path.resolve(args[outAt + 1])
    : path.join(os.tmpdir(), "casual-enjoyer-stand");
const only = args.find((arg, i) => !arg.startsWith("--") && i !== outAt + 1);
fs.mkdirSync(out, { recursive: true });
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "casual-enjoyer-edge-"));

const { default: config } = await import("./vite.config.mjs");
const server = await createServer(config);
await server.listen();
const address = server.httpServer?.address();
if (!address || typeof address === "string") throw new Error("no port");
const origin = `http://127.0.0.1:${String(address.port)}`;

const { SCENES } = await server.ssrLoadModule(path.join(here, "scenes.mjs"));
const base = [
  "--headless=new",
  "--disable-gpu",
  "--no-first-run",
  "--no-default-browser-check",
  "--disable-extensions",
  "--disable-sync",
  "--disable-background-networking",
  "--disable-component-update",
  "--no-pings",
  // Every host name goes nowhere; only the page's own 127.0.0.1 is let through.
  "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
  "--deny-permission-prompts",
  "--hide-scrollbars",
  "--run-all-compositor-stages-before-draw",
  "--disable-gpu-compositing",
  `--user-data-dir=${profile}`,
  "--virtual-time-budget=4000",
];

try {
  for (const id of Object.keys(SCENES).filter(
    (id) => !only || id.startsWith(only)
  )) {
    const url = `${origin}/?scene=${encodeURIComponent(id)}`;
    const { stdout } = await run(
      EDGE,
      [
        ...base,
        `--window-size=${String(WIDTH)},${String(WINDOW_HEIGHT)}`,
        "--dump-dom",
        url,
      ],
      { maxBuffer: 64 << 20 }
    );
    const height = Number(/<title>(\d+)<\/title>/.exec(stdout)?.[1]);
    if (!height) {
      throw new Error(
        `${id}: the page did not draw: ${/<title>([^<]*)<\/title>/.exec(stdout)?.[1] ?? "no title"}`
      );
    }
    const file = path.join(out, `${id}.png`);
    await run(EDGE, [
      ...base,
      "--force-device-scale-factor=2",
      `--window-size=${String(WIDTH)},${String(Math.max(height, WINDOW_HEIGHT))}`,
      `--screenshot=${file}`,
      url,
    ]);
    console.log(
      file,
      `${String(WIDTH)}x${String(Math.max(height, WINDOW_HEIGHT))}`
    );
  }
} finally {
  await server.close();
  fs.rmSync(profile, { recursive: true, force: true });
}
