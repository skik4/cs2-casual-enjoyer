// Vite for the app's page as the stand renders it: `ui/` as it is, with the Tauri shell
// swapped for fake-shell.mjs, which plays the scene named in the URL. Only render.mjs
// starts it, on 127.0.0.1.
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..", "..", "..");

export default {
  configFile: false,
  root: path.join(repo, "ui"),
  clearScreen: false,
  logLevel: "warn",
  server: {
    host: "127.0.0.1",
    port: 0,
    fs: { allow: [repo] },
  },
  plugins: [
    {
      name: "stand-shell",
      enforce: "pre",
      resolveId(source, importer) {
        const from = (importer ?? "").replace(/\\/g, "/");
        if (source === "./shell" && from.endsWith("/ui/src/main.ts")) {
          return path.join(here, "fake-shell.mjs");
        }
        return null;
      },
    },
  ],
};
