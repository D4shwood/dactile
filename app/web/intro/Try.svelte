<script lang="ts" module>
  export interface Line {
    id: number;
    who: string;
    text: string;
  }
</script>

<script lang="ts">
  // A scene anyone can go on writing, as in the app: Enter gives the turn to
  // the other one, and the name comes by itself.
  import { onMount, tick } from "svelte";

  let { lines = $bindable(), colors }: { lines: Line[]; colors: Record<string, string> } = $props();

  let list: HTMLElement;
  let next = 100;
  /// Someone wrote here: what writes itself stops.
  let touched = $state(false);

  const field = (i: number) => list.querySelectorAll("textarea")[i];
  const other = (who: string) => (who === "ADA" ? "BARAN" : "ADA");

  /// As tall as what is in it.
  function grow(t: HTMLTextAreaElement) {
    const fit = () => {
      t.style.height = "0";
      t.style.height = `${t.scrollHeight}px`;
    };
    // Again at each letter, whoever writes it.
    $effect(() => {
      void lines[Number(t.dataset.at)]?.text;
      fit();
    });
    const o = new ResizeObserver(([e]) => {
      if (e.contentRect.width !== was) fit();
      was = e.contentRect.width;
    });
    let was = 0;
    o.observe(t);
    return () => o.disconnect();
  }

  async function key(e: KeyboardEvent, i: number) {
    touched = true;
    const line = lines[i];
    if (e.key === "Enter" && !e.isComposing) {
      e.preventDefault();
      if (!line.text.trim() || lines.length > 40) return;
      const at = (e.currentTarget as HTMLTextAreaElement).selectionStart;
      lines.splice(i + 1, 0, { id: next++, who: other(line.who), text: line.text.slice(at).trimStart() });
      line.text = line.text.slice(0, at).trimEnd();
      await tick();
      field(i + 1).focus();
      field(i + 1).setSelectionRange(0, 0);
    } else if (e.key === "Backspace" && !line.text && lines.length > 1) {
      e.preventDefault();
      lines.splice(i, 1);
      await tick();
      field(Math.max(0, i - 1)).focus();
    }
  }

  onMount(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const line = lines[2];
    const words = line.text;
    let timer: ReturnType<typeof setTimeout>;
    line.text = "";
    let n = 0;
    const write = () => {
      if (touched) return void (line.text ||= words);
      line.text = words.slice(0, ++n);
      if (n < words.length) timer = setTimeout(write, 38 + Math.random() * 50);
    };
    const seen = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        seen.disconnect();
        timer = setTimeout(write, 700);
      },
      { threshold: 0.6 },
    );
    seen.observe(list);
    return () => {
      seen.disconnect();
      clearTimeout(timer);
    };
  });
</script>

<div class="lines" bind:this={list}>
  {#each lines as line, i (line.id)}
    <div class="line">
      <button
        style:color={colors[line.who]}
        title="Konuşanı değiştir"
        onclick={() => {
          touched = true;
          line.who = other(line.who);
        }}>{line.who}</button
      >
      <div class={{ yours: !touched && i === lines.length - 1 }}>
        <textarea
          rows="1"
          spellcheck="false"
          aria-label="{line.who} konuşuyor"
          placeholder={i === lines.length - 1 ? "Sıra sende. Yaz, sonra Enter'a bas." : ""}
          bind:value={line.text}
          data-at={i}
          {@attach grow}
          onfocus={() => (touched = true)}
          onkeydown={(e) => key(e, i)}
        ></textarea>
      </div>
    </div>
  {/each}
</div>

<style>
  .line {
    display: grid;
    grid-template-columns: var(--names) minmax(0, 1fr);
    gap: var(--gap);
    margin: 0 0 0.35em;
    animation: come 0.25s;
  }
  @keyframes come {
    from {
      opacity: 0;
      transform: translateY(-6px);
    }
  }
  button {
    align-self: start;
    padding: 0;
    border: 0;
    background: none;
    font-size: 0.72em;
    font-weight: 700;
    line-height: 2.15;
    text-align: right;
    cursor: pointer;
  }
  /* A cursor waits where one would go on, until they do. */
  .yours {
    position: relative;
  }
  .yours::before {
    content: "";
    position: absolute;
    top: 0.2em;
    left: -4px;
    width: 2px;
    height: 1.2em;
    background: #e63e1e;
    animation: blink 1.06s steps(1) infinite;
  }
  @keyframes blink {
    50% {
      opacity: 0;
    }
  }
  textarea {
    display: block;
    width: 100%;
    margin: 0;
    padding: 0;
    overflow: hidden;
    resize: none;
    border: 0;
    border-radius: 0;
    background: none;
    color: inherit;
    font: inherit;
    outline: none;
  }
  textarea::placeholder {
    color: #6b6b6b;
    font-style: italic;
  }
  button:focus-visible {
    outline: 3px solid #e63e1e;
  }
  @media (prefers-reduced-motion: reduce) {
    .line {
      animation: none;
    }
  }
</style>
