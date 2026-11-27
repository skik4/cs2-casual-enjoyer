// Which rules of docs/spec have a test that names them (docs/test-plan.md, "Tests name
// their rules"). A test names its rules in a comment line above it:
//
//   // spec: 02 TF-1, 03 §4.2, 07 S8
//
// Rules are the IDs of 02 (TF-1), 07 (W1) and 09 (LB-1), the numbered sections of 03 to 06 that hold
// no subsections (§4.2), and the numbered behaviours of 08 (B1). Smells, open questions,
// constants and history are no rules, but a test may still name them.
//
// Usage: node scripts/rules.mjs [--all | --tags]
//   --all   lists every untested rule
//   --tags  only checks that every tag names a rule or section of the spec, as
//           `npm run check` does
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const specDir = join(root, "docs", "spec");
const notRules = new RegExp(
  [
    "smell",
    "open question",
    "constant",
    "release history",
    "^terms$",
    "reading this",
    "how to read",
    "rules that look odd",
    "why players",
    "not read, on purpose",
    "methods the app does not use",
  ].join("|"),
  "i"
);

/** @type {Map<string, {title: string, rules: Set<string>, targets: Set<string>}>} */
const docs = new Map();

for (const file of readdirSync(specDir).sort()) {
  const number = file.slice(0, 2);
  const text = readFileSync(join(specDir, file), "utf8");
  const title = (/^# (?:\d+\.?\s*)?(.+)$/m.exec(text)?.[1] ?? file).trim();
  const rules = new Set();
  const targets = new Set();

  if (number === "02" || number === "09") {
    for (const [, id] of text.matchAll(/\*\*([A-Z]{2}-\d+)\b/g)) rules.add(id);
  } else if (number === "07") {
    for (const [, id] of text.matchAll(/^- ([A-Z]\d{1,2})\. /gm)) rules.add(id);
  } else if (number === "08") {
    for (const [, n] of text.matchAll(/^(\d)\. \*\*/gm)) rules.add(`B${n}`);
  }

  const sections = [...text.matchAll(/^#{2,3} (\d+(?:\.\d+)?)\.? (.+)$/gm)];
  for (const [, section, heading] of sections) {
    targets.add(`§${section}`);
    if (["02", "07", "08", "09"].includes(number)) continue;
    const parent = sections.some(([, other]) =>
      other.startsWith(`${section}.`)
    );
    if (!parent && !notRules.test(heading.trim())) rules.add(`§${section}`);
  }
  for (const [, id] of text.matchAll(/\*\*([SQ]\d+)\./g)) targets.add(id);
  for (const rule of rules) targets.add(rule);
  docs.set(number, { title, rules, targets });
}

/** Every file under `dir` whose name ends in one of `endings` */
function files(dir, endings) {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter(
      (entry) => entry.isFile() && endings.some((e) => entry.name.endsWith(e))
    )
    .map((entry) => join(entry.parentPath, entry.name));
}

const tested = new Map([...docs.keys()].map((number) => [number, new Set()]));
const unknown = [];
const sources = [
  ...["core", "adapters", "app"].flatMap((dir) =>
    files(join(root, dir, "src"), [".rs"])
  ),
  ...files(join(root, "ui", "src"), [".ts"]),
  ...files(join(root, "scripts"), [".test.mjs"]),
];
for (const file of sources) {
  const lines = readFileSync(file, "utf8").split(/\r?\n/);
  lines.forEach((line, index) => {
    const tag = /\/\/\s*spec:\s*(.+)$/.exec(line);
    if (!tag) return;
    for (const item of tag[1].split(",")) {
      const match = /^\s*(\d\d)\s+(\S+)\s*$/.exec(item);
      const doc = match && docs.get(match[1]);
      if (!doc || !doc.targets.has(match[2])) {
        unknown.push(
          `${file.slice(root.length + 1)}:${index + 1}  ${item.trim()}`
        );
        continue;
      }
      if (doc.rules.has(match[2])) tested.get(match[1]).add(match[2]);
    }
  });
}

const all = process.argv.includes("--all");
const tagsOnly = process.argv.includes("--tags");
let total = 0;
let covered = 0;
for (const [number, doc] of tagsOnly ? [] : docs) {
  if (doc.rules.size === 0) continue;
  const done = tested.get(number);
  total += doc.rules.size;
  covered += done.size;
  console.log(
    `${number} ${doc.title}: ${done.size} of ${doc.rules.size} rules have a test`
  );
  const untested = [...doc.rules].filter((rule) => !done.has(rule));
  if (untested.length > 0) {
    const shown = all ? untested : untested.slice(0, 12);
    const more = untested.length - shown.length;
    console.log(
      `  untested: ${shown.join(", ")}${more > 0 ? `, and ${more} more` : ""}`
    );
  }
}
if (!tagsOnly)
  console.log(`\nIn all: ${covered} of ${total} rules have a test.`);
if (unknown.length > 0) {
  console.log("\nTags that name no rule or section of the spec:");
  for (const line of unknown) console.log(`  ${line}`);
  process.exitCode = 1;
}
