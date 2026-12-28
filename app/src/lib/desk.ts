import type { EditorView } from "@codemirror/view";
import type { Live } from "./live";

/// What stands beside the page.
export type Side = "" | "pdf" | "notes" | "cast" | "files" | "look" | "guide" | "cover" | "keys";

/// The writer around one of its parts (the notes, the cast, the cover):
/// what such a part reads of it and does through it.
export interface Desk {
  readonly view: EditorView;
  readonly tr: boolean;
  /// Nothing may be written here now.
  readonly locked: boolean;
  /// The room, when the play is written live.
  readonly live: Live | null;
  side: Side;
  say(text: string, warn?: boolean): void;
  /// The page's width changed: the cursor stays in sight.
  keepCursor(): void;
  /// Something else stands beside the page now: the notes' marks follow
  /// their panel, and the cursor stays in sight.
  sideMoved(): void;
}
