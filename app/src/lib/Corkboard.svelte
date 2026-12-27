<script lang="ts">
  // The new look's corkboard: the scenes' cards hung wherever they help one
  // think, notes beside them, and threads from pin to pin that hang, swing
  // and can be taken hold of (ropes.ts). A cork wall, or a plain one. What
  // is hung here is kept beside the play and moves no scene in it: that is
  // the scene list's.
  import { onMount, tick, untrack } from "svelte";
  import type { BoardEdit, Card, ScenePart, Settings, Wall } from "./api";
  import { sayTime, sceneColor } from "./scenes";
  import { corners, draw, Rope, within, type Corners, type Point } from "./ropes";
  import SceneMenu from "./SceneMenu.svelte";

  let {
    tr,
    cards,
    parts,
    summaries,
    look,
    locked,
    load,
    edit,
    wear,
    paint,
    sum,
    open,
  }: {
    tr: boolean;
    cards: Card[];
    /// The scenes, new each time the play is read again.
    parts: ScenePart[];
    /// Scene summaries by where their card starts.
    summaries: Record<number, string>;
    look: Settings["board"];
    locked: boolean;
    load: () => Promise<Wall>;
    /// Kept beside the play; `make` is asked again if the play changed
    /// meanwhile.
    edit: (make: () => Promise<BoardEdit>) => Promise<void>;
    wear: (look: Settings["board"]) => void;
    paint: (at: number, color: string) => void;
    sum: (at: number) => void;
    open: (at: number) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const cork = $derived(look === "cork");
  const W = 200;
  const H = 134;
  /// Where the pin goes through, on the card.
  const PIN = { x: W / 2, y: 5 };
  /// The colours a thread can be, core's names.
  /// The last is the string's on cork, by day and by night.
  const DYES: [string, string, string, string][] = [
    ["red", "Kırmızı", "Red", "#c4242b"],
    ["yellow", "Sarı", "Yellow", "#e0ab1c"],
    ["blue", "Mavi", "Blue", "#2c6cb8"],
    ["green", "Yeşil", "Green", "#35864a"],
  ];
  const strung = (c: string) => DYES.find((d) => d[0] === c)?.[3] ?? DYES[0][3];
  const TILT = [-1.8, 1.4, -0.8, 1.6, -1.3, 0.9, 2];
  const DROP = [0, 20, 6, 26, 10];

  // ------------------------------------------------------- what is hung

  /// What hangs on the wall. A scene goes by its turn in the play ("s0"),
  /// since it may have no id yet; a note by its key.
  interface Hung {
    id: string;
    scene: number | null;
    x: number;
    y: number;
    turn: number;
    text: string;
  }
  interface Thread {
    a: string;
    b: string;
    color: string;
    text: string;
    behind: string[];
  }

  let hung = $state<Hung[]>([]);
  let threads = $state<Thread[]>([]);
  /// As it is kept now, and as it was when what shows was read from it.
  let wall: Wall = { cards: [], notes: [], threads: [] };
  let shown = wall;
  let ready = $state(false);
  /// Being dragged or written: what comes back from the play waits.
  let busy = false;
  let late = false;

  /// The scenes in their turn, an act a row or more, five to a row.
  function turns(): [number, number][] {
    const out: [number, number][] = [];
    let act = -1;
    let n = 0;
    let row = 0;
    const acts = cards.filter((c) => c.act).map((c) => c.at);
    for (const p of parts) {
      const mine = acts.filter((a) => a <= p.at).length;
      if (mine !== act) {
        if (n) row += Math.ceil(n / 5);
        act = mine;
        n = 0;
      }
      out.push([44 + (n % 5) * (W + 46), 44 + (row + Math.floor(n / 5)) * (H + 66) + DROP[n % 5]]);
      n++;
    }
    return out;
  }

  let asked = 0;
  async function read() {
    const mine = ++asked;
    const got = await load().catch(() => null);
    if (!got || mine !== asked) return;
    if (busy) {
      late = true;
      return;
    }
    wall = shown = got;
    const own = turns();
    const by = new Map(got.cards.map((c, i) => [c.key, `s${i}`]));
    const id = (key: string) => by.get(key) ?? key;
    hung = [
      ...got.cards.map((c, i) => {
        const [x, y] = c.pos ?? own[i] ?? [44, 44];
        return { id: `s${i}`, scene: i, x, y, turn: TILT[i % TILT.length], text: "" };
      }),
      ...got.notes.map((n, i) => ({ id: n.key, scene: null, x: n.pos[0], y: n.pos[1], turn: TILT[(i + 3) % TILT.length], text: n.text })),
    ];
    threads = got.threads.map((t) => ({ a: id(t.a), b: id(t.b), color: t.color, text: t.text, behind: t.behind.map(id) }));
    ready = true;
  }
  $effect(() => {
    void parts;
    void cards;
    untrack(() => void read());
  });

  /// What was being done is done: the wall as it is kept, if it waited.
  function free() {
    busy = false;
    if (late) {
      late = false;
      void read();
    }
  }

  /// A scene by its id if it had one, else by its turn: others may have
  /// written since.
  const end = (id: string) => {
    if (!/^s\d+$/.test(id)) return { key: id, at: null };
    const n = Number(id.slice(1));
    const { key } = shown.cards[n];
    const c = (key && wall.cards.find((c) => c.key === key)) || wall.cards[n];
    return { key: c.key, at: c.at };
  };
  const pos = (h: { x: number; y: number }): [number, number] => [Math.round(h.x), Math.round(h.y)];
  /// Kept, one after another, each with the wall as the one before it left
  /// it: that one may have written ids into the play.
  let keeping: Promise<void> = Promise.resolve();
  const keep = (make: () => BoardEdit) =>
    (keeping = keeping.then(async () => {
      await edit(async () => {
        wall = await load();
        return make();
      });
      await read();
    }));
  const keepThread = (t: Thread) => {
    const now = $state.snapshot(t);
    return keep(() => ({ kind: "thread", a: end(now.a), b: end(now.b), color: now.color, text: now.text, behind: now.behind.map(end) }));
  };

  const partOf = (h: Hung) => (h.scene === null ? undefined : parts[h.scene]);
  const cardAt = $derived(new Map(cards.map((c) => [c.at, c])));
  const acts = $derived(cards.filter((c) => c.act));
  /// "II. Perde, 3 dk", the act only when there are more.
  function told(p: ScenePart) {
    const act = acts.length > 1 ? acts.filter((a) => a.at <= p.at).at(-1)?.label : "";
    return (act ? `${act}, ` : "") + sayTime(p.secs, tr);
  }
  const named = (h: Hung) => {
    const p = partOf(h);
    if (!p) return h.text || l("Not", "Note");
    return p.label + (p.place ? `${/^\d/.test(p.label) ? "." : ":"} ${p.place}` : "");
  };

  // ------------------------------------------------------------ the wall

  let view: HTMLElement | undefined = $state();
  let inner: HTMLElement | undefined = $state();
  let canvas: HTMLCanvasElement | undefined = $state();
  let seen = $state({ w: 0, h: 0 });
  /// As wide and high as what hangs on it, with room to hang more.
  const wide = $derived(Math.max(seen.w, ...hung.map((h) => h.x + W + 90)));
  const high = $derived(Math.max(seen.h, ...hung.map((h) => h.y + H + 120)));
  /// Turned a little on cork, and by the hand that carries it.
  let swing = $state(0);
  let carried = $state<string | null>(null);
  const turnOf = (h: Hung) => (cork ? h.turn + (carried === h.id ? swing : 0) : 0);
  const pinOf = (h: Hung): Point => ({ x: h.x + PIN.x, y: h.y + PIN.y });
  const edges = (h: Hung): Corners => corners(h.x, h.y, W, H, turnOf(h), PIN);
  const at = (e: { clientX: number; clientY: number }): Point => {
    const r = inner!.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };
  /// The topmost one at `p`.
  const cardUnder = (p: Point) => hung.filter((h) => within(p, edges(h)) || Math.hypot(p.x - pinOf(h).x, p.y - pinOf(h).y) < 17).at(-1);

  // --------------------------------------------------------- the threads

  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const ropes = new Map<string, Rope>();
  const name = (t: { a: string; b: string }) => `${t.a} ${t.b}`;
  let frame = 0;
  let then = 0;
  /// The one being pulled from a pin, not tied yet.
  let loose = $state<{ from: string; to: Point } | null>(null);
  /// Only this one's threads stand out.
  let lit = $state<string | null>(null);

  const hidden = (t: Thread) => (cork ? hung.filter((h) => t.behind.includes(h.id)) : hung).map(edges);

  /// The strings follow their pins; new ones hang at once.
  function tie() {
    const at = new Map(hung.map((h) => [h.id, pinOf(h)]));
    const now = new Set<string>();
    const all = threads.map((t) => ({ key: name(t), a: at.get(t.a), b: at.get(t.b) }));
    if (loose) all.push({ key: "loose", a: at.get(loose.from), b: loose.to });
    for (const { key, a, b } of all) {
      if (!a || !b) continue;
      now.add(key);
      const r = ropes.get(key);
      if (r) r.hang(a, b);
      else {
        const made = new Rope(key, a, b);
        made.settle();
        ropes.set(key, made);
      }
    }
    for (const key of ropes.keys()) if (!now.has(key)) ropes.delete(key);
  }

  function paintRopes() {
    const g = canvas?.getContext("2d");
    if (!g || !canvas || !view) return;
    const dpr = devicePixelRatio || 1;
    const [w, h] = [Math.round(seen.w * dpr), Math.round(seen.h * dpr)];
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, w, h);
    g.setTransform(dpr, 0, 0, dpr, -view.scrollLeft * dpr, -view.scrollTop * dpr);
    const style = getComputedStyle(view);
    const dye = (c: string) => (cork ? strung(c) : style.getPropertyValue(`--scene-${c}`).trim() || strung(c));
    const all = threads.flatMap((t) => {
      const rope = ropes.get(name(t));
      return rope ? [{ rope, color: dye(t.color), words: t.text, faint: lit !== null && t.a !== lit && t.b !== lit, behind: hidden(t) }] : [];
    });
    const pulled = ropes.get("loose");
    if (pulled) all.push({ rope: pulled, color: dye("red"), words: "", faint: false, behind: [] });
    draw(g, all, {
      cork,
      font: `13px ${style.fontFamily}`,
      ink: style.color,
      ground: style.backgroundColor,
      cards: hung.map(edges),
      view: new DOMRect(view.scrollLeft, view.scrollTop, seen.w, seen.h),
    });
  }

  function run(now: number) {
    frame = 0;
    const steps = Math.min(3, Math.max(1, Math.round((now - then) / (1000 / 60))));
    then = now;
    let moving = false;
    for (const r of ropes.values()) {
      if (r.still) continue;
      if (calm.matches && !r.held) r.settle();
      else for (let i = 0; i < steps; i++) r.step();
      moving ||= !r.still;
    }
    paintRopes();
    if (moving) wake();
  }
  function wake() {
    if (!frame) frame = requestAnimationFrame(run);
  }
  $effect(() => {
    // Everything the strings are drawn from.
    void [seen.w, seen.h, lit, cork, loose?.to.x, loose?.to.y, swing, wide, high];
    for (const h of hung) void [h.x, h.y];
    for (const t of threads) void [t.color, t.text, t.behind.length];
    untrack(() => {
      tie();
      wake();
    });
  });
  onMount(() => {
    const size = new ResizeObserver(() => (seen = { w: view!.clientWidth, h: view!.clientHeight }));
    size.observe(view!);
    // Day and night, another theme, a font that came late.
    const worn = new MutationObserver(wake);
    worn.observe(document.documentElement, { attributes: true });
    void document.fonts.ready.then(wake);
    return () => {
      size.disconnect();
      worn.disconnect();
      cancelAnimationFrame(frame);
    };
  });

  /// The string within reach of `p`, the nearest.
  function reach(p: Point, by: number) {
    let best: { t: Thread; r: Rope; i: number; far: number } | null = null;
    for (const t of threads) {
      const r = ropes.get(name(t));
      if (!r) continue;
      const n = r.near(p, hidden(t));
      if (n.far < (best?.far ?? by)) best = { t, r, ...n };
    }
    return best;
  }

  let over = $state(false);
  let last: Point | null = null;
  /// A hand going by moves the strings, and one within reach can be taken.
  function pass(e: PointerEvent) {
    if (e.buttons || e.pointerType !== "mouse" || !inner) return;
    const p = at(e);
    if (last && !calm.matches) for (const r of ropes.values()) r.brush(p, p.x - last.x, p.y - last.y);
    last = p;
    over = !onControl(e.target) && !!reach(p, 8);
    wake();
  }
  const onControl = (t: EventTarget | null) => !!(t as HTMLElement).closest?.(".pin, .tied, textarea.on, .note button");

  /// The card a held string would go behind, or come out from.
  let under = $state<string | null>(null);

  /// Taken hold of before the card under it hears of it.
  function take(e: PointerEvent) {
    if (e.button || onControl(e.target)) return;
    const from = at(e);
    const got = reach(from, e.pointerType === "mouse" ? 8 : 16);
    if (!got) return;
    e.preventDefault();
    e.stopPropagation();
    const { t, r, i } = got;
    let moved = false;
    const on = view!;
    on.setPointerCapture(e.pointerId);
    busy = true;
    const move = (m: PointerEvent) => {
      const p = at(m);
      moved ||= Math.hypot(p.x - from.x, p.y - from.y) > 4;
      if (!moved) return;
      r.held = { i, at: p };
      r.wake();
      under = (!locked && cork && cardUnder(p)?.id) || null;
      wake();
    };
    const up = (m: PointerEvent) => {
      on.removeEventListener("pointermove", move);
      on.removeEventListener("pointerup", up);
      on.removeEventListener("pointercancel", up);
      r.held = null;
      r.wake();
      wake();
      const card = under;
      under = null;
      if (!moved && m.type === "pointerup") lookAt(t);
      else if (card) tuck(t, t.behind.includes(card) ? t.behind.filter((k) => k !== card) : [...t.behind, card]);
      free();
    };
    on.addEventListener("pointermove", move);
    on.addEventListener("pointerup", up);
    on.addEventListener("pointercancel", up);
  }
  function tuck(t: Thread, behind: string[]) {
    const back = behind.length > t.behind.length;
    t.behind = behind;
    say(back ? l("İp kartın arkasına geçti. Yine yap: öne gelir.", "The thread went behind the card. Once more and it comes out.") : l("İp öne geldi.", "The thread came to the front."));
    void keepThread(t);
  }
  /// The cards the string goes over now.
  const crossed = (t: Thread) => {
    const r = ropes.get(name(t));
    return r ? hung.filter((h) => r.pts.some((p) => within(p, edges(h)))).map((h) => h.id) : [];
  };

  // ------------------------------------------------- one thread, looked at

  let tied = $state<{ t: Thread; x: number; y: number; was: string } | null>(null);
  function lookAt(t: Thread) {
    const r = ropes.get(name(t));
    if (!r || locked) return;
    const p = r.middle([]);
    tied = {
      t,
      was: t.text,
      x: Math.max(view!.scrollLeft + 8, Math.min(view!.scrollLeft + seen.w - 250, p.x - 121)),
      y: Math.max(view!.scrollTop + 8, Math.min(view!.scrollTop + seen.h - 190, p.y + 22)),
    };
    busy = true;
  }
  /// Its words are kept once it is put down.
  function put() {
    const was = tied;
    if (!was) return;
    tied = null;
    if (was.t.text !== was.was) void keepThread(was.t);
    free();
  }
  function untie() {
    const t = tied!.t;
    tied = null;
    threads = threads.filter((o) => name(o) !== name(t));
    void keep(() => ({ kind: "unthread", a: end(t.a).key, b: end(t.b).key }));
    free();
  }

  // ---------------------------------------------------------- the hands

  let news = $state("");
  const say = (t: string) => (news = t);
  const hint = $derived(
    news ||
      (locked
        ? l("Salt okunur: panoya bakabilirsin.", "Read only: you can look at the board.")
        : l("Kartı istediğin yere as. Raptiyeden raptiyeye çek: ip.", "Hang a card anywhere. Pull from pin to pin: a thread.")),
  );
  let writing = $state<string | null>(null);

  function carry(e: PointerEvent, h: Hung) {
    if (e.button || writing === h.id || (e.target as HTMLElement).closest(".pin, button")) return;
    const el = e.currentTarget as HTMLElement;
    const from = { x: e.clientX, y: e.clientY };
    const [x, y] = [h.x, h.y];
    let moved = false;
    let before = e.clientX;
    el.setPointerCapture(e.pointerId);
    const move = (m: PointerEvent) => {
      if (!moved && (locked || Math.hypot(m.clientX - from.x, m.clientY - from.y) < 5)) return;
      if (!moved) {
        // On top of the others from now on.
        moved = busy = true;
        carried = h.id;
      }
      h.x = Math.max(0, x + m.clientX - from.x);
      h.y = Math.max(0, y + m.clientY - from.y);
      if (!calm.matches) swing = swing * 0.7 + Math.max(-7, Math.min(7, (m.clientX - before) * 0.5)) * 0.3;
      before = m.clientX;
    };
    const up = (m: PointerEvent) => {
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", up);
      el.removeEventListener("pointercancel", up);
      carried = null;
      swing = 0;
      if (moved) {
        const { id } = h;
        const to = pos(h);
        const scene = h.scene !== null;
        void keep(() => ({ kind: "hang", what: end(id), pos: to }));
        if (scene) say(l("Kart orada kaldı. Oyundaki sahne sırası değişmedi.", "The card stays there. The scenes' order in the play is as it was."));
        free();
      } else if (m.type === "pointerup") press(h);
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
  }
  function press(h: Hung) {
    if (h.scene === null) return write(h);
    lit = lit === h.id ? null : h.id;
    say(
      lit
        ? l("Yalnız bu kartın ipleri parlak. Çift tıkla: sahneye git.", "Only this card's threads stand out. Double-click: go to the scene.")
        : l("Bütün ipler görünüyor.", "Every thread shows."),
    );
  }
  function go(h: Hung) {
    const p = partOf(h);
    if (p) open(p.at);
  }

  /// From a pin: pulled, a thread; pressed, what the scene offers.
  let menu = $state<{ at: number; color: string; x: number; y: number } | null>(null);
  function pull(e: PointerEvent, h: Hung) {
    if (e.button || locked) return;
    e.preventDefault();
    e.stopPropagation();
    const el = e.currentTarget as HTMLElement;
    const from = { x: e.clientX, y: e.clientY };
    let moved = false;
    el.setPointerCapture(e.pointerId);
    const move = (m: PointerEvent) => {
      if (!moved && Math.hypot(m.clientX - from.x, m.clientY - from.y) < 5) return;
      moved = busy = true;
      loose = { from: h.id, to: at(m) };
      const c = cardUnder(loose.to);
      under = c && c.id !== h.id ? c.id : null;
    };
    const up = (m: PointerEvent) => {
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", up);
      el.removeEventListener("pointercancel", up);
      const to = under;
      under = null;
      loose = null;
      if (!moved && m.type === "pointerup") offer(h, el);
      if (moved && to && m.type === "pointerup") join(h.id, to);
      else free();
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
  }
  function join(a: string, b: string) {
    let t = threads.find((o) => (o.a === a && o.b === b) || (o.a === b && o.b === a));
    if (!t) {
      threads.push({ a, b, color: "red", text: "", behind: [] });
      t = threads[threads.length - 1];
      tie();
      void keepThread(t);
      say(l("Yeni ip. Üstüne bir şey yaz ya da boş bırak.", "A new thread. Write something on it, or leave it bare."));
    }
    lookAt(t);
  }
  function offer(h: Hung, el: Element) {
    const p = partOf(h);
    const r = el.getBoundingClientRect();
    if (p) menu = { at: p.at, color: p.color, x: r.left, y: r.bottom };
    else write(h);
  }

  // ------------------------------------------------------------- notes

  const NEW = "new";
  async function write(h: Hung) {
    if (locked) return;
    writing = h.id;
    busy = true;
    await tick();
    const box = inner?.querySelector<HTMLTextAreaElement>("textarea.on");
    box?.focus();
    box?.setSelectionRange(box.value.length, box.value.length);
  }
  function pinNote(p: Point) {
    if (locked || writing) return;
    hung.push({ id: NEW, scene: null, x: Math.max(0, p.x - W / 2), y: Math.max(0, p.y - 20), turn: TILT[(wall.notes.length + 3) % TILT.length], text: "" });
    void write(hung[hung.length - 1]);
  }
  /// In the middle of what is on the screen.
  const pinHere = () => pinNote({ x: view!.scrollLeft + seen.w / 2, y: view!.scrollTop + seen.h * 0.4 });
  function written(h: Hung, text: string) {
    if (writing !== h.id) return;
    writing = null;
    const was = h.text;
    const key = h.id === NEW ? "" : h.id;
    h.text = text.trim();
    const to = pos(h);
    const now = h.text;
    if (!now) hung = hung.filter((o) => o.id !== h.id);
    if (now !== was) void keep(() => ({ kind: "note", key, text: now, pos: to }));
    free();
  }

  /// The arrows hang a card a little further that way.
  let nudged = false;
  function onkeydown(e: KeyboardEvent, h: Hung) {
    if (e.target !== e.currentTarget) return;
    const by = { ArrowLeft: [-16, 0], ArrowRight: [16, 0], ArrowUp: [0, -16], ArrowDown: [0, 16] }[e.key];
    if (by && !locked) {
      nudged = busy = true;
      h.x = Math.max(0, h.x + by[0]);
      h.y = Math.max(0, h.y + by[1]);
    } else if (e.key === "Enter") h.scene === null ? void write(h) : go(h);
    else return;
    e.preventDefault();
  }
  function onkeyup(h: Hung) {
    if (!nudged) return;
    nudged = false;
    const { id } = h;
    const to = pos(h);
    void keep(() => ({ kind: "hang", what: end(id), pos: to }));
    free();
  }
  /// A finger on a string holds it; anywhere else it scrolls the wall.
  const touches = (el: HTMLElement) => {
    const f = (e: TouchEvent) => {
      if (!onControl(e.target) && reach(at(e.touches[0]), 16)) e.preventDefault();
    };
    el.addEventListener("touchstart", f, { passive: false });
    return () => el.removeEventListener("touchstart", f);
  };
  const focused = (el: HTMLElement) => el.focus();
</script>

<!-- Escape puts the thread down wherever the focus is, and leaves the board
     open. -->
<svelte:window
  onpointerdown={(e) => tied && !(e.target as HTMLElement).closest(".tied") && put()}
  onkeydowncapture={(e) => tied && e.key === "Escape" && (e.preventDefault(), e.stopImmediatePropagation(), put())}
/>

<div class={["board", look]}>
  <div class="bar">
    {#if !locked}<button class="add" onclick={pinHere}>+ {l("Not", "Note")}</button>{/if}
    <span class="hint" role="status">{hint}</span>
    <div class="looks" role="group" aria-label={l("Panonun görünüşü", "How the board looks")}>
      <button aria-pressed={cork} onclick={() => wear("cork")}>{l("Mantar", "Cork")}</button>
      <button aria-pressed={!cork} onclick={() => wear("plain")}>{l("Sade", "Plain")}</button>
    </div>
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={["wall", { over }]}
    bind:this={view}
    {@attach touches}
    onpointermove={pass}
    onpointerleave={() => ((last = null), (over = false))}
    onpointerdowncapture={take}
    onscroll={wake}
    ondblclick={(e) => !(e.target as HTMLElement).closest(".card, .pin, .tied") && !reach(at(e), 8) && pinNote(at(e))}
  >
    <canvas bind:this={canvas} style:width="{seen.w}px" style:height="{seen.h}px" style:margin-bottom="-{seen.h}px"></canvas>
    <div class="inner" bind:this={inner} style:width="{wide}px" style:height="{high}px" style:--w="{W}px" style:--h="{H}px">
      {#each hung as h (h.id)}
        {const p = $derived(partOf(h))}
        <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
        <article
          class={["card", { note: h.scene === null, faint: lit !== null && lit !== h.id && !threads.some((t) => (t.a === lit && t.b === h.id) || (t.b === lit && t.a === h.id)), carried: carried === h.id, under: under === h.id, hidden: !!p && cardAt.get(p.at)?.hidden }]}
          style:left="{h.x}px"
          style:top="{h.y}px"
          style:--turn="{turnOf(h)}deg"
          role="button"
          tabindex="0"
          aria-label={named(h)}
          onpointerdown={(e) => carry(e, h)}
          ondblclick={() => go(h)}
          onkeydown={(e) => onkeydown(e, h)}
          onkeyup={() => onkeyup(h)}
          oncontextmenu={(e) => {
            if (!p || locked) return;
            e.preventDefault();
            menu = { at: p.at, color: p.color, x: e.clientX, y: e.clientY };
          }}
        >
          {#if p}
            <b>{named(h)}</b>
            {#if summaries[p.at]}<p>{summaries[p.at]}</p>{:else if p.first}<p class="first">{p.first}</p>{/if}
            <i>{told(p)}</i>
          {:else if writing === h.id}
            <textarea
              class="on"
              value={h.text}
              placeholder={l("Bir fikir, bir söz, bir soru", "An idea, a line, a question")}
              onblur={(e) => written(h, e.currentTarget.value)}
              onkeydown={(e) => {
                e.stopPropagation();
                if (e.key === "Escape" || (e.key === "Enter" && !e.shiftKey)) {
                  e.preventDefault();
                  e.currentTarget.blur();
                }
              }}
            ></textarea>
          {:else}
            <p>{h.text}</p>
          {/if}
        </article>
      {/each}
      <!-- Over the threads, which are tied to them. -->
      {#each hung as h (h.id)}
        {#if h.id !== NEW}
          {const p = $derived(partOf(h))}
          <button
            class={["pin", { under: under === h.id }]}
            style:left="{h.x + PIN.x}px"
            style:top="{h.y + PIN.y}px"
            style:--c={p && sceneColor(p.color, h.scene!)}
            disabled={locked}
            title={p ? l("Çek: ip. Tıkla: rengi, özeti.", "Pull: a thread. Click: its colour, summary.") : l("Çek: ip", "Pull: a thread")}
            aria-label={p ? l(`${named(h)}: rengi, özeti`, `${named(h)}: its colour, summary`) : l(`${named(h)}: yaz`, `${named(h)}: write`)}
            onpointerdown={(e) => pull(e, h)}
            onkeydown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), offer(h, e.currentTarget))}
          ></button>
        {/if}
      {/each}
      {#if tied}
        <div
          class="tied"
          role="dialog"
          tabindex="-1"
          aria-label={l("İp", "Thread")}
          style:left="{tied.x}px"
          style:top="{tied.y}px"
          onkeydown={(e) => e.key === "Enter" && e.target instanceof HTMLInputElement && (e.preventDefault(), e.stopPropagation(), put())}
        >
          <input bind:value={tied.t.text} maxlength="120" placeholder={l("İpin üstüne yaz", "Write on the thread")} aria-label={l("İpin yazısı", "The thread's words")} {@attach focused} />
          <div class="dyes">
            {#each DYES as [c, t, e] (c)}
              <button style:--c={cork ? strung(c) : sceneColor(c, 0)} aria-pressed={tied.t.color === c} aria-label={l(t, e)} title={l(t, e)} onclick={() => ((tied!.t.color = c), void keepThread(tied!.t))}></button>
            {/each}
          </div>
          {#if cork}
            <button onclick={() => tuck(tied!.t, tied!.t.behind.length ? [] : crossed(tied!.t))}>
              {tied.t.behind.length ? l("Kartların önüne al", "Bring in front of the cards") : l("Kartların arkasına at", "Put behind the cards")}
            </button>
          {/if}
          <button onclick={untie}>{l("İpi çıkar", "Take the thread off")}</button>
        </div>
      {/if}
    </div>
    <!-- The strings are drawn; here they can be read and reached by key. -->
    {#if threads.length}
      <ul class="unseen" aria-label={l("İpler", "Threads")}>
        {#each threads as t (name(t))}
          {const ends = $derived([t.a, t.b].map((id) => hung.find((h) => h.id === id)).filter((h) => !!h))}
          <li><button disabled={locked} onclick={() => lookAt(t)}>{ends.map(named).join(" – ")}{t.text ? `: ${t.text}` : ""}</button></li>
        {/each}
      </ul>
    {/if}
    {#if ready && !hung.length}
      <p class="none">{l("Henüz sahne yok. Boş yere çift tıkla: not.", "No scenes yet. Double-click an empty place: a note.")}</p>
    {/if}
  </div>
</div>

{#if menu}
  <SceneMenu {tr} {...menu} paint={(c) => paint(menu!.at, c)} sum={() => sum(menu!.at)} go={() => open(menu!.at)} close={() => (menu = null)} />
{/if}

<style>
  .board {
    display: flex;
    flex-direction: column;
    height: 100%;
    color: var(--chrome-fg);
    font: 15px/1.4 var(--sans);
    background: var(--page);
  }
  .bar {
    display: flex;
    flex: none;
    gap: 22px;
    align-items: center;
    min-height: 42px;
    padding: 0 20px;
    color: var(--chrome-muted);
    border-bottom: 1px solid var(--chrome-line);
  }
  .bar button {
    padding: 10px 0;
    color: var(--chrome-muted);
    font: inherit;
    white-space: nowrap;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .bar .add,
  .bar button:hover,
  .bar [aria-pressed="true"] {
    color: var(--chrome-fg);
  }
  .bar .add,
  .bar [aria-pressed="true"] {
    font-weight: 700;
  }
  .hint {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: 14px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .looks {
    display: flex;
    gap: 18px;
  }
  .wall {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: auto;
    overscroll-behavior: contain;
    background-color: var(--page);
    user-select: none;
  }
  .wall.over,
  .wall.over .card {
    cursor: grab;
  }
  /* Real cork's grain, a tile that meets itself; dimmed when the rest is. */
  .cork .wall {
    background: url("./cork.webp") 0 0 / 460px local #a87c4f;
  }
  :global(:root[data-mode="dark"]) .cork .wall {
    background-image: linear-gradient(rgba(18, 11, 5, 0.42), rgba(18, 11, 5, 0.42)), url("./cork.webp");
    background-size: auto, 460px;
  }
  canvas {
    position: sticky;
    top: 0;
    left: 0;
    z-index: 3;
    display: block;
    pointer-events: none;
  }
  .inner {
    position: relative;
  }
  .card {
    position: absolute;
    z-index: 1;
    display: flex;
    flex-direction: column;
    width: var(--w);
    height: var(--h);
    padding: 22px 15px 10px;
    background: color-mix(in srgb, var(--page) 90%, var(--chrome-fg));
    transform: rotate(var(--turn));
    transform-origin: 50% 5px;
    cursor: grab;
    touch-action: none;
  }
  .card.carried {
    z-index: 2;
    cursor: grabbing;
  }
  .card:focus-visible,
  .pin:focus-visible {
    outline: 2px solid var(--mark);
    outline-offset: 2px;
  }
  .card.under {
    outline: 3px solid var(--mark);
  }
  .card.faint {
    opacity: 0.45;
  }
  .card b {
    display: -webkit-box;
    flex: none;
    overflow: hidden;
    line-height: 1.3;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow-wrap: anywhere;
  }
  .card p {
    flex: 0 1 auto;
    min-height: 0;
    margin: 4px 0 0;
    overflow: hidden;
    font-size: 14px;
    line-height: 1.35;
    overflow-wrap: anywhere;
  }
  .card .first,
  .card i {
    color: var(--chrome-muted);
  }
  .card i {
    flex: none;
    margin-top: auto;
    padding-top: 4px;
    font-size: 13px;
    font-style: normal;
  }
  .card.hidden {
    font-style: italic;
  }
  .note {
    background: var(--page);
    border: 1px solid var(--chrome-muted);
  }
  .note p {
    white-space: pre-wrap;
  }
  textarea {
    flex: 1;
    width: 100%;
    padding: 0;
    color: inherit;
    font: 14px/1.35 var(--sans);
    background: none;
    border: 0;
    outline: none;
    resize: none;
    user-select: text;
    touch-action: auto;
    cursor: text;
  }
  textarea::placeholder {
    color: inherit;
    opacity: 0.6;
  }
  /* Paper on cork is paper by day and by night. */
  .cork .card {
    color: #1a1a1a;
    background: #fbfaf5;
    box-shadow:
      0 1px 2px rgba(20, 10, 0, 0.45),
      0 7px 12px rgba(20, 10, 0, 0.28);
  }
  .cork .card.carried {
    box-shadow:
      0 2px 3px rgba(20, 10, 0, 0.3),
      0 18px 24px rgba(20, 10, 0, 0.34);
  }
  .cork .note {
    background: #fdefa0;
    border: 0;
  }
  .cork .card .first,
  .cork .card i {
    color: #5c5a55;
  }
  .pin {
    position: absolute;
    z-index: 4;
    width: 34px;
    height: 34px;
    margin: -17px 0 0 -17px;
    padding: 0;
    background: none;
    border: 0;
    cursor: crosshair;
    touch-action: none;
  }
  .pin::after {
    content: "";
    position: absolute;
    inset: 9px;
    background: var(--c, var(--chrome-muted));
    border-radius: 50%;
  }
  .pin:hover:not(:disabled)::after,
  .pin.under::after {
    inset: 7px;
  }
  .cork .pin::after {
    background: radial-gradient(circle at 36% 30%, rgba(255, 255, 255, 0.75), rgba(255, 255, 255, 0) 34%), radial-gradient(circle at 50% 50%, transparent 52%, rgba(0, 0, 0, 0.28)), var(--c, #d9d4c8);
    box-shadow: 2px 5px 4px rgba(20, 10, 0, 0.45);
  }
  .tied {
    position: absolute;
    z-index: 6;
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 242px;
    padding: 12px;
    color: var(--chrome-fg);
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  .tied input {
    padding: 7px 9px;
    color: var(--chrome-fg);
    font: 15px var(--sans);
    background: var(--chrome-2);
    border: 0;
    user-select: text;
  }
  .tied input:focus {
    outline: 2px solid var(--mark);
  }
  .tied > button {
    padding: 0;
    color: inherit;
    font: inherit;
    text-align: left;
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 4px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .dyes {
    display: flex;
    gap: 12px;
  }
  .dyes button {
    width: 28px;
    height: 28px;
    background: var(--c);
    border: 0;
    cursor: pointer;
  }
  .dyes [aria-pressed="true"] {
    outline: 3px solid var(--mark);
    outline-offset: 2px;
  }
  .none {
    position: absolute;
    top: 44px;
    left: 44px;
    margin: 0;
  }
  .cork .none {
    padding: 10px 14px;
    color: #1a1a1a;
    background: #fbfaf5;
  }
  .unseen {
    position: absolute;
    top: 0;
    left: 0;
    width: 1px;
    height: 1px;
    margin: 0;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
  }
  @media (max-width: 720px) {
    .bar {
      gap: 14px;
      padding: 0 14px;
    }
    .hint {
      display: none;
    }
    .looks {
      margin-left: auto;
    }
  }
</style>
