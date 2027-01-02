<script lang="ts">
  import { flushSync } from "svelte";
  // The one line at the top: where one is (the play, its cards,
  // its characters) on the left, what is used while writing on the right,
  // in words. Every other command is under "Daha", a list with a
  // search; Alt alone opens it, as Ctrl+P does.
  import { api } from "./api";
  import { COMMANDS, type Act, type Command } from "./commands";
  import { touch } from "./pointer";

  let {
    tr,
    name,
    dirty,
    section,
    single,
    onTop,
    dark,
    notes,
    side,
    run,
    file,
    old,
    later = null,
    share,
    sharing,
  }: {
    tr: boolean;
    /// The play's; it goes back to the plays.
    name: string;
    dirty: boolean;
    section: "text" | "board" | "casting";
    /// Only the cursor's scene shows.
    single: boolean;
    /// The names stand above the speech.
    onTop: boolean;
    dark: boolean;
    /// New notes.
    notes: number;
    /// The panel open beside the page.
    side: string;
    run: (a: Act) => void;
    file: () => void;
    /// The play is in the old format, and may be put into the new one.
    old: boolean;
    /// What the new format can't do yet: not listed.
    later?: Set<string> | null;
    /// Opens who the play is shared with; none where it can't be.
    share?: (() => void) | null;
    sharing: boolean;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const said = (x: { tr: string; en: string }) => (tr ? x.tr : x.en);
  const key = (id: string) => run({ do: "key", id });

  /// Typst makes the PDF here, so XeLaTeX is another way to one.
  let typst = $state(false);
  void api.hasTypst().then((has) => (typst = has), () => {});

  let open = $state(false);
  let query = $state("");
  let box: HTMLInputElement | undefined = $state();
  let more: HTMLElement | undefined = $state();

  const plain = (s: string) => s.toLocaleLowerCase("tr");
  const shown = $derived(
    COMMANDS
      .map((t) => ({ ...t, commands: t.commands.filter((b) => (typst || !b.typst) && (old || !b.old) && !(b.act.do === "key" && later?.has(b.act.id)) && plain(said(b)).includes(plain(query.trim()))) }))
      .filter((t) => t.commands.length),
  );

  export function focusSearch(type = true) {
    open = true;
    query = "";
    if (!type) return;
    // At once: a letter typed before the next frame would go into the play.
    flushSync();
    box?.focus();
  }
  function press(b: Command) {
    open = false;
    run(b.act);
  }

  /// Alt pressed and nothing else yet: on its release the list opens.
  let altAlone = false;
  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Alt") {
      altAlone = !e.repeat;
      e.preventDefault();
      return;
    }
    altAlone = false;
    if (open && e.key === "Escape") {
      open = false;
      e.preventDefault();
      e.stopImmediatePropagation();
      key("text");
    }
  }
  function onkeyup(e: KeyboardEvent) {
    if (e.key === "Alt" && altAlone) {
      e.preventDefault();
      if (open) open = false;
      else focusSearch();
    }
    altAlone = false;
  }
</script>

<svelte:window {onkeydown} {onkeyup} onpointerdown={(e) => open && !more?.contains(e.target as Node) && (open = false)} />

<header class={["line", { open }]} data-tauri-drag-region="deep">
  <button class="play" data-tour="home" title={l("Bütün oyunlar", "All the plays")} onclick={() => key("home")}>{name}{dirty ? " *" : ""}</button>
  <nav class="places" aria-label={l("Oyunun bölümleri", "The play's parts")}>
    <button aria-current={section === "text"} onclick={() => key("text")}>{l("Metin", "Text")}</button>
    <button aria-current={section === "board"} onclick={() => section !== "board" && key("board")}>{l("Pano", "Board")}</button>
    <button data-tour="people" aria-current={section === "casting"} onclick={() => section !== "casting" && key("casting")}>{l("Karakterler", "Characters")}</button>
  </nav>
  <div class="tools">
    {#if section === "text"}
      <button aria-pressed={single} title="F4" onclick={() => key("focus")}>{l("Tek sahne", "One scene")}</button>
      <button aria-pressed={onTop} onclick={() => key("names")}>{l("Ad üstte", "Names above")}</button>
      <button aria-pressed={side === "look"} onclick={() => key("look")}>{l("Görünüm", "Look")}</button>
      <button title="Ctrl+F" onclick={() => key("find")}>{l("Bul", "Find")}</button>
      <button aria-pressed={side === "notes"} title="Ctrl+N" onclick={() => key("notes")}>{l("Notlar", "Notes")}{notes ? ` (${notes})` : ""}</button>
      <button data-tour="pdf" aria-pressed={side === "pdf"} title="F5" onclick={() => key("build")}>PDF</button>
    {/if}
    {#if share}<button data-tour="share" aria-pressed={sharing} onclick={share}>{l("Paylaş", "Share")}</button>{/if}
    <button title="F6" onclick={() => key("theme")}>{dark ? l("Gündüz", "Day") : l("Gece", "Night")}</button>
  </div>
  <div class="more" bind:this={more}>
    <button aria-expanded={open} title="Alt" onclick={() => (open ? (open = false) : focusSearch(!touch()))}>{l("Daha", "More")}</button>
    {#if open}
      <div class="all" data-tauri-drag-region="false" role="dialog" aria-label={l("Bütün komutlar", "Every command")}>
        <input
          bind:this={box}
          bind:value={query}
          placeholder={l("Komut ara", "Search commands")}
          onkeydown={(e) => {
            if (e.key !== "Enter" || !shown[0]) return;
            // The command puts the cursor back in the play: the key stays here.
            e.preventDefault();
            press(shown[0].commands[0]);
          }}
        />
        <div class="lists">
          {#each shown as t (t.en)}
            <section>
              <h2>{said(t)}</h2>
              {#each t.commands as b, i (i)}
                <button onclick={() => press(b)}><span>{said(b)}</span><kbd>{b.key}</kbd></button>
              {/each}
            </section>
          {:else}
            <p>{l("Böyle bir komut yok.", "No such command.")}</p>
          {/each}
        </div>
        <footer>
          <button onclick={() => ((open = false), file())}>{l("Oyunun bilgisi", "About the play")}</button>
        </footer>
      </div>
    {/if}
  </div>
</header>

<style>
  .line {
    position: relative;
    z-index: 20;
    display: flex;
    flex: none;
    gap: 20px;
    height: 48px;
    padding: 0 calc(20px + var(--window-buttons, 0px)) 0 20px;
    font: 15px var(--sans);
    white-space: nowrap;
    background: var(--page);
    border-bottom: 1px solid var(--chrome-line);
  }
  /* Over the editor's own panels too: Find is one, at 300. */
  .line.open {
    z-index: 400;
  }
  button {
    padding: 0;
    color: var(--chrome-muted);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    color: var(--chrome-fg);
  }
  .play {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 264px;
    overflow: hidden;
    color: var(--chrome-fg);
    font-weight: 700;
    text-overflow: ellipsis;
  }
  .places,
  .tools {
    display: flex;
    gap: 20px;
  }
  .tools {
    margin-left: auto;
  }
  [aria-current="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: inset 0 -4px var(--mark);
  }
  [aria-pressed="true"],
  [aria-expanded="true"] {
    color: var(--chrome-fg);
    box-shadow: inset 0 -4px var(--chrome-fg);
  }
  .more {
    display: flex;
  }
  .all {
    position: absolute;
    top: 100%;
    right: 0;
    display: flex;
    flex-direction: column;
    width: min(1000px, 100vw);
    max-height: calc(100vh - 90px);
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  .all input {
    padding: 14px 20px;
    color: var(--chrome-fg);
    font-size: 19px;
    background: none;
    border: 0;
    border-bottom: 1px solid var(--chrome-line);
    outline: none;
    user-select: text;
  }
  .lists {
    padding: 16px 20px;
    overflow: auto;
    columns: 220px;
    column-gap: 28px;
  }
  section {
    margin-bottom: 20px;
  }
  h2 {
    margin: 0 0 4px;
    font-size: 15px;
    break-after: avoid;
  }
  section button {
    display: flex;
    gap: 12px;
    justify-content: space-between;
    width: 100%;
    padding: 4px 0;
    break-inside: avoid;
  }
  section button:hover:not(:disabled),
  section button:focus-visible {
    text-decoration: underline;
  }
  section button:disabled {
    opacity: 0.5;
  }
  kbd {
    font: 13px var(--sans);
  }
  footer {
    display: flex;
    gap: 24px;
    padding: 12px 20px;
    border-top: 1px solid var(--chrome-line);
  }
  @media (pointer: coarse) {
    section button {
      align-items: center;
      min-height: 40px;
    }
  }
  /* On a phone the writing's words go under the thumb. */
  @media (max-width: 900px) {
    .line {
      gap: 16px;
      padding: 0 calc(14px + var(--window-buttons, 0px)) 0 14px;
    }
    .tools {
      position: fixed;
      inset: auto 0 0;
      z-index: 20;
      justify-content: space-between;
      height: 44px;
      padding: 0 14px;
      overflow-x: auto;
      background: var(--page);
      border-top: 1px solid var(--chrome-line);
    }
    .places {
      gap: 16px;
      margin-left: auto;
    }
    .all {
      position: fixed;
      inset: 48px 0 0;
      width: auto;
      max-height: none;
      border-width: 1px 0 0;
    }
  }
</style>
