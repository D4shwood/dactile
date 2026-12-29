<script lang="ts">
  // Who the play is shared with: the people in it, and "anyone with the
  // link". Nothing is shared until the first of either; the play moves to a
  // place of its own then, and opens again (`start`).
  import { api, type Role, type Sharing } from "./api";
  import { notify } from "./asking.svelte";

  let {
    tr,
    path,
    old,
    start,
    convert,
    close,
  }: {
    tr: boolean;
    path: string;
    /// In the old format, which isn't shared by itself.
    old: boolean;
    /// Shares it, and does `then` where it is now.
    start: (then: (path: string) => Promise<unknown>) => Promise<void>;
    convert: () => void;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);

  let now = $state<Sharing | null>(null);
  let known = $state<{ id: string; name: string }[]>([]);
  let error = $state("");
  let busy = $state(false);
  let who = $state("");
  let as = $state<Role>("writer");
  /// Asked once more before the old link is no longer good.
  let renewing = $state(false);

  const project = $derived(now?.project ?? null);
  /// Not shared yet, it is theirs; shared, its admin is its owner.
  const owner = $derived(!!now && (!project || project.role === "admin"));
  /// One play of a project of several: its people are the project's.
  const ofProject = $derived(!!project && !project.single);
  const adds = $derived(!ofProject && (owner || project?.role === "writer"));

  const ROLES: [Role, string, string][] = [
    ["writer", "yazar", "writes"],
    ["reader", "not bırakır", "leaves notes"],
    ["viewer", "okur", "reads"],
  ];
  const does = (r: Role) => {
    if (r === "admin") return ofProject ? l("yönetici", "admin") : l("sahibi", "owner");
    const [, t, e] = ROLES.find(([k]) => k === r)!;
    return l(t, e);
  };
  const LINK: [Role | "", string, string][] = [
    ["", "Yalnızca eklenenler", "Only those added"],
    ["viewer", "Linki olan herkes okur", "Anyone with the link reads"],
    ["reader", "Linki olan herkes not bırakır", "Anyone with the link leaves notes"],
    ["writer", "Linki olan herkes yazar", "Anyone with the link writes"],
  ];

  async function load() {
    const [s, p] = await Promise.all([api.sharing(path), api.projectPeople().catch(() => [])]);
    now = s;
    known = p.filter((x) => !s.project?.members.some((m) => m.id === x.id));
  }
  $effect(() => {
    void path;
    if (!old) void load().catch((e) => (error = String(e)));
  });

  async function act(f: () => Promise<unknown>) {
    error = "";
    busy = true;
    try {
      await f();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  /// Done to the shared play; it is shared first if it isn't.
  const onShared = (f: (path: string) => Promise<unknown>) =>
    act(async () => {
      if (!project) return start(f);
      await f(now!.path);
      await load();
    });

  const add = () =>
    onShared(async (at) => {
      const id = (project ?? (await api.sharing(at)).project)!.id;
      await api.projectMember(id, who.trim(), as);
      who = "";
    });
  const setRole = (id: string, role: Role | null) => onShared(() => api.projectMember(project!.id, id, role));
  const setLink = (role: Role | null, notes = now?.link?.notes ?? false, fresh = false) => {
    renewing = false;
    return onShared((at) => api.shareLink(at, role, notes, fresh));
  };

  async function copy(e: Event) {
    const at = e.currentTarget as HTMLElement;
    await navigator.clipboard.writeText(now!.link!.url);
    notify({ text: l("Link kopyalandı.", "The link is copied."), at });
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopImmediatePropagation();
    close();
  }}
/>

<div class="share" role="dialog" aria-label={l("Paylaş", "Share")}>
  <header>
    <h2>{l("Paylaş", "Share")}</h2>
    <button onclick={close}>{l("Kapat", "Close")}</button>
  </header>

  {#if old}
    <p>{l("Bu oyun eski biçimde. Paylaşmak için önce yeni biçime çevir; eski dosya olduğu gibi kalır.", "This play is in the old format. Convert it first to share it; the old file stays as it is.")}</p>
    <button class="ui-btn primary" onclick={convert}>{l("Yeni biçime çevir", "Convert it")}</button>
  {:else if now}
    <section>
      <h3>{l("Kişiler", "People")}</h3>
      {#if ofProject}
        <p>{l(`Bu oyun ${project!.name} projesinde; kişileri Projeler'den eklenir.`, `This play is in the project ${project!.name}; its people are added under Projects.`)}</p>
      {/if}
      {#each project?.members ?? [] as m (m.id)}
        <div class="person">
          <span><b>{m.name}</b> {m.id}{#if m.by_link && owner}, {l("hesabını kendi açtı", "opened their own account")}{/if}</span>
          {#if owner && !ofProject && m.role !== "admin"}
            <select value={m.role} disabled={busy} aria-label={l(`${m.name}: ne yapar`, `${m.name}: does what`)} onchange={(e) => setRole(m.id, e.currentTarget.value as Role)}>
              {#each ROLES as [k, t, e]}<option value={k}>{l(t, e)}</option>{/each}
            </select>
            <button disabled={busy} onclick={() => setRole(m.id, null)}>{l("Çıkar", "Remove")}</button>
          {:else}
            <span>{does(m.role)}</span>
          {/if}
        </div>
      {/each}
      {#if adds}
        <form
          class="add"
          onsubmit={(e) => {
            e.preventDefault();
            void add();
          }}
        >
          <input bind:value={who} list="share-known" autocapitalize="none" spellcheck="false" placeholder={l("Kullanıcı adı ya da e-posta", "User name or e-mail")} aria-label={l("Kullanıcı adı ya da e-posta", "User name or e-mail")} />
          <datalist id="share-known">{#each known as k (k.id)}<option value={k.id}>{k.name}</option>{/each}</datalist>
          <select bind:value={as} aria-label={l("Ne yapar", "Does what")}>
            {#each ROLES as [k, t, e]}<option value={k}>{l(t, e)}</option>{/each}
          </select>
          <button class="ui-btn primary" disabled={busy || !who.trim()}>{l("Ekle", "Add")}</button>
        </form>
      {/if}
    </section>

    {#if owner}
      <section>
        <h3>{l("Link", "Link")}</h3>
        <select class="wide" value={now.link?.role ?? ""} disabled={busy} aria-label={l("Linkle kim girer", "Who comes in by the link")} onchange={(e) => setLink((e.currentTarget.value || null) as Role | null)}>
          {#each LINK.filter(([k]) => !ofProject || !k || k === "viewer") as [k, t, e]}<option value={k}>{l(t, e)}</option>{/each}
        </select>
        {#if now.link}
          <div class="add">
            <input readonly value={now.link.url} aria-label={l("Oyunun linki", "The play's link")} onfocus={(e) => e.currentTarget.select()} />
            <button class="ui-btn primary" onclick={copy}>{l("Kopyala", "Copy")}</button>
          </div>
          <p>
            {now.link.role === "viewer"
              ? l("Hesabı olmayan da okur.", "Those with no account read it too.")
              : l("Hesabı olmayan yalnızca okur; daha fazlası için aynı sayfada hesap açar.", "Those with no account only read; for more they open one on the same page.")}
            {l("Orada kimsenin adı görünmez, ama oyunun içinde ve kapağında yazanlar görünür.", "No one's name shows there, but what is written in the play and on its cover does.")}
          </p>
          <label class="check">
            <input type="checkbox" checked={now.link.notes} disabled={busy} onchange={(e) => setLink(now!.link!.role, e.currentTarget.checked)} />
            {l("Hesabı olmayanlar notları da görsün", "Those with no account see the notes too")}
          </label>
          {#if renewing}
            <p>
              {l("Eski link çalışmaz olur.", "The old link stops working.")}
              <button disabled={busy} onclick={() => setLink(now!.link!.role, undefined, true)}>{l("Yenile", "Renew")}</button>
              <button onclick={() => (renewing = false)}>{l("Vazgeç", "Cancel")}</button>
            </p>
          {:else}
            <button onclick={() => (renewing = true)}>{l("Linki yenile", "Renew the link")}</button>
          {/if}
        {/if}
      </section>
    {/if}
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</div>

<style>
  .share {
    position: fixed;
    top: 48px;
    right: 0;
    z-index: 390;
    box-sizing: border-box;
    width: min(460px, 100vw);
    max-height: calc(100vh - 90px);
    padding: 16px 20px 20px;
    overflow: auto;
    color: var(--chrome-fg);
    font: 15px/1.5 var(--sans);
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  h2 {
    margin: 0;
    font-size: 19px;
  }
  h3 {
    margin: 18px 0 6px;
    font-size: 15px;
  }
  p {
    margin: 8px 0;
    color: var(--chrome-muted);
  }
  button:not(:global(.ui-btn)) {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:not(:global(.ui-btn)):hover:not(:disabled) {
    color: var(--chrome-fg);
    text-decoration: underline;
  }
  .person {
    display: flex;
    gap: 14px;
    align-items: baseline;
    padding: 6px 0;
    color: var(--chrome-muted);
    border-bottom: 1px solid var(--chrome-line);
  }
  .person > :first-child {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .person b {
    color: var(--chrome-fg);
  }
  .add {
    display: flex;
    gap: 8px;
    margin: 12px 0;
  }
  input:not([type="checkbox"]),
  select {
    box-sizing: border-box;
    min-width: 0;
    height: 38px;
    padding: 0 10px;
    color: var(--chrome-fg);
    font: inherit;
    background: var(--page);
    border: 1px solid var(--chrome-line);
    border-radius: 0;
  }
  .add input {
    flex: 1;
  }
  .wide {
    width: 100%;
  }
  .person select {
    height: 30px;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    margin: 10px 0;
  }
  .error {
    color: var(--danger);
  }
  @media (max-width: 900px) {
    .share {
      inset: 48px 0 44px;
      width: auto;
      max-height: none;
      border-width: 1px 0 0;
    }
  }
</style>
