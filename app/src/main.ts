import { mount } from "svelte";
import "./fonts/fonts.css";
import "./lib/theme.css";
import App from "./App.svelte";
import { invoke } from "@tauri-apps/api/core";

// Errors in the window go to the terminal the app runs from.
const report = (m: unknown) => invoke("log", { message: String(m) }).catch(() => {});
window.addEventListener("error", (e) => report(`${e.message} @ ${e.filename}:${e.lineno}\n${e.error?.stack ?? ""}`));
window.addEventListener("unhandledrejection", (e) => report(`unhandled: ${e.reason?.stack ?? e.reason}`));

// A file dropped where nothing takes it would open in the window's place.
for (const on of ["dragover", "drop"] as const)
  window.addEventListener(on, (e) => {
    if (e.dataTransfer?.types.includes("Files")) e.preventDefault();
  });

// The desktop's window has no use for a browser's menu ("Stop", "Reload"): a
// right click opens Dactile's own menus, or nothing. A site keeps the
// browser's.
if ("__TAURI_INTERNALS__" in window) window.addEventListener("contextmenu", (e) => e.preventDefault());

export default mount(App, { target: document.getElementById("app")! });
