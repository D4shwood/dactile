<script lang="ts">
  // The page the play is written on: the editor's place, a sheet on a desk
  // (or the text across the window), and how the play's text looks there.
  import type { Snippet } from "svelte";

  let {
    host = $bindable(),
    desk = $bindable(),
    band = $bindable(),
    dakt,
    bandLook,
    gone,
    plain,
    source,
    numbers,
    typewriter,
    sceneAlign,
    zoom,
    onwheel,
    onclick,
    onmouseup,
    foot,
  }: {
    host?: HTMLDivElement;
    /// What scrolls, and the typewriter's band behind it (band.ts).
    desk?: HTMLDivElement;
    band?: HTMLDivElement;
    /// The new format's page (dakt.css).
    dakt: boolean;
    bandLook: string;
    gone: boolean;
    plain: boolean;
    source: boolean;
    numbers: boolean;
    typewriter: boolean;
    sceneAlign: string;
    zoom: number;
    onwheel: (e: WheelEvent) => void;
    onclick: (e: MouseEvent) => void;
    onmouseup: (e: MouseEvent) => void;
    /// Under the text.
    foot?: Snippet;
  } = $props();
</script>

{#if typewriter}<div class="ground"></div><div bind:this={band} class={["band", bandLook, { gone }]} aria-hidden="true"><i></i></div>{/if}
<div bind:this={desk} class={["desk", { gone, plain, typewriter }]} {onwheel}>
  <div class={["page", { source, nonums: !numbers, typewriter, dakt }]} data-scene-align={sceneAlign} style={`--z: ${zoom / 100}`}>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div bind:this={host} {onclick} {onmouseup}></div>
    {@render foot?.()}
  </div>
</div>

<style>
  :global(.cm-panels.cm-panels-top) {
    position: relative;
    border: 0 !important;
    background: transparent !important;
  }
  .desk {
    position: absolute;
    inset: 0;
    overflow: auto;
    background: var(--desk);
    padding: 28px 0 80px;
  }
  /* The typewriter's band: it stays, and the paper moves under it. */
  .band {
    position: absolute;
    top: 50%;
    left: 0;
    right: 0;
    z-index: 0;
    transform: translateY(-50%);
    box-sizing: border-box;
    transition: height 0.15s ease-out;
    pointer-events: none;
  }
  .ground {
    position: absolute;
    inset: 0;
    background: var(--page);
  }
  .band:is(.grey, .ruler) {
    background: color-mix(in srgb, var(--fg) 7%, var(--page));
  }
  .band.lines {
    border: solid color-mix(in srgb, var(--fg) 30%, var(--page));
    border-width: 1px 0;
  }
  .band.ruler {
    border-bottom: 1px solid color-mix(in srgb, var(--fg) 35%, var(--page));
  }
  .band i {
    display: none;
  }
  .band.ruler i {
    display: block;
    position: absolute;
    left: var(--from, 0);
    right: var(--to, 0);
    bottom: -6px;
    height: 5px;
    background: repeating-linear-gradient(90deg, color-mix(in srgb, var(--fg) 35%, var(--page)) 0 1px, transparent 1px 40px);
  }
  .band.gone {
    visibility: hidden;
  }
  :global(:root[data-screen="new"]) .desk.typewriter,
  :global(:root[data-screen="new"]) .desk.typewriter .page {
    background: transparent;
  }
  /* The first line and the last reach the middle too. */
  :global(:root[data-screen="new"]) .desk.typewriter .page {
    padding-top: 50vh;
    padding-bottom: 50vh;
  }
  :global(:root[data-animations="off"]) .band {
    transition: none;
  }
  .desk.gone {
    visibility: hidden;
  }
  .desk.plain {
    background: var(--page);
    padding-top: 0;
  }
  .desk.plain .page {
    box-shadow: none;
    width: auto;
    max-width: calc((var(--page-width) + 8) * 1em * var(--z));
    min-height: 0;
  }
  .page {
    --z: 1;
    width: calc(var(--page-width) * 1em * var(--z));
    max-width: calc(100% - 32px);
    margin: 0 auto;
    background: var(--page);
    color: var(--fg);
    box-shadow:
      0 1px 2px rgba(0, 0, 0, 0.12),
      0 6px 24px rgba(0, 0, 0, 0.14);
    padding: calc(3.2em * var(--z)) calc(3.6em * var(--z));
    font-size: calc(var(--page-size) * var(--z));
    min-height: calc(62em * var(--z));
    user-select: text;
  }
  /* ---- the page's text ---- */
  .page :global(.cm-editor) {
    background: transparent;
    font-family: var(--page-font);
    font-size: 1em;
    line-height: var(--line-spacing);
  }
  .page :global(.cm-scroller) {
    font-family: var(--page-font);
    line-height: var(--line-spacing);
  }
  .page :global(.cm-editor.cm-focused) {
    outline: none;
  }
  .page :global(.cm-content) {
    padding: 0;
  }
  /* `drawSelection` blinks the layer around it. */
  .page :global(.cm-cursor) {
    border-left: 2px solid var(--accent-ink);
  }
  .page :global(.cm-selectionBackground),
  .page :global(.cm-focused .cm-selectionBackground) {
    background: var(--selection) !important;
  }
  .page :global(.cm-line) {
    padding: 0;
  }
  /* The PDF's draft line number, in the page's margin as the class sets it. */
  .page :global(.cm-line[data-n]) {
    position: relative;
  }
  /* The scroller reaches into the page's margin, so the numbers there show;
     the text stays where it was. */
  .page:not(.source) :global(.cm-scroller) {
    margin-left: -3em;
    padding-left: 3em;
  }
  .page :global(.cm-line[data-n])::before {
    content: attr(data-n);
    position: absolute;
    right: calc(100% + 1em);
    top: 0.5em;
    font-family: var(--mono);
    font-size: 0.62em;
    font-style: normal;
    font-weight: normal;
    letter-spacing: 0;
    line-height: 1;
    text-indent: 0;
    color: var(--muted);
    white-space: nowrap;
  }
  .page :global(.cm-gutters) {
    background: transparent;
    border: 0;
    color: var(--muted);
  }
  .page :global(.cm-nums .cm-gutterElement) {
    font-family: var(--mono);
    font-size: 0.7em;
    padding: 0.25em 1em 0 0;
    text-align: right;
  }
  .page:not(.source) :global(.cm-gutters),
  .page.nonums :global(.cm-gutters) {
    display: none;
  }
  /* No line and no widget of its own line has a margin above or below: the
     editor doesn't see it, and takes every place under it for one higher up
     (End then goes to the next line). Padding it sees. */
  .page :global(.cm-b-line) {
    padding-left: 8.5em;
    text-indent: -8.5em;
    padding-bottom: 0.15em;
  }
  .page :global(.cm-c-name) {
    display: inline-block;
    width: 8.5em;
    text-indent: 0;
    font-family: var(--sans);
    font-size: 0.82em;
    font-weight: 600;
    letter-spacing: 0.04em;
    color: var(--name-ref);
    vertical-align: baseline;
  }
  .page :global(.cm-c-star) {
    color: var(--star);
    font-weight: 800;
  }
  /* Each character in their own colour, when the settings say so. */
  :global(:root[data-who="on"]) .page :global(.cm-b-line .cm-c-name) {
    color: var(--who, var(--name-ref));
  }
  .page :global(.cm-c-ref) {
    font-variant: small-caps;
    color: var(--name-ref);
  }
  .page :global(.cm-b-direction),
  .page :global(.cm-m-dir),
  .page :global(.cm-c-dir) {
    font-style: italic;
    color: var(--muted);
  }
  .page :global(.cm-b-stage) {
    text-align: center;
    font-style: italic;
    padding: 0 3em;
  }
  .page :global(.cm-b-middir) {
    text-align: right;
    font-style: italic;
    color: var(--muted);
  }
  .page :global(.cm-b-act),
  .page :global(.cm-b-scene),
  .page :global(.cm-b-section),
  .page :global(.cm-b-page) {
    text-align: center;
  }
  .page :global(.cm-c-act) {
    display: inline-block;
    white-space: pre-line;
    margin: 1.6em 0 0.8em;
    font-family: var(--sans);
    font-weight: 700;
    letter-spacing: 0.16em;
    color: var(--heading);
    font-size: 1.15em;
  }
  .page :global(.cm-c-scene) {
    display: inline-block;
    white-space: pre-line;
    margin: 1.1em 0 0.5em;
    font-family: var(--sans);
    font-weight: 600;
    color: var(--heading);
    font-size: 0.95em;
    line-height: 1.6;
  }
  .page :global(.cm-c-section) {
    display: inline-block;
    margin: 1.2em 0 0.4em;
    font-family: var(--sans);
    font-weight: 700;
    letter-spacing: 0.15em;
    color: var(--heading);
  }
  .page :global(.cm-c-faint),
  .page :global(.cm-b-comment),
  .page :global(.cm-m-raw) {
    color: var(--faint);
  }
  .page :global(.cm-b-comment) {
    font-family: var(--mono);
    font-size: 0.8em;
  }
  .page :global(.cm-m-under) {
    text-decoration: underline;
  }
  .page :global(.cm-m-em) {
    font-style: italic;
  }
  .page :global(.cm-m-strong) {
    font-weight: 700;
  }
  .page :global(.cm-m-sc) {
    font-variant-caps: small-caps;
  }
  .page :global(.cm-m-sup),
  .page :global(.cm-m-sub) {
    font-size: 0.7em;
    line-height: 0;
    vertical-align: super;
  }
  .page :global(.cm-m-sub) {
    vertical-align: sub;
  }
  .page :global(.cm-c-verse) {
    color: var(--faint);
    font-size: 0.8em;
  }
  .page :global(.cm-b-unknown) {
    color: var(--warn);
  }
  .page.source :global(.cm-line) {
    font-family: var(--mono);
    font-size: 0.82em;
    text-indent: 0;
    padding-left: 0;
    text-align: left;
    font-style: normal;
    color: var(--fg);
  }
  /* A line that is a command, or not yet anything else: the page's own
     letters. A macro's name and braces are faint wherever they show. */
  .page:not(.source) :global(:is(.cm-raw, .cm-b-raw)) {
    text-indent: 0;
    text-align: left;
    font-style: normal;
  }
  .page:not(.source) :global(.cm-b-raw),
  .page:not(.source) :global(.cm-code) {
    color: var(--muted);
  }
  .page:not(.source) :global(.cm-code) {
    font-size: 0.85em;
    font-weight: 400;
    font-style: normal;
    letter-spacing: 0;
  }
  /* A heading with the cursor in it: its words as they will stand. */
  .page:not(.source) :global(.cm-head) {
    font-family: var(--sans);
    color: var(--heading);
    text-indent: 0;
  }
  .page:not(.source) :global(.cm-head-words) {
    font-weight: 600;
  }
  .page:not(.source) :global(.cm-head[data-cast])::after {
    content: attr(data-cast);
    display: block;
  }
  .page :global(.cm-note) {
    text-decoration: underline wavy color-mix(in srgb, var(--claret) 70%, transparent);
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .page :global(.cm-note-dot) {
    position: relative;
    display: inline-block;
    width: 0;
    height: 1em;
    vertical-align: top;
  }
  .page :global(.cm-note-dot)::before {
    content: "";
    position: absolute;
    top: 0.55em;
    left: -1.3em;
    width: 0.55em;
    height: 0.55em;
    border-radius: 50%;
    background: var(--claret);
    cursor: pointer;
  }
  .page :global(.cm-note-dot.done)::before {
    background: var(--faint);
    opacity: 0.6;
  }
  .page :global(.cm-note-done) {
    text-decoration-style: dotted;
    text-decoration-color: var(--faint);
  }
  .page :global(.cm-note-picked) {
    background: color-mix(in srgb, var(--claret) 18%, transparent);
  }
  /* The new look: a quiet line under what a note is about, and the marker
     on the one picked. */
  :global(:root[data-screen="new"]) .page :global(.cm-note) {
    text-decoration: underline 1px var(--muted);
  }
  :global(:root[data-screen="new"]) .page :global(.cm-note-picked) {
    background: var(--marker);
  }
  /* The cover is no sheet here: it is said from the page's edge like a
     scene, and the cast stands as in the scenes, names in the margin. */
  :global(:root[data-screen="new"]) .page {
    --edge: 8.5em;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover) {
    padding: 4em 0 1em;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover)::after,
  :global(:root[data-screen="new"]) .page :global(.cm-cover-hint) {
    display: none;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-box) {
    width: auto;
    margin: 0;
    padding-left: var(--edge);
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-sheet) {
    display: block;
    aspect-ratio: auto;
    padding: 0;
    font-size: 1em;
    line-height: 1.3;
    border: 0;
    box-shadow: none;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-part) {
    text-align: left;
    outline: none;
    scroll-margin: 80px 0;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-foot) {
    margin-top: 1.6em;
    color: var(--muted);
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-head) {
    display: block;
    margin: 3em 0 0.6em;
    padding-left: var(--edge);
    color: var(--muted);
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-cast) {
    padding: 0;
    font-size: 1em;
    outline: none;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-cast li) {
    display: grid;
    grid-template-columns: var(--edge) minmax(0, 1fr);
    gap: 0;
    align-items: baseline;
    margin: 0;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-cast li > span)::before {
    content: none;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-cast li > :first-child) {
    padding-right: 1.15em;
    font-weight: 700;
    text-align: right;
    overflow-wrap: anywhere;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-name) {
    font-size: 0.82em;
  }
  /* A group: the brace in the gap between its names and what they are. */
  :global(:root[data-screen="new"]) .page :global(.cm-cover-cast .cm-cover-group) {
    position: relative;
    align-items: center;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-brace-box) {
    position: absolute;
    top: 0.2em;
    bottom: 0.2em;
    left: calc(var(--edge) - 0.9em);
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-group-name) {
    align-self: center;
    padding: 0;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cover-text:hover) {
    text-decoration: underline;
    text-decoration-color: var(--faint);
    text-underline-offset: 4px;
  }
  /* What is being changed, marked like the line being written. */
  :global(:root[data-screen="new"]) .page :global(:is(.cm-cover-part.picked .cm-cover-text, .cm-cover-text.marked)) {
    background: var(--marker);
    box-shadow:
      0.25em 0 var(--marker),
      -0.25em 0 var(--marker);
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
  }
  /* A foreword and the like: from the same edge, headed like a scene. */
  :global(:root[data-screen="new"]) .page:not(.source) :global(:is(.cm-b-section, .cm-b-prose):not(.cm-raw)) {
    padding-left: var(--edge);
    text-align: left;
    text-indent: 0;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-c-section) {
    margin: 1em 0 0.5em;
    font-size: 1.45em;
    font-weight: 700;
    line-height: 1.25;
    letter-spacing: 0;
    text-align: left;
  }
  /* `\maketitle` and `\kisiler`, under the cover that shows both. */
  :global(:root[data-screen="new"]) .page :global(.cm-c-front:not(:hover)) {
    opacity: 0;
  }
  /* The font's own small capitals have no ğ. */
  :global(:root[data-screen="new"]) .page :global(:is(.cm-c-ref, .cm-m-sc)) {
    font-size: 0.86em;
    font-variant: normal;
    text-transform: uppercase;
  }
  @media (max-width: 900px) {
    :global(:root[data-screen="new"]) .page :global(.cm-cover-part) {
      scroll-margin-bottom: 60vh;
    }
  }
  @media (max-width: 720px) {
    :global(:root[data-screen="new"]) .page {
      --edge: 5em;
    }
    :global(:root[data-screen="new"]) .page :global(.cm-cover) {
      padding-top: 1.5em;
    }
    :global(:root[data-screen="new"]) .page :global(.cm-cover-cast li > :first-child) {
      padding-right: 0.8em;
    }
    :global(:root[data-screen="new"]) .page :global(.cm-cover-name) {
      font-size: 0.7em;
    }
  }
  /* The dot clear of the line's number. */
  :global(:root[data-screen="new"]) .page:not(.nonums) :global(.cm-note-dot)::before {
    left: -2.7em;
    background: var(--muted);
  }
  .page :global(.cm-folded) {
    position: relative;
    padding: 0.6em calc(0.6em + 2px);
    color: var(--faint);
    font-style: italic;
    cursor: pointer;
  }
  .page :global(.cm-folded)::before {
    content: "";
    position: absolute;
    inset: 0.4em auto 0.4em 0;
    border-left: 2px solid var(--accent-ink);
  }
  .page :global(.cm-folded:hover) {
    color: var(--accent-ink);
  }
  .page :global(.cm-dimmed .cm-line:not(.cm-here)),
  .page :global(.cm-dimmed .cm-cover) {
    opacity: 0.32;
    transition: opacity 0.15s;
  }
  .page[data-scene-align="left"] :global(.cm-b-scene) {
    text-align: left;
  }
  .page[data-scene-align="right"] :global(.cm-b-scene) {
    text-align: right;
  }
  .page :global(.cm-summary) {
    position: relative;
    top: -0.4em;
    margin: 0 auto;
    padding-bottom: 0.4em;
    max-width: 80%;
    text-align: center;
    font-style: italic;
    font-size: 0.9em;
    color: var(--faint);
  }
  .page :global(.cm-misspelt) {
    text-decoration: underline wavy var(--danger);
    text-decoration-skip-ink: none;
    text-underline-offset: 3px;
  }
  :global(.dactile-menu.cm-tooltip) {
    background: var(--chrome);
    color: var(--chrome-fg);
    border: 1px solid var(--chrome-line);
    border-radius: 6px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
    overflow: hidden;
    font-family: var(--sans, system-ui);
  }
  :global(.dactile-menu.cm-tooltip-autocomplete > ul) {
    max-height: 18em;
    min-width: 320px;
    font-family: inherit;
  }
  :global(.dactile-menu.cm-tooltip-autocomplete > ul > li) {
    padding: 3px 10px;
    line-height: 1.5;
  }
  :global(.dactile-menu.cm-tooltip-autocomplete > ul > li[aria-selected]) {
    background: var(--claret);
    color: var(--on-claret);
  }
  :global(.dactile-menu .cm-completionLabel) {
    font-family: var(--mono);
    font-size: 13px;
    font-weight: 600;
  }
  :global(.dactile-menu .cm-completionDetail) {
    margin-left: 1em;
    font-family: system-ui, sans-serif;
    font-style: normal;
    font-size: 12.5px;
    opacity: 0.75;
  }
  :global(.dactile-menu completion-section) {
    display: block;
    padding: 4px 10px 2px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--chrome-muted);
    border-bottom: 0;
  }
  :global(.spell-menu) {
    position: fixed;
    z-index: 50;
    min-width: 180px;
    padding: 4px;
    display: flex;
    flex-direction: column;
    background: var(--chrome);
    color: var(--chrome-fg);
    border: 1px solid var(--chrome-line);
    border-radius: 6px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
    font-size: 13px;
  }
  :global(.spell-menu button) {
    text-align: left;
    background: none;
    border: 0;
    padding: 5px 10px;
    border-radius: 4px;
    cursor: pointer;
    color: inherit;
  }
  :global(.spell-menu button:hover),
  :global(.spell-menu button:focus) {
    background: var(--chrome-2);
    outline: none;
  }
  :global(.spell-menu .spell-sugg) {
    font-family: var(--serif);
    font-size: 14px;
    font-weight: 600;
  }
  :global(.spell-menu .spell-learn) {
    color: var(--accent-ink);
  }
  :global(.spell-menu hr) {
    border: 0;
    border-top: 1px solid var(--chrome-line);
    margin: 3px 0;
  }
  :global(.spell-quiet) {
    padding: 5px 10px;
    color: var(--chrome-muted);
  }
  .page :global(.cm-chip) {
    cursor: pointer;
  }
  .page :global(.cm-cover) {
    position: relative;
    padding: 1.5em 0 calc(3.5em + 1px);
    cursor: pointer;
  }
  .page :global(.cm-cover)::after {
    content: "";
    position: absolute;
    inset: auto 0 1.5em;
    border-bottom: 1px solid var(--faint);
  }
  /* The cover's sheet, as the class prints it: A4, a share of the page. */
  .page :global(.cm-cover-box) {
    width: min(100%, 26em);
    margin: 0 auto 1.5em;
    container-type: inline-size;
  }
  .page :global(.cm-cover-sheet) {
    display: flex;
    flex-direction: column;
    aspect-ratio: 210 / 297;
    padding: calc(100cqw * 0.16) calc(100cqw * 0.15) calc(100cqw * 0.12);
    font-size: calc(100cqw * 12 / 595.3);
    line-height: 1.2;
    background: var(--page);
    border: 1px solid var(--faint);
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.12);
  }
  /* The class's \vspace*{\fill} and \vfill: the middle stands mid-sheet. */
  .page :global(.cm-cover-middle) {
    margin: auto 0;
  }
  .page :global(.cm-cover-small) {
    font-size: 0.8em;
  }
  .page :global(.cm-cover-head) {
    display: none;
  }
  .page :global(li > span:not(:empty) + span:not(:empty))::before {
    content: " — ";
  }
  .page :global(.cm-cover-part) {
    text-align: var(--align);
    border-radius: 2px;
    outline: 1px dashed transparent;
    outline-offset: 2px;
  }
  .page :global(.cm-cover-part:hover),
  .page :global(.cm-cover-cast:hover) {
    outline-color: var(--faint);
  }
  .page :global(.cm-cover-part.picked),
  .page :global(.cm-cover-cast.picked) {
    outline: 1.5px solid var(--accent-ink);
  }
  .page :global(.cm-cover-part.empty) {
    opacity: 0.4;
  }
  .page :global(.cm-cover-cast) {
    border-radius: 2px;
    outline: 1px dashed transparent;
    outline-offset: 4px;
    list-style: none;
    padding: 0 2em;
    text-align: left;
    margin: 0;
    font-size: 0.9em;
    line-height: 1.6;
  }
  .page :global(.cm-cover-group) {
    display: flex;
    justify-content: flex-start;
    align-items: stretch;
    gap: 0.4em;
    margin: 0.3em 0;
  }
  .page :global(.cm-cover-members) {
    text-align: left;
  }
  .page :global(.cm-cover-brace-box) {
    position: relative;
    width: 0.6em;
    flex: none;
  }
  .page :global(.cm-cover-brace) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
  }
  .page :global(.cm-cover-group-name) {
    align-self: center;
    padding-left: 0.4em;
  }
  .page :global(.cm-cover-hint) {
    margin-top: 1em;
    text-align: center;
    font: 11px var(--sans);
    color: var(--faint);
  }
  /* ---- the new look (look.ts): no sheet on a desk, all that is said from
     one straight edge, the names in the margin before it ---- */
  :global(:root[data-screen="new"]) .desk {
    padding-top: 12px;
    background: var(--page);
  }
  /* Room under the last line: it is written in the middle of the window, and
     what goes from under it doesn't pull the page down. */
  :global(:root[data-screen="new"]) .page {
    box-shadow: none;
    padding-bottom: 45vh;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-cursor) {
    border-left-color: var(--fg);
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-c-name) {
    padding-right: 1.4em;
    box-sizing: border-box;
    text-align: right;
    font-weight: 700;
    letter-spacing: 0;
    width: calc(8.5em / 0.82);
    /* The space after the command stands in the margin, not before the speech. */
    margin-right: -0.32em;
  }
  /* An empty line, and what was typed a moment ago: at the edge where the
     words will stand, so the cursor doesn't jump there with the first one. */
  :global(:root[data-screen="new"]) .page:not(.source) :global(:is(.cm-line:not([class*="cm-b-"], [class*="cm-d-"]), .cm-b-blank, .cm-b-prose)) {
    padding-left: 8.5em;
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-line.cm-empty) {
    text-indent: 0;
  }
  /* A line shown as it is typed keeps to the speech's edge; a name, to the
     margin it will stand in. */
  :global(:root[data-screen="new"]) .page:not(.source) :global(:is(.cm-raw, .cm-b-raw, .cm-head)) {
    padding-left: 8.5em;
  }
  :global(:root[data-screen="new"][data-names="side"]) .page:not(.source) :global(.cm-raw.cm-naming) {
    width: 7.35em;
    padding-left: 0;
    text-align: right;
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-head-scene) {
    padding-top: 1.45em;
    padding-bottom: 0.72em;
    line-height: 1.25;
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-head-act) {
    padding-top: 1.4em;
    color: var(--muted);
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-head-scene .cm-head-words),
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-head-scene[data-cast])::after {
    font-size: 1.45em;
    font-weight: 700;
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-head-act .cm-head-words) {
    font-weight: 400;
  }
  :global(:root[data-screen="new"]) .page:not(.source) :global(:is(.cm-b-direction, .cm-b-stage, .cm-b-middir, .cm-b-act, .cm-b-scene):not(.cm-raw)) {
    padding-left: 8.5em;
    padding-right: 0;
    text-align: left;
    text-indent: 0;
  }
  /* A direction's parentheses stand over the marker beside them, and an
     empty one has room for the cursor. */
  .page :global(.cm-c-dir) {
    position: relative;
  }
  .page :global(.cm-c-opens) {
    margin-right: 0.3em;
  }
  .page :global(.cm-c-closes) {
    margin-left: 0.3em;
  }
  /* What the rehearsal asks for, under the line it is asked for on. */
  .page :global(.cm-asked) {
    max-width: calc(8.5em / 0.88 + 30em);
    box-sizing: border-box;
    padding: 0.5em 0 1.5em calc(8.5em / 0.88);
    color: var(--muted);
    font: 0.88em/1.5 var(--sans);
    cursor: default;
    user-select: none;
  }
  .page :global(.cm-asked :is(b, button)) {
    color: var(--fg);
  }
  .page :global(.cm-asked button) {
    padding: 0;
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .page :global(.cm-asked button:focus-visible) {
    outline: 2px solid var(--fg);
    outline-offset: 2px;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-c-act) {
    margin: 1.4em 0 0;
    font-size: 1em;
    font-weight: 400;
    letter-spacing: 0;
    color: var(--muted);
  }
  :global(:root[data-screen="new"]) .page :global(.cm-c-scene) {
    margin: 1em 0 0.5em;
    font-size: 1.45em;
    font-weight: 700;
    line-height: 1.25;
  }
  :global(:root[data-screen="new"]) .page :global(.cm-summary) {
    max-width: none;
    margin: 0;
    padding-left: calc(8.5em / 0.9);
    text-align: left;
    color: var(--muted);
  }
  :global(:root[data-screen="new"][data-names="top"]) .page:not(.source) :global(.cm-b-line) {
    text-indent: 0;
  }
  :global(:root[data-screen="new"][data-names="top"]) .page:not(.source) :global(.cm-c-name) {
    /* Room for the space after the command: the speech starts at the edge. */
    width: calc(100% - 0.6em);
    margin: 0;
    padding: 0.4em 0 0;
    text-align: left;
  }
  @media (max-width: 720px) {
    :global(:root[data-screen="new"]) .page {
      width: auto;
      max-width: none;
      padding: 1em 14px;
    }
    :global(:root[data-screen="new"]) .page :global(.cm-line[data-n])::before {
      content: none;
    }
    :global(:root[data-screen="new"]) .page:not(.source) :global(.cm-b-line) {
      padding-left: 5em;
      text-indent: -5em;
    }
    :global(:root[data-screen="new"][data-names="top"]) .page:not(.source) :global(.cm-b-line) {
      text-indent: 0;
    }
    :global(:root[data-screen="new"]) .page:not(.source) :global(:is(.cm-raw, .cm-b-raw, .cm-head, .cm-line:not([class*="cm-b-"], [class*="cm-d-"]), .cm-b-blank, .cm-b-prose)) {
      padding-left: 5em;
    }
    :global(:root[data-screen="new"][data-names="side"]) .page:not(.source) :global(.cm-raw.cm-naming) {
      width: 4.4em;
    }
    .page :global(.cm-asked) {
      padding-left: calc(5em / 0.88);
    }
    :global(:root[data-screen="new"][data-names="side"]) .page:not(.source) :global(.cm-c-name) {
      width: calc(5em / 0.7);
      padding-right: 0.8em;
      font-size: 0.7em;
      overflow-wrap: anywhere;
    }
    :global(:root[data-screen="new"]) .page:not(.source) :global(:is(.cm-b-direction, .cm-b-stage, .cm-b-middir, .cm-b-act, .cm-b-scene):not(.cm-raw)) {
      padding-left: 5em;
    }
  }
  .page :global(.cm-panels) {
    background: var(--chrome);
    color: var(--chrome-fg);
    font-family: var(--sans);
  }
</style>
