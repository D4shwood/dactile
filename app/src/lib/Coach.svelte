<script lang="ts">
  // A box that points at a part of the screen, and a frame around the part:
  // what someone new is shown in their first play (beginning.svelte.ts).
  import type { Spot } from "./beginning.svelte";

  let { spot, quit }: { spot: Spot; quit: () => void } = $props();

  let box = $state<HTMLElement>();
  /// The part's place on the screen, and the box's beside it.
  let part = $state({ x: 0, y: 0, w: 0, h: 0 });
  /// It is on the screen: not while the board is open over it, say.
  let there = $state(true);
  let put = $state({ x: 0, y: 0, side: "under", tip: 0 });

  function place() {
    const r = document.querySelector(spot.at)?.getBoundingClientRect();
    there = !!r?.width;
    if (!r || !box) return;
    const [W, H] = [innerWidth, innerHeight];
    const { offsetWidth: w, offsetHeight: h } = box;
    const gap = 14;
    const next = { x: r.x, y: r.y, w: r.width, h: Math.min(r.height, H - r.y) };
    // A tall part has it at its side.
    const beside = r.height > H / 2 && r.right + gap + w < W;
    const middle = r.x + Math.min(r.width / 2, 140);
    const x = beside ? r.right + gap : Math.max(8, Math.min(middle - 40, W - w - 8));
    const under = r.bottom + gap + h < H;
    const y = beside ? r.y + 24 : under ? r.bottom + gap : r.y - gap - h;
    const side = beside ? "beside" : under ? "under" : "over";
    const at = { x, y, side, tip: beside ? 24 : Math.max(16, Math.min(middle - x, w - 24)) };
    if (JSON.stringify([next, at]) !== JSON.stringify([part, put])) [part, put] = [next, at];
  }

  $effect(() => {
    document.querySelector(spot.at)?.scrollIntoView({ block: "nearest", inline: "center" });
    place();
    // Panels open and close beside it.
    const clock = setInterval(place, 150);
    return () => clearInterval(clock);
  });
</script>

<svelte:window onresize={place} onkeydowncapture={(e) => e.key === "Escape" && (e.preventDefault(), e.stopPropagation(), quit())} />

<div hidden={!there} class={["frame", { small: part.w < 200 }]} style="left:{part.x}px;top:{part.y}px;width:{part.w}px;height:{part.h}px"></div>
<div hidden={!there} class="coach spot {put.side}" role="status" bind:this={box} style="left:{put.x}px;top:{put.y}px;--tip:{put.tip}px">
  <small>{spot.count}</small>
  <p>{#each spot.text.split("*") as s, i (i)}{#if i % 2}<b>{s}</b>{:else}{s}{/if}{/each}</p>
  {#each spot.does as d (d.label)}
    <!-- The keyboard stays the play's: what is written goes on the page. -->
    <button type="button" onmousedown={(e) => e.preventDefault()} onclick={d.run}>{d.label}</button>
  {/each}
</div>

<style>
  .frame {
    position: fixed;
    z-index: 30;
    outline: 3px solid var(--mark);
    outline-offset: -3px;
    pointer-events: none;
  }
  /* A word has it around, not over, its letters. */
  .frame.small {
    outline-offset: 5px;
  }
  .spot {
    position: fixed;
    z-index: 31;
    width: min(330px, calc(100vw - 16px));
  }
</style>
