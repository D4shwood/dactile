<script lang="ts">
  // The line under the rehearsal's page: what to do now, and that it was
  // done. A way out always at its end.
  import { touch } from "./pointer";
  import { says } from "./rehearsal";

  let {
    tr,
    done,
    end,
    begin,
  }: {
    tr: boolean;
    /// How far the play says they are; 4 when its PDF was made.
    done: 0 | 1 | 2 | 3 | 4;
    /// Enough of it.
    end: () => void;
    /// To a play of their own.
    begin: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  /// What it says follows a moment after, not with the first letter written.
  const WAIT = 1200;
  const READ = 7000;
  let shown = $state<0 | 1 | 2 | 3 | 4>(0);
  let next = $state(false);
  $effect(() => {
    const to = done;
    if (to === shown) return;
    const t = setTimeout(() => ((shown = to), (next = false)), WAIT);
    return () => clearTimeout(t);
  });
  $effect(() => {
    void shown;
    const t = setTimeout(() => (next = true), READ);
    return () => clearTimeout(t);
  });
  const words = $derived(says(tr, touch(), shown));
  const text = $derived((next && words[1]) || words[0]);
</script>

<aside class="rehearsal" aria-label={l("Prova", "Rehearsal")}>
  {#key text}<p role="status">{text}</p>{/key}
  {#if shown === 4}
    <button class="begin" onclick={begin}>{l("Yeni bir oyuna başla", "Start a new play")}</button>
  {/if}
  <button onclick={end}>{l("Bitir", "Finish")}</button>
</aside>

<style>
  .rehearsal {
    display: flex;
    flex: none;
    gap: 8px 24px;
    align-items: center;
    justify-content: center;
    padding: 14px 20px;
    color: var(--fg);
    font: 16px/1.45 var(--sans);
    background: var(--marker);
  }
  p {
    max-width: 780px;
    margin: 0;
    animation: come 0.35s ease-out;
  }
  button {
    flex: none;
    padding: 4px 0;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .begin {
    padding: 8px 18px;
    color: var(--on-claret);
    font-weight: 700;
    text-decoration: none;
    background: var(--claret);
  }
  button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  @keyframes come {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    p {
      animation: none;
    }
  }
  @media (max-width: 720px) {
    .rehearsal {
      flex-wrap: wrap;
      justify-content: space-between;
      padding: 10px 14px;
      font-size: 15px;
    }
    p {
      flex: 1 1 60%;
    }
  }
</style>
