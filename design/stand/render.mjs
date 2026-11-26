// Renders the pages screens.mjs wrote (in OUT) to ../screens/*.png with headless Edge: a temporary
// profile, every host name unresolvable (no request leaves the PC), no extensions, no window.
// Usage: node screens.mjs && node render.mjs [id prefix]
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { OUT } from "./screens.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const EDGE = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
const prof = path.join(OUT, "edge-profile");
const only = process.argv[2] || "";
const outDir = path.join(here, "..", "screens");
fs.mkdirSync(outDir, { recursive: true });
const manifest = JSON.parse(
  fs.readFileSync(path.join(OUT, "screens", "manifest.json"), "utf8")
);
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
  "--host-resolver-rules=MAP * ~NOTFOUND",
  "--allow-file-access-from-files",
  "--hide-scrollbars",
  "--run-all-compositor-stages-before-draw",
  "--disable-gpu-compositing",
  `--user-data-dir=${prof}`,
  "--virtual-time-budget=3000",
];
for (const s of manifest.filter((m) => !only || m.id.startsWith(only))) {
  const file = path.join(OUT, "screens", s.id + ".html");
  const url = "file:///" + file.replace(/\\/g, "/");
  const dom = execFileSync(
    EDGE,
    [...base, `--window-size=${s.w},1000`, "--dump-dom", url],
    { encoding: "utf8", maxBuffer: 64 << 20 }
  );
  const h = Number((dom.match(/<title>(\d+)<\/title>/) || [])[1]);
  if (!h) throw new Error("no height for " + s.id);
  const out = path.join(outDir, s.id + ".png");
  execFileSync(
    EDGE,
    [
      ...base,
      "--force-device-scale-factor=2",
      `--window-size=${s.w},${h}`,
      `--screenshot=${out}`,
      url,
    ],
    { stdio: "ignore" }
  );
  console.log(s.id, s.w + "x" + h);
}
