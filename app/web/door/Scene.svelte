<script lang="ts">
  // The mill of the example play, at night, in the snow: its door ajar, and
  // someone in it. Drawn here, flat, in the logo's colours; night whatever
  // the page is. `at` and `low` say where
  // its door is, across and down; `into` walks up to it and through, 0 to 1.
  import { onMount } from "svelte";

  let { at = 0.6, near = 1, low = 0.585, into = 0 }: { at?: number; near?: number; low?: number; into?: number } = $props();

  /// The door's middle, and what a view 1000 high looks at.
  const DOOR = { x: 1120, y: 585 };

  let w = $state(1600);
  let h = $state(900);
  const ease = (k: number) => k * k * (3 - 2 * k);
  const view = $derived.by(() => {
    const k = ease(into);
    // As one walks: each step makes the door larger by as much.
    const high = (1000 / near) * Math.pow(0.17 * near * Math.min(1, w / h / 1.7 + 0.35), k);
    const wide = (high * w) / h;
    const x = at + (0.5 - at) * k;
    const y = low * (1 - k) + 0.5 * k;
    return `${DOOR.x - wide * x} ${DOOR.y - high * y} ${wide} ${high}`;
  });
  /// Whoever stands in the door goes in first.
  const gone = $derived(Math.min(1, into * 2.2));

  let canvas: HTMLCanvasElement;
  onMount(() => {
    const c = canvas.getContext("2d")!;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const flakes = Array.from({ length: 260 }, () => {
      const deep = Math.random() ** 2;
      return { x: Math.random(), y: Math.random(), deep, size: 1.5 + deep * 6, sway: Math.random() * 6 };
    });
    let wind = 0;
    let blow = 0;
    let last = 0;
    let px = 0;
    let frame = 0;
    let seen = true;
    const draw = (now: number) => {
      const dt = Math.min(50, now - last) / 1000;
      last = now;
      const dpr = Math.min(2, devicePixelRatio);
      if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
        canvas.width = Math.round(w * dpr);
        canvas.height = Math.round(h * dpr);
      }
      c.setTransform(dpr, 0, 0, dpr, 0, 0);
      c.clearRect(0, 0, w, h);
      blow *= 0.985;
      wind += (blow - wind) * 0.05;
      c.fillStyle = "#fff";
      const many = Math.min(flakes.length, Math.round((w * h) / 4500));
      for (const f of flakes.slice(0, many)) {
        f.y += (dt * (26 + f.deep * 95) * (1 + into * 2)) / h;
        f.x += (dt * (-14 - f.deep * 34 + wind * (0.4 + f.deep) + Math.sin(now / 900 + f.sway) * 12)) / w;
        if (f.y > 1.02) [f.y, f.x] = [-0.02, Math.random()];
        f.x = ((f.x % 1) + 1) % 1;
        c.globalAlpha = (0.3 + f.deep * 0.65) * (1 - into);
        c.fillRect(f.x * w, f.y * h, f.size, f.size);
      }
      if (!still && seen) frame = requestAnimationFrame(draw);
    };
    // Only while it is on the screen.
    const watch = new IntersectionObserver(([e]) => {
      cancelAnimationFrame(frame);
      seen = e.isIntersecting;
      if (seen) frame = requestAnimationFrame(draw);
    });
    watch.observe(canvas);
    // The snow gives way to a hand waved through it.
    const wave = (e: PointerEvent) => {
      blow = Math.max(-420, Math.min(420, blow + (e.clientX - px) * 1.6));
      px = e.clientX;
    };
    addEventListener("pointermove", wave, { passive: true });
    return () => {
      cancelAnimationFrame(frame);
      watch.disconnect();
      removeEventListener("pointermove", wave);
    };
  });
</script>

<div class="scene" aria-hidden="true" bind:clientWidth={w} bind:clientHeight={h}>
  <svg viewBox={view} preserveAspectRatio="none">
    <!-- Hills, and the ground the mill stands on. -->
    <path fill="#1a1a1a" d="M-3000 640Q-900 470 -100 610T900 590T1900 560T5000 640V3000H-3000Z" />
    <path fill="#222" d="M150 640l26 -110l26 110ZM196 640l20 -80l20 80ZM310 636l30 -130l30 130ZM1560 628l28 -120l28 120ZM1622 628l20 -84l20 84ZM1780 630l32 -140l32 140Z" />
    <!-- The mill. -->
    <path fill="#262626" d="M925 725L988 180H1252L1315 725Z" />
    <path fill="#303030" d="M1190 180H1252L1315 725H1215Z" />
    <path fill="#191919" d="M968 184L1012 92Q1120 20 1228 92L1272 184Z" />
    {#if w > h * 0.7}
      <path fill="#f6efe0" d="M1098 300h44v52h-44Z" />
      <path stroke="#262626" stroke-width="6" d="M1120 300v52M1098 326h44" />
    {/if}
    <g transform="translate(1120 140)">
      <g class="sails" fill="none" stroke="#4a4a4a" stroke-width="7">
        {#each [0, 90, 180, 270] as turn (turn)}
          <path transform="rotate({turn})" d="M0 0V-390M0 -380H66V-70H0M0 -318H66M0 -256H66M0 -194H66M0 -132H66" />
        {/each}
      </g>
    </g>
    <circle cx="1120" cy="140" r="17" fill="#e63e1e" />
    <!-- Snow on the ground, and the light on it. -->
    <path fill="#353535" d="M-3000 760Q-400 690 500 728T1500 722T5000 770V4000H-3000Z" />
    <path fill="#f6efe0" d="M1040 726H1200L1700 1700H380Z" />
    <path fill="#d8cfbb" d="M935 850h20v9h-20ZM968 884h23v10h-23ZM902 922h26v11h-26ZM940 966h29v13h-29ZM862 1012h33v14h-33ZM908 1066h37v16h-37Z" />
    <!-- The door, and the way in. -->
    <path fill="#f6efe0" d="M1040 444H1200V727H1040Z" />
    <path fill="#e63e1e" d="M1040 444L948 412V768L1040 727Z" />
    <path fill="#a92a10" d="M1040 444L1031 441V731L1040 727Z" />
    <circle cx="966" cy="592" r="7" fill="#111" />
    <g opacity={1 - gone} transform="translate({1146 - gone * 26} {727 - gone * 14}) scale({1 - gone * 0.35})">
      <path fill="#d8cfbb" d="M-20 0H20L74 214H-46Z" />
      <path fill="#111" d="M-24 0L-19 -118Q-17 -146 0 -146T19 -118L24 0Z" />
      <circle cx="0" cy="-166" r="17" fill="#111" />
      <path fill="#e63e1e" d="M-19 -148H19V-136H-19ZM8 -140L20 -96L9 -94L0 -138Z" />
    </g>
  </svg>
  <canvas bind:this={canvas}></canvas>
</div>

<style>
  .scene {
    position: absolute;
    inset: 0;
    overflow: clip;
    background: #111;
  }
  svg,
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .sails {
    transform-origin: 0 0;
    rotate: 24deg;
    animation: turn 70s linear infinite;
  }
  @keyframes turn {
    to {
      transform: rotate(-360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .sails {
      animation: none;
    }
  }
</style>
