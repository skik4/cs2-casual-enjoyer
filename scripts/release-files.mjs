// The files of a release (07 P12, docs/release.md). After the owner's `tauri build` with the
// update signing key, this copies the setup Tauri built under the name it is published by,
// and writes the two update manifests beside it:
//
//   latest.json  for 1.0's own updater (Tauri): the version, the date, the setup's address
//                under the release's tag, and its signature;
//   latest.yml   for 0.9's updater (electron-updater): the version, the setup's name, its
//                sha512 and size, as 0.9.7's own release has it.
//
// First it checks the setup as Tauri's updater will: signed by the key in
// app/tauri.conf.json, for the version being released. Last it checks the folder as it will
// be uploaded: these three files and nothing else, each manifest matching the setup.
//
// Usage: node scripts/release-files.mjs
//   reads   target/release/bundle/nsis/<product name>_<version>_x64-setup.exe and its .sig
//   writes  target/release-files/v<version>/
import { createHash, createPublicKey, verify } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const REPOSITORY = "skik4/cs2-casual-enjoyer";
/** Tauri's updater looks for this platform, after the same with `-nsis` added */
export const PLATFORM = "windows-x86_64";

/** The app's version: the workspace's, which app/tauri.conf.json leaves alone */
export function workspaceVersion(cargoToml) {
  const lines = cargoToml.split(/\r?\n/);
  const start = lines.indexOf("[workspace.package]");
  if (start < 0) throw new Error("Cargo.toml has no [workspace.package]");
  for (const line of lines.slice(start + 1)) {
    if (line.startsWith("[")) break;
    const match = /^version\s*=\s*"([^"]+)"\s*$/.exec(line);
    if (match) return match[1];
  }
  throw new Error("Cargo.toml's [workspace.package] has no version");
}

/** Where Tauri puts the NSIS setup it builds */
export function builtSetup(root, productName, version) {
  return join(
    root,
    "target",
    "release",
    "bundle",
    "nsis",
    `${productName}_${version}_x64-setup.exe`
  );
}

/** The name the setup is published under, 0.9's (07 P4) */
export function publishedName(version) {
  return `Casual-Enjoyer-Setup-${version}.exe`;
}

/** Where a release's setup is downloaded from */
export function downloadUrl(version) {
  return `https://github.com/${REPOSITORY}/releases/download/v${version}/${publishedName(version)}`;
}

/** The lines of a minisign file, kept by Tauri as base64 of the file's text */
function minisignLines(base64) {
  return Buffer.from(base64.trim(), "base64")
    .toString("utf8")
    .split(/\r?\n/)
    .filter((line) => line !== "");
}

/** A minisign public key, as `plugins.updater.pubkey` holds it */
export function parsePublicKey(base64) {
  const lines = minisignLines(base64);
  const bytes = Buffer.from(lines[1] ?? "", "base64");
  if (
    lines.length !== 2 ||
    !lines[0].startsWith("untrusted comment: ") ||
    bytes.length !== 42 ||
    bytes.toString("latin1", 0, 2) !== "Ed"
  ) {
    throw new Error("the updater's public key is no minisign public key");
  }
  return {
    keyId: bytes.subarray(2, 10),
    key: createPublicKey({
      key: {
        kty: "OKP",
        crv: "Ed25519",
        x: bytes.subarray(10).toString("base64url"),
      },
      format: "jwk",
    }),
  };
}

/** A minisign signature, as Tauri's `.sig` file holds it */
export function parseSignature(base64) {
  const lines = minisignLines(base64);
  const bytes = Buffer.from(lines[1] ?? "", "base64");
  const algorithm = bytes.toString("latin1", 0, 2);
  if (
    lines.length !== 4 ||
    !lines[0].startsWith("untrusted comment: ") ||
    !lines[2].startsWith("trusted comment: ") ||
    bytes.length !== 74 ||
    (algorithm !== "ED" && algorithm !== "Ed")
  ) {
    throw new Error("the setup's signature is no minisign signature");
  }
  return {
    // "ED" signs the file's BLAKE2b-512 hash, "Ed" (older) the file itself
    prehashed: algorithm === "ED",
    keyId: bytes.subarray(2, 10),
    signature: bytes.subarray(10),
    trustedComment: lines[2].slice("trusted comment: ".length),
    globalSignature: Buffer.from(lines[3], "base64"),
  };
}

/** The version a trusted comment names, read as Tauri's updater reads it */
export function signedVersion(trustedComment) {
  return trustedComment
    .split("\t")
    .find((field) => field.startsWith("version:"))
    ?.slice("version:".length);
}

/**
 * Checks a setup the way Tauri's updater will, with `requireSignedVersion` on: signed by
 * the key, the trusted comment signed too, and the version signed being the version
 * offered. Throws the reason otherwise.
 */
export function checkSignature(
  data,
  signatureBase64,
  publicKeyBase64,
  version
) {
  const publicKey = parsePublicKey(publicKeyBase64);
  const signature = parseSignature(signatureBase64);
  if (!signature.keyId.equals(publicKey.keyId)) {
    throw new Error(
      "the setup is signed by another key than the one in app/tauri.conf.json"
    );
  }
  const message = signature.prehashed
    ? createHash("blake2b512").update(data).digest()
    : data;
  if (!verify(null, message, publicKey.key, signature.signature)) {
    throw new Error("the setup does not match its signature");
  }
  const global = Buffer.concat([
    signature.signature,
    Buffer.from(signature.trustedComment, "utf8"),
  ]);
  if (!verify(null, global, publicKey.key, signature.globalSignature)) {
    throw new Error("the signature's trusted comment is not the one signed");
  }
  const signed = signedVersion(signature.trustedComment);
  if (signed === undefined) {
    throw new Error(
      "the signature names no version, and the app requires one (requireSignedVersion)"
    );
  }
  if (signed.replace(/^v/, "") !== version) {
    throw new Error(`the setup is signed for ${signed}, not ${version}`);
  }
}

/** latest.yml for 0.9's updater, laid out as 0.9.7's own */
export function latestYml({ version, name, sha512, size, date }) {
  return [
    `version: ${version}`,
    "files:",
    `  - url: ${name}`,
    `    sha512: ${sha512}`,
    `    size: ${size}`,
    `path: ${name}`,
    `sha512: ${sha512}`,
    `releaseDate: '${date}'`,
    "",
  ].join("\n");
}

/** Reads back the latest.yml this script writes; nothing else */
export function parseLatestYml(text) {
  const pattern = new RegExp(
    [
      "^version: (?<version>\\S+)",
      "files:",
      "  - url: (?<url>\\S+)",
      "    sha512: (?<fileSha512>\\S+)",
      "    size: (?<size>\\d+)",
      "path: (?<path>\\S+)",
      "sha512: (?<sha512>\\S+)",
      "releaseDate: '(?<releaseDate>[^']+)'",
      "$",
    ].join("\\n")
  );
  const fields = pattern.exec(text)?.groups;
  if (!fields) throw new Error("latest.yml is not laid out as 0.9.7's");
  return { ...fields, size: Number(fields.size) };
}

/** latest.json for Tauri's updater; no notes, which the app does not show */
export function latestJson({ version, url, signature, date }) {
  const manifest = {
    version,
    pub_date: date,
    platforms: { [PLATFORM]: { signature, url } },
  };
  return `${JSON.stringify(manifest, null, 2)}\n`;
}

/**
 * Checks a release folder as it will be uploaded: the setup and the two manifests and
 * nothing else, each manifest naming this version and matching the setup.
 */
export function checkReleaseFolder(dir, version, publicKeyBase64) {
  const name = publishedName(version);
  const expected = [name, "latest.json", "latest.yml"].sort();
  const found = readdirSync(dir).sort();
  if (found.join("\n") !== expected.join("\n")) {
    throw new Error(
      `${dir} must hold ${expected.join(", ")} and nothing else, not ${found.join(", ")}`
    );
  }
  const data = readFileSync(join(dir, name));

  const json = JSON.parse(readFileSync(join(dir, "latest.json"), "utf8"));
  const platform = json.platforms?.[PLATFORM];
  if (json.version !== version) {
    throw new Error(`latest.json offers ${json.version}, not ${version}`);
  }
  if (platform?.url !== downloadUrl(version)) {
    throw new Error(
      `latest.json points at ${platform?.url}, not ${downloadUrl(version)}`
    );
  }
  checkSignature(data, platform.signature, publicKeyBase64, version);

  const yml = parseLatestYml(readFileSync(join(dir, "latest.yml"), "utf8"));
  const sha512 = createHash("sha512").update(data).digest("base64");
  const mismatches = [
    yml.version !== version && "the version",
    (yml.url !== name || yml.path !== name) && "the setup's name",
    (yml.fileSha512 !== sha512 || yml.sha512 !== sha512) && "the sha512",
    yml.size !== data.length && "the size",
    yml.releaseDate !== json.pub_date && "the date, against latest.json's",
  ].filter(Boolean);
  if (mismatches.length > 0) {
    throw new Error(
      `latest.yml does not match the setup: ${mismatches.join(", ")}`
    );
  }
}

/** Writes and checks a release's files under `root`; answers their paths */
export function releaseFiles({ root, now = new Date() }) {
  const version = workspaceVersion(
    readFileSync(join(root, "Cargo.toml"), "utf8")
  );
  const config = JSON.parse(
    readFileSync(join(root, "app", "tauri.conf.json"), "utf8")
  );
  const publicKey = config.plugins?.updater?.pubkey;
  if (typeof publicKey !== "string" || publicKey === "") {
    throw new Error("app/tauri.conf.json names no updater public key");
  }
  const setup = builtSetup(root, config.productName, version);
  if (!existsSync(setup) || !existsSync(`${setup}.sig`)) {
    throw new Error(
      `no setup and signature at ${setup}(.sig): build with the signing key first`
    );
  }
  const signature = readFileSync(`${setup}.sig`, "utf8").trim();
  checkSignature(readFileSync(setup), signature, publicKey, version);

  const out = join(root, "target", "release-files", `v${version}`);
  mkdirSync(out, { recursive: true });
  const name = publishedName(version);
  copyFileSync(setup, join(out, name));
  const data = readFileSync(join(out, name));
  const date = now.toISOString();
  writeFileSync(
    join(out, "latest.yml"),
    latestYml({
      version,
      name,
      sha512: createHash("sha512").update(data).digest("base64"),
      size: data.length,
      date,
    })
  );
  writeFileSync(
    join(out, "latest.json"),
    latestJson({ version, url: downloadUrl(version), signature, date })
  );
  checkReleaseFolder(out, version, publicKey);
  return [name, "latest.json", "latest.yml"].map((file) => join(out, file));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    const files = releaseFiles({ root: join(import.meta.dirname, "..") });
    console.log("The release's files, checked:");
    for (const file of files) console.log(`  ${file}`);
  } catch (error) {
    console.error(
      `No release files: ${error instanceof Error ? error.message : error}`
    );
    process.exitCode = 1;
  }
}
