// The door's page, mounted where the app would be: for someone not signed
// in, and for the links mail brings (an invitation, a new password, an
// address to check).
import { mount } from "svelte";
import "../../src/fonts/fonts.css";
import "../../src/lib/theme.css";
import { applyLook } from "../../src/lib/look";
import { LOOK } from "../link/look";
import Door from "./Door.svelte";

export function open(way: { google: boolean; mail: boolean; joins: boolean; terms: string }) {
  // Day or night, as the visitor's system has it.
  applyLook(LOOK);
  document.body.innerHTML = '<div id="door"></div>';
  mount(Door, { target: document.getElementById("door")!, props: { way } });
}
