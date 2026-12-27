<script lang="ts">
  // The line under the page: where the cursor is, what was just said, the
  // play's state (saved, held, live and who is in) and the zoom.
  import type { Opened } from "./api";
  import type { Link, RoomInfo } from "./live";

  let {
    tr,
    opened,
    where,
    message,
    locked,
    held,
    room,
    link,
    dirty,
    zoom,
    theme,
    takePen,
    dropPen,
    again,
    resetZoom,
  }: {
    tr: boolean;
    opened: Opened;
    where: string;
    message: { text: string; warn: boolean } | null;
    locked: boolean;
    /// Why the play can't be written now, when it can't.
    held: string;
    room: RoomInfo | null;
    link: Link;
    dirty: boolean;
    zoom: number;
    /// Empty in the new look, which has no ribbon either.
    theme: string;
    takePen: () => void;
    dropPen: () => void;
    /// Opened again, to try for the pen once its holder has let go.
    again: () => void;
    resetZoom: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
</script>

<footer class="status">
  <span>{where}</span>
  <span class="grow"></span>
  {#if message}<span class={{ warn: message.warn }}>{message.text}</span>{/if}
  {#if opened.live}
    {#if locked}<span class="warn">{held}</span>{/if}
    {#if room?.take}
      <button class="zoom" onclick={takePen}>{l("Kalemi al", "Take the pen")}</button>
    {/if}
    {#if room?.mine && room.mode === "turns" && room.people.length > 1}
      <button class="zoom" onclick={dropPen}>{l("Kalemi bırak", "Give up the pen")}</button>
    {/if}
    <span class="muted">
      {link === "live"
        ? `${l("canlı", "live")} · ${room?.people.join(", ") ?? ""}`
        : link === "offline"
          ? l("bağlantı koptu · yazdıkların bekliyor", "cut off · your writing waits")
          : l("bağlanıyor", "connecting")}
    </span>
  {:else if locked}
    <span class="warn">{held}</span>
    {#if !opened.reader}
      <!-- Opened again: theirs, once they have closed it. -->
      <button class="zoom" onclick={again}>{l("Yeniden dene", "Try again")}</button>
    {/if}
  {:else}
    <span class="muted">{dirty ? l("kaydedilmedi", "unsaved") : l("kaydedildi", "saved")}</span>
  {/if}
  <button class="zoom" title="Ctrl+0" onclick={resetZoom}>{zoom}%</button>
  {#if theme}
    <span class="muted">{theme}</span>
    <span class="muted">Alt: {l("şerit harfleri", "ribbon letters")}</span>
  {/if}
</footer>

<style>
  .status {
    display: flex;
    gap: 14px;
    align-items: center;
    height: 26px;
    padding: 0 12px;
    font-size: 12px;
    background: var(--chrome);
    border-top: 1px solid var(--chrome-line);
  }
  .status > * {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status .grow {
    flex: 1;
  }
  .status .muted {
    color: var(--chrome-muted);
  }
  .status .warn {
    color: var(--accent-ink);
    font-weight: 600;
  }
  .zoom {
    border: 0;
    background: none;
    cursor: pointer;
    color: var(--chrome-muted);
  }
</style>
