// What Dactile is, for someone who comes to the site and is not signed in.
import { mount } from "svelte";
import "../../src/fonts/fonts.css";
import "../../src/lib/theme.css";
import { applyLook } from "../../src/lib/look";
import { LOOK } from "../link/look";
import Intro from "./Intro.svelte";

export function open(way: { joins: boolean; terms: string }) {
  // Day always: the page comes out of the night into a lit sheet.
  applyLook({ ...LOOK, tone: "day" });
  document.body.innerHTML = '<div id="intro"></div>';
  mount(Intro, { target: document.getElementById("intro")!, props: { way } });
}
