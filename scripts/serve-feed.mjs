// A local update feed for the test on a spare Windows user (docs/release.md, 3). It serves
// the files of one folder to this computer only, so that 0.9.7's updater, pointed here,
// takes a release candidate that was never published.
//
// Usage: node scripts/serve-feed.mjs <folder> [port, 8765]
import { createReadStream, readdirSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** A server for the files right in `folder`: GET or HEAD of a file's name, nothing else */
export function feedServer(folder) {
  const root = resolve(folder);
  return createServer((request, response) => {
    let name;
    try {
      name = decodeURIComponent(
        new URL(request.url ?? "/", "http://feed").pathname.slice(1)
      );
    } catch {
      response.writeHead(400).end();
      return;
    }
    const path = join(root, name);
    const served =
      (request.method === "GET" || request.method === "HEAD") &&
      readdirSync(root).includes(name) &&
      statSync(path).isFile();
    if (!served) {
      response.writeHead(404).end();
      return;
    }
    response.writeHead(200, {
      "Content-Length": statSync(path).size,
      "Content-Type": "application/octet-stream",
    });
    if (request.method === "HEAD") response.end();
    else createReadStream(path).pipe(response);
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [folder, port = "8765"] = process.argv.slice(2);
  if (folder === undefined) {
    console.error("Usage: node scripts/serve-feed.mjs <folder> [port]");
    process.exitCode = 1;
  } else {
    feedServer(folder).listen(Number(port), "127.0.0.1", () => {
      console.log(`Serving ${resolve(folder)} at http://127.0.0.1:${port}/`);
    });
  }
}
