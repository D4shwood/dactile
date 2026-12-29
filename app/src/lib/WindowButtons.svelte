<!-- The window's own buttons, on the app's top line: the desktop draws no bar
     over it (`decorations` in tauri.conf.json). What takes hold of the window
     says so with `data-tauri-drag-region`, and keeps `--window-buttons` free
     on its right. Not in the browser, whose window is its own. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  let { tr }: { tr: boolean } = $props();
  const l = (t: string, e: string) => (tr ? t : e);

  const win = getCurrentWindow();
  let large = $state(false);
  let full = $state(false);

  async function look() {
    [large, full] = await Promise.all([win.isMaximized(), win.isFullscreen()]);
  }

  onMount(() => {
    document.documentElement.style.setProperty("--window-buttons", "138px");
    void look();
    const off = win.onResized(() => void look());
    return () => void off.then((f) => f());
  });
</script>

{#if !full}
  {#if !large}<div class="edge"></div>{/if}
  <div class="window" role="group" aria-label={l("Pencere", "Window")}>
    <button tabindex="-1" aria-label={l("Küçült", "Minimize")} title={l("Küçült", "Minimize")} onclick={() => win.minimize()}>
      <svg viewBox="0 0 10 10"><path d="M0 5.5h10" /></svg>
    </button>
    <button
      tabindex="-1"
      aria-label={large ? l("Önceki boyut", "Restore") : l("Büyüt", "Maximize")}
      title={large ? l("Önceki boyut", "Restore") : l("Büyüt", "Maximize")}
      onclick={() => win.toggleMaximize()}
    >
      <svg viewBox="0 0 10 10"><path d={large ? "M.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2" : "M.5.5h9v9h-9z"} /></svg>
    </button>
    <button class="close" tabindex="-1" aria-label={l("Pencereyi kapat", "Close the window")} title={l("Kapat", "Close")} onclick={() => win.close()}>
      <svg viewBox="0 0 10 10"><path d="M.5.5l9 9M9.5.5l-9 9" /></svg>
    </button>
  </div>
{/if}

<style>
  /* Over everything, a question's veil too: the window can always be shut. */
  .window {
    position: fixed;
    top: 0;
    right: 0;
    z-index: 500;
    display: flex;
    height: 47px;
  }
  button {
    display: grid;
    place-items: center;
    width: 46px;
    padding: 0;
    color: var(--chrome-muted);
    background: none;
    border: 0;
  }
  button:hover {
    color: var(--chrome-fg);
    background: var(--hover);
  }
  .close:hover {
    color: #fff;
    background: #e63e1e;
  }
  svg {
    width: 10px;
    height: 10px;
    overflow: visible;
    fill: none;
    stroke: currentColor;
    shape-rendering: crispEdges;
  }
  .close svg {
    shape-rendering: auto;
  }
  /* Where the window ends, over another as dark. */
  .edge {
    position: fixed;
    inset: 0;
    z-index: 499;
    border: 1px solid var(--chrome-line);
    pointer-events: none;
  }
</style>
