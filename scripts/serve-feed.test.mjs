// Tests of scripts/serve-feed.mjs, on a folder of its own and a port the system picks.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";

import { feedServer } from "./serve-feed.mjs";

const parent = mkdtempSync(join(tmpdir(), "serve-feed-"));
const folder = join(parent, "feed");
mkdirSync(join(folder, "inner"), { recursive: true });
writeFileSync(join(folder, "latest.yml"), "version: 1.2.3\n");
writeFileSync(join(parent, "outside.txt"), "not served");

const server = feedServer(folder);
let base = "";
before(async () => {
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  base = `http://127.0.0.1:${server.address().port}`;
});
after(() => {
  server.close();
  rmSync(parent, { recursive: true, force: true });
});

test("a file of the folder is served, with a query string as an updater adds one", async () => {
  const answer = await fetch(`${base}/latest.yml?noCache=abc`);
  assert.equal(answer.status, 200);
  assert.equal(await answer.text(), "version: 1.2.3\n");
  const head = await fetch(`${base}/latest.yml`, { method: "HEAD" });
  assert.equal(head.status, 200);
  assert.equal(head.headers.get("content-length"), "15");
});

test("nothing outside the folder, no folder, nothing missing and no other method", async () => {
  for (const path of [
    "/..%2Foutside.txt",
    "/inner",
    "/missing.exe",
    "/",
    "/%E0%A4%A",
  ]) {
    const answer = await fetch(`${base}${path}`);
    assert.ok([400, 404].includes(answer.status), `${path}: ${answer.status}`);
  }
  const post = await fetch(`${base}/latest.yml`, { method: "POST" });
  assert.equal(post.status, 404);
});
