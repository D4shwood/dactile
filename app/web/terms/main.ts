// The text on privacy and use, mounted where the app would be: for whoever
// opens it, signed in or not.
import { mount } from "svelte";
import "../../src/lib/theme.css";
import { applyLook } from "../../src/lib/look";
import { LOOK } from "../link/look";
import Terms from "./Terms.svelte";

export function open() {
  applyLook(LOOK);
  document.body.innerHTML = '<div id="terms"></div>';
  mount(Terms, { target: document.getElementById("terms")! });
}
