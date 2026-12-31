<script lang="ts">
  // Beside the way in: a scene of the example play. A door ajar in the snow,
  // someone in it, and what is said. Drawn here, flat, in the logo's colours;
  // night whatever the page is.
  const random = (() => {
    let r = 7;
    return () => (r = (r * 16807) % 2147483647) / 2147483647;
  })();
  const snow = Array.from({ length: 56 }, () => {
    const long = 9 + random() * 12;
    return { x: random() * 1060, y: random() * 1000, size: 3 + random() * 6, long, since: -random() * long, faint: 0.35 + random() * 0.6 };
  });
</script>

<div class="scene" aria-hidden="true">
  <svg viewBox="0 0 1000 1000" preserveAspectRatio="xMidYMid slice">
    <path class="light" d="M610 250H800V700H610ZM610 699H800L980 1000H250Z" />
    <path class="door" d="M610 250L700 285V745L610 700Z" />
    <path class="dark" d="M712 700V560a22 22 0 1 1 44 0V700ZM722 520a12 12 0 1 1 24 0a12 12 0 1 1-24 0ZM712 698H756L700 900H560Z" />
    {#each snow as s, i (i)}
      <rect
        x={s.x}
        y={s.y}
        width={s.size}
        height={s.size}
        opacity={s.faint}
        style:--up="{-s.y - 40}px"
        style:animation-duration="{s.long}s"
        style:animation-delay="{s.since}s"
      />
    {/each}
  </svg>
  <div class="said">
    <p><b>ADA</b> Kapıyı kim açık bıraktı?</p>
    <p><b>BARAN</b> Rüzgâr açtı, kar getirdi.</p>
  </div>
</div>

<style>
  .scene {
    position: sticky;
    top: 0;
    height: 100vh;
    overflow: clip;
    background: #121212;
    color: #f6efe0;
  }
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .light {
    fill: #f6efe0;
  }
  .door {
    fill: #e63e1e;
  }
  .dark {
    fill: #121212;
  }
  rect {
    fill: #fff;
    animation: fall linear infinite;
  }
  @keyframes fall {
    from {
      transform: translate(0, var(--up));
    }
    to {
      transform: translate(-60px, calc(var(--up) + 1100px));
    }
  }
  .said {
    position: absolute;
    top: 9%;
    left: 7%;
    max-width: 60%;
    font-size: clamp(20px, 2.1vw, 31px);
    line-height: 1.35;
  }
  p {
    margin: 0;
    animation: said 0.7s 0.5s backwards;
  }
  p + p {
    animation-delay: 2s;
  }
  @keyframes said {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  b {
    margin-right: 0.5em;
    font-size: 0.62em;
    color: #ff5a3a;
  }
  @media (max-width: 860px) {
    .scene {
      position: relative;
      height: 190px;
    }
    .said {
      top: 18px;
      left: 20px;
      max-width: 56%;
      font-size: 16px;
    }
    b {
      display: block;
      font-size: 11px;
    }
  }
  @media (max-width: 860px) and (max-height: 560px) {
    .scene {
      display: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    rect,
    p {
      animation: none;
    }
  }
</style>
