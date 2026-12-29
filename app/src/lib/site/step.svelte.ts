// This computer's plays kept in step with the site it is linked to
// (src-tauri/src/sync.rs): how each stands, and what came. The desktop's
// alone: in the browser the plays are the site's, and nothing here runs.

import { invoke as tauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Clash } from "../bindings/Clash";
import { ask } from "../asking.svelte";
import { isOnSite } from "./desk";

/// `Word` of core/src/sync.rs.
export type Word =
  | { kind: "online" | "waiting" | "twin" }
  | { kind: "here"; why: boolean }
  | { kind: "shared" | "trouble"; why: string };

export interface Status {
  /// The site keeps plays in step.
  can: boolean;
  asked: boolean;
  agreed: boolean;
  /// Why the site couldn't be reached.
  away: string | null;
  words: [string, Word][];
}

interface Told {
  changed: string[];
  came: string[];
  split: string[];
  erased: string[];
  words: [string, Word][];
  away: string | null;
}

const own = "__TAURI_INTERNALS__" in window;

/// `null`: not linked. `rounds` counts those that changed something here.
export const step = $state<{ now: Status | null; rounds: number }>({ now: null, rounds: 0 });

export async function lookAtStep() {
  if (own) step.now = await tauri<Status | null>("sync_status").catch(() => null);
}

/// The plays written here by what the site had, each time; the answer ends it.
export function onStep(f: (changed: string[]) => void): Promise<() => void> {
  return listen<Told>("sync", ({ payload: t }) => f(t.changed));
}

if (own)
  void listen<Told>("sync", ({ payload: t }) => {
    if (step.now) Object.assign(step.now, { words: t.words, away: t.away });
    if (t.changed.length || t.came.length || t.split.length || t.erased.length) step.rounds++;
  });

export const stepNow = () => tauri<void>("sync_now");
export const stepOwn = (path: string) => tauri<void>("sync_own", { path }).then(lookAtStep);
export const stepHere = (path: string, on: boolean) => tauri<void>("sync_here", { path, on }).then(lookAtStep);
export const stepErase = (at: string) => tauri<void>("sync_erase", { at });
export const stepAgree = (yes: boolean) => tauri<void>("sync_agree", { yes }).then(lookAtStep);

const mine = () => own && !isOnSite();
export const stepClashes = (path: string) => (mine() ? tauri<Clash[]>("sync_clashes", { path }) : Promise.resolve([]));
export const stepSettled = (path: string, clash: Clash) => (mine() ? tauri<void>("sync_settled", { path, clash }) : Promise.resolve());

/// Every play goes to the site from here on: said plainly, and only on a yes.
export async function askStep(tr: boolean, at?: Event) {
  const l = (t: string, e: string) => (tr ? t : e);
  const yes = await ask({
    title: l("Oyunların siteye de kaydedilsin mi?", "Keep your plays on the site too?"),
    detail: l(
      "Bu siteye bağlanınca bütün oyunların oraya da kaydedilir. Siteyi yöneten kişi onları okuyabilir. Dışarıda tutmak istediğin bir oyun varsa önce «Şimdi değil» de, oyuna sağ tıklayıp «Yalnızca bu bilgisayarda» seç.",
      "Linked to this site, all your plays are kept there too. Whoever runs the site can read them. To keep one out, say “Not now” first, then right click it and choose “On this computer alone”.",
    ),
    yes: l("Kaydedilsin", "Keep them there too"),
    no: l("Şimdi değil", "Not now"),
    danger: false,
    at,
  });
  await stepAgree(yes);
}

/// A play's word, and why, on the list.
export function wordFor(path: string, tr: boolean): { text: string; why?: string } | null {
  const l = (t: string, e: string) => (tr ? t : e);
  const now = step.now;
  if (!now?.can || isOnSite()) return null;
  const w = now.words.find(([p]) => p === path)?.[1];
  if (w?.kind === "here")
    return w.why
      ? { text: l("eşlenmiyor", "not kept in step"), why: l("Sitede eski bir kopyası duruyor.", "The site has an older copy.") }
      : { text: l("yalnızca bu bilgisayarda", "on this computer alone") };
  if (!now.agreed) return null;
  switch (w?.kind) {
    case "online":
      return { text: l("çevrimiçi", "online") };
    case "waiting":
      return { text: l("bekliyor", "waiting"), why: now.away ?? undefined };
    case "shared":
      return { text: l("sitede paylaşılıyor", "shared on the site") };
    case "twin":
      return { text: l("ikinci kopya, eşlenmiyor", "a second copy, not kept in step") };
    case "trouble":
      return { text: l("siteye gitmedi", "didn't reach the site"), why: w.why };
  }
  return path.endsWith(".tex") ? { text: l("eski biçimde, eşlenmiyor", "in the old format, not kept in step") } : null;
}

export const wordOf = (path: string) => step.now?.words.find(([p]) => p === path)?.[1] ?? null;
