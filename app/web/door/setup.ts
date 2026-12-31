// Whether the account signed in here lacks a password or an address, and the
// step that asks for them (Setup.svelte) put over the page if so. Until it is
// done the page behind it takes no clicks and no keys.
import { mount, unmount } from "svelte";
import Setup from "./Setup.svelte";

export interface Lacking {
  id: string;
  name: string;
  /// They have a password.
  password: boolean;
  /// An address is to be asked for.
  address: boolean;
  google: boolean;
  sends: boolean;
}

/// `kept`: what brings them back to where they were, from Google.
export async function setup([key, value]: [string, string | null]) {
  const r = await fetch("/api/hesap").catch(() => null);
  if (!r?.ok) return;
  const a = await r.json();
  // One a mail was sent to is given: it is asked for again if that ends.
  const address = !(a.mail && a.checked) && !a.checking && (a.google || a.sends);
  if (a.password && !address) return;
  const me: Lacking = { id: a.id, name: a.name, password: a.password, address, google: a.google, sends: a.sends };
  const target = document.createElement("div");
  const behind = [...document.body.children].filter((e): e is HTMLElement => e instanceof HTMLElement && !e.inert);
  for (const e of behind) e.inert = true;
  document.body.append(target);
  const step = mount(Setup, {
    target,
    props: {
      me,
      leaves: () => value && sessionStorage.setItem(key, value),
      done: () => {
        void unmount(step);
        target.remove();
        for (const e of behind) e.inert = false;
      },
    },
  });
}
