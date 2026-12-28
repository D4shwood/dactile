<script lang="ts">
  // A character's own page, under their line of the chart: on the left what
  // the writer keeps about them, on the right what the play itself tells.
  // Kept beside the play as it is written, never printed.
  import { onDestroy, untrack } from "svelte";
  import { api, type PersonCard, type PersonPage, type RoleRow, type SaidLine } from "./api";

  let {
    tr,
    p,
    roles,
    whoOf,
    readOnly,
    go,
    meet,
    redo,
    say,
  }: {
    tr: boolean;
    p: PersonPage;
    roles: RoleRow[];
    whoOf: Map<string, string>;
    readOnly: boolean;
    go: (at: number) => void;
    /// To another character's page.
    meet: (alias: string) => void;
    /// The name and what they are, changed in the play.
    redo: () => void;
    say: (text: string, warn?: boolean) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let card = $state<PersonCard>(untrack(() => ({ wants: p.wants, against: p.against, notes: p.notes, age: p.age, relations: p.relations })));
  const FIELDS: [keyof PersonCard, string, string, string, string][] = [
    ["wants", "Ne istiyor?", "What do they want?", "", ""],
    ["against", "Önünde ne var?", "What stands in their way?", "", ""],
    ["age", "Yaşı", "Age", "", ""],
    ["relations", "İlişkileri", "Relations", "", ""],
    ["notes", "Notlar", "Notes", "yaşı, geçmişi, kostümü, sesi…", "age, past, costume, voice…"],
  ];
  // The terminal app's two are here only for whom they were written.
  const fields = untrack(() => FIELDS.filter(([k]) => (k !== "age" && k !== "relations") || p[k]));

  let timer: ReturnType<typeof setTimeout> | undefined;
  function changed() {
    clearTimeout(timer);
    timer = setTimeout(keep, 600);
  }
  function keep() {
    clearTimeout(timer);
    timer = undefined;
    api.castingEdit({ kind: "card", alias: p.alias, card: $state.snapshot(card) }).catch((e) => say(String(e), true));
  }
  onDestroy(() => timer && keep());

  /// As tall as what is in it.
  const grows = (box: HTMLTextAreaElement) => {
    const fit = () => {
      box.style.height = "auto";
      box.style.height = `${box.scrollHeight + 2}px`;
    };
    fit();
    box.addEventListener("input", fit);
    return () => box.removeEventListener("input", fit);
  };
  const named = (alias: string) => roles.find((r) => r.alias === alias)?.name ?? alias;
  const table = $derived([p.full, p.desc].filter(Boolean).join(", "));
</script>

{#snippet quote(name: string, s: SaidLine)}
  <div class="told" data-part>
    <h3>{name}</h3>
    <button type="button" class="said" onclick={() => go(s.at)} title={l("Oyunda göster", "Show it in the play")}>
      <span>{s.text}</span>
      <small>{s.scene}</small>
    </button>
  </div>
{/snippet}

<div class="person" style:--who={whoOf.get(p.alias)}>
  <div class="mine">
    {#each fields as [key, t, e, ht, he] (key)}
      <label data-part>
        <span>{l(t, e)}</span>
        <textarea rows={key === "notes" ? 5 : 1} bind:value={card[key]} oninput={changed} placeholder={l(ht, he)} disabled={readOnly} {@attach grows}></textarea>
      </label>
    {/each}
    <p data-part>{l("Bunlar oyunun yanında durur, PDF'e girmez.", "These stay beside the play and are never printed.")}</p>
  </div>
  <div class="play">
    <div class="told" data-part>
      <h3>{l("Kapaktaki listede", "In the cast list")}</h3>
      <span>{table}</span>
      {#if !readOnly}<button type="button" class="word" onclick={redo}>{l("Değiştir", "Change")}</button>{/if}
    </div>
    {#if p.first}
      {@render quote(p.last ? l("İlk sözü", "Their first words") : l("Tek sözü", "Their only words"), p.first)}
    {:else}
      <div class="told" data-part><span class="none">{l("Henüz konuşmuyor.", "Hasn't spoken yet.")}</span></div>
    {/if}
    {#if p.last}{@render quote(l("Son sözü", "Their last words"), p.last)}{/if}
    {#if p.with.length}
      <div class="told" data-part>
        <h3>{l("En çok kiminle konuşuyor?", "Whom do they talk with most?")}</h3>
        <ul>
          {#each p.with.slice(0, 5) as [alias, n] (alias)}
            <li style:--who={whoOf.get(alias)}>
              <button type="button" onclick={() => meet(alias)}>{named(alias)}</button>
              <i style:width="{(n / p.with[0][1]) * 100}%"></i>
              <small>{l(`${n} kez`, n === 1 ? "once" : `${n} times`)}</small>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  </div>
</div>

<style>
  .person {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 32px 64px;
    padding: 28px 0 56px;
    font: 15px/1.5 var(--sans);
  }
  .mine,
  .play {
    display: grid;
    gap: 20px;
    align-content: start;
    min-width: 0;
  }
  label span,
  h3 {
    display: block;
    margin: 0 0 4px;
    color: var(--chrome-muted);
    font: 14px/1.45 var(--sans);
  }
  textarea {
    display: block;
    box-sizing: border-box;
    width: 100%;
    padding: 7px 10px;
    overflow: hidden;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    border-radius: 0;
    resize: none;
    user-select: text;
  }
  textarea:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  textarea::placeholder {
    color: var(--chrome-muted);
    opacity: 1;
  }
  p {
    margin: -8px 0 0;
    color: var(--chrome-muted);
    font-size: 13px;
  }
  .none,
  small {
    color: var(--chrome-muted);
    font-size: 13px;
  }
  button {
    padding: 0;
    color: inherit;
    font: inherit;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .word {
    margin-left: 10px;
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 3px;
  }
  .said {
    display: block;
  }
  .said span {
    display: -webkit-box;
    overflow: hidden;
    font-family: var(--page-font);
    font-size: 17px;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }
  .said small {
    display: block;
  }
  .said:hover span,
  li button:hover {
    text-decoration: underline;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
    text-underline-offset: 4px;
  }
  button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: 9em minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
  }
  li button {
    overflow: hidden;
    font-weight: 700;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  li i {
    height: 12px;
    background: var(--who);
  }
  @media (max-width: 760px) {
    .person {
      grid-template-columns: minmax(0, 1fr);
    }
    li {
      grid-template-columns: 6.5em minmax(0, 1fr) auto;
    }
  }
</style>
