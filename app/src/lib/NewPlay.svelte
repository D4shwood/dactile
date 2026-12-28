<script lang="ts">
  // A new play in the new look: its name, what it starts with, and the
  // cover's lines for whoever wants them now.
  import { untrack } from "svelte";
  import { takesFocus } from "./focusing";
  import type { TemplateCard } from "./api";

  let {
    tr,
    templates,
    into,
    asks,
    last,
    error,
    create,
  }: {
    tr: boolean;
    templates: TemplateCard[];
    /// The project it goes in, by name.
    into: string | null;
    /// The cover's lines: key, name in Turkish and in English.
    asks: [string, string, string][];
    /// What was last written for them.
    last: Record<string, string>;
    error: string;
    create: (template: TemplateCard, title: string, details: Record<string, string>) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let title = $state("");
  let picked = $state(untrack(() => templates[0]?.index));
  let details = $state<Record<string, string>>({});
  const template = $derived(templates.find((t) => t.index === picked));
  const used = $derived(Object.entries(last).filter(([k, v]) => v.trim() && !details[k]?.trim()));
</script>

<form
  onsubmit={(e) => {
    e.preventDefault();
    if (template && title.trim()) create(template, title, $state.snapshot(details));
  }}
>
  <h1>{into ? l(`Yeni oyun, ${into} içinde`, `New play, in ${into}`) : l("Yeni oyun", "New play")}</h1>
  <label class="title">
    <span>{l("Adı ne?", "What is it called?")}</span>
    <input bind:value={title} {@attach takesFocus} placeholder={l("Oyunun adı", "The play's title")} />
  </label>
  <fieldset>
    <legend>{l("Neyle başlasın?", "What does it start with?")}</legend>
    {#each templates as t (t.index)}
      <label class={{ on: t.index === picked }}>
        <input type="radio" name="template" value={t.index} bind:group={picked} />
        <b>{t.name}</b>
        <small>{t.about}</small>
      </label>
    {/each}
  </fieldset>
  <details>
    <summary>{l("Kapak bilgilerini şimdiden yaz", "Write the cover's lines now")}</summary>
    <div class="asks">
      {#each asks as [k, t, e] (k)}
        <label><span>{l(t, e)}</span><input value={details[k] ?? ""} oninput={(ev) => (details[k] = ev.currentTarget.value)} /></label>
      {/each}
    </div>
    {#if used.length}
      <button type="button" class="word" onclick={() => (details = { ...details, ...Object.fromEntries(used) })}>{l("Son girilenleri kullan", "Use the last ones")}</button>
    {/if}
  </details>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <button class="go" disabled={!title.trim() || !template}>{l("Oluştur", "Create")}</button>
</form>

<style>
  form {
    display: grid;
    gap: 32px;
    justify-items: start;
    font: 15px/1.45 var(--sans);
  }
  h1 {
    margin: 0;
    font: 700 28px/1.2 var(--sans);
    overflow-wrap: anywhere;
  }
  label span,
  legend {
    display: block;
    margin: 0 0 6px;
    padding: 0;
    color: var(--chrome-muted);
    font-size: 14px;
  }
  .title {
    width: min(620px, 100%);
  }
  .title input {
    padding: 8px 12px;
    font-size: 24px;
    font-weight: 700;
  }
  input:not([type="radio"]) {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    padding: 6px 8px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    border-radius: 0;
    user-select: text;
  }
  .title input:not([type="radio"]) {
    padding: 8px 12px;
    font: 700 24px/1.3 var(--sans);
  }
  input::placeholder {
    color: var(--chrome-muted);
    font-weight: 400;
    opacity: 1;
  }
  input:not([type="radio"]):focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  fieldset {
    width: min(620px, 100%);
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }
  fieldset label {
    display: grid;
    grid-template-columns: 11em minmax(0, 1fr);
    gap: 2px 16px;
    align-items: baseline;
    padding: 10px 0;
    border-bottom: 1px solid var(--chrome-line);
    cursor: pointer;
  }
  fieldset input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  fieldset b {
    justify-self: start;
    font-weight: 400;
  }
  fieldset .on b {
    font-weight: 700;
    box-shadow: 0 3px var(--mark);
  }
  fieldset label:hover b {
    box-shadow: 0 3px var(--mark);
  }
  fieldset label:has(:focus-visible) {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  small {
    color: var(--chrome-muted);
    font-size: 14px;
  }
  details {
    width: min(620px, 100%);
  }
  summary {
    cursor: pointer;
  }
  .asks {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 14px 20px;
    padding: 16px 0 12px;
  }
  .word {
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
  .go {
    padding: 9px 22px;
    color: var(--on-claret);
    font: 700 15px var(--sans);
    background: var(--claret);
    border: 0;
    border-radius: 0;
    cursor: pointer;
  }
  .go:disabled {
    opacity: 0.45;
    cursor: default;
  }
  :is(.go, .word, summary):focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .error {
    margin: 0;
    color: var(--danger);
  }
  @media (max-width: 560px) {
    fieldset label {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
