// The page's entry point: the styles, the Tauri shell, and the app.

import "./styles/styles.css";

import { App } from "./app";
import { tauriShell } from "./shell";

const shell = tauriShell();

// The page's errors go to the app log, so a check run and the owner's log show them.
window.addEventListener("error", (event) => {
  shell.reportError(
    `${event.message} at ${event.filename}:${String(event.lineno)}`
  );
});
window.addEventListener("unhandledrejection", (event) => {
  shell.reportError(`unhandled: ${String(event.reason)}`);
});

void new App(shell).start();
