<script lang="ts">
  // The built PDF beside the page, drawn by pdf.js: the line over it,
  // the keys and the mouse. The pages themselves are in pdf/sheets.ts.
  import { drag } from "./pointer";
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import * as pdfjs from "./pdf/pdfjs";
  import { api, type BuildResult, type SyncPlace, type Viewer } from "./api";
  import Clock from "./pdf/Clock.svelte";
  import Line from "./pdf/Line.svelte";
  import { centimetres, clampZoom, MAX_COPIES, printProblem, stepOf, stepZoom, Trail, type Mode } from "./pdf/layout";
  import { Lens, LENS_SIZE } from "./pdf/lens";
  import { lineAt, placesOf, type Spots } from "./pdf/places";
  import Search from "./pdf/Search.svelte";
  import { Sheets, type Fit, type Place } from "./pdf/sheets";
  import Side from "./pdf/Side.svelte";

  pdfjs.GlobalWorkerOptions.workerSrc = pdfjs.workerUrl;

  let {
    tr,
    rebuild,
    result,
    preview = null,
    spots,
    building,
    close,
    goto,
    say,
  }: {
    tr: boolean;
    rebuild: () => void;
    result: BuildResult | null;
    /// What is shown for it, in the screen's font; the result is what is
    /// printed and opened, of `copies` pages.
    preview?: { path: string; copies: number } | null;
    /// Where the lines are, in a PDF of Typst's; null for XeLaTeX's.
    spots: Spots | null;
    building: boolean;
    close: () => void;
    goto: (line: number, quiet?: boolean) => void;
    say: (text: string, warn?: boolean) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);

  let root: HTMLElement | undefined = $state();
  let host: HTMLDivElement | undefined = $state();
  let box: HTMLInputElement | undefined = $state();
  let sheets: Sheets | undefined = $state();
  let o = $state<Viewer | null>(null);
  let mode = $state<Mode>("select");
  let page = $state(1);
  let pages = $state(0);
  let zoom = $state(100);
  let wide = $state(false);
  let menu = $state(false);
  let failure = $state("");
  // A rectangle being dragged out, in the window's coordinates.
  let band = $state<{ x: number; y: number; w: number; h: number } | null>(null);
  let doc = $state.raw<pdfjs.PDFDocumentProxy | null>(null);
  let full = $state(false);
  let present = $state(false);
  let clock = $state(false);
  let laser = $state<{ x: number; y: number } | null>(null);
  // An empty box is null.
  let printing = $state<{ first: number | null; last: number | null; copies: number | null } | null>(null);
  let printNote = $state("");
  let labels = $state.raw<string[] | null>(null);
  let search: Search | undefined = $state();
  // The lens while the button is held: where it is, and what draws in it.
  let glass = $state<{ x: number; y: number } | null>(null);
  let glassCanvas: HTMLCanvasElement | undefined = $state();
  let lens: Lens | null = null;

  const trail = new Trail<Place>();

  // ------------------------------------------------------- the document

  // Which load is the latest; an older one stops where it stands.
  let drawn = 0;
  // Lets go of the document on the screen.
  let release: (() => void) | null = null;

  /// A document lives as long as its pages are on the screen. Each one is
  /// closed in `finally`, and its worker with it.
  async function show(path: string, n: number) {
    const bytes = new Uint8Array(await api.pdf(path));
    if (n !== drawn) return;
    // pdf.js takes the bytes over: their length is gone after.
    const length = bytes.length;
    const loading = pdfjs.getDocument({ data: bytes });
    try {
      const opened = await loading.promise;
      if (n !== drawn || !sheets) return;
      failure = "";
      await sheets.open(opened);
      // A newer build came meanwhile: this one is about to close.
      if (n !== drawn) return sheets.forget(opened);
      pages = opened.numPages;
      labels = await opened.getPageLabels();
      doc = opened;
      if (waiting) void reveal(...waiting);
      waiting = null;
      const ended = new Promise<void>((done) => {
        release?.();
        release = done;
      });
      await ended;
    } finally {
      await loading.destroy();
    }
  }

  $effect(() => {
    if (result?.kind === "built" && sheets && o) {
      const n = ++drawn;
      const path = preview?.path ?? result.pdf;
      untrack(() => {
        show(path, n).catch((e) => {
          if (n === drawn) failure = String(e);
        });
      });
    }
  });

  onMount(async () => {
    const v = (await api.settings()).viewer;
    if (!host) return;
    o = v;
    kept = { ...v };
    sheets = new Sheets(host, {
      page: (n) => (page = n),
      zoom: (z) => (zoom = z),
      error: (text) => (failure = text),
      link: follow,
    });
    apply();
    // On the words, the paper's margins out of sight.
    sheets.fit("text");
    pinching(host);
  });

  // A drawing under way stops, and the document closes.
  onDestroy(() => {
    drawn++;
    endLens();
    if (full || present) api.fullScreen(false).catch(() => {});
    sheets?.destroy();
    release?.();
    release = null;
    clearTimeout(following);
    // A change made just before closing is kept too.
    if (saving) {
      clearTimeout(saving);
      save();
    }
  });

  // ------------------------------------------------------- the lines

  // A line asked for before the PDF was on the screen.
  let waiting: [number, number] | null = null;
  let lastLine = 0;
  let following = 0;

  /// From the writer: the place of a line, lit up for a moment.
  export async function reveal(line: number, column: number, quiet = false) {
    if (!doc || !sheets) {
      waiting = [line, column];
      return;
    }
    try {
      const places = spots ? placesOf(spots, line) : await api.syncView(line, column);
      const first = places[0];
      if (!first) return;
      const top = await sheets.pageTop(first.page);
      const rect = (p: SyncPlace) => [p.x, top - p.y - p.height, p.x + p.width, top - p.y];
      await sheets.reveal(first.page, rect(first), places.filter((p) => p.page === first.page).map(rect));
    } catch (e) {
      if (!quiet) say(String(e), true);
    }
  }

  /// The writer's cursor moved: followed, if the choice is on.
  export function cursorMoved(line: number, column: number) {
    if (!o?.follow_cursor || line === lastLine) return;
    lastLine = line;
    clearTimeout(following);
    following = window.setTimeout(() => reveal(line, column, true), 350);
  }

  /// To the writer: the line behind a place of the PDF.
  async function toSource(page: number, x: number, top: number, quiet = false, stay = quiet) {
    if (result?.kind !== "built") return;
    try {
      const line = spots ? lineAt(spots, page, x, top) : await api.syncEdit(result.pdf, page, x, top);
      if (line) goto(line, stay);
      else if (!quiet) say(l("PDF'in bu yeri bir satıra bağlı değil.", "This place in the PDF has no line."), true);
    } catch (e) {
      if (!quiet) say(String(e), true);
    }
  }

  // ------------------------------------------------------- the choices

  let saving = 0;
  /// The choices as last sent.
  let kept: Viewer | Record<string, never> = {};
  /// The choices kept, a moment after the last change.
  function keep() {
    clearTimeout(saving);
    saving = window.setTimeout(save, 400);
  }

  /// Only what changed goes out: another window has its own choices.
  function save() {
    saving = 0;
    if (!o) return;
    const now = $state.snapshot(o) as Viewer;
    const was = kept as Record<string, unknown>;
    const changed = Object.entries(now).filter(([k, v]) => v !== was[k]);
    if (!changed.length) return;
    kept = now;
    api.set("viewer", Object.fromEntries(changed)).catch((e) => say(String(e), true));
  }

  function apply() {
    if (!o || !sheets) return;
    sheets.set({ columns: o.columns, rows: 1, offset: 0, single: false }, true, 0);
  }

  /// A choice changed: on the pages, and in the settings.
  function choose(patch: Partial<Viewer>) {
    if (!o) return;
    Object.assign(o, patch);
    apply();
    keep();
  }

  // ------------------------------------------------------- the whole screen

  function setFull(on: boolean) {
    full = on;
    api.fullScreen(on).catch((e) => say(String(e), true));
  }

  /// One page at a time, on black. The grid and the fit chosen come back
  /// after.
  function startShow() {
    if (!sheets || !pages) return;
    menu = false;
    present = true;
    api.fullScreen(true).catch((e) => say(String(e), true));
    sheets.set({ columns: 1, rows: 1, offset: 0, single: true }, false, 0);
    sheets.fit("window");
    host?.focus();
  }

  function endShow() {
    present = false;
    laser = null;
    clock = false;
    if (!full) api.fullScreen(false).catch((e) => say(String(e), true));
    apply();
    if (!o) return;
    sheets?.fit("text");
    host?.focus();
  }

  /// In a presentation: left next, right previous, the middle button the
  /// laser pointer while held.
  function showDown(e: PointerEvent) {
    e.preventDefault();
    if (e.button === 0) sheets?.go(page + 1);
    else if (e.button === 2) sheets?.go(page - 1);
    else if (e.button === 1) {
      laser = { x: e.clientX, y: e.clientY };
      drag(
        e,
        (m) => (laser = { x: m.clientX, y: m.clientY }),
        () => (laser = null),
      );
    }
  }

  function showKey(e: KeyboardEvent): boolean {
    const keys: Record<string, () => void> = {
      Escape: endShow,
      ArrowRight: () => sheets?.go(page + 1),
      ArrowDown: () => sheets?.go(page + 1),
      PageDown: () => sheets?.go(page + 1),
      " ": () => sheets?.go(page + 1),
      ArrowLeft: () => sheets?.go(page - 1),
      ArrowUp: () => sheets?.go(page - 1),
      PageUp: () => sheets?.go(page - 1),
      Home: () => sheets?.go(1),
      End: () => sheets?.go(pages),
      c: () => (clock = !clock),
      C: () => (clock = !clock),
    };
    const f = keys[e.key];
    if (!f) return false;
    e.preventDefault();
    e.stopPropagation();
    f();
    return true;
  }

  // ------------------------------------------------------- printing

  const sheetsToPrint = $derived(preview?.copies ?? pages);
  function openPrint() {
    menu = false;
    printing = { first: 1, last: sheetsToPrint, copies: 1 };
    printNote = "";
  }

  /// A double click is one print.
  let sending = false;

  async function print() {
    const p = printing;
    if (!p || sending || result?.kind !== "built") return;
    const notes = {
      first: l(`İlk sayfa 1 ile ${sheetsToPrint} arasında bir tam sayı olmalı.`, `The first page must be a whole number from 1 to ${sheetsToPrint}.`),
      last: l(`Son sayfa 1 ile ${sheetsToPrint} arasında bir tam sayı olmalı.`, `The last page must be a whole number from 1 to ${sheetsToPrint}.`),
      order: l("İlk sayfa son sayfadan büyük olamaz.", "The first page can't come after the last."),
      copies: l(`Kopya sayısı 1 ile ${MAX_COPIES} arasında bir tam sayı olmalı.`, `Copies must be a whole number from 1 to ${MAX_COPIES}.`),
    };
    const problem = printProblem(p.first, p.last, p.copies, sheetsToPrint);
    if (problem) return void (printNote = notes[problem]);
    sending = true;
    try {
      await api.pdfPrint(result.pdf, p.first!, p.last!, p.copies!);
      printing = null;
      say(l("Yazıcıya gönderildi.", "Sent to the printer."));
    } catch (e) {
      printNote = String(e);
    }
    sending = false;
  }

  /// Ctrl+F: the search panel, ready to type in.
  async function openSearch() {
    if (!o) return;
    menu = false;
    if (o.right !== "search") choose({ right: "search" });
    await tick();
    search?.focus();
  }

  async function findAgain(against: boolean) {
    if (!o) return;
    if (o.right !== "search") return openSearch();
    search?.again(against);
  }

  function fit(f: Fit) {
    sheets?.fit(f);
  }

  function setZoom(z: number, x?: number, y?: number) {
    sheets?.setZoom(clampZoom(z), x, y);
  }

  // ------------------------------------------------------- moving about

  /// A jump: the place left behind can be gone back to.
  function jump(act: () => void) {
    if (!sheets) return;
    trail.jump(sheets.place());
    act();
  }

  function back() {
    const to = sheets && trail.back(sheets.place());
    if (to) sheets?.restore(to);
  }

  function forward() {
    const to = sheets && trail.forward(sheets.place());
    if (to) sheets?.restore(to);
  }

  /// A link or an outline entry. Web addresses go to the browser.
  async function follow(dest: unknown, url?: string) {
    if (url) {
      if (!/^(https?:|mailto:)/i.test(url)) return say(l("Bu bağlantı açılmaz.", "This link can't be opened."), true);
      return api.openUrl(url).catch((e) => say(String(e), true));
    }
    try {
      const to = await sheets?.follow(dest);
      if (to) jump(() => void sheets?.reveal(to.page, to.rect));
    } catch (e) {
      say(String(e), true);
    }
  }

  /// The page box takes a page's number, or its label if the PDF has them.
  function pageOf(text: string): number {
    const t = text.trim();
    const i = labels?.indexOf(t) ?? -1;
    return i >= 0 ? i + 1 : parseInt(t, 10);
  }

  const step = () => (o ? stepOf({ columns: o.columns, rows: 1, offset: 0, single: false }) : 1);

  function goPage(text: string) {
    const n = pageOf(text);
    if (n >= 1 && n <= pages) jump(() => sheets?.go(n));
    else say(l(`Sayfa 1 ile ${pages} arasında olmalı.`, `The page must be from 1 to ${pages}.`), true);
  }

  function act(what: string) {
    const path = result?.kind === "built" ? result.pdf : null;
    switch (what) {
      case "external":
        if (path) api.launch(path).catch((e) => say(String(e), true));
        break;
      case "reveal":
        if (path) api.reveal(path).catch((e) => say(String(e), true));
        break;
      case "back":
        back();
        break;
      case "forward":
        forward();
        break;
      case "first":
        jump(() => sheets?.go(1));
        break;
      case "previous":
        sheets?.go(page - step());
        break;
      case "next":
        sheets?.go(page + step());
        break;
      case "last":
        jump(() => sheets?.go(pages));
        break;
      case "close":
        close();
        break;
    }
  }

  // ------------------------------------------------------- keys

  /// Keys act here only while the focus is in the viewer; those not taken
  /// go on to the writer.
  function onkey(e: KeyboardEvent) {
    if (present && showKey(e)) return;
    const mod = e.ctrlKey || e.metaKey;
    const typing = (e.target as HTMLElement).matches?.("input, select, textarea");
    const take = (f: () => void) => {
      e.preventDefault();
      e.stopPropagation();
      f();
    };
    if (e.altKey && !mod) {
      if (e.key === "ArrowLeft") return take(back);
      if (e.key === "ArrowRight") return take(forward);
      return;
    }
    if (mod && e.shiftKey && (e.key === "f" || e.key === "F")) return take(() => setFull(!full));
    if (mod && !e.shiftKey) {
      if (e.key === "=" || e.key === "+") return take(() => setZoom(stepZoom(zoom, true)));
      if (e.key === "-") return take(() => setZoom(stepZoom(zoom, false)));
      if (e.key === "1") return take(() => setZoom(100));
      if (e.key === "2") return take(() => fit("width"));
      if (e.key === "3") return take(() => fit("window"));
      if (e.key === "4") return take(() => fit("text"));
      if (e.key === "j" || e.key === "J") return take(gotoBox);
      if (e.key === "f" || e.key === "F") return take(openSearch);
      if (e.key === "Home") return take(() => act("first"));
      if (e.key === "End") return take(() => act("last"));
      return;
    }
    if (e.key === "Escape") return take(escape);
    if (e.key === "F3" && !mod) return take(() => findAgain(e.shiftKey));
    if (e.key === "F5" && !mod) return take(startShow);
    if (typing || mod) return;
    if (e.key === "Home") return take(() => act("first"));
    if (e.key === "End") return take(() => act("last"));
    if (e.key === "ArrowLeft") return take(() => act("previous"));
    if (e.key === "ArrowRight") return take(() => act("next"));
  }

  function gotoBox() {
    box?.focus();
  }

  /// Esc closes one thing at a time, the last opened first.
  function escape() {
    if (glass) endLens();
    else if (printing) printing = null;
    else if (menu) menu = false;
    else if (band) band = null;
    else if (full) setFull(false);
    else if (o?.right) {
      choose({ right: "" });
      host?.focus();
    } else if (o?.left) {
      choose({ left: "" });
      host?.focus();
    } else if (wide) wide = false;
    else close();
  }

  function endLens() {
    lens?.end();
    lens = null;
    glass = null;
  }

  /// The lens opens under the pointer and follows it while the button is
  /// held.
  async function openLens(e: PointerEvent) {
    if (!o || !sheets?.under(e.clientX, e.clientY)) return;
    const point = (m: PointerEvent) => {
      if (lens) glass = { x: m.clientX, y: m.clientY };
      lens?.move(m.clientX, m.clientY);
    };
    glass = { x: e.clientX, y: e.clientY };
    drag(e, point, endLens);
    await tick();
    if (!glassCanvas || !glass) return;
    lens = new Lens(sheets, glassCanvas, LENS_SIZE);
    lens.move(glass.x, glass.y);
  }

  // ------------------------------------------------------- the mouse

  function onwheel(e: WheelEvent) {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const r = host!.getBoundingClientRect();
    setZoom(zoom * (e.deltaY < 0 ? 1.1 : 1 / 1.1), e.clientX - r.left, e.clientY - r.top);
  }

  // Pinching on a touch screen; WebKit's gesture events where they exist.
  let pinchFrom = 0;
  let pinchZoom = 100;
  const apart = (t: TouchList) => Math.hypot(t[0].clientX - t[1].clientX, t[0].clientY - t[1].clientY);

  function pinching(el: HTMLElement) {
    el.addEventListener("touchstart", (e) => {
      if (e.touches.length !== 2) return;
      pinchFrom = apart(e.touches);
      pinchZoom = zoom;
    });
    el.addEventListener(
      "touchmove",
      (e) => {
        if (e.touches.length !== 2 || !pinchFrom) return;
        e.preventDefault();
        setZoom((pinchZoom * apart(e.touches)) / pinchFrom);
      },
      { passive: false },
    );
    el.addEventListener("touchend", () => (pinchFrom = 0));
    el.addEventListener("gesturestart", (e) => {
      e.preventDefault();
      pinchZoom = zoom;
    });
    el.addEventListener("gesturechange", (e) => {
      e.preventDefault();
      setZoom(pinchZoom * (e as unknown as { scale: number }).scale);
    });
  }

  /// The mouse's back and forward buttons.
  function onmouseup(e: MouseEvent) {
    if (e.button === 3) back();
    else if (e.button === 4) forward();
    else return;
    e.preventDefault();
  }

  let clicking = 0;

  /// A plain click, in any mode, shows its line in the writer. Dragging,
  /// holding the lens and selecting don't; a second click selects a word,
  /// so the first waits for it.
  function watchClick(e: PointerEvent) {
    clearTimeout(clicking);
    const [x, y, at] = [e.clientX, e.clientY, Date.now()];
    window.addEventListener(
      "pointerup",
      (u) => {
        const still = Math.hypot(u.clientX - x, u.clientY - y) < 4 && Date.now() - at < 350;
        if (!still || !window.getSelection()?.isCollapsed || e.detail > 1) return;
        clicking = window.setTimeout(() => {
          const s = sheets?.at(x, y);
          if (s) void toSource(s.page, s.x, s.top, true, false);
        }, 240);
      },
      { once: true },
    );
  }

  function ondown(e: PointerEvent) {
    if (present) return showDown(e);
    if (e.button !== 0 || !sheets || !host) return;
    if (e.target === host && e.offsetX > host.clientWidth) return; // Its scroll bar.
    const mod = e.ctrlKey || e.metaKey;
    // A plain click on a link follows it, in any mode.
    if (!mod && !e.shiftKey && !e.altKey && (e.target as HTMLElement).closest?.("a.link")) return;
    if (!mod && !e.shiftKey && !e.altKey) watchClick(e);
    if (mod && e.shiftKey) {
      e.preventDefault();
      const s = sheets.at(e.clientX, e.clientY);
      if (s) void copyPlace(s.x, s.y);
      return;
    }
    if (mod) {
      e.preventDefault();
      const s = sheets.at(e.clientX, e.clientY);
      if (s) void toSource(s.page, s.x, s.top);
      return;
    }
    if (mode !== "magnify") return;
    e.preventDefault();
    if (e.altKey) return setZoom(stepZoom(zoom, false), ...inside(e));
    if (!e.shiftKey) return void openLens(e);
    const [x, y] = [e.clientX, e.clientY];
    band = { x, y, w: 0, h: 0 };
    drag(
      e,
      (m) => {
        if (band) band = { x: Math.min(x, m.clientX), y: Math.min(y, m.clientY), w: Math.abs(m.clientX - x), h: Math.abs(m.clientY - y) };
      },
      (m) => {
        const b = band;
        band = null;
        if (!b) return;
        if (b.w > 8 && b.h > 8) {
          sheets?.zoomTo(b.x, b.y, b.x + b.w, b.y + b.h);
        } else setZoom(stepZoom(zoom, true), ...inside(m));
      },
    );
  }

  /// A point of the window, in the view.
  function inside(e: MouseEvent): [number, number] {
    const r = host!.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  }

  async function copyPlace(x: number, y: number) {
    const text = centimetres(x, y);
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      // WebKitGTK may refuse the clipboard API: the old way, as the writer does.
      const t = document.createElement("textarea");
      t.value = text;
      root?.append(t);
      t.select();
      const ok = document.execCommand("copy");
      t.remove();
      host?.focus();
      if (!ok) return say(l("Pano kullanılamadı.", "The clipboard can't be used."), true);
    }
    say(l(`Konum kopyalandı: ${text} cm`, `Position copied: ${text} cm`));
  }

  const none = $derived(result?.kind !== "built" && pages === 0);
  /// Under More: what is done, then what stays chosen.
  const pick = (act: () => void) => () => ((menu = false), act());
  const desktop = "__TAURI_INTERNALS__" in window;
  const spread = $derived(o?.columns === 2);

</script>

{#snippet choice(name: string, on: boolean, act: () => void, roomy = false)}
  <button class={{ roomy }} role="menuitemcheckbox" aria-checked={on} onclick={pick(act)}><span>{name}</span>{#if on}<span class="is">{l("açık", "on")}</span>{/if}</button>
{/snippet}

{#snippet rest()}
  {#if o}
    {const v = $derived(o)}
    <div class="rest" role="menu">
      <button role="menuitem" disabled={none} onclick={pick(startShow)}>{l("Sunum", "Presentation")}</button>
      <button role="menuitem" disabled={none} onclick={pick(openPrint)}>{l("Yazdır", "Print")}</button>
      <button role="menuitem" disabled={none} onclick={pick(() => act("external"))}>{preview ? l("Basım kopyasını aç", "Open the copy to print") : desktop ? l("Başka programda aç", "Open in another program") : l("Yeni sekmede aç", "Open in a new tab")}</button>
      {#if desktop}<button role="menuitem" disabled={none} onclick={pick(() => act("reveal"))}>{l("Klasöründe göster", "Show in its folder")}</button>{/if}
      <hr />
      <button role="menuitem" disabled={none} onclick={pick(() => fit("window"))}>{l("Bütün sayfayı göster", "Show the whole page")}</button>
      {@render choice(l("Küçük sayfalar", "Small pages"), !!v.left, () => choose({ left: v.left ? "" : "thumbs" }), true)}
      {@render choice(l("İki sayfa yan yana", "Two pages side by side"), spread, () => choose({ columns: spread ? 1 : 2 }), true)}
      {@render choice(l("Pencereyi kapla", "Fill the window"), wide, () => (wide = !wide), true)}
      {@render choice(l("Gece renkleri", "Night colours"), v.invert, () => choose({ invert: !v.invert }))}
      {@render choice(l("Yazdığım yeri izle", "Follow where I write"), v.follow_cursor, () => choose({ follow_cursor: !v.follow_cursor }))}
    </div>
  {/if}
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<aside class={["pdf", { wide: wide || full || present, present }]} bind:this={root} tabindex="-1" onkeydown={onkey} onmouseup={onmouseup}>
  {#if present}
    <!-- No bars in a presentation. -->
  {:else if o}
    <Line {tr} bind:menu bind:box {page} {pages} label={labels?.[page - 1] ?? ""} {zoom} disabled={!pages} {building} finding={o.right === "search"} lens={mode === "magnify"} magnify={() => (mode = mode === "magnify" ? "select" : "magnify")} go={goPage} step={(up) => setZoom(stepZoom(zoom, up))} fit={() => fit("text")} find={() => (o?.right === "search" ? choose({ right: "" }) : openSearch())} {rebuild} {close} more={rest} />
    {#if o.right === "search" && sheets}
      <Search bind:this={search} {tr} {doc} {page} {sheets} {say} close={() => (choose({ right: "" }), host?.focus())} />
    {/if}
  {/if}
  {#if result?.kind === "failed"}
    <div class="error">
      <strong>{tr ? "PDF çıkmadı" : "No PDF"}</strong>
      <p>{result.message}</p>
      {#if result.line}
        <button class="ui-btn" onclick={() => goto(result.line!)}>
          {tr ? `${result.line}. satıra git` : `Go to line ${result.line}`}
        </button>
      {/if}
    </div>
  {:else if failure}
    <div class="error" role="alert">
      <strong>{l("PDF gösterilemedi", "The PDF can't be shown")}</strong>
      <p>{failure}</p>
    </div>
  {:else if !result && !building}
    <p class="muted empty">{tr ? "F5 ile derle." : "Build with F5."}</p>
  {/if}
  {#if building && !pages}<p class="muted empty">{l("PDF hazırlanıyor…", "Making the PDF…")}</p>{/if}
  <div class="middle">
    {#if o?.left && !present}
      <Side {tr} {doc} {page} {labels} go={(n) => jump(() => sheets?.go(n))} />
    {/if}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_static_element_interactions -->
    <div class={[`pages ${mode}`, { invert: o?.invert, holding: !!glass }]} bind:this={host} tabindex="0" onpointerdown={ondown} {onwheel} oncontextmenu={(e) => present && e.preventDefault()}></div>
  </div>
  {#if laser}
    <div class="laser" style:left="{laser.x}px" style:top="{laser.y}px"></div>
  {/if}
  {#if present && clock}
    <div class="showclock"><Clock {tr} /></div>
  {/if}
  {#if printing}
    <div class="print" role="dialog" aria-label={l("Yazdır", "Print")}>
      <strong>{l("Yazdır", "Print")}</strong>
      {#if preview}<p class="times">{l(`Basılan kopya Times ile dizilir: ${preview.copies} sayfa.`, `The printed copy is set in Times: ${preview.copies} pages.`)}</p>{/if}
      <label>{l("İlk sayfa", "First page")} <input type="number" min="1" max={sheetsToPrint} bind:value={printing.first} /></label>
      <label>{l("Son sayfa", "Last page")} <input type="number" min="1" max={sheetsToPrint} bind:value={printing.last} /></label>
      <label>{l("Kopya", "Copies")} <input type="number" min="1" max={MAX_COPIES} bind:value={printing.copies} /></label>
      {#if printNote}<p class="note-print" role="alert">{printNote}</p>{/if}
      <div class="row">
        <button class="ui-btn small primary" title={l("Varsayılan yazıcıya gönder", "Send to the default printer")} onclick={print}>{l("Yazdır", "Print")}</button>
        <button class="ui-btn small" title={l("Vazgeç (Esc)", "Cancel (Esc)")} onclick={() => (printing = null)}>{l("Vazgeç", "Cancel")}</button>
      </div>
    </div>
  {/if}
  {#if glass && o}
    <div
      class={["lens", { invert: o.invert }]}
      style:left="{glass.x - LENS_SIZE / 2}px"
      style:top="{glass.y - LENS_SIZE / 2}px"
      style:width="{LENS_SIZE}px"
      style:height="{LENS_SIZE}px"
    >
      <canvas bind:this={glassCanvas}></canvas>
      <!-- Where the pointer is: the pointer itself is hidden, so as not to
           cover what is looked at. -->
      <span class="focus"></span>
    </div>
  {/if}
  {#if band}
    <div class="band" style:left="{band.x}px" style:top="{band.y}px" style:width="{band.w}px" style:height="{band.h}px"></div>
  {/if}
</aside>

<style>
  .pdf {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    outline: none;
    background: var(--desk);
    border-left: 1px solid var(--chrome-line);
  }
  .pdf.wide {
    position: fixed;
    inset: 0;
    z-index: 40;
    border: 0;
  }
  .pdf.present {
    background: #000;
  }
  .present .pages {
    overflow: hidden;
    cursor: default;
  }
  .laser {
    position: fixed;
    z-index: 8;
    width: 14px;
    height: 14px;
    margin: -7px 0 0 -7px;
    border-radius: 50%;
    pointer-events: none;
    background: #ff2a2a;
    box-shadow: 0 0 12px 4px rgba(255, 42, 42, 0.6);
  }
  .showclock {
    position: fixed;
    right: 16px;
    bottom: 16px;
    z-index: 8;
    background: var(--chrome);
  }
  .print {
    position: absolute;
    top: 48px;
    left: 50%;
    z-index: 7;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    color: var(--chrome-fg);
    font: 14px var(--sans);
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  .times {
    max-width: 240px;
    margin: 0;
    color: var(--chrome-muted);
  }
  .note-print {
    max-width: 240px;
    margin: 0;
    color: var(--claret);
  }
  .print label {
    display: flex;
    gap: 24px;
    align-items: center;
    justify-content: space-between;
  }
  .print input {
    width: 4em;
    padding: 4px 6px;
    color: inherit;
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    caret-color: var(--accent-ink);
  }
  .print .row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    align-items: center;
  }
  .muted {
    color: var(--chrome-muted);
  }
  .empty {
    margin: 0;
    padding: 24px 16px;
    font-size: 14px;
  }
  .middle {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .lens {
    position: fixed;
    z-index: 7;
    overflow: hidden;
    pointer-events: none;
    background: white;
    outline: 1px solid #000;
  }
  .lens canvas {
    display: block;
    width: 100%;
    height: 100%;
  }
  .lens .focus {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 17px;
    height: 17px;
    transform: translate(-50%, -50%);
    opacity: 0.45;
  }
  .lens .focus::before,
  .lens .focus::after {
    content: "";
    position: absolute;
    background: #000;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.8);
  }
  .lens .focus::before {
    left: 7px;
    top: 0;
    width: 3px;
    height: 17px;
  }
  .lens .focus::after {
    left: 0;
    top: 7px;
    width: 17px;
    height: 3px;
  }
  .lens.invert canvas {
    filter: invert(1) hue-rotate(180deg);
  }
  .pages :global(.sheet a.link) {
    position: absolute;
    z-index: 2;
    cursor: pointer;
  }
  .pages :global(.sheet a.link:focus-visible) {
    outline: 2px solid var(--accent-ink);
  }
  .pages :global(.marks) {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .pages :global(.marks div) {
    position: absolute;
    mix-blend-mode: multiply;
  }
  .pages :global(.marks .hit) {
    background: #ffd84d;
  }
  .pages :global(.marks .now) {
    background: #ff9f43;
  }
  .pages :global(.marks .flash) {
    /* The paper is white in every theme, and so is the marker's yellow. */
    background: #ffe45c;
    animation: flash 2.5s ease-out forwards;
  }
  @keyframes flash {
    70% {
      opacity: 1;
    }
    100% {
      opacity: 0;
    }
  }
  .pages {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: auto;
    position: relative;
    outline: none;
    scrollbar-color: var(--chrome-muted) transparent;
  }
  .pages.magnify {
    cursor:
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='24' height='24'%3E%3Ccircle cx='10' cy='10' r='7' fill='none' stroke='%23000' stroke-width='3'/%3E%3Ccircle cx='10' cy='10' r='7' fill='none' stroke='%23fff' stroke-width='1.5'/%3E%3Cpath d='M15 15l6 6' stroke='%23000' stroke-width='3'/%3E%3C/svg%3E")
        10 10,
      zoom-in;
  }
  .pages.magnify.holding {
    cursor: none;
  }
  .pages :global(.grid) {
    display: grid;
    gap: 14px;
    width: max-content;
    margin: 0 auto;
    padding: 16px;
    position: relative;
  }
  .pages :global(.sheet) {
    position: relative;
    overflow: hidden;
    background: white;
    outline: 1px solid var(--chrome-line);
  }
  .present .pages :global(.sheet) {
    outline: none;
  }
  .pages :global(.sheet[hidden]) {
    display: none;
  }
  .pages :global(.sheet canvas) {
    display: block;
    width: 100%;
    height: 100%;
  }
  .pages.invert :global(canvas) {
    filter: invert(1) hue-rotate(180deg);
  }
  /* pdf.js's text layer: invisible text over the canvas, to select. */
  .pages :global(.textLayer) {
    position: absolute;
    inset: 0;
    overflow: clip;
    line-height: 1;
    text-align: initial;
    transform-origin: 0 0;
    text-size-adjust: none;
    pointer-events: none;
    user-select: none;
    -webkit-user-select: none;
  }
  .pages.select :global(.textLayer) {
    pointer-events: auto;
    user-select: text;
    -webkit-user-select: text;
  }
  .pages :global(.textLayer span),
  .pages :global(.textLayer br) {
    position: absolute;
    color: transparent;
    white-space: pre;
    cursor: text;
    transform-origin: 0% 0%;
  }
  .pages :global(.textLayer span.markedContent) {
    top: 0;
    height: 0;
  }
  .pages :global(.textLayer ::selection) {
    color: transparent;
    background: color-mix(in srgb, var(--claret) 30%, transparent);
  }
  .pages :global(.textLayer .endOfContent) {
    position: absolute;
    inset: 100% 0 0;
    display: block;
    z-index: 0;
    cursor: default;
    user-select: none;
    -webkit-user-select: none;
  }
  .pages :global(.textLayer.selecting .endOfContent) {
    top: 0;
  }
  .pages :global(.textLayer[data-main-rotation="90"]) {
    transform: rotate(90deg) translateY(-100%);
  }
  .pages :global(.textLayer[data-main-rotation="180"]) {
    transform: rotate(180deg) translate(-100%, -100%);
  }
  .pages :global(.textLayer[data-main-rotation="270"]) {
    transform: rotate(270deg) translateX(-100%);
  }
  /* On the page, white in every theme. */
  .band {
    position: fixed;
    z-index: 5;
    pointer-events: none;
    border: 1px solid #000;
    background: color-mix(in srgb, var(--claret) 15%, transparent);
  }

  .rest {
    position: absolute;
    top: 100%;
    right: 0;
    display: grid;
    min-width: 250px;
    max-height: calc(100vh - 140px);
    padding: 8px 0;
    overflow: auto;
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  .rest button {
    display: flex;
    gap: 24px;
    justify-content: space-between;
    padding: 6px 16px;
    color: var(--chrome-fg);
    font: 14px var(--sans);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .rest button:hover:not(:disabled),
  .rest button:focus-visible {
    background: var(--hover);
    outline: none;
  }
  .rest button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .rest hr {
    width: 100%;
    margin: 8px 0;
    border: 0;
    border-top: 1px solid var(--chrome-line);
  }
  .is {
    color: var(--chrome-muted);
  }
  .pages.invert :global(.marks div) {
    mix-blend-mode: normal;
    opacity: 0.4;
  }
  .error {
    padding: 16px;
    font: 14px/1.45 var(--sans);
    background: var(--page);
    border-bottom: 1px solid var(--chrome-fg);
  }
  .error p {
    max-height: 30vh;
    margin: 6px 0;
    overflow: auto;
    font: 13px/1.4 var(--mono);
    white-space: pre-wrap;
    user-select: text;
  }
  /* On a phone the PDF has the whole screen under the top line. */
  @media (max-width: 900px) {
    .pdf:not(.wide) {
      position: absolute;
      inset: 0;
      z-index: 8;
      border: 0;
    }
    /* No room beside the page: the small pages stay away. */
    .middle > :global(.side),
    .rest .roomy {
      display: none;
    }
  }
</style>
