// The one check every commit passes first (CLAUDE.md, "Testing"): formatting, lints,
// types and every test of the whole tree, stopping at the first failure.
import { spawnSync } from "node:child_process";

const steps = [
  ["Rust formatting", "cargo fmt --all -- --check"],
  [
    "Rust lints",
    "cargo clippy --workspace --all-targets --locked -- -D warnings && cargo clippy --workspace --all-targets --locked --features casual-enjoyer/e2e -- -D warnings",
  ],
  [
    "Rust tests",
    "cargo test --workspace --locked --features casual-enjoyer/e2e",
  ],
  ["Spec references in tests", "node scripts/rules.mjs --tags"],
  ["Script tests", 'node --test "scripts/*.test.mjs"'],
  ["Formatting", "npx prettier --check ."],
  ["TypeScript and JavaScript lints", "npx eslint ."],
  ["TypeScript types", "npx tsc -p ui"],
  // The page has no tests until its views exist (docs/plan.md, step 6).
  ["UI tests", "npx vitest run --root ui --passWithNoTests"],
];

for (const [name, command] of steps) {
  console.log(`\n== ${name}: ${command}`);
  const result = spawnSync(command, { shell: true, stdio: "inherit" });
  if (result.status !== 0) {
    console.error(`\n${name} failed.`);
    process.exit(result.status ?? 1);
  }
}
console.log("\nEvery check passed.");
