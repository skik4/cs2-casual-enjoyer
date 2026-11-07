// The page's entry point: the styles, the Tauri shell, and the app.

import "./styles/styles.css";

import { App } from "./app";
import { tauriShell } from "./shell";

void new App(tauriShell()).start();
