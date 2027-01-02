<script lang="ts">
  // The mill of the example play, at night, cut in lino, its sails turning
  // slowly. `art/linocut.mjs` makes the two pictures.
  import night from "./art/night.webp";
  import sails from "./art/sails.webp";

  let { low }: { low: boolean } = $props();

  /// The plate is 1300 by 1200; the mill's door is at 635, 862 of it, and
  /// stays in view whatever the window's shape.
  let w = $state(1300);
  let h = $state(1200);
  const size = $derived(Math.max(low ? h / 640 : h / 1060, w / 1300));
  const x = $derived(Math.min(0, Math.max(w - 1300 * size, w * 0.5 - 635 * size)));
  const y = $derived(Math.min(0, Math.max(h - 1200 * size, h * (low ? 0.94 : 0.78) - 862 * size)));
</script>

<div class="mill" aria-hidden="true" bind:clientWidth={w} bind:clientHeight={h}>
  <div style:transform="translate({x}px, {y}px) scale({size})">
    <img src={night} alt="" />
    <img class="sails" src={sails} alt="" />
  </div>
</div>

<style>
  .mill {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: #111;
  }
  .mill div {
    position: absolute;
    width: 1300px;
    height: 1200px;
    transform-origin: 0 0;
  }
  img {
    position: absolute;
    top: 0;
    left: 0;
    width: 1300px;
  }
  .sails {
    top: -170px;
    left: 150px;
    width: 1000px;
    rotate: 14deg;
  }
  @media (prefers-reduced-motion: no-preference) {
    /* In steps, as a print is moved: and a small computer rests between. */
    .sails {
      animation: turn 90s steps(720) infinite;
    }
  }
  @keyframes turn {
    from {
      rotate: 14deg;
    }
    to {
      rotate: 374deg;
    }
  }
</style>
