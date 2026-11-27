// Every colour the page's styles write must be one of Steam's own, from the client's
// steamui/css/sp.css (07 V1). A colour mixed in the page is none of Steam's, so
// color-mix() is refused too. The test reads sp.css from Steam's default folder, or from
// STEAM_SP_CSS, and is skipped when neither is there.
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const root = join(import.meta.dirname, "..");
const stylesDir = join(root, "ui", "src", "styles");
const spPath =
  process.env.STEAM_SP_CSS ?? "C:/Program Files (x86)/Steam/steamui/css/sp.css";

const HEX = /#(?:[0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3})\b/gi;
const RGB =
  /rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)/gi;

/** One spelling per colour: #rrggbb, or r,g,b,alpha in thousandths. */
function hexKey(text) {
  const s = text.toLowerCase();
  if (s.length === 4) {
    return `#${[...s.slice(1)].map((c) => c + c).join("")}`;
  }
  return s;
}

function rgbKey(r, g, b, a) {
  const alpha = a === undefined ? 1000 : Math.round(Number(a) * 1000);
  if (alpha === 1000) {
    return `#${[r, g, b].map((v) => Number(v).toString(16).padStart(2, "0")).join("")}`;
  }
  return `${[r, g, b].map(Number).join(",")},${alpha}`;
}

/** Every colour written in a stylesheet, comments left out. */
export function colours(css) {
  const text = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const found = new Set();
  for (const m of text.matchAll(HEX)) found.add(hexKey(m[0]));
  for (const m of text.matchAll(RGB)) found.add(rgbKey(m[1], m[2], m[3], m[4]));
  return found;
}

function pageStyles() {
  return readdirSync(stylesDir)
    .filter((name) => name.endsWith(".css"))
    .map((name) => ({
      name,
      css: readFileSync(join(stylesDir, name), "utf8"),
    }));
}

// spec: 07 V1
test("every colour of the page's styles is one of Steam's own", (t) => {
  if (!existsSync(spPath)) {
    t.skip(`Steam's sp.css is not at ${spPath}`);
    return;
  }
  const steam = colours(readFileSync(spPath, "utf8"));
  const missing = [];
  for (const { name, css } of pageStyles()) {
    for (const colour of colours(css)) {
      if (!steam.has(colour)) missing.push(`${name}: ${colour}`);
    }
  }
  assert.deepEqual(missing, []);
});

// spec: 07 V1
test("the page mixes no colours of its own", () => {
  const mixing = pageStyles()
    .filter(({ css }) =>
      /color-mix\(/.test(css.replace(/\/\*[\s\S]*?\*\//g, ""))
    )
    .map(({ name }) => name);
  assert.deepEqual(mixing, []);
});

// spec: 07 V1
test("colours are read in every spelling the styles use", () => {
  assert.deepEqual(
    [
      ...colours(
        "a{color:#FFF;background:rgba(26, 159, 255, 0.22);border:rgb(0,0,0)}"
      ),
    ],
    ["#ffffff", "26,159,255,220", "#000000"]
  );
});
