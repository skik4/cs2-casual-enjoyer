// The shell as Tauri carries it (07 C3): the page's calls and the snapshot events.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

import type { PageInput, Shell, Snapshot } from "./contract";

export function tauriShell(): Shell {
  return {
    send(input: PageInput) {
      invoke("send", { input }).catch(() => undefined);
    },
    snapshot: () => invoke<Snapshot | null>("snapshot").catch(() => null),
    // Resolves once the page listens, so a snapshot sent after that is never missed.
    onSnapshot: (listener) =>
      listen<Snapshot>("snapshot", (event) => {
        listener(event.payload);
      }).then(
        () => undefined,
        () => undefined
      ),
    openLink: (url) => invoke<boolean>("open_link", { url }).catch(() => false),
    version: () => invoke<string>("app_version").catch(() => "unknown"),
    reportError(message: string) {
      invoke("report_error", { message }).catch(() => undefined);
    },
    minimize() {
      getCurrentWindow()
        .minimize()
        .catch(() => undefined);
    },
    close() {
      getCurrentWindow()
        .close()
        .catch(() => undefined);
    },
  };
}
