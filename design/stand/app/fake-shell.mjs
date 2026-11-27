/* global document, location */
// The shell the stand's page gets in place of Tauri's: the scene named by `?scene=` as the
// core's snapshot, nothing sent anywhere, no link opened. Once drawn, the page's height
// goes into the title, for render.mjs.
import { SCENES } from "./scenes.mjs";

const id = new URLSearchParams(location.search).get("scene") ?? "";
const scene = SCENES[id];

export function tauriShell() {
  return {
    send() {
      // Nothing reaches a core: there is none.
    },
    snapshot: () => Promise.resolve(scene ? scene.snapshot() : null),
    onSnapshot() {
      if (scene) {
        setTimeout(() => {
          if (scene.view) {
            document.querySelector(`[data-view="${scene.view}"]`)?.click();
          }
          scene.after?.(document);
          setTimeout(() => {
            document.title = String(document.documentElement.scrollHeight);
          }, 200);
        }, 200);
      } else {
        document.title = "no scene " + id;
      }
      return Promise.resolve();
    },
    reportError() {
      // No app log either.
    },
    openLink: () => Promise.resolve(false),
    version: () => Promise.resolve("1.0.0"),
    minimize() {
      // No window to minimize.
    },
    close() {
      // No window to close.
    },
  };
}
