<script lang="ts">
  // Two people in one scene, each writing a line of it at the same time.
  import { onMount } from "svelte";
  let { colors }: { colors: Record<string, string> } = $props();

  const LINES = [
    { who: "CEM", by: "Ece", color: "#2f62ae", text: "Kimse yok mu? Bir ışık olsun yeter." },
    { who: "DENİZ", by: "", color: "", text: "Işık değirmende. Ama değirmenci konuk sevmez." },
    { who: "CEM", by: "Baran", color: "#b3230a", text: "Ben konuk sayılmam. Beş dakika ısınır, giderim." },
  ];
  let shown = $state(LINES.map((l) => l.text.length));
  let list: HTMLElement;

  onMount(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const timers: ReturnType<typeof setTimeout>[] = [];
    shown[0] = 9;
    shown[2] = 4;
    const write = (i: number) => {
      shown[i] += 1;
      if (shown[i] < LINES[i].text.length) timers[i] = setTimeout(write, 60 + Math.random() * 110, i);
    };
    const seen = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        seen.disconnect();
        timers[0] = setTimeout(write, 500, 0);
        timers[2] = setTimeout(write, 1100, 2);
      },
      { threshold: 0.7 },
    );
    seen.observe(list);
    return () => {
      seen.disconnect();
      timers.forEach(clearTimeout);
    };
  });
</script>

<div bind:this={list} role="img" aria-label="Ece ile Baran aynı sahneyi birlikte yazıyor">
  {#each LINES as l, i (i)}
    <div class="line">
      <b style:color={colors[l.who]}>{l.who}</b>
      <span
        >{l.text.slice(0, shown[i])}{#if l.by}<i style:--c={l.color}><em>{l.by}</em></i>{/if}</span
      >
    </div>
  {/each}
</div>

<style>
  .line {
    display: grid;
    grid-template-columns: var(--names) minmax(0, 1fr);
    gap: var(--gap);
    min-height: 1.55em;
    margin: 0 0 0.75em;
  }
  b {
    font-size: 0.72em;
    line-height: 2.15;
    text-align: right;
  }
  i {
    position: relative;
    display: inline-block;
    width: 2px;
    height: 1.2em;
    margin: 0 2px;
    background: var(--c);
    vertical-align: -0.22em;
  }
  em {
    position: absolute;
    top: 0;
    left: 2px;
    padding: 4px 6px;
    background: var(--c);
    color: #fff;
    font: 600 12px/1.1 var(--sans);
  }
</style>
