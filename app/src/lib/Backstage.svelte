<script lang="ts">
  // What a play has of its own, beside it: its details, its settings, and
  // saving it as a template.
  import { api, type Opened, type PlaySettings, type Preview } from "./api";
  import { onMount } from "svelte";
  import SidePanel from "./SidePanel.svelte";

  let {
    tr,
    readOnly,
    opened,
    page = $bindable(),
    text,
    say,
    recheck,
    close,
  }: {
    tr: boolean;
    readOnly: boolean;
    opened: Opened;
    /// "info", "settings" or "template".
    page: string;
    text: () => string;
    say: (text: string, warn?: boolean) => void;
    /// The spelling looked at again, a word having left the dictionary.
    recheck: () => void;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);

  let info = $state<Preview | null>(null);
  onMount(() => void api.preview(opened.path).then((i) => (info = i), () => {}));

  // The play's own settings, kept beside it.
  let playSettings = $state<PlaySettings | null>(null);
  let templateName = $state("");

  onMount(() => void api.playSettings().then((s) => (playSettings = s)));

  async function setWpm(wpm: number | null) {
    try {
      await api.playWpm(wpm);
    } catch (e) {
      say(String(e), true);
    }
    playSettings = await api.playSettings();
  }

  async function unlearn(word: string) {
    await api.playUnlearn(word);
    playSettings = await api.playSettings();
    recheck();
  }

  async function saveTemplate() {
    try {
      const path = await api.saveTemplate(text(), templateName);
      say(l(`Şablon kaydedildi: ${path}`, `Template saved: ${path}`));
      close();
    } catch (e) {
      say(String(e), true);
    }
  }
</script>

<SidePanel {tr} title={info?.title || opened.name} {close}>
  <div class="beside">
    {#if info?.author}<p>{info.author}</p>{/if}
    <h3>{l("Dosya", "File")}</h3>
    <p>{opened.path}</p>
    {#if playSettings?.parent}
      <h3>{l("Taslağı olduğu oyun", "A draft of")}</h3>
      <p>{playSettings.parent}</p>
    {/if}
    {#if playSettings}
      <h3>{l("Konuşma hızı", "Pace")}</h3>
      <p>
        <input
          type="number"
          min="30"
          max="400"
          aria-label={l("Dakikada kelime", "Words a minute")}
          disabled={readOnly}
          value={playSettings.wpm ?? playSettings.default_wpm}
          onchange={(e) => setWpm(Number(e.currentTarget.value))}
        />
        {l("kelime, dakikada", "words a minute")}
        {#if playSettings.wpm !== null && !readOnly}
          <button onclick={() => setWpm(null)}>{l(`${playSettings.default_wpm} olsun`, `Back to ${playSettings.default_wpm}`)}</button>
        {/if}
      </p>
      <small>{l("Süreler buna göre hesaplanır.", "The times follow it.")}</small>
      <h3>{l("Oyunun sözlüğü", "The play's dictionary")}</h3>
      {#if playSettings.words.length === 0}
        <small>{l("Henüz kelime yok. Yazım menüsünden eklenen kelimeler burada durur.", "No words yet. Those added from the spelling menu are kept here.")}</small>
      {/if}
      <ul>
        {#each playSettings.words as w (w)}
          <li><span>{w}</span>{#if !readOnly}<button aria-label={l(`${w}: sözlükten çıkar`, `${w}: take it out`)} onclick={() => unlearn(w)}>{l("Çıkar", "Remove")}</button>{/if}</li>
        {/each}
      </ul>
    {/if}
    <h3>{l("Şablon olarak kaydet", "Save as a template")}</h3>
    <form onsubmit={(e) => (e.preventDefault(), void saveTemplate())}>
      <input bind:value={templateName} aria-label={l("Şablon adı", "Template name")} placeholder={l("Şablon adı", "Template name")} {@attach (el) => { if (page === "template") el.focus(); }} />
      <button disabled={!templateName.trim()}>{l("Kaydet", "Save")}</button>
    </form>
    <small>{l("Kapağı, karakterleri, perdeleri ve sahneleri kalır; replikleri kalmaz. Yeni oyun açarken seçersin.", "Its cover, cast, acts and scenes stay; its lines don't. Choose it when starting a new play.")}</small>
  </div>
</SidePanel>

<style>
  .beside h3 {
    margin: 24px 0 4px;
    color: var(--chrome-muted);
    font: 14px/1.45 var(--sans);
  }
  .beside {
    font-size: 15px;
  }
  .beside p {
    margin: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .beside small {
    display: block;
    margin-top: 6px;
    color: var(--chrome-muted);
    font-size: 13px;
  }
  .beside form {
    display: flex;
    gap: 12px;
  }
  .beside input {
    flex: 1;
    min-width: 0;
    padding: 6px 8px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
  }
  .beside input[type="number"] {
    width: 5em;
    margin-right: 4px;
  }
  .beside input:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  .beside button {
    padding: 0;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .beside button:disabled {
    color: var(--chrome-muted);
    text-decoration: none;
    cursor: default;
  }
  .beside button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .beside ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .beside li {
    display: flex;
    justify-content: space-between;
    padding: 5px 0;
    border-bottom: 1px solid var(--chrome-line);
  }
</style>
