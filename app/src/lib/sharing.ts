// Sharing a play the first time moves it, and it is opened again where it is
// now: the window that was open over it opens again with it.

let after: string | null = null;

export const keepSharing = (path: string) => void (after = path);

/// Whether the play at `path` was just shared; asked once.
export function takeSharing(path: string): boolean {
  const yes = after === path;
  after = null;
  return yes;
}
