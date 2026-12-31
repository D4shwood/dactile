// The page of a play's link, mounted where the app would be: the play, read
// as it is written, for someone with no account here. One who has an
// account goes on into the play itself.
import { mount } from "svelte";
import "../../src/fonts/fonts.css";
import "../../src/lib/theme.css";
import { applyLook } from "../../src/lib/look";
import Link from "./Link.svelte";
import { LOOK } from "./look";

export function open(code: string, way: { google: boolean; terms: string }) {
  applyLook(LOOK);
  document.body.innerHTML = '<div id="app"></div>';
  mount(Link, { target: document.getElementById("app")!, props: { code, way } });
}
