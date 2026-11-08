// Tests of scripts/release-files.mjs on a made-up build: a setup of random bytes, signed in
// minisign's format with a key made here, never the owner's.
import assert from "node:assert/strict";
import {
  createHash,
  generateKeyPairSync,
  randomBytes,
  sign as ed25519Sign,
} from "node:crypto";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import {
  builtSetup,
  checkReleaseFolder,
  checkSignature,
  latestYml,
  parseLatestYml,
  releaseFiles,
  workspaceVersion,
} from "./release-files.mjs";

const roots = [];
after(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true });
});

/** A minisign key pair; the public half as app/tauri.conf.json holds it */
function minisignKeys() {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  const keyId = randomBytes(8);
  const raw = Buffer.from(publicKey.export({ format: "jwk" }).x, "base64url");
  const text = [
    `untrusted comment: minisign public key: ${Buffer.from(keyId).reverse().toString("hex").toUpperCase()}`,
    Buffer.concat([Buffer.from("Ed"), keyId, raw]).toString("base64"),
    "",
  ].join("\n");
  return { keyId, privateKey, pubkey: Buffer.from(text).toString("base64") };
}

/** A signature as Tauri's .sig file holds it */
function minisign(data, keys, { comment, prehashed = true } = {}) {
  const trusted =
    comment ?? "timestamp:1762600000\tfile:setup.exe\tversion:1.2.3";
  const message = prehashed
    ? createHash("blake2b512").update(data).digest()
    : data;
  const signature = ed25519Sign(null, message, keys.privateKey);
  const global = ed25519Sign(
    null,
    Buffer.concat([signature, Buffer.from(trusted)]),
    keys.privateKey
  );
  const text = [
    "untrusted comment: signature from tauri secret key",
    Buffer.concat([
      Buffer.from(prehashed ? "ED" : "Ed"),
      keys.keyId,
      signature,
    ]).toString("base64"),
    `trusted comment: ${trusted}`,
    global.toString("base64"),
    "",
  ].join("\n");
  return Buffer.from(text).toString("base64");
}

/** A workspace with a built and signed setup of version 1.2.3 */
function builtWorkspace({
  keys = minisignKeys(),
  signedBy = keys,
  comment,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), "release-files-"));
  roots.push(root);
  writeFileSync(
    join(root, "Cargo.toml"),
    '[workspace]\nmembers = ["app"]\n\n[workspace.package]\nversion = "1.2.3"\nedition = "2024"\n'
  );
  mkdirSync(join(root, "app"));
  writeFileSync(
    join(root, "app", "tauri.conf.json"),
    JSON.stringify({
      productName: "Casual Enjoyer",
      plugins: { updater: { pubkey: keys.pubkey } },
    })
  );
  const setup = builtSetup(root, "Casual Enjoyer", "1.2.3");
  mkdirSync(join(setup, ".."), { recursive: true });
  const data = randomBytes(4096);
  writeFileSync(setup, data);
  writeFileSync(`${setup}.sig`, minisign(data, signedBy, { comment }));
  return { root, keys, setup, data };
}

const NOW = new Date("2026-11-10T12:00:00.000Z");

// spec: 07 P12, 07 P4
test("a release holds the setup under 0.9's name and two manifests that match it", () => {
  const { root, keys, data } = builtWorkspace();
  const files = releaseFiles({ root, now: NOW });
  const out = join(root, "target", "release-files", "v1.2.3");
  assert.deepEqual(files, [
    join(out, "Casual-Enjoyer-Setup-1.2.3.exe"),
    join(out, "latest.json"),
    join(out, "latest.yml"),
  ]);
  assert.deepEqual(readFileSync(files[0]), data);

  const sha512 = createHash("sha512").update(data).digest("base64");
  assert.equal(
    readFileSync(files[2], "utf8"),
    [
      "version: 1.2.3",
      "files:",
      "  - url: Casual-Enjoyer-Setup-1.2.3.exe",
      `    sha512: ${sha512}`,
      "    size: 4096",
      "path: Casual-Enjoyer-Setup-1.2.3.exe",
      `sha512: ${sha512}`,
      "releaseDate: '2026-11-10T12:00:00.000Z'",
      "",
    ].join("\n")
  );

  const signature = readFileSync(
    builtSetup(root, "Casual Enjoyer", "1.2.3") + ".sig",
    "utf8"
  ).trim();
  assert.deepEqual(JSON.parse(readFileSync(files[1], "utf8")), {
    version: "1.2.3",
    pub_date: "2026-11-10T12:00:00.000Z",
    platforms: {
      "windows-x86_64": {
        signature,
        url: "https://github.com/skik4/cs2-casual-enjoyer/releases/download/v1.2.3/Casual-Enjoyer-Setup-1.2.3.exe",
      },
    },
  });
  // Written again over the same folder, the release stays whole
  releaseFiles({ root, now: NOW });
  checkReleaseFolder(out, "1.2.3", keys.pubkey);
});

// spec: 07 P12
test("a setup changed after it was signed is refused", () => {
  const { root, setup, data } = builtWorkspace();
  data[100] ^= 1;
  writeFileSync(setup, data);
  assert.throws(
    () => releaseFiles({ root, now: NOW }),
    /does not match its signature/
  );
});

// spec: 07 P12
test("a setup signed by another key than the config's is refused", () => {
  const { root } = builtWorkspace({ signedBy: minisignKeys() });
  assert.throws(() => releaseFiles({ root, now: NOW }), /another key/);
});

// spec: 07 P12, 07 U2
test("a setup signed for another version, or for none, is refused", () => {
  const older = builtWorkspace({
    comment: "timestamp:1762600000\tfile:setup.exe\tversion:1.2.2",
  });
  assert.throws(
    () => releaseFiles({ root: older.root, now: NOW }),
    /signed for 1\.2\.2, not 1\.2\.3/
  );
  const none = builtWorkspace({
    comment: "timestamp:1762600000\tfile:setup.exe",
  });
  assert.throws(
    () => releaseFiles({ root: none.root, now: NOW }),
    /names no version/
  );
});

// spec: 07 P12
test("a trusted comment changed after signing is refused", () => {
  const keys = minisignKeys();
  const data = randomBytes(64);
  const text = Buffer.from(minisign(data, keys), "base64")
    .toString("utf8")
    .replace("version:1.2.3", "version:1.2.4");
  assert.throws(
    () =>
      checkSignature(
        data,
        Buffer.from(text).toString("base64"),
        keys.pubkey,
        "1.2.4"
      ),
    /trusted comment is not the one signed/
  );
});

// spec: 07 P12
test("an older signature over the whole file, not its hash, still counts", () => {
  const keys = minisignKeys();
  const data = randomBytes(64);
  checkSignature(
    data,
    minisign(data, keys, { prehashed: false }),
    keys.pubkey,
    "1.2.3"
  );
});

// spec: 07 P12
test("a release folder with anything else in it, or a manifest off, is refused", () => {
  const { root, keys } = builtWorkspace();
  const [, json, yml] = releaseFiles({ root, now: NOW });
  const out = join(root, "target", "release-files", "v1.2.3");

  writeFileSync(join(out, "Casual-Enjoyer-Setup-1.2.2.exe"), "old");
  assert.throws(
    () => checkReleaseFolder(out, "1.2.3", keys.pubkey),
    /nothing else/
  );
  rmSync(join(out, "Casual-Enjoyer-Setup-1.2.2.exe"));

  const good = readFileSync(yml, "utf8");
  writeFileSync(yml, good.replace("size: 4096", "size: 4095"));
  assert.throws(
    () => checkReleaseFolder(out, "1.2.3", keys.pubkey),
    /the size/
  );
  writeFileSync(yml, good);

  const manifest = JSON.parse(readFileSync(json, "utf8"));
  manifest.platforms["windows-x86_64"].url = manifest.platforms[
    "windows-x86_64"
  ].url.replace("v1.2.3", "v1.2.2");
  writeFileSync(json, JSON.stringify(manifest));
  assert.throws(
    () => checkReleaseFolder(out, "1.2.3", keys.pubkey),
    /points at .*v1\.2\.2/
  );
});

// spec: 07 P12
test("with nothing built yet, the script says where it looked", () => {
  const { root, setup } = builtWorkspace();
  rmSync(setup);
  assert.throws(
    () => releaseFiles({ root, now: NOW }),
    (error) => error.message.includes(setup)
  );
});

test("the version is the workspace's", () => {
  assert.equal(
    workspaceVersion(
      '[workspace]\nmembers = []\n\n[workspace.package]\nedition = "2024"\nversion = "1.0.0"\n\n[workspace.dependencies]\nversion = "9.9.9"\n'
    ),
    "1.0.0"
  );
  assert.throws(
    () => workspaceVersion('[package]\nversion = "1.0.0"\n'),
    /no \[workspace\.package\]/
  );
});

test("latest.yml reads back field by field", () => {
  const text = latestYml({
    version: "1.0.0",
    name: "Casual-Enjoyer-Setup-1.0.0.exe",
    sha512: "abc+/=",
    size: 12,
    date: "2026-11-10T12:00:00.000Z",
  });
  assert.deepEqual(parseLatestYml(text), {
    version: "1.0.0",
    url: "Casual-Enjoyer-Setup-1.0.0.exe",
    fileSha512: "abc+/=",
    size: 12,
    path: "Casual-Enjoyer-Setup-1.0.0.exe",
    sha512: "abc+/=",
    releaseDate: "2026-11-10T12:00:00.000Z",
  });
});
