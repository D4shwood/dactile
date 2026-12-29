<script lang="ts">
  // The notes, in the page's margin: each beside the line it is
  // about, going up and down with the page. The one picked stands at its
  // line and the others make room. Done and archived ones, and all of them
  // on a phone, are a plain list.
  import { untrack } from "svelte";
  import type { EditorView } from "@codemirror/view";
  import { takesFocus } from "./focusing";
  import { touch } from "./pointer";
  import { focus } from "./focus";
  import { ask } from "./asking.svelte";
  import { fixable, noteKeys } from "./noteKeys";
  import type { NoteCard } from "./api";

  let {
    tr,
    play,
    cards,
    picked,
    authors,
    draft = $bindable(),
    pasting = $bindable(),
    me = $bindable(),
    signedIn = false,
    reader = false,
    looks = false,
    pick,
    unpick,
    set,
    setMany,
    add,
    reply,
    fix,
    fixMany,
    back,
    paste,
    fromFile,
    close,
  }: {
    tr: boolean;
    /// The play's page.
    play: () => EditorView;
    cards: NoteCard[];
    picked: number | null;
    authors: string[];
    /// A new note being written: its text, or null.
    draft: string | null;
    /// A reply being pasted: its text, or null.
    pasting: string | null;
    me: string;
    /// On a site, signed in: the notes are `me`'s, no name to type.
    signedIn?: boolean;
    /// One who only reads the play: notes and replies, and deleting their own.
    reader?: boolean;
    /// One who leaves no notes either.
    looks?: boolean;
    pick: (i: number) => void;
    unpick: () => void;
    set: (i: number, state: string) => void;
    setMany: (ids: string[], state: string) => Promise<void>;
    add: (author: string, body: string) => void;
    reply: (i: number, author: string, text: string) => void;
    fix: (i: number) => void;
    fixMany: (which: number[]) => void;
    /// To the text, from the notes.
    back: () => void;
    paste: (text: string, author: string) => void;
    fromFile: () => void;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const view = untrack(() => play());
  let show = $state<"open" | "all" | "archive">("open");
  let replying = $state<number | null>(null);
  let replyText = $state("");
  let pasteFrom = $state("");
  /// The picked note's seldom used deeds show.
  let more = $state(false);
  const mayDelete = (c: NoteCard) => !looks && (!reader || (signedIn && c.author === me));

  let narrow = $state(false);
  $effect(() => {
    const phone = matchMedia("(max-width: 900px)");
    const read = () => (narrow = phone.matches);
    read();
    phone.addEventListener("change", read);
    return () => phone.removeEventListener("change", read);
  });
  const beside = $derived(show === "open" && !narrow);

  const open = $derived(cards.filter((c) => !c.archived && c.state === "open"));
  /// The open notes with a line on show; the others wait in the lists.
  let placed = $state<number[]>([]);
  const shown = $derived.by(() => {
    if (show === "archive") return cards.filter((c) => c.archived);
    if (show === "all") return cards.filter((c) => !c.archived);
    if (!beside) return open;
    return open.filter((c) => placed.includes(c.i)).sort((a, b) => a.from! - b.from! || a.i - b.i);
  });
  const away = $derived(beside ? open.length - shown.length : 0);
  const fixes = $derived(fixable(show === "open" ? open : shown));

  // ----------------------------------------------------- beside its line

  const GAP = 8;
  const DRAFT = -1;
  /// Where each stands, from the top of the page.
  let tops = $state<Record<number, number>>({});
  /// How far the page has gone up, in this column.
  let scrolled = $state(0);
  let column: HTMLElement | undefined = $state();
  const boxes = new Map<number, HTMLElement>();

  /// Hidden with its scene, when one scene shows alone.
  function hidden(from: number) {
    let is = false;
    view.state.field(focus, false)?.deco.between(from, from, (a, b) => {
      if (a <= from && b > from && b > a + 1) is = true;
    });
    return is;
  }
  /// The top of the line at `pos`, from the page's top.
  const lineTop = (pos: number) => view.lineBlockAt(Math.min(pos, view.state.doc.length)).top * view.scaleY;

  /// What the page scrolls in.
  function scroller() {
    let box: HTMLElement | null = view.contentDOM.parentElement;
    while (box && !(box.scrollHeight > box.clientHeight && /auto|scroll/.test(getComputedStyle(box).overflowY))) box = box.parentElement;
    return box;
  }

  function follow() {
    if (column) scrolled = view.documentTop - column.getBoundingClientRect().top;
  }
  /// The furthest down a note can stand and still be scrolled to.
  function bottom() {
    const box = scroller();
    return box ? box.getBoundingClientRect().top - box.scrollTop + box.scrollHeight - view.documentTop - GAP : Infinity;
  }
  function place() {
    if (!beside || !column) return;
    follow();
    const here = open.filter((c) => c.from !== null && !hidden(c.from));
    const ids = here.map((c) => c.i);
    if (ids.length !== placed.length || ids.some((x, k) => x !== placed[k])) placed = ids;
    const list = here.map((c) => ({ i: c.i, want: lineTop(c.from!) }));
    if (draft !== null) list.push({ i: DRAFT, want: lineTop(view.state.selection.main.head) });
    list.sort((a, b) => a.want - b.want || a.i - b.i);
    const high = list.map((n) => boxes.get(n.i)?.offsetHeight ?? 0);
    const y = list.map((n) => n.want);
    const pin = list.findIndex((n) => n.i === (draft !== null ? DRAFT : picked));
    // Down the page each makes room for the one above. From the picked one
    // up it is the other way round, and so from the last, not to run out
    // of the page.
    const last = y.length - 1;
    const down = () => {
      for (let k = 1; k <= last; k++) if (k !== pin) y[k] = Math.max(y[k], y[k - 1] + high[k - 1] + GAP);
    };
    const up = (from: number) => {
      for (let k = from - 1; k >= 0; k--) y[k] = Math.min(y[k], y[k + 1] - high[k] - GAP);
    };
    down();
    if (pin >= 0) up(pin), down();
    else if (last >= 0) (y[last] = Math.min(y[last], bottom() - high[last])), up(last);
    const next = Object.fromEntries(list.map((n, k) => [n.i, Math.round(y[k])]));
    if (list.some((n) => next[n.i] !== tops[n.i])) tops = next;
  }

  let queued = 0;
  const soon = () => (queued ||= requestAnimationFrame(() => ((queued = 0), place())));
  const sizes = new ResizeObserver(soon);
  /// `{@attach stands(i)}`: a note's box, measured to stand clear of the next.
  const stands = (i: number) => (box: HTMLElement) => {
    boxes.set(i, box);
    sizes.observe(box);
    return () => {
      boxes.delete(i);
      sizes.unobserve(box);
    };
  };
  $effect(() => {
    void [cards, picked, draft, beside, column];
    soon();
  });
  $effect(() => {
    const page = view.contentDOM;
    sizes.observe(page);
    // The page scrolls in a box of its own: heard on its way down.
    const moved = () => (follow(), soon());
    addEventListener("scroll", moved, true);
    return () => {
      sizes.disconnect();
      removeEventListener("scroll", moved, true);
      cancelAnimationFrame(queued);
    };
  });
  /// The wheel over the notes turns the page: they have no scroll of their own.
  function wheel(e: WheelEvent) {
    if (e.ctrlKey) return;
    scroller()?.scrollBy({ top: e.deltaMode ? e.deltaY * 20 : e.deltaY });
  }

  // ------------------------------------------------------------- the deeds

  let list: HTMLElement | undefined = $state();
  export function focusList() {
    list?.focus();
    if (picked === null && shown.length) pick(shown[0].i);
  }
  /// In a list, the note picked on the page comes into sight.
  $effect(() => {
    if (picked !== null && !beside) boxes.get(picked)?.scrollIntoView({ block: "nearest" });
  });
  function choose(i: number) {
    if (picked !== i) more = false;
    pick(i);
  }
  // -------------------------------------------------------- several at once

  /// Notes are being chosen, not picked: Seç, or a click with Ctrl or Shift.
  let choosing = $state(false);
  /// The chosen ones, by id: their places change as others come and go.
  let chosen = $state<string[]>([]);
  /// The last one clicked: Shift chooses from it.
  let anchor: string | null = null;
  const whole = $derived((beside ? open : shown).filter(mayDelete));
  const some = $derived(whole.filter((c) => chosen.includes(c.id)));

  function stop() {
    choosing = false;
    chosen = [];
    anchor = null;
  }
  /// `one` is the note clicked, if one was.
  function start(one?: NoteCard) {
    const from = cards.find((c) => c.i === picked);
    choosing = true;
    chosen = one && from && mayDelete(from) ? [from.id] : [];
    anchor = one && from ? from.id : null;
    replying = null;
    unpick();
  }
  function all() {
    if (!choosing) start();
    chosen = some.length === whole.length ? [] : whole.map((c) => c.id);
  }
  function clicked(c: NoteCard, e: MouseEvent) {
    const several = e.ctrlKey || e.metaKey || e.shiftKey;
    if (!choosing && !(several && !looks)) return picked === c.i || choose(c.i);
    if (!choosing) start(c);
    if (!mayDelete(c)) return;
    const a = whole.findIndex((x) => x.id === anchor);
    if (e.shiftKey && a >= 0) {
      const b = whole.findIndex((x) => x.id === c.id);
      const run = whole.slice(Math.min(a, b), Math.max(a, b) + 1).map((x) => x.id);
      chosen = [...new Set([...chosen, ...run])];
    } else {
      chosen = chosen.includes(c.id) ? chosen.filter((x) => x !== c.id) : [...chosen, c.id];
      anchor = c.id;
    }
  }
  async function setSome(state: string) {
    const ids = some.map((c) => c.id);
    stop();
    await setMany(ids, state);
  }
  async function removeSome(at: Event) {
    const n = some.length;
    if (!n) return;
    const title = n === 1 ? l("Bu not silinsin mi?", "Delete this note?") : l(`${n} not silinsin mi?`, `Delete ${n} notes?`);
    if (await ask({ title, detail: l("Silinen not geri gelmez.", "A deleted note doesn't come back."), yes: l("Sil", "Delete"), no: l("Vazgeç", "Cancel"), danger: true, at })) await setSome("delete");
  }

  const answer = (i: number) => ((replying = i), (replyText = ""));
  function keys(e: KeyboardEvent) {
    const ours = !looks && ((e.ctrlKey || e.metaKey) && e.key === "a" ? all : choosing && { Escape: stop, Delete: () => void removeSome(e) }[e.key]);
    if (ours && !(e.target as Element).closest("textarea")) {
      e.preventDefault();
      e.stopPropagation();
      ours();
    } else if (e.target === list && !choosing) deeds(e);
  }
  const deeds = (e: KeyboardEvent) =>
    noteKeys(e, { shown, picked, reader, pick: choose, set, fix, fixMany, reply: (i) => looks || answer(i), draft: () => looks || (draft = draft ?? ""), back });
  async function remove(c: NoteCard, e: MouseEvent) {
    if (await ask({ title: l("Bu not silinsin mi?", "Delete this note?"), yes: l("Sil", "Delete"), no: l("Vazgeç", "Cancel"), danger: true, at: e })) set(c.i, "delete");
  }

  const TABS = $derived([
    ["open", l("Açık", "Open"), open.length],
    ["all", l("Hepsi", "All"), cards.filter((c) => !c.archived).length],
    ["archive", l("Arşiv", "Archive"), cards.filter((c) => c.archived).length],
  ] as const);
</script>

<datalist id="note-authors">
  {#each authors as a}<option value={a}></option>{/each}
</datalist>

{#snippet writing()}
  <form
    class="write"
    onsubmit={(e) => {
      e.preventDefault();
      add(me, draft ?? "");
    }}
  >
    {#if !signedIn}
      <input bind:value={me} list="note-authors" placeholder={l("Kimden", "From")} aria-label={l("Kimden", "From")} />
    {/if}
    <textarea bind:value={draft} rows="3" {@attach (box) => box.focus({ preventScroll: true })} placeholder={l("“alıntı” ve not", "“quote” and the note")}></textarea>
    <div class="deeds">
      <button class="ui-btn small primary">{l("Ekle", "Add")}</button>
      <button type="button" onclick={() => (draft = null)}>{l("Vazgeç", "Cancel")}</button>
    </div>
  </form>
{/snippet}

{#snippet note(c: NoteCard)}
  {const on = $derived(!choosing && picked === c.i)}
  {const taken = $derived(choosing && chosen.includes(c.id))}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
  <article class={["note", { on, taken, done: c.state !== "open" }]} aria-current={on} onmousedown={(e) => e.shiftKey && e.preventDefault()} onclick={(e) => clicked(c, e)}>
    <header>
      {#if choosing && mayDelete(c)}<input type="checkbox" checked={taken} aria-label={l("Seç", "Choose")} />{/if}
      <b title={c.author}>{c.author || l("Adsız", "No name")}</b>
      {#if !beside && c.line}<span>{l(`satır ${c.line}`, `line ${c.line}`)}</span>{/if}
      {#if c.state !== "open"}<span>{c.state === "done" ? l("yapıldı", "done") : l("gizli", "hidden")}</span>{/if}
    </header>
    <p class="says">{c.text}</p>
    {#if c.gone && c.state === "open"}<p class="aside">{l("Buradaki yazı değişmiş, düzeltilmiş olabilir.", "The words here changed; it may be put right.")}</p>{/if}
    {#if c.from === null}<p class="aside">{l("Metinde yeri bulunamadı.", "Its place in the text wasn't found.")}</p>{/if}
    {#each c.replies as [who, what]}
      <p class="reply"><b>{who}</b> {what}</p>
    {/each}
    {#if on}
      {#if replying === c.i}
        <form
          class="write"
          onsubmit={(e) => {
            e.preventDefault();
            reply(c.i, me, replyText);
            replying = null;
          }}
        >
          <textarea bind:value={replyText} rows="2" {@attach takesFocus} aria-label={l("Cevap", "Reply")}></textarea>
          <div class="deeds">
            <button class="ui-btn small primary" disabled={!replyText.trim()}>{l("Gönder", "Send")}</button>
            <button type="button" onclick={() => (replying = null)}>{l("Vazgeç", "Cancel")}</button>
          </div>
        </form>
      {:else}
        <div class="deeds">
          {#if c.fixable && c.state === "open" && !reader}
            <button class="ui-btn small primary" onclick={() => fix(c.i)}>{l("Uygula", "Apply")}</button>
          {/if}
          {#if !looks}<button onclick={() => answer(c.i)}>{l("Cevapla", "Reply")}</button>{/if}
          {#if !reader}
            <button onclick={() => set(c.i, c.state === "open" ? "done" : "open")}>{c.state === "open" ? l("Yapıldı", "Done") : l("Yeniden aç", "Open again")}</button>
          {/if}
          {#if mayDelete(c)}
            <button aria-expanded={more} onclick={() => (more = !more)}>{l("Daha", "More")}</button>
          {/if}
        </div>
        {#if more && mayDelete(c)}
          <div class="deeds">
            {#if !reader}
              <button onclick={() => set(c.i, c.archived ? "unarchive" : "archive")}>{c.archived ? l("Arşivden çıkar", "Unarchive") : l("Arşivle", "Archive")}</button>
              {#if c.state === "open"}<button onclick={() => set(c.i, "hidden")}>{l("Gizle", "Hide")}</button>{/if}
            {/if}
            <button onclick={(e) => remove(c, e)}>{l("Sil", "Delete")}</button>
          </div>
        {/if}
      {/if}
    {/if}
  </article>
{/snippet}

<aside class="notes" aria-label={l("Notlar", "Notes")}>
  <nav>
    {#each TABS as [id, name, n] (id)}
      <button aria-pressed={show === id} onclick={() => (stop(), (show = id))}>{name} {n || ""}</button>
    {/each}
    <button class="close" onclick={close}>{l("Kapat", "Close")}</button>
  </nav>

  {#if pasting !== null}
    <form
      class="write pasted"
      onsubmit={(e) => {
        e.preventDefault();
        paste(pasting ?? "", pasteFrom);
      }}
    >
      <p class="aside">{l("Numaralı her madde bir not olur: “139: …” ya da “- 20: …”.", "Each numbered item becomes a note: “139: …” or “- 20: …”.")}</p>
      <input bind:value={pasteFrom} list="note-authors" placeholder={l("Kimden (Claude, Atölye…)", "From (Claude, Workshop…)")} />
      <textarea bind:value={pasting} rows="7" aria-label={l("Yapıştırılan notlar", "The pasted notes")}></textarea>
      <div class="deeds">
        <button class="ui-btn small primary" disabled={!pasteFrom.trim() || !pasting?.trim()}>{l("Notlara çevir", "Make notes")}</button>
        <button type="button" onclick={() => (pasting = null)}>{l("Vazgeç", "Cancel")}</button>
      </div>
    </form>
  {/if}

  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <section class={["list", { beside }]} aria-label={l("Not listesi", "The list of notes")} tabindex="0" bind:this={list} onkeydown={keys} onwheel={(e) => beside && wheel(e)}>
    {#if beside}
      {#if !open.length && draft === null}
        <p class="empty">{touch() ? l("Açık not yok. Metinde bir yeri seçip Yeni not'a dokun.", "No open notes. Select some of the text and tap New note.") : l("Açık not yok. Metinde bir yeri seçip Alt+N'ye bas.", "No open notes. Select some of the text and press Alt+N.")}</p>
      {/if}
      <div class="column" bind:this={column}>
        <div class="sheet" style:transform="translateY({scrolled}px)">
          {#each shown as c (c.i)}
            <div class={["stand", { set: tops[c.i] !== undefined }]} style:transform="translateY({tops[c.i] ?? 0}px)" {@attach stands(c.i)}>{@render note(c)}</div>
          {/each}
          {#if draft !== null}
            <div class={["stand", { set: tops[DRAFT] !== undefined }]} style:transform="translateY({tops[DRAFT] ?? 0}px)" {@attach stands(DRAFT)}>{@render writing()}</div>
          {/if}
        </div>
      </div>
    {:else}
      {#if draft !== null}{@render writing()}{/if}
      {#each shown as c, k (c.i)}
        {#if c.group && c.group !== shown[k - 1]?.group}<h3>{c.group}</h3>{/if}
        <div {@attach stands(c.i)}>{@render note(c)}</div>
      {:else}
        <p class="empty">{show === "archive" ? l("Arşivde not yok.", "The archive is empty.") : l("Not yok.", "No notes.")}</p>
      {/each}
    {/if}
  </section>

  <footer>
   {#if choosing}
    <span class="all" role="status">{some.length ? l(`${some.length} not seçili`, `${some.length} notes chosen`) : l("Seçmek için notlara dokun", "Tap the notes to choose them")}</span>
    <button onclick={all}>{some.length && some.length === whole.length ? l("Hiçbirini seçme", "Choose none") : l("Tümünü seç", "Choose all")}</button>
    {#if some.length}
      {#if !reader}
        {#if some.some((c) => c.state === "open")}<button onclick={() => setSome("done")}>{l("Yapıldı", "Done")}</button>{/if}
        <button onclick={() => setSome(show === "archive" ? "unarchive" : "archive")}>{show === "archive" ? l("Arşivden çıkar", "Unarchive") : l("Arşivle", "Archive")}</button>
      {/if}
      <button onclick={removeSome}>{l("Sil", "Delete")}</button>
    {/if}
    <button onclick={stop}>{l("Vazgeç", "Cancel")}</button>
   {:else}
    {#if away}
      <button onclick={() => (show = "all")}>{l(`${away} not bu sayfada görünmüyor`, `${away} not shown on this page`)}</button>
    {/if}
    {#if fixes.length && !reader}
      <button class="all" onclick={() => fixMany(fixes.map((x) => x.i))}>{l(`Tümünü uygula (${fixes.length})`, `Apply all (${fixes.length})`)}</button>
    {/if}
    {#if !looks}<button title="Alt+N" onclick={() => (unpick(), (draft = draft ?? ""))}>{l("Yeni not", "New note")}</button>{/if}
    {#if !reader}
      <button title={l("Bir cevaptaki numaralı maddeleri not yapar", "Makes notes of a reply's numbered items")} onclick={() => (pasting = pasting ?? "")}>{l("Yapıştır", "Paste")}</button>
      <button title={l("Olan notlar iki kez gelmez", "Notes already here don't come twice")} onclick={fromFile}>{l("Dosyadan al", "From a file")}</button>
    {/if}
    {#if whole.length > 1}<button title={l("Ctrl ya da Shift ile tıklamak da seçer", "Clicking with Ctrl or Shift chooses too")} onclick={() => start()}>{l("Seç", "Choose")}</button>{/if}
   {/if}
  </footer>
</aside>

<style>
  .notes {
    display: flex;
    flex-direction: column;
    min-width: 0;
    color: var(--fg);
    font: 14px/1.45 var(--sans);
    background: var(--page);
  }
  button:not(:global(.ui-btn)) {
    padding: 0;
    color: var(--chrome-muted);
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:not(:global(.ui-btn)):hover {
    color: var(--chrome-fg);
  }
  nav,
  footer {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    gap: 4px 16px;
    padding: 0 16px;
  }
  nav button:not(:global(.ui-btn)) {
    height: 40px;
  }
  nav [aria-pressed="true"]:not(:global(.ui-btn)) {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: inset 0 -4px var(--chrome-fg);
  }
  .close {
    margin-left: auto;
  }
  footer {
    padding-block: 10px;
    border-top: 1px solid var(--chrome-line);
  }
  .all {
    flex-basis: 100%;
    text-align: left;
  }
  .list {
    flex: 1;
    min-height: 0;
    padding: 0 16px 16px;
    overflow: auto;
    user-select: text;
  }
  .list:focus {
    outline: none;
  }
  .list:focus-visible {
    box-shadow: inset 0 0 0 1px var(--chrome-fg);
  }
  .list.beside {
    position: relative;
    padding: 0;
    overflow: hidden;
  }
  .column {
    position: absolute;
    inset: 0 16px;
  }
  .stand {
    position: absolute;
    inset: 0 0 auto;
    /* Not `visibility`: what is written there takes the keyboard before it
       has its place. */
    opacity: 0;
    pointer-events: none;
  }
  .stand.set {
    opacity: 1;
    pointer-events: auto;
    transition: transform 0.15s ease-out;
  }
  .empty,
  .aside {
    margin: 0;
    color: var(--muted);
  }
  .empty {
    padding: 16px;
  }
  .aside {
    font-size: 13px;
  }
  h3 {
    margin: 18px 0 4px;
    font: 700 15px var(--sans);
  }
  .note {
    padding: 8px 10px;
    overflow-wrap: anywhere;
    background: var(--page);
    border: 1px solid var(--chrome-line);
    cursor: pointer;
  }
  .list:not(.beside) .note {
    margin-bottom: 8px;
  }
  .note:hover {
    border-color: var(--chrome-muted);
  }
  .note.on {
    border-color: var(--chrome-fg);
    cursor: auto;
  }
  .note.taken {
    border-color: var(--chrome-fg);
    background: var(--chrome-2);
  }
  /* The note takes the click. */
  header input {
    flex: none;
    align-self: center;
    width: 15px;
    height: 15px;
    margin: 0;
    accent-color: var(--chrome-fg);
    pointer-events: none;
  }
  .note.done:not(.on) > * {
    color: var(--muted);
  }
  header {
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  header b {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  header span {
    flex: none;
    color: var(--muted);
    font-size: 13px;
  }
  .on header b {
    padding: 0 3px;
    margin-left: -3px;
    background: var(--marker);
  }
  .says {
    margin: 2px 0 0;
    white-space: pre-wrap;
  }
  /* Beside the page a long note waits, cut short, until it is picked. */
  .beside .note:not(.on) .says {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }
  .reply {
    margin: 6px 0 0;
    white-space: pre-wrap;
  }
  .aside {
    margin-top: 4px;
  }
  .deeds {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: center;
    margin-top: 8px;
  }
  .write {
    display: grid;
    gap: 8px;
    padding: 10px;
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  .note .write {
    margin-top: 8px;
    padding: 0;
    border: 0;
  }
  .pasted {
    margin: 8px 16px;
  }
  .write .deeds {
    margin-top: 0;
  }
  input,
  textarea {
    width: 100%;
    min-width: 0;
    padding: 6px 8px;
    color: var(--fg);
    background: none;
    border: 1px solid var(--chrome-line);
    resize: vertical;
    user-select: text;
  }
  input:focus,
  textarea:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  /* On a phone they come up from below, and the text stays in sight. */
  @media (max-width: 900px) {
    .notes {
      position: absolute;
      inset: auto 0 0;
      z-index: 8;
      height: 52%;
      border-top: 1px solid var(--chrome-fg);
    }
  }
</style>
