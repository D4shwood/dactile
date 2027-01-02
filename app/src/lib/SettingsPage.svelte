<script lang="ts">
  // The settings on the start screen. Nothing to save: each is
  // kept as it is changed, and a piece of a page beside them shows it.
  import { touch } from "./pointer";
  import { api, type Look, type Settings } from "./api";
  import AccountForm from "./AccountForm.svelte";
  import LookLines from "./LookLines.svelte";
  import People from "./People.svelte";

  let {
    tr,
    settings,
    look,
    setLook,
    lookError,
    folder,
    account,
    owner,
    renamed,
    reload,
    keys,
    guided,
    learn,
    site,
    toSite,
  }: {
    tr: boolean;
    settings: Settings;
    look: Look;
    setLook: <K extends keyof Look>(key: K, value: Look[K]) => void;
    lookError: string;
    /// The plays' folder can be chosen here; in the browser it is the server's.
    folder: boolean;
    account: boolean;
    owner: boolean;
    renamed: (name: string) => void;
    reload: () => unknown;
    /// The keys worth knowing.
    keys: () => void;
    /// The play that shows how Dactile is written in; null where no play is kept.
    /// A new play with its boxes, once more.
    guided: () => void;
    /// Bringing in from Word or a PDF, tried on a sample.
    learn: (pdf: boolean) => void;
    /// This computer, to a Dactile site; null where there is nothing to link.
    site: "linked" | "alone" | null;
    toSite: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const LANGS = [
    ["tr", "Türkçe"],
    ["en", "English"],
  ] as const;

  let wrong = $state("");
  async function keep(key: "author" | "plays_dir" | "lang" | "write_bar", value: string | boolean) {
    wrong = "";
    try {
      await api.set(key, value);
      await reload();
    } catch (e) {
      wrong = String(e);
    }
  }
</script>

<h1>{l("Ayarlar", "Settings")}</h1>
<div class="settings">
  <section>
    <div class="row">
      <label for="set-author">{l("Yazar", "Author")}</label>
      <span class="box">
        <input id="set-author" value={settings.author} onchange={(e) => keep("author", e.currentTarget.value)} />
        <small>{l("Yeni oyunların kapağına yazılır.", "Goes on the cover of new plays.")}</small>
      </span>
    </div>
    {#if folder}
      <div class="row">
        <label for="set-folder">{l("Oyunların klasörü", "Plays' folder")}</label>
        <span class="box"><input id="set-folder" value={settings.plays_dir} onchange={(e) => keep("plays_dir", e.currentTarget.value)} /></span>
      </div>
    {/if}
    <div class="row">
      <span class="name">{l("Dil", "Language")}</span>
      <span class="set" role="group" aria-label={l("Dil", "Language")}>
        {#each LANGS as [id, name] (id)}
          <button type="button" lang={id} aria-pressed={settings.lang === id} onclick={() => keep("lang", id)}>{name}</button>
        {/each}
      </span>
    </div>
    {#if !touch()}
      <div class="row">
        <span class="name">{l("Yazı düğmeleri", "Writing buttons")}</span>
        <span class="box">
          <span class="set" role="group" aria-label={l("Yazı düğmeleri", "Writing buttons")}>
            {#each [[true, l("Göster", "Show")], [false, l("Gizle", "Hide")]] as const as [on, name] (name)}
              <button type="button" aria-pressed={settings.write_bar === on} onclick={() => keep("write_bar", on)}>{name}</button>
            {/each}
          </span>
          <small>{l("Kişilerin adları, yönerge ve sahne, sayfanın üstünde.", "The characters' names, a direction and a scene, over the page.")}</small>
        </span>
      </div>
    {/if}
    {#if wrong}<p class="error" role="alert">{wrong}</p>{/if}
  </section>

  <section>
    <h2>{l("Görünüm", "Look")}</h2>
    <div class="look">
      <LookLines {tr} {look} set={setLook} />
      <div class="sample" aria-hidden="true">
        <b class="scene">{l("1. Sahne", "Scene 1")}</b>
        <p class="to"><em>{l("Kar yağıyor. Değirmenin kapısı açık.", "It is snowing. The mill's door is open.")}</em></p>
        <p><b style:color={look.character_colors === false ? null : "var(--who-0)"}>ADA</b><span>{l("Kapıyı kim açık bıraktı? Sürgüyü içeriden çeken biri olmalı.", "Who left the door open? Someone must have drawn the bolt from inside.")}</span></p>
        <p><b style:color={look.character_colors === false ? null : "var(--who-1)"}>BARAN</b><span><mark>{l("Rüzgâr açtı, kar getirdi.", "The wind did, and brought the snow.")}</mark></span></p>
      </div>
    </div>
    {#if lookError}<p class="error" role="alert">{lookError}</p>{/if}
  </section>

  {#if account}
    <section>
      <h2>{l("Hesabım", "My account")}</h2>
      <AccountForm {tr} {renamed} />
    </section>
  {/if}
  {#if owner}
    <section>
      <h2>{l("Kişiler", "People")}</h2>
      <People {tr} />
    </section>
  {/if}

  {#if site}
    <section class="help">
      <h2>{l("Çevrimiçi", "Online")}</h2>
      <p>
        <button type="button" onclick={toSite}>{site === "linked" ? l("Bağlantıya bak", "See the link") : l("Bir siteye bağlan", "Link to a site")}</button>
        <small>{l("Bir Dactile sitesindeki oyunların ve projelerin bu bilgisayarda da açılır.", "Your plays and projects on a Dactile site open on this computer too.")}</small>
      </p>
    </section>
  {/if}

  <section class="help">
    <h2>{l("Yardım", "Help")}</h2>
    <p><button type="button" onclick={keys}>{l("Tuşları göster", "Show the keys")}</button><small>{l("Yazarken F1 de açar.", "F1 does too, while writing.")}</small></p>
    <p>
      <button type="button" onclick={() => learn(false)}>{l("Örnek Word'ü getir", "Bring in a sample Word file")}</button>
      <button type="button" onclick={() => learn(true)}>{l("Örnek PDF'i getir", "Bring in a sample PDF")}</button>
      <small>{l("Word'den ve PDF'ten oyun almayı, örnek bir dosyayla adım adım gösterir.", "Shows how a play is brought in from Word and PDF, step by step.")}</small>
    </p>
    <p><button type="button" onclick={guided}>{l("Yol göstererek yeni oyun aç", "Start a new play with the boxes")}</button><small>{l("İlk oyundaki kutucuklar: ne yazacağını ve neyin nerede olduğunu gösterir.", "The boxes of a first play: what to write, and what is where.")}</small></p>
  </section>
</div>

<style>
  .settings {
    font: 15px/1.45 var(--sans);
  }
  section {
    display: grid;
    gap: 14px;
    padding: 24px 0 32px;
    border-top: 1px solid var(--chrome-line);
  }
  h2 {
    margin: 0 0 4px;
    font: 700 20px/1.25 var(--sans);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    align-items: baseline;
  }
  .row > :first-child {
    flex: 0 0 10em;
    color: var(--chrome-muted);
  }
  .box {
    flex: 1 1 260px;
    max-width: 420px;
    min-width: 0;
  }
  .box input {
    width: 100%;
  }
  small {
    display: block;
    margin-top: 4px;
    color: var(--chrome-muted);
    font-size: 13px;
  }
  .settings :global(input:not([type="checkbox"])) {
    box-sizing: border-box;
    min-width: 0;
    padding: 6px 8px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    border-radius: 0;
  }
  .settings :global(input:not([type="checkbox"]):focus) {
    border-color: var(--chrome-fg);
    outline: none;
  }
  .set {
    display: flex;
    gap: 16px;
  }
  .set button {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .set button:hover {
    color: var(--chrome-fg);
  }
  .set [aria-pressed="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: 0 2px var(--chrome-fg);
  }
  .look {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 28px 56px;
    align-items: start;
  }
  /* A piece of the page, in its own font, size and spacing. */
  .sample {
    position: sticky;
    top: 0;
    max-width: calc(var(--page-width) * 1em);
    padding: 24px 0 24px 28px;
    overflow: hidden;
    color: var(--fg);
    font-family: var(--page-font);
    font-size: var(--page-size);
    line-height: var(--line-spacing);
    border-left: 1px solid var(--chrome-line);
  }
  .sample .scene,
  .sample .to {
    display: block;
    margin-left: 5.4em;
  }
  .sample .scene {
    margin-left: calc(5.4em / 1.45);
    font-size: 1.45em;
    line-height: 1.25;
  }
  .sample p {
    display: grid;
    grid-template-columns: 5.4em minmax(0, 1fr);
    align-items: baseline;
    margin: 0;
  }
  .sample p > b {
    padding-right: 1.2em;
    font-size: 0.82em;
    text-align: right;
  }
  .sample .to {
    margin-block: 0.4em 0.8em;
    color: var(--muted);
  }
  .sample mark {
    color: inherit;
    background: var(--marker);
  }
  /* The account's and the people's forms, plain as the rest. */
  .settings :global(:is(.account, .people) button),
  .help button {
    padding: 0;
    color: var(--chrome-fg);
    font: inherit;
    font-weight: 400;
    background: none;
    border: 0;
    border-radius: 0;
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .settings :global(:is(.account, .people) form button) {
    padding: 6px 0;
  }
  .settings :global(.does button + button) {
    margin-left: 16px;
  }
  .settings :global(.account h3) {
    color: var(--chrome-fg);
    font: 700 15px var(--sans);
    letter-spacing: 0;
    text-transform: none;
  }
  .settings :global(.desks li) {
    padding: 6px 0;
    background: none;
    border: 0;
    border-bottom: 1px solid var(--chrome-line);
    border-radius: 0;
  }
  .settings :global(.people) {
    overflow-x: auto;
  }
  .settings :global(button:focus-visible) {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .help p {
    margin: 0;
  }
  .error {
    margin: 0;
    color: var(--danger);
  }
  @media (max-width: 900px) {
    .look {
      grid-template-columns: minmax(0, 1fr);
    }
    .sample {
      position: static;
      padding: 20px 0 0;
      border-top: 1px solid var(--chrome-line);
      border-left: 0;
    }
  }
</style>
