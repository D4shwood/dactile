<script lang="ts">
  // The desktop's "Online": linking this computer to a Dactile site,
  // and once linked, the plays and projects there, opened here as in a
  // browser (site/desk.ts sends the window's commands to the site while
  // one of them is open). The desktop only: in the browser the page is the
  // site.
  import { onMount } from "svelte";
  import type { Archived, Home, PlayCard } from "./api";
  import Archive from "./Archive.svelte";
  import { ask, notify } from "./asking.svelte";
  import { API, SignedOut } from "./site/commands";
  import { askStep, lookAtStep, step, stepAgree } from "./site/step.svelte";
  import {
    site,
    siteConnect,
    siteDoor,
    siteForget,
    siteLink,
    siteUpdate,
    siteUpdateInstall,
    siteWait,
    useSite,
    type SiteDoor,
    type SiteLink,
  } from "./site/desk";

  let {
    tr,
    open,
    local = true,
    changed,
  }: {
    tr: boolean;
    open: (path: string) => void;
    local?: boolean;
    /// Whether this computer is linked, as that is found out or changes.
    changed: (linked: boolean) => void;
  } = $props();
  const l = (t: string, e: string) => (tr ? t : e);

  let link = $state<SiteLink | null>(null);
  $effect(() => {
    if (!loading) changed(!!link);
  });
  let door = $state<SiteDoor | null>(null);
  let home = $state<Pick<Home, "plays" | "projects"> | null>(null);
  /// The site's archive, and whether it is what is shown.
  let archived = $state.raw<Archived[]>([]);
  let inArchive = $state(false);
  /// What went wrong, said in place of the list.
  let trouble = $state("");
  let loading = $state(true);

  // Linking.
  let address = $state("");
  let code = $state("");
  let busy = $state(false);

  /// The site's version and API: a site that speaks another API is not
  /// opened from here until one of them is updated.
  const fits = $derived(door?.api === API);
  /// The site's own desktop, when it is newer than this one.
  let newer = $state<string | null>(null);
  let updating = $state(false);
  async function update() {
    updating = true;
    try {
      await siteUpdateInstall();
    } catch (e) {
      trouble = l("Güncelleme olmadı: ", "The update didn't go through: ") + String(e);
      updating = false;
    }
  }

  async function load() {
    loading = true;
    trouble = "";
    try {
      link = await siteLink();
      if (!link) return;
      door = await siteDoor(link.url);
      newer = await siteUpdate().catch(() => null);
      if (door.api !== API) return;
      home = await site.call<Home>("home", {});
      archived = await site.call<Archived[]>("archive", {});
    } catch (e) {
      if (e instanceof SignedOut) {
        // Taken off on the site: the link is no good, and goes.
        await siteForget().catch(() => {});
        link = door = home = null;
        trouble = l(
          "Site bu bilgisayarı artık tanımıyor; yeniden bağlanabilirsin.",
          "The site no longer knows this computer; you can link it again.",
        );
      } else trouble = String(e);
    } finally {
      loading = false;
    }
  }
  onMount(load);

  async function connect() {
    busy = true;
    trouble = "";
    try {
      const d = await siteDoor(address);
      code = (await siteConnect(address)).code;
      door = d;
      link = await siteWait();
      code = "";
      notify({ text: l(`${link.name} olarak bağlandın.`, `Linked as ${link.name}.`) });
      await load();
      await lookAtStep();
      if (local && step.now?.can && !step.now.agreed) await askStep(tr);
    } catch (e) {
      code = "";
      trouble = String(e);
    } finally {
      busy = false;
    }
  }

  async function forget(e: MouseEvent) {
    const yes = await ask({
      title: l("Site bağlantısı kaldırılsın mı?", "Unlink the site?"),
      detail: l("Sitedeki oyunların orada kalır; buradan açılmaz.", "Your plays stay on the site; they no longer open here."),
      yes: l("Kaldır", "Unlink"),
      no: l("Vazgeç", "Cancel"),
      danger: true,
      at: e,
    });
    if (!yes) return;
    await siteForget();
    link = door = home = null;
    await lookAtStep();
  }

  async function stop(e: MouseEvent) {
    const yes = await ask({
      title: l("Oyunların artık siteye gitmesin mi?", "Stop keeping your plays on the site?"),
      detail: l(
        "Siteye giden kopyalar orada, buradakiler burada kalır; yazdıkların birbirine geçmez.",
        "The copies there stay there and yours stay here; what is written no longer goes across.",
      ),
      yes: l("Gitmesin", "Stop"),
      no: l("Vazgeç", "Cancel"),
      danger: false,
      at: e,
    });
    if (yes) await stepAgree(false);
  }

  async function archive(p: PlayCard, at: Event) {
    const yes = await ask({
      title: l(`«${p.title}» arşivlensin mi?`, `Archive «${p.title}»?`),
      detail: l("Listeden kalkar, sitenin arşivinden geri alabilirsin.", "Off the list; the site's archive gives it back."),
      yes: l("Arşivle", "Archive"),
      no: l("Vazgeç", "Cancel"),
      at,
    });
    if (!yes) return;
    try {
      await site.call("play_archive", { path: p.path });
      await load();
      notify({ text: l(`«${p.title}» arşivde.`, `«${p.title}» is in the archive.`), at });
    } catch (e) {
      notify({ text: String(e), warn: true, at });
    }
  }

  async function openThere(p: PlayCard) {
    await useSite(true);
    open(p.path);
  }

  const when = (s: number | null) =>
    s ? new Date(s * 1000).toLocaleDateString(tr ? "tr-TR" : "en-GB", { day: "numeric", month: "short" }) : "";
</script>

<h1>{l("Çevrimiçi", "Online")}</h1>

{#snippet shelf(title: string, plays: PlayCard[], note: string, mine: boolean)}
  <section class="shelf">
    <h2>{title}{#if note}<em>{note}</em>{/if}</h2>
    {#if plays.length}
      <ul>
        {#each plays as p (p.path)}
          <li>
            <button class="play" onclick={() => openThere(p)} title={p.title}>
              <b>{p.title}</b>
              <span class="meta">{[p.author, p.draft, when(p.modified)].filter(Boolean).join(", ")}</span>
            </button>
            {#if mine}<button class="put" onclick={(e) => archive(p, e)} aria-label={l(`«${p.title}» oyununu arşivle`, `Archive «${p.title}»`)}>{l("Arşivle", "Archive")}</button>{/if}
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">{l("Burada oyun yok.", "No plays here.")}</p>
    {/if}
  </section>
{/snippet}

{#if loading && !code}
  <p class="muted">{l("Bakılıyor…", "Looking…")}</p>
{:else if !link}
  <p class="lead">
    {#if !local}
      {l(
        "Bu Dactile sitedeki oyunlarını açar: yazdıkların orada kalır, PDF'i site yapar. ",
        "This Dactile opens your plays on a site: what you write stays there, and the site makes the PDF. ",
      )}
    {/if}
    {l(
      "Bu bilgisayarı bir Dactile sitesindeki hesabına bağla: oradaki oyunların ve projelerin burada da açılır, birlikte yazma dahil. Parola buraya yazılmaz; tarayıcıda onaylarsın.",
      "Link this computer to your account on a Dactile site: your plays and projects there open here too, writing together included. No password is typed here; you say yes in the browser.",
    )}
  </p>
  {#if code}
    <div class="ui-card waiting">
      <p>{l("Tarayıcıda açılan sayfada bu kodu gör ve onayla:", "On the page the browser opened, look for this code and say yes:")}</p>
      <p class="code">{code.slice(0, 4)}-{code.slice(4)}</p>
      <p class="muted">{l("Bekleniyor… (on dakika)", "Waiting… (ten minutes)")}</p>
    </div>
  {:else}
    <form
      class="connect"
      onsubmit={(e) => {
        e.preventDefault();
        void connect();
      }}
    >
      <label class="ui-label">
        {l("Sitenin adresi", "The site's address")}
        <input class="ui-field" bind:value={address} placeholder="https://oyun.example" spellcheck="false" autocapitalize="none" required />
      </label>
      <button class="ui-btn primary" disabled={busy || !address.trim()}>{l("Bağlan", "Link")}</button>
    </form>
  {/if}
  {#if trouble}<p class="error">{trouble}</p>{/if}
{:else}
  <div class="who">
    <span class="ui-clip">
      {l("Bağlı", "Linked")}: <b>{link.name}</b> · {link.url.replace(/^https?:\/\//, "")}
      {#if door}<span class="muted">· {l("site", "site")} {door.version}</span>{/if}
    </span>
    <span class="grow"></span>
    {#if newer && fits}
      <button class="ui-btn small primary" disabled={updating} onclick={update}>
        {updating ? l("Güncelleniyor…", "Updating…") : l("Yeni sürüm: güncelle", "New version: update")}
      </button>
    {/if}
    <button class="ui-btn small" onclick={load}>{l("Yenile", "Refresh")}</button>
    <button class="ui-btn small danger" onclick={forget}>{l("Bağlantıyı kaldır", "Unlink")}</button>
  </div>
  {#if local && step.now?.can}
    <p class="steps">
      {#if step.now.agreed}
        {step.now.away
          ? l("Bu bilgisayardaki oyunların siteye ulaşınca gidecek: ", "This computer's plays go once the site can be reached: ") + step.now.away
          : l("Bu bilgisayardaki oyunların siteye de kaydediliyor.", "This computer's plays are kept on the site too.")}
        <button class="ui-btn small" onclick={stop}>{l("Durdur", "Stop")}</button>
      {:else}
        {l("Bu bilgisayardaki oyunların yalnızca burada.", "This computer's plays are here alone.")}
        <button class="ui-btn small" onclick={(e) => askStep(tr, e)}>{l("Siteye de kaydet…", "Keep them on the site too…")}</button>
      {/if}
    </p>
  {/if}
  {#if trouble}
    <p class="error">{trouble}</p>
  {:else if door && !fits}
    <div class="ui-card waiting">
      <p>
        <b>{l("Sürümler uyuşmuyor.", "The versions don't match.")}</b>
        {l(
          `Site ${door.version}, bu Dactile başka bir sürüm. Sitedeki oyunlar, ikisi aynı sürüme gelince buradan açılır.`,
          `The site is ${door.version}, this Dactile another version. The site's plays open here once both are the same.`,
        )}
      </p>
      {#if newer}
        <button class="ui-btn primary" disabled={updating} onclick={update}>
          {updating ? l("Güncelleniyor…", "Updating…") : l("Sitenin sürümüne güncelle", "Update to the site's version")}
        </button>
      {/if}
    </div>
  {:else if inArchive}
    <button class="put" onclick={() => (inArchive = false)}>{l("Sitedeki oyunlar", "The plays on the site")}</button>
    <Archive
      {tr}
      web
      steps={false}
      plays={archived}
      bring={(path) => site.call<string>("archive_back", { path })}
      wipe={(path) => site.call("archive_erase", { path })}
      back={load}
      changed={load}
    />
  {:else if home}
    {const single = $derived((home.projects ?? []).filter((p) => p.single))}
    {const withMe = $derived(single.filter((p) => p.role !== "admin").flatMap((p) => p.plays))}
    {@render shelf(l("Oyunlarım", "My plays"), [...home.plays, ...single.filter((p) => p.role === "admin").flatMap((p) => p.plays)], "", true)}
    {#if withMe.length}{@render shelf(l("Benimle paylaşılanlar", "Shared with me"), withMe, "", false)}{/if}
    {#each (home.projects ?? []).filter((p) => !p.single) as pr (pr.id)}
      {@render shelf(pr.name, pr.plays, pr.mode === "together" ? l("birlikte", "together") : l("sırayla", "in turns"), pr.role === "admin" || pr.role === "writer")}
    {/each}
    {#if archived.length}
      <button class="put" onclick={() => (inArchive = true)}>{l("Sitenin arşivi", "The site's archive")} ({archived.length})</button>
    {/if}
  {/if}
{/if}

<style>
  .lead {
    max-width: 640px;
    color: var(--chrome-muted);
  }
  .connect {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: end;
    max-width: 640px;
  }
  .connect .ui-label {
    flex: 1 1 280px;
  }
  .waiting {
    max-width: 520px;
    padding: 14px 18px;
  }
  .waiting p {
    margin: 0 0 6px;
  }
  .code {
    color: var(--accent-ink);
    font: 600 28px var(--mono);
    letter-spacing: 0.12em;
  }
  .who {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
    max-width: 900px;
    margin-bottom: 16px;
  }
  .grow {
    flex: 1;
  }
  .steps {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: baseline;
  }
  .shelf {
    max-width: 900px;
    margin-bottom: 34px;
  }
  .shelf h2 {
    margin: 0 0 10px;
    font: 700 18px var(--sans);
  }
  .shelf em {
    margin-left: 12px;
    color: var(--chrome-muted);
    font: 400 15px var(--sans);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 8px 24px;
    align-items: baseline;
    border-top: 1px solid var(--chrome-line);
  }
  .play {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 4px 20px;
    align-items: baseline;
    min-width: 0;
    padding: 14px 0;
    color: var(--chrome-fg);
    font: 15px var(--sans);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .play b {
    font-size: 19px;
    overflow-wrap: anywhere;
  }
  .play:hover b {
    text-decoration: underline;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
    text-underline-offset: 5px;
  }
  .put {
    padding: 6px 0;
    color: var(--chrome-muted);
    font: 15px var(--sans);
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .put:hover {
    color: var(--chrome-fg);
  }
  .meta,
  .muted {
    color: var(--chrome-muted);
    font-size: 15px;
  }
  .error {
    color: var(--danger);
  }
</style>
