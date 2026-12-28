<script lang="ts">
  // What stands beside the page in the new look: its name, a way out, and
  // what it holds. On a phone it comes up from below, the page in sight.
  import type { Snippet } from "svelte";

  let { tr, title, close, children, foot }: { tr: boolean; title: string; close: () => void; children: Snippet; foot?: Snippet } = $props();
</script>

<aside class="beside" aria-label={title}>
  <header>
    <strong>{title}</strong>
    <button type="button" title="Esc" onclick={close}>{tr ? "Kapat" : "Close"}</button>
  </header>
  <div class="holds">{@render children()}</div>
  {#if foot}<footer>{@render foot()}</footer>{/if}
</aside>

<style>
  .beside {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    color: var(--chrome-fg);
    font: 14px/1.45 var(--sans);
    background: var(--page);
  }
  header,
  footer {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    min-height: 40px;
    padding: 0 16px;
  }
  footer {
    border-top: 1px solid var(--chrome-line);
  }
  .holds {
    flex: 1;
    min-width: 0;
    min-height: 0;
    padding: 0 16px 24px;
    overflow: hidden auto;
  }
  header button,
  footer :global(button) {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  header button:hover,
  footer :global(button:hover) {
    color: var(--chrome-fg);
  }
  header button:focus-visible,
  footer :global(button:focus-visible) {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  @media (max-width: 900px) {
    .beside {
      position: absolute;
      inset: auto 0 0;
      z-index: 8;
      height: 52%;
      border-top: 1px solid var(--chrome-fg);
    }
  }
</style>
