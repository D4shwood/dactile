// The writer's keys: which action (`key` in Writer.svelte) a key press asks
// for. The editor's own keys (typing, Ctrl+Z) are not among them; Ctrl+S is,
// for when the keyboard is elsewhere, as in the notes.

export type Press = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">;

const PLAIN: Record<string, string> = {
  F1: "keys",
  F2: "source",
  F3: "typewriter",
  F4: "focus",
  F5: "build",
  F6: "theme",
  F7: "page",
  F8: "dim",
  F9: "casting",
  F12: "pdf-panel",
};

const CTRL: Record<string, string> = {
  "=": "zoom-in",
  "+": "zoom-in",
  "-": "zoom-out",
  "0": "zoom-reset",
  s: "save",
  g: "board",
  p: "commands",
  w: "close",
  n: "notes",
  k: "search",
  o: "cast",
  "'": "pdf-show",
  b: "bold",
  i: "italic",
  u: "underline",
};

/// Either case; and any of Turkish's i's.
const ALT: Record<string, string> = {
  i: "cover",
  ı: "cover",
  İ: "cover",
  p: "cover-source",
  n: "note-here",
  s: "spelling",
  e: "summary",
  b: "split",
  j: "join",
};

/// Whether a key as CodeMirror names it ("Mod-u") is one of these: its own
/// binding would run as well (Ctrl+U underlined and took back the last edit).
export function taken(key: string | undefined): boolean {
  const m = /^(Mod|Ctrl|Alt)-(.)$/.exec(key ?? "");
  return !!m && shortcut({ key: m[2], ctrlKey: m[1] !== "Alt", metaKey: false, altKey: m[1] === "Alt", shiftKey: false }) !== undefined;
}

export function shortcut(e: Press): string | undefined {
  const mod = e.ctrlKey || e.metaKey;
  if (mod && e.key === "F1") return "fold";
  if (mod && !e.altKey) {
    if (e.key === "N" && e.shiftKey) return "notes-list";
    if (CTRL[e.key]) return CTRL[e.key];
  }
  if (e.altKey && !mod) {
    const id = ALT[e.key] ?? ALT[e.key.toLowerCase()];
    if (id) return id;
  }
  return PLAIN[e.key];
}
