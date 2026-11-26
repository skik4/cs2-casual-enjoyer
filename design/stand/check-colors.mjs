// Every hex and rgba value in ../style.css and the pages screens.mjs wrote must occur in Steam's sp.css.
// Invented avatar gradients (stand-ins for Steam pictures) are left out. Usage: node screens.mjs && node check-colors.mjs
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { OUT } from "./screens.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const sp = fs
  .readFileSync("C:/Program Files (x86)/Steam/steamui/css/sp.css", "utf8")
  .toLowerCase();
const hex = (s) => {
  s = s.toLowerCase();
  return s.length === 4 ? "#" + [...s.slice(1)].map((c) => c + c).join("") : s;
};
const key = (r, g, b, a) =>
  [r, g, b].map(Number).join(",") + "," + Math.round(Number(a) * 1000);
const have = new Set();
for (const m of sp.matchAll(/#[0-9a-f]{6}\b|#[0-9a-f]{3}\b/g))
  have.add(hex(m[0]));
for (const m of sp.matchAll(
  /rgba\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*\)/g
))
  have.add(key(m[1], m[2], m[3], m[4]));
const texts = [
  fs.readFileSync(path.join(here, "..", "style.css"), "utf8"),
  ...fs
    .readdirSync(path.join(OUT, "screens"))
    .filter((f) => f.endsWith(".html"))
    .map((f) => fs.readFileSync(path.join(OUT, "screens", f), "utf8")),
].map((t) =>
  t
    .replace(
      /class="av"[^>]*style="background:linear-gradient\(135deg[^"]*"/g,
      ""
    )
    .replace(/style="background:linear-gradient\(135deg[^"]*"/g, "")
);
const miss = new Set();
for (const t of texts) {
  for (const m of t.matchAll(/#[0-9a-fA-F]{6}\b|#[0-9a-fA-F]{3}\b/g))
    if (!have.has(hex(m[0]))) miss.add(m[0]);
  for (const m of t.matchAll(
    /rgba\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*\)/g
  ))
    if (!have.has(key(m[1], m[2], m[3], m[4]))) miss.add(m[0]);
}
console.log(
  miss.size
    ? "NOT in sp.css: " + [...miss].join(" ")
    : "all colours occur in sp.css"
);
process.exitCode = miss.size ? 1 : 0;
