<script lang="ts">
  // The archive: the plays taken off the list, to bring back or to erase.
  import { api, type Archived } from "./api";
  import { ask, notify } from "./asking.svelte";
  import { stepErase } from "./site/step.svelte";

  let {
    tr,
    web,
    steps,
    plays,
    bring = api.archiveBack,
    wipe = (at) => (steps ? stepErase(at) : api.archiveErase(at)),
    back,
    changed,
  }: {
    tr: boolean;
    /// On a site, whose backups hold a copy for a while.
    web: boolean;
    /// On a computer whose plays are kept on a site too.
    steps: boolean;
    plays: Archived[];
    /// Out of the archive, and out of it for good: this computer's, unless
    /// it is a site's that is shown.
    bring?: (at: string) => Promise<string>;
    wipe?: (at: string) => Promise<unknown>;
    /// One came back: where it is.
    back: (path: string) => Promise<void>;
    changed: () => Promise<void>;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const day = (s: number) => new Date(s * 1000).toLocaleDateString(tr ? "tr-TR" : "en-GB", { day: "numeric", month: "long", year: "numeric" });
  let busy = $state(false);
  let error = $state("");

  async function run(what: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      await what();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  const restore = (p: Archived, at: Event) =>
    run(async () => {
      const path = await bring(p.path);
      await back(path);
      notify({ text: l(`«${p.title}» oyunlarının arasında.`, `«${p.title}» is among your plays again.`), at });
    });

  async function erase(p: Archived, at: Event) {
    const yes = await ask({
      title: l(`«${p.title}» kalıcı olarak silinsin mi?`, `Erase «${p.title}» for good?`),
      detail: [
        l("Oyun, notları ve eski hâlleri silinir. Geri alınamaz.", "The play, its notes and its earlier versions go. It can't be undone."),
        p.shared ? l("Paylaştığın kişiler de bir daha açamaz.", "Nobody you shared it with can open it again.") : "",
        steps
          ? l(
              "Sitede kopyası varsa o da silinir; başka bilgisayarlardaki kopyalara dokunulmaz.",
              "A copy on the site goes too; copies on other computers are left alone.",
            )
          : "",
        web || steps ? l("Şifreli yedeklerde bir kopyası kalabilir.", "A copy may stay in the encrypted backups.") : "",
      ]
        .filter(Boolean)
        .join(" "),
      yes: l("Kalıcı sil", "Erase"),
      no: l("Vazgeç", "Cancel"),
      danger: true,
      at,
    });
    if (yes)
      await run(async () => {
        await wipe(p.path);
        await changed();
      });
  }
</script>

<h1>{l("Arşiv", "Archive")}</h1>
{#if error}<p class="error">{error}</p>{/if}
{#if !plays.length}
  <p class="none">{l("Arşivde oyun yok.", "Nothing in the archive.")}</p>
{/if}
<ul>
  {#each plays as p (p.path)}
    <li data-archived={p.title}>
      <b>{p.title}{#if p.draft}<em>{p.draft}</em>{/if}{#if p.project}<em>{p.project}</em>{/if}{#if p.shared}<em>{l("paylaşılıyordu", "was shared")}</em>{/if}</b>
      <span>{day(p.when)}</span>
      <button disabled={busy} onclick={(e) => void restore(p, e)}>{l("Geri al", "Bring back")}</button>
      {#if p.erases}<button disabled={busy} onclick={(e) => void erase(p, e)}>{l("Kalıcı sil", "Erase")}</button>{/if}
    </li>
  {/each}
</ul>

<style>
  h1 {
    margin: 0 0 18px;
    font: 700 28px var(--serif);
  }
  .error {
    color: var(--accent-ink);
  }
  .none {
    color: var(--chrome-muted);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 24px;
    align-items: baseline;
    padding: 14px 0;
    font-size: 15px;
    border-top: 1px solid var(--chrome-line);
  }
  b {
    flex: 1 1 220px;
    min-width: 0;
    font-size: 17px;
    overflow-wrap: anywhere;
  }
  em {
    margin-left: 10px;
    color: var(--chrome-muted);
    font: 14px var(--sans);
  }
  span {
    color: var(--chrome-muted);
  }
  button {
    padding: 0;
    color: var(--chrome-fg);
    font: 15px var(--sans);
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:last-child:not(:nth-child(3)) {
    color: var(--chrome-muted);
  }
  button:hover {
    color: var(--chrome-fg);
  }
  button:disabled {
    opacity: 0.5;
  }
</style>
