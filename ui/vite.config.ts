import { defineConfig } from "vitest/config";

// The shell loads the built page; the dev server runs only under `tauri dev`, on the
// port named in app/tauri.conf.json.
export default defineConfig({
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2022", outDir: "dist", emptyOutDir: true },
  test: { environment: "happy-dom" },
});
