<script lang="ts">
  // The play's scenes on a board: cards to drag about, the thread between
  // their pins going with them.
  let { cards }: { cards: { name: string; says: string; color: string }[] } = $props();

  const WIDE = [
    [3, 8],
    [37, 24],
    [70, 6],
    [52, 60],
    [12, 58],
  ];
  const NARROW = [
    [2, 3],
    [52, 14],
    [6, 36],
    [53, 48],
    [4, 70],
  ];
  const THREADS = [
    [0, 1],
    [1, 2],
    [1, 3],
    [4, 3],
  ];

  let w = $state(0);
  let h = $state(0);
  let cardWide = $state(0);
  let moved = $state<Record<number, [number, number]>>({});
  let top = $state<number[]>([]);
  let held = $state(-1);

  /// Where a card is: hundredths of the board.
  const spot = (i: number) => moved[i] ?? (w && w < 620 ? NARROW : WIDE)[i];
  const pin = (i: number) => [(spot(i)[0] / 100) * w + cardWide / 2, (spot(i)[1] / 100) * h + 4];
  /// A thread hangs by as much as it is slack.
  const thread = ([a, b]: number[]) => {
    const [x, y] = pin(a);
    const [u, v] = pin(b);
    const sag = 26 + Math.max(0, 260 - Math.hypot(u - x, v - y)) * 0.35;
    return `M${x} ${y}Q${(x + u) / 2} ${Math.max(y, v) * 0.4 + ((y + v) / 2) * 0.6 + sag} ${u} ${v}`;
  };

  function put(i: number, x: number, y: number) {
    const most = 100 - (cardWide / w) * 100;
    moved[i] = [Math.max(0, Math.min(most, x)), Math.max(0, Math.min(74, y))];
  }

  function take(e: PointerEvent, i: number) {
    const card = e.currentTarget as HTMLElement;
    card.setPointerCapture(e.pointerId);
    held = i;
    top = [...top.filter((n) => n !== i), i];
    const [x, y] = spot(i);
    const from = [e.clientX, e.clientY];
    const move = (e: PointerEvent) => put(i, x + ((e.clientX - from[0]) / w) * 100, y + ((e.clientY - from[1]) / h) * 100);
    const drop = () => {
      held = -1;
      card.removeEventListener("pointermove", move);
      for (const on of ["pointerup", "pointercancel"] as const) card.removeEventListener(on, drop);
    };
    card.addEventListener("pointermove", move);
    for (const on of ["pointerup", "pointercancel"] as const) card.addEventListener(on, drop);
  }

  const STEPS: Record<string, [number, number]> = { ArrowLeft: [-3, 0], ArrowRight: [3, 0], ArrowUp: [0, -3], ArrowDown: [0, 3] };
  function step(e: KeyboardEvent, i: number) {
    const by = STEPS[e.key];
    if (!by) return;
    e.preventDefault();
    put(i, spot(i)[0] + by[0], spot(i)[1] + by[1]);
  }
</script>

<div class="board" bind:clientWidth={w} bind:clientHeight={h}>
  <svg class="threads" aria-hidden="true">
    {#each THREADS as t (t.join())}<path d={thread(t)} />{/each}
  </svg>
  {#each cards as c, i (i)}
    <button
      class={{ held: held === i }}
      style:left="{spot(i)[0]}%"
      style:top="{spot(i)[1]}%"
      style:z-index={top.indexOf(i) + 1}
      style:--c={c.color}
      bind:offsetWidth={null, (v) => (cardWide = v ?? cardWide)}
      aria-label="{c.name}, ok tuşlarıyla taşınır"
      onpointerdown={(e) => take(e, i)}
      onkeydown={(e) => step(e, i)}
    >
      <b>{i + 1}. {c.name}</b>
      <span>{c.says}</span>
    </button>
  {/each}
  <svg aria-hidden="true">
    {#each cards as c, i (i)}<circle cx={pin(i)[0]} cy={pin(i)[1]} r="7" fill={c.color} />{/each}
  </svg>
</div>

<style>
  .board {
    position: relative;
    height: clamp(430px, 62vh, 600px);
    /* Dots, as the app's board has. */
    background-image: radial-gradient(#cfcfcf 1.2px, transparent 1.4px);
    background-size: 26px 26px;
  }
  button {
    position: absolute;
    display: grid;
    align-content: start;
    gap: 6px;
    width: clamp(138px, 27%, 270px);
    min-height: 124px;
    padding: 22px 14px 14px;
    border: 0;
    border-radius: 0;
    background: #e9e9e9;
    color: #111;
    text-align: left;
    cursor: grab;
    touch-action: none;
    transition: transform 0.15s;
  }
  button:hover {
    background: #e2e2e2;
  }
  .held {
    cursor: grabbing;
    transform: rotate(-1.5deg) scale(1.03);
  }
  button:focus-visible {
    outline: 3px solid #e63e1e;
  }
  b {
    font-size: clamp(15px, 0.95vw, 18px);
    line-height: 1.3;
  }
  span {
    display: -webkit-box;
    overflow: hidden;
    font-size: clamp(14px, 0.87vw, 16px);
    line-height: 1.4;
    color: #555;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }
  svg {
    position: absolute;
    inset: 0;
    z-index: 20;
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none;
  }
  .threads {
    z-index: 0;
  }
  path {
    fill: none;
    stroke: #e63e1e;
    stroke-width: 2;
  }
  @media (prefers-reduced-motion: reduce) {
    button {
      transition: none;
    }
  }
</style>
