<script lang="ts">
  import KeyList from "./KeyList.svelte";
  // The start screen: one line of words along the top, and under it the
  // plays, a new one, the files, the projects or the settings.
  import { untrack } from "svelte";
  import Logo from "./Logo.svelte";
  import { ask, notify, shown as said, type Where } from "./asking.svelte";
  import { fileName } from "./paths";
  import { onScreen } from "./pointer";
  import { api, onlyReads, type Archived, type Door, type Files, type Home, type Look, type PlayCard, type Preview, type Shown } from "./api";
  import Archive from "./Archive.svelte";
  import FileList from "./FileList.svelte";
  import Import from "./Import.svelte";
  import SettingsPage from "./SettingsPage.svelte";
  import Projects from "./Projects.svelte";
  import SiteShelf from "./SiteShelf.svelte";
  import { localPlays, siteLink } from "./site/desk";
  import { step, stepHere, stepOwn, wordFor, wordOf } from "./site/step.svelte";
  import { applyLook, lookSeed, pickLook } from "./look";
  import Plays from "./Plays.svelte";
  import { isDakt } from "./dakt";
  import { beginFirst } from "./beginning.svelte";
  import FirstTime from "./FirstTime.svelte";
  import Temporary from "./Temporary.svelte";

  let {
    home,
    tr,
    open,
    reload,
    at = "home",
  }: { home: Home; tr: boolean; open: (path: string, here?: boolean) => void; reload: () => Promise<void>; at?: "home" | "new" } = $props();

  type Section = "home" | "new" | "open" | "projects" | "site" | "archive" | "settings" | "keys";
  let section = $state<Section>(untrack(() => at));
  /// False where this computer opens a site's plays alone: only
  /// "Online" and this computer's own settings.
  let local = $state(true);
  void localPlays().then((v) => {
    local = v;
    if (!v) section = "site";
  });
  /// This computer is linked to a site: its plays have a place of their own
  /// along the top. Until then the settings link it.
  let linked = $state(false);
  void siteLink().then((v) => (linked = !!v), () => {});
  const SITE_ONLY: Section[] = ["site", "settings", "keys"];
  // In the browser: who is signed in, and the way out.
  let door = $state<Door | null>(null);
  void api
    .door()
    .then((d) => (door = d))
    .catch(() => {});
  let chosen = $state<PlayCard | null>(null);
  let preview = $state<Preview | null>(null);
  let files = $state<Files | null>(null);
  let error = $state("");
  let filter = $state("");

  let look = $state(untrack(() => pickLook(home.settings)));
  let lookError = $state("");

  function setLook<K extends keyof Look>(key: K, value: Look[K]) {
    look[key] = value;
    applyLook(look);
    lookError = "";
    api.set(key, value).catch((e) => (lookError = String(e)));
  }

  const l = (t: string, e: string) => (tr ? t : e);
  const ago = (s: number | null) => {
    if (!s) return "";
    const d = new Date(s * 1000);
    return d.toLocaleDateString(tr ? "tr-TR" : "en-GB", { day: "numeric", month: "short", year: "numeric" });
  };

  /// The list's tab: the plays written here, those imported, or a
  /// project's (`p:` and its id, on the web).
  let shelf = $state<string>("mine");
  /// Those started as projects; a play shared by itself is a play: its
  /// owner's stays among their own, the others' have a place.
  const all = $derived(home.projects ?? []);
  const projects = $derived(all.filter((p) => !p.single));
  const mineShared = $derived(all.filter((p) => p.single && p.role === "admin").flatMap((p) => p.plays));
  const withMe = $derived(all.filter((p) => p.single && p.role !== "admin").flatMap((p) => p.plays));
  /// One's own plays, the shared ones where their dates put them; a draft
  /// stays under its play.
  const own = $derived.by(() => {
    const out = [...home.plays];
    for (const p of mineShared) {
      const at = out.findIndex((x) => !x.depth && (x.modified ?? 0) < (p.modified ?? 0));
      out.splice(at < 0 ? out.length : at, 0, p);
    }
    return out;
  });
  const project = $derived(projects.find((p) => "p:" + p.id === shelf) ?? null);
  const projectOf = (p: PlayCard) => all.find((x) => x.plays.includes(p)) ?? null;
  /// One who only reads the open tab's project, or the chosen play.
  const reader = $derived(onlyReads(project ? project.role : chosen && projectOf(chosen)?.role));
  const importedCount = $derived(own.filter((p) => p.imported).length);
  const everyPlay = $derived([...home.plays, ...all.flatMap((p) => p.plays)]);
  const plays = $derived(
    (project ? project.plays : shelf === "shared" ? withMe : own.filter((p) => p.imported === (shelf === "imported"))).filter((p) =>
      (p.title + " " + p.author + " " + p.path).toLocaleLowerCase("tr").includes(filter.toLocaleLowerCase("tr")),
    ),
  );
  /// Where a new play goes: the open tab's project, where they may write.
  const into = $derived(project && !reader ? project : null);
  const ROLE: Record<string, [string, string]> = {
    admin: ["yönetici", "admin"],
    writer: ["yazar", "writer"],
    reader: ["not bırakır", "leaves notes"],
    viewer: ["okur", "reads"],
  };
  // ------------------------------------------------------------ the desk

  /// The plays opened lately, then the ones changed lately: four at most.
  const recentPlays = $derived.by(() => {
    const byPath = new Map(everyPlay.map((p) => [p.path, p]));
    const got = (home.settings.recent ?? []).flatMap((r) => byPath.get(r) ?? []);
    const more = everyPlay.filter((p) => !got.includes(p)).sort((a, b) => (b.modified ?? 0) - (a.modified ?? 0));
    return [...got, ...more].slice(0, 4);
  });
  /// A play and its drafts to the other tab, and the list after it.
  async function moveShelf(p: PlayCard) {
    try {
      await api.playImported(p.path, !p.imported);
      want = p.path;
      await reload();
    } catch (e) {
      error = String(e);
    }
  }

  async function choose(p: PlayCard) {
    chosen = p;
    preview = null;
    files = null;
    api.files(p.path).then(
      (f) => {
        if (chosen === p) files = f;
      },
      (e) => (error = String(e)),
    );
    preview = await api.preview(p.path).catch(() => null);
  }

  async function reloadFiles() {
    const p = chosen;
    if (!p) return;
    const f = await api.files(p.path).catch(() => null);
    if (f && chosen === p) files = f;
  }

  async function openFolder() {
    error = "";
    await api.launch(home.folder.path).catch((e) => (error = String(e)));
  }

  /// No play of their own yet: the rehearsal and the example aren't.
  const isNew = $derived(!everyPlay.some((p) => !/[\\/](prova|rehearsal|ornek-oyun)\.dakt$/.test(p.path)) && !all.length);
  /// Someone new: the writing bar's buttons, and a hand in their first play.
  async function welcome() {
    await api.set("write_bar", true);
    beginFirst();
  }

  /// A new play, in the open tab's project if there is one: its page at
  /// once, and the name it is given there.
  async function begin() {
    error = "";
    try {
      if (isNew) await welcome();
      open(await api.begin(into?.folder ?? null));
    } catch (e) {
      error = String(e);
    }
  }

  async function example() {
    try {
      open(await api.example());
    } catch (e) {
      error = String(e);
    }
  }

  /// The play that shows how it is done, from its beginning.
  async function rehearse() {
    try {
      await api.set("rehearsed", false);
      if (isNew) await api.set("write_bar", true);
      open(await api.rehearsal());
    } catch (e) {
      error = String(e);
    }
  }

  // ------------------------------------------------------------ importing

  let importing = $state<Shown | null>(null);
  let learning = $state(false);

  /// The document to learn it on.
  async function importSample(pdf: boolean) {
    error = "";
    try {
      learning = true;
      importing = await api.importSample(pdf);
    } catch (e) {
      error = String(e);
    }
  }
  let reading = $state("");
  /// Pages read of how many, in a book read from its images.
  let ocr = $state<[number, number] | null>(null);

  async function importFile() {
    const f = await api.pickImport();
    if (f) await readImport(f);
  }

  async function readImport(f: string) {
    error = "";
    reading = fileName(f);
    const off = await api.onOcr((done, total) => (ocr = [done, total]));
    try {
      learning = false;
      importing = await api.importRead(f);
    } catch (e) {
      error = String(e);
    }
    off();
    reading = "";
    ocr = null;
  }

  // For trying it from a script, where no file chooser comes up.
  if (import.meta.env.DEV) (window as unknown as { __dactileImport: typeof readImport }).__dactileImport = readImport;

  // ------------------------------------- drafts, copies, names, the archive

  type PlayForm = { kind: "fork" | "copy" | "rename"; title: string; draft: string; file: string; touched: boolean; error: string };
  let form = $state<PlayForm | null>(null);
  /// To pick once the list has it.
  let want = $state<string | null>(null);

  async function startForm(kind: PlayForm["kind"]) {
    // The form is beside the list of files.
    section = "open";
    const p = chosen!;
    const s =
      kind === "fork"
        ? await api.forkStart(p.path, p.draft, new Date().toLocaleDateString("tr-TR", { day: "2-digit", month: "2-digit", year: "numeric" }))
        : kind === "copy"
          ? await api.copyStart(p.title)
          : await api.renameStart(p.path);
    form = { kind, ...s, file: alike(p.path, s.file), touched: false, error: "" };
  }

  /// A copy is in the format of what it is made from.
  const alike = (path: string, file: string) => (isDakt(path) ? file.replace(/\.tex$/, ".dakt") : file);

  /// The file name follows the title or the draft until edited by hand.
  async function follow() {
    const f = form!;
    if (f.touched || f.kind === "rename") return;
    const file = f.kind === "fork" ? await api.forkFile(chosen!.path, f.draft) : await api.titleFile(f.title);
    if (form === f) f.file = alike(chosen!.path, file);
  }

  async function submitForm() {
    const f = form!;
    const p = chosen!.path;
    try {
      const made =
        f.kind === "rename"
          ? await api.playRename(p, f.title, f.file)
          : f.kind === "fork"
            ? await api.playMake(p, null, f.draft, f.file)
            : await api.playMake(p, f.title, null, f.file);
      form = null;
      // After the list: a new title under the same path is a new card.
      await reload();
      want = made;
    } catch (e) {
      f.error = String(e);
    }
  }

  /// The plays in the archive; it has a place on the screen once it has one.
  let archived = $state.raw<Archived[]>([]);
  async function reloadArchive() {
    if (local) archived = await api.archive();
  }
  $effect(() => {
    void step.rounds;
    void reloadArchive().catch(() => {});
  });

  /// On this computer alone, or on the site too.
  async function keepHere(p: PlayCard, on: boolean, at: Where) {
    const word = wordOf(p.path);
    const there = word?.kind === "online" || (word?.kind === "waiting" && step.now?.agreed);
    if (
      on &&
      there &&
      !(await ask({
        title: l(`«${p.title}» yalnızca bu bilgisayarda mı kalsın?`, `Keep «${p.title}» on this computer alone?`),
        detail: l(
          "Bundan sonra yazdıkların siteye gitmez. Sitede kopyası varsa orada kalır; oradan arşivleyip silebilirsin.",
          "What you write from now on doesn't go to the site. A copy that is there stays; you can archive and erase it there.",
        ),
        yes: l("Burada kalsın", "Keep it here"),
        no: l("Vazgeç", "Cancel"),
        danger: false,
        at,
      }))
    )
      return;
    await stepHere(p.path, on).catch((e) => (error = String(e)));
  }

  /// Plays to the archive, asked where it was asked for; Undo brings them
  /// back.
  async function archive(paths: string[], at: Where) {
    const one = paths.length === 1 ? everyPlay.find((p) => p.path === paths[0]) : undefined;
    const drafts = one ? await api.playDrafts(one.path) : 0;
    const shares = everyPlay.some((p) => paths.includes(p.path) && mineShared.includes(p));
    const yes = await ask({
      title: one ? l(`«${one.title}» arşivlensin mi?`, `Archive «${one.title}»?`) : l(`${paths.length} oyun arşivlensin mi?`, `Archive ${paths.length} plays?`),
      detail: [
        l("Listeden kalkar, arşivden geri alabilirsin.", "Off the list; the archive gives it back."),
        shares ? l("Paylaştığın kişiler geri alana kadar açamaz.", "Those you shared it with can't open it until then.") : "",
        drafts ? l(`Taslakları (${drafts}) yerinde kalır.`, `Its drafts (${drafts}) stay.`) : "",
      ]
        .filter(Boolean)
        .join(" "),
      yes: l("Arşivle", "Archive"),
      no: l("Vazgeç", "Cancel"),
      danger: false,
      at,
    });
    if (!yes) return;
    form = null;
    const kept: string[] = [];
    try {
      for (const path of paths) kept.push(await api.playArchive(path));
      picks = [];
    } catch (e) {
      error = String(e);
    }
    await reload();
    await reloadArchive();
    if (kept.length)
      notify({
        text: one ? l(`«${one.title}» arşivde.`, `«${one.title}» is in the archive.`) : l(`${kept.length} oyun arşivde.`, `${kept.length} plays are in the archive.`),
        action: { label: l("Geri al", "Undo"), run: () => void restore(kept) },
        at,
      });
  }

  /// Whether `p` is theirs to archive: of one play shared by itself only
  /// its owner's is.
  const mayArchive = (p: PlayCard) => {
    const of = projectOf(p);
    return !of || of.role === "admin" || (!of.single && of.role === "writer");
  };

  // ------------------------------------- several plays, and the right click

  /// The paths chosen with Shift or Ctrl, past the one on view.
  let picks = $state<string[]>([]);
  let anchor = $state<string | null>(null);
  /// The menu of a right click.
  let menu = $state<{ x: number; y: number } | null>(null);
  /// Asking the name of a book to gather the chosen plays under.
  let gathering = $state<string | null>(null);
  let working = $state("");

  function clickRow(p: PlayCard, e: MouseEvent) {
    form = null;
    gathering = null;
    if (e.shiftKey && anchor) {
      const a = plays.findIndex((x) => x.path === anchor);
      const b = plays.indexOf(p);
      picks = plays.slice(Math.min(a, b), Math.max(a, b) + 1).map((x) => x.path);
    } else if (e.ctrlKey || e.metaKey) {
      picks = picks.includes(p.path) ? picks.filter((x) => x !== p.path) : [...picks, p.path];
      anchor = p.path;
    } else {
      picks = [];
      anchor = p.path;
    }
    void choose(p);
  }

  function rightClick(p: PlayCard, e: MouseEvent) {
    e.preventDefault();
    if (!picks.includes(p.path)) {
      picks = [];
      anchor = p.path;
      void choose(p);
    }
    form = null;
    menu = { x: e.clientX, y: e.clientY };
  }

  /// A menu's choice: the menu goes, whatever it does.
  const pick = (run: () => void) => () => {
    menu = null;
    run();
  };

  async function gather() {
    if (gathering === null) return;
    try {
      const inOrder = plays.filter((p) => picks.includes(p.path)).map((p) => p.path);
      want = await api.bookGather(inOrder, gathering);
      gathering = null;
      picks = [];
      await reload();
    } catch (e) {
      error = String(e);
    }
  }

  async function bookPdf(p: PlayCard) {
    working = l("Kitap derleniyor…", "Building the book…");
    try {
      await api.launch(await api.bookPdf(p.path));
    } catch (e) {
      error = String(e);
    }
    working = "";
  }

  async function restore(kept: string[]) {
    try {
      let back = "";
      for (const at of kept) back = await api.archiveBack(at);
      await reload();
      await reloadArchive();
      want = back;
    } catch (e) {
      error = String(e);
    }
  }

  async function browse() {
    const f = await api.pick();
    if (f) open(f);
  }

  $effect(() => {
    const wanted = want && everyPlay.find((p) => p.path === want);
    if (wanted) {
      want = null;
      const theirs = projects.find((x) => x.plays.includes(wanted));
      shelf = theirs ? "p:" + theirs.id : withMe.includes(wanted) ? "shared" : wanted.imported ? "imported" : "mine";
      choose(wanted);
    }
    if ((shelf.startsWith("p:") && !project) || (shelf === "shared" && !withMe.length)) shelf = "mine";
    if (chosen && !everyPlay.some((p) => p.path === chosen!.path)) chosen = null;
    if (chosen && !plays.some((p) => p.path === chosen!.path)) chosen = null;
    if (!chosen && plays.length) choose(plays[0]);
  });

  /// The words along the top.
  const TOP: [Section, string, string][] = [
    ["home", "Oyunlar", "Plays"],
    ["new", "Yeni oyun", "New play"],
    ["projects", "Projeler", "Projects"],
    ["site", "Çevrimiçi", "Online"],
    ["open", "Dosyalar", "Files"],
    ["settings", "Ayarlar", "Settings"],
  ];
  const night = $derived(lookSeed(look).mode === "dark");
  // Projects are the site's: in the browser. The desktop reaches a site's
  // through "Online".
  const isHere = (id: Section) => (id !== "projects" || !!door) && (id !== "site" || !door) && (local || SITE_ONLY.includes(id));

</script>

<div class="start">
  <header class="top" data-tauri-drag-region="deep">
    <div class="logo"><Logo height={22} /></div>
    <nav aria-label="Dactile">
      {#each TOP.filter(([id]) => isHere(id) && (id !== "site" || linked || !local || section === "site")) as [id, t, e] (id)}
        <button aria-current={section === id} onclick={() => (id === "new" ? void begin() : (section = id))}>{l(t, e)}</button>
      {/each}
    </nav>
    <span class="grow"></span>
    {#if door?.name}<span class="me">{door.name}</span>{/if}
    <button onclick={() => setLook("tone", night ? "day" : "night")}>{night ? l("Gündüz", "Day") : l("Gece", "Night")}</button>
    {#if door}<button onclick={() => api.signOut()}>{l("Çıkış", "Sign out")}</button>{/if}
  </header>

  <main>
    <!-- In the browser the folder is the server's: nothing to change. -->
    {#if home.folder.temporary && !door && section !== "settings" && section !== "keys"}
      <Temporary {tr} shown={home.folder.shown} label={l("Oyunlar klasörünü değiştir", "Change the plays folder")} act={() => (section = "settings")} />
    {/if}
    {#if section === "home"}
      {#if error}<p class="error">{error}</p>{/if}
      {#if !everyPlay.length && !all.length}
        <FirstTime
          {tr}
          rehearse={home.settings.rehearsed ? null : () => void rehearse()}
          begin={() => void begin()}
          bring={() => void importFile()}
          learn={(pdf) => void importSample(pdf)}
        />
      {:else}
      <Plays
        {tr}
        last={filter ? null : (recentPlays[0] ?? null)}
        plays={plays.filter((p) => filter || p !== recentPlays[0])}
        reads={(p) => onlyReads(projectOf(p)?.role)}
        shared={(p) => mineShared.includes(p)}
        {open}
        menu={rightClick}
        word={(p) => wordFor(p.path, tr)}
      >
        {#snippet shelves()}
          {#if projects.length || withMe.length || importedCount || everyPlay.length > 8}
            <div class="which">
              {#if projects.length || withMe.length || importedCount}
                <button aria-pressed={shelf === "mine"} onclick={() => (shelf = "mine")}>{l("Oyunlarım", "My plays")}</button>
                {#if importedCount}<button aria-pressed={shelf === "imported"} onclick={() => (shelf = "imported")}>{l("İçe aktarılanlar", "Imported")}</button>{/if}
                {#if withMe.length}<button aria-pressed={shelf === "shared"} onclick={() => (shelf = "shared")}>{l("Benimle paylaşılanlar", "Shared with me")}</button>{/if}
                {#each projects as pr (pr.id)}
                  <button aria-pressed={shelf === "p:" + pr.id} onclick={() => (shelf = "p:" + pr.id)}>{pr.name}</button>
                {/each}
              {/if}
              <input class="ui-field" bind:value={filter} placeholder={l("Oyun ara", "Search plays")} />
            </div>
          {/if}
        {/snippet}
      </Plays>
      {/if}
      {#if reading}
        <p class="muted">
          {l(`${reading} okunuyor…`, `Reading ${reading}…`)}
          {#if ocr}{l(`OCR ${ocr[0]}/${ocr[1]} sayfa`, `OCR ${ocr[0]}/${ocr[1]} pages`)} <button onclick={() => api.importStop()}>{l("Durdur", "Stop")}</button>{/if}
        </p>
      {/if}
      <div class={["more", { few: !everyPlay.length && !all.length }]}>
        {#if everyPlay.length || all.length}
          <button class="first" onclick={() => void begin()}>{l("Yeni bir oyuna başla", "Start a new play")}</button>
          <button onclick={importFile} title=".docx .odt .pdf .md .txt">{l("İçe aktar", "Import")}</button>
        {/if}
        <button onclick={browse} title={l("bir .dakt ya da .tex dosyası", "a .dakt or .tex file")}>{l("Dosya aç", "Open a file")}</button>
        <button onclick={example} title={l("bir kopyası, oynamak için", "a copy to play with")}>{l("Örnek oyun", "Example play")}</button>
        {#if archived.length}<button onclick={() => ((said.notice = null), (section = "archive"))}>{l("Arşiv", "Archive")} ({archived.length})</button>{/if}
      </div>
    {/if}

    <!-- In the browser the folder is the server's, nothing to show. -->
    {#if section === "open" && !door}
      <p class="folder">
        <span>{l("Oyunlar klasörü", "Plays folder")}:</span>
        {#if home.folder.exists}
          <button class="link" title={home.folder.path} onclick={openFolder}>{home.folder.shown}</button>
        {:else}
          <span class="where" title={home.folder.path}>{home.folder.shown}</span>
          <span class="muted">{l("henüz yok: ilk oyunla oluşur.", "not there yet: the first play makes it.")}</span>
        {/if}
      </p>
    {/if}

    {#if section === "open"}
      <div class="plays">
        <div class="list">
          <div class="listhead">
            <h2>{l("Bütün oyunlar", "All plays")}</h2>
            <input class="ui-field" bind:value={filter} placeholder={l("Ara…", "Search…")} />
            <button class="ui-btn small" onclick={browse}>{l("Başka bir dosya…", "Another file…")}</button>
            <button class="ui-btn small" onclick={importFile}>{l("İçe aktar…", "Import…")}</button>
          </div>
          {#if reading}
            <p class="muted">
              {l(`${reading} okunuyor…`, `Reading ${reading}…`)}
              {#if ocr}
                {l(`OCR ${ocr[0]}/${ocr[1]} sayfa`, `OCR ${ocr[0]}/${ocr[1]} pages`)}
                <button onclick={() => api.importStop()}>{l("Durdur", "Stop")}</button>
              {/if}
            </p>
          {/if}
          {#if error}
            <p class="error">{error}</p>
          {/if}
          <div class="shelves" role="tablist">
            <button role="tab" aria-selected={shelf === "mine"} class={{ on: shelf === "mine" }} onclick={() => (shelf = "mine")}>
              {l("Oyunlarım", "My plays")} <small>{own.length - importedCount}</small>
            </button>
            <button role="tab" aria-selected={shelf === "imported"} class={{ on: shelf === "imported" }} onclick={() => (shelf = "imported")}>
              {l("İçe aktarılanlar", "Imported")} <small>{importedCount}</small>
            </button>
            {#if withMe.length}
              <button role="tab" aria-selected={shelf === "shared"} class={{ on: shelf === "shared" }} onclick={() => (shelf = "shared")}>
                {l("Benimle paylaşılanlar", "Shared with me")} <small>{withMe.length}</small>
              </button>
            {/if}
            {#each projects as p (p.id)}
              <button role="tab" aria-selected={shelf === "p:" + p.id} class={{ on: shelf === "p:" + p.id }} onclick={() => (shelf = "p:" + p.id)}>
                {p.name} <small>{p.plays.length}</small>
                <span class="role">{l(...ROLE[p.role])}</span>
              </button>
            {/each}
          </div>
          {#if project && !plays.length}
            <p class="muted">
              {reader
                ? l("Bu projede henüz oyun yok.", "No plays in this project yet.")
                : l("Bu projede henüz oyun yok. Yukarıdan yeni bir tane başlat: bu projeye açılır.", "No plays in this project yet. Start one above: it goes in this project.")}
            </p>
          {:else if shelf === "imported" && !plays.length}
            <p class="muted">
              {l("İçe aktarılan oyun yok. Eski bir oyunu buraya almak için ona sağ tıkla.", "Nothing imported. To bring an older play here, right click it.")}
            </p>
          {:else if !plays.length}
            <p class="muted">
              {door
                ? l("Henüz oyun yok. Yukarıdan yeni bir tane başlat.", "No plays yet. Start one above.")
                : l(`${home.settings.plays_dir} içinde oyun yok. Yukarıdan yeni bir tane başlat.`, `No plays in ${home.settings.plays_dir}. Start one above.`)}
            </p>
          {/if}
          {#if picks.length > 1}
            <div class="several">
              <span>{l(`${picks.length} oyun seçili`, `${picks.length} plays chosen`)}</span>
              {#if gathering !== null}
                <input class="ui-field" aria-label={l("Kitabın adı", "The book's title")} bind:value={gathering} />
                <button class="ui-btn small" onclick={gather}>{l("Kitap yap", "Make the book")}</button>
                <button class="ui-btn small" onclick={() => (gathering = null)}>{l("Vazgeç", "Cancel")}</button>
              {:else}
                <button class="ui-btn small" onclick={() => (gathering = "")}>{l("Kitapta topla", "Gather in a book")}</button>
                <button class="ui-btn small" onclick={(e) => archive(picks, e)}>{l("Arşivle", "Archive")}</button>
                <button class="ui-btn small" onclick={() => (picks = [])}>{l("Seçimi bırak", "Clear")}</button>
              {/if}
            </div>
          {/if}
          {#if working}<p class="muted">{working}</p>{/if}
          {#each plays as p}
            <button
              class={["row", { on: chosen?.path === p.path, picked: picks.includes(p.path) }]}
              style:padding-left="{10 + p.depth * 22}px"
              onclick={(e) => clickRow(p, e)}
              ondblclick={() => open(p.path)}
              oncontextmenu={(e) => rightClick(p, e)}
            >
              {#if p.lead.length}
                <span class="lead" aria-hidden="true">{#each p.lead as cell}<i class={cell}></i>{/each}</span>
              {/if}
              <span class="t">{p.title}{#if p.draft}<em> · {p.draft}</em>{/if}{#if p.book}<em> · {l("kitap", "book")}</em>{/if}{#if mineShared.includes(p)}<em> · {l("paylaşılıyor", "shared")}</em>{/if}{#if wordFor(p.path, tr)}<em title={wordFor(p.path, tr)?.why}> · {wordFor(p.path, tr)?.text}</em>{/if}</span>
              <span class="m">{p.acts ? `${p.acts} ${l("perde", "acts")}` : l("Tek Perde", "One act")} · {p.scenes} {l("sahne", "scenes")} · ~{p.minutes} {l("dk", "min")}</span>
              <span class="d">{ago(p.modified)}{p.elsewhere ? " · " + l("dışarıda", "elsewhere") : ""}</span>
            </button>
          {/each}
        </div>
        <aside class="preview">
          {#if chosen}
            <div class="paper">
              <div class="ptitle">{preview?.title ?? chosen.title}</div>
              <div class="pauthor">{preview?.author ?? chosen.author}</div>
              {#if preview}
                <ul class="pcast">
                  {#each preview.cast.slice(0, 8) as c}<li>{c}</li>{/each}
                </ul>
                {#each preview.acts.slice(0, 4) as [act, scenes]}
                  {#if act}<div class="pact">{act}</div>{/if}
                  {#each scenes.slice(0, 5) as s}<div class="pscene">{s}</div>{/each}
                {/each}
              {/if}
            </div>
            <div class="facts">
              {chosen.characters} {l("karakter", "characters")} · {chosen.words} {l("söz", "words")}
            </div>
            <button class="ui-btn primary wide" onclick={() => open(chosen!.path)}>{l("Aç", "Open")}</button>
            {#if reader}
              <p class="muted">{l("Bu oyunu okursun, değiştirmezsin.", "You read this play, you don't change it.")}</p>
            {:else}
            <div class="tools">
              <button class="ui-btn small" onclick={() => startForm("fork")} title={l("Bu hâlinden yeni bir taslak; hangi oyundan geldiğini hatırlar", "A new draft from it as it is; it remembers where it came from")}>{l("Yeni taslak", "New draft")}</button>
              <button class="ui-btn small" onclick={() => startForm("copy")}>{l("Kopya", "Copy")}</button>
              <button class="ui-btn small" onclick={() => startForm("rename")}>{l("Adını değiştir", "Rename")}</button>
              {#if mayArchive(chosen)}<button class="ui-btn small" onclick={(e) => archive([chosen!.path], e)}>{l("Arşivle", "Archive")}</button>{/if}
            </div>
            {/if}
            {#if form}
              <form class="playform" onsubmit={(e) => (e.preventDefault(), void submitForm())}>
                {#if form.kind === "fork"}
                  <label>{l("Taslak no", "Draft")}<input class="ui-field" bind:value={form.draft} oninput={follow} /></label>
                {:else}
                  <label>{l("Başlık", "Title")}<input class="ui-field" bind:value={form.title} oninput={follow} /></label>
                {/if}
                <label>{l("Dosya", "File")}<input class="ui-field" bind:value={form.file} oninput={() => (form!.touched = true)} /></label>
                {#if form.error}<span class="error">{form.error}</span>{/if}
                <div>
                  <button class="ui-btn primary">{form.kind === "rename" ? l("Değiştir", "Rename") : l("Oluştur", "Make")}</button>
                  <button type="button" class="ui-btn small" onclick={() => (form = null)}>{l("Vazgeç", "Cancel")}</button>
                </div>
              </form>
            {/if}
            {#if files}
              {#if files.temporary && !home.folder.temporary}
                <Temporary {tr} shown={files.folder.shown} />
              {/if}
              <h3 class="fileshead">{l("Bu oyunun dosyaları", "This play's files")}</h3>
              <FileList {tr} {files} {open} reload={reloadFiles} />
            {/if}
            <div class="path">{chosen.path}</div>
          {/if}
        </aside>
      </div>
    {/if}

    {#if section === "projects"}
      <Projects {tr} changed={() => void reload()} />
    {/if}

    {#if section === "site"}
      <SiteShelf {tr} {open} {local} changed={(v) => (linked = v)} />
    {/if}

    {#if section === "settings"}
      <SettingsPage
        {tr}
        settings={home.settings}
        {look}
        {setLook}
        {lookError}
        folder={!door && local}
        account={!!door}
        owner={!!door?.owner}
        renamed={(name) => door && (door = { ...door, name })}
        {reload}
        keys={() => (section = "keys")}
        site={door || !local ? null : linked ? "linked" : "alone"}
        toSite={() => (section = "site")}
        rehearse={local ? () => void rehearse() : null}
        learn={(pdf) => void importSample(pdf)}
      />
    {/if}

    {#if section === "archive"}
      <button class="back" onclick={() => (section = "home")}>{l("Oyunlar", "Plays")}</button>
      <Archive
        {tr}
        web={!!door}
        steps={!door && !!step.now?.agreed}
        plays={archived}
        back={async (path) => {
          await reload();
          await reloadArchive();
          want = path;
        }}
        changed={async () => {
          await reload();
          await reloadArchive();
        }}
      />
    {/if}

    {#if section === "keys"}
      <button class="back" onclick={() => (section = "settings")}>{l("Ayarlar", "Settings")}</button>
      <h1>{l("Tuşlar", "Keys")}</h1>
      <KeyList {tr} />
    {/if}
  </main>
</div>

{#if importing}
  <Import {tr} start={importing} steps={learning || !importedCount} sample={learning} {open} close={() => (importing = null)} own={() => void importFile()} />
{/if}

{#if menu && chosen}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scrim" onclick={() => (menu = null)} oncontextmenu={(e) => (e.preventDefault(), (menu = null))}></div>
  <div class="context" role="menu" tabindex="-1" {@attach onScreen} style:left="{menu.x}px" style:top="{menu.y}px" onkeydown={(e) => e.key === "Escape" && (menu = null)}>
    {#if reader}
      <button role="menuitem" onclick={pick(() => open(chosen!.path))}>{l("Aç", "Open")}</button>
    {:else if picks.length > 1}
      <button role="menuitem" onclick={pick(() => (gathering = ""))}>{l("Kitapta topla", "Gather in a book")}</button>
      <button role="menuitem" onclick={(e) => ((menu = null), void archive(picks, e))}>{l(`${picks.length} oyunu arşivle`, `Archive ${picks.length} plays`)}</button>
    {:else}
      {const p = $derived(chosen)}
      <button role="menuitem" onclick={pick(() => open(p.path))}>{l("Aç", "Open")}</button>
      {#if p.book}
        <button role="menuitem" onclick={pick(() => bookPdf(p))}>{l("Kitabın PDF'ini oluştur", "Make the book's PDF")}</button>
      {/if}
      <button role="menuitem" onclick={pick(() => startForm("fork"))}>{l("Yeni taslak", "New draft")}</button>
      <button role="menuitem" onclick={pick(() => startForm("copy"))}>{l("Kopya", "Copy")}</button>
      <button role="menuitem" onclick={pick(() => startForm("rename"))}>{l("Adını değiştir", "Rename")}</button>
      <button role="menuitem" onclick={pick(() => api.reveal(p.path))}>{l("Dosya gezgininde göster", "Show in the file manager")}</button>
      {#if !project}
        <button role="menuitem" onclick={pick(() => moveShelf(p))}>
          {p.imported ? l("Oyunlarıma taşı", "Move to my plays") : l("İçe aktarılanlara taşı", "Move to imported")}
        </button>
      {/if}
      {#if step.now?.can && isDakt(p.path)}
        {const w = $derived(wordOf(p.path))}
        {#if w?.kind === "shared"}
          <button role="menuitem" onclick={pick(() => open(p.path, true))}>{l("Bu bilgisayardaki eski hâlini aç", "Open this computer's older copy")}</button>
        {:else if w?.kind === "twin"}
          <button role="menuitem" onclick={pick(() => stepOwn(p.path).catch((e) => (error = String(e))))}>{l("Ayrı bir oyun yap", "Make it a play of its own")}</button>
        {:else if w?.kind === "here"}
          <button role="menuitem" onclick={pick(() => keepHere(p, false, null))}>{l("Siteye de kaydedilsin", "Keep it on the site too")}</button>
        {:else}
          <button role="menuitem" onclick={(e) => ((menu = null), void keepHere(p, true, e))}>{l("Yalnızca bu bilgisayarda", "On this computer alone")}</button>
        {/if}
      {/if}
      {#if mayArchive(p)}<button role="menuitem" onclick={(e) => ((menu = null), void archive([p.path], e))}>{l("Arşivle", "Archive")}</button>{/if}
    {/if}
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 40;
  }
  .context {
    position: fixed;
    z-index: 41;
    min-width: 210px;
    padding: 4px;
    display: flex;
    flex-direction: column;
    background: var(--chrome);
    border: 1px solid var(--chrome-line);
  }
  .context button {
    all: unset;
    padding: 6px 10px;
    cursor: pointer;
    font-size: 13px;
  }
  .context button:hover,
  .context button:focus-visible {
    background: var(--chrome-line);
  }
  .several {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    padding: 6px 10px;
    margin-bottom: 6px;
    border: 1px solid var(--chrome-line);
  }
  .row.picked {
    outline: 1px solid var(--claret);
    outline-offset: -1px;
  }
  .folder {
    display: flex;
    gap: 8px;
    align-items: baseline;
    min-width: 0;
    margin: 24px 0 0;
    font-size: 13px;
    color: var(--chrome-muted);
  }
  .folder > span:first-child {
    flex: none;
  }
  .folder .link,
  .folder .where {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .folder .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent-ink);
    font: inherit;
    cursor: pointer;
  }
  .folder .link:hover {
    text-decoration: underline;
  }
  .folder .muted {
    flex: none;
  }
  .fileshead {
    margin: 16px 0 4px;
    font-size: 13px;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 8px;
  }
  .playform {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 8px;
    font-size: 12px;
  }
  .playform label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    color: var(--chrome-muted);
  }
  .start {
    display: grid;
    grid-template-rows: 48px minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    height: 100%;
    background: var(--page);
  }
  .grow {
    flex: 1;
  }
  .top,
  .top nav {
    display: flex;
    gap: 22px;
    white-space: nowrap;
  }
  .top {
    align-items: stretch;
    padding: 0 calc(20px + var(--window-buttons, 0px)) 0 20px;
    font-size: 15px;
    border-bottom: 1px solid var(--chrome-line);
  }
  .top .logo,
  .top .me {
    align-self: center;
  }
  .top .me {
    color: var(--chrome-muted);
  }
  .top button,
  .more button,
  .which button {
    padding: 0;
    color: var(--chrome-muted);
    font: 15px var(--sans);
    background: none;
    border: 0;
    cursor: pointer;
  }
  .top button:hover,
  .more button:hover,
  .which button:hover {
    color: var(--chrome-fg);
  }
  .top [aria-current="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: inset 0 -4px var(--mark);
  }
  .more {
    display: flex;
    flex-wrap: wrap;
    gap: 12px 28px;
    padding: 20px 0;
    border-top: 1px solid var(--chrome-line);
  }
  .back {
    margin: 0 0 12px;
    padding: 0;
    color: var(--chrome-muted);
    font: 15px var(--sans);
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .more.few {
    padding-top: 0;
    border-top: 0;
  }
  .more .first {
    color: var(--chrome-fg);
    font-weight: 700;
  }
  .which {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 22px;
    align-items: center;
    padding-bottom: 14px;
  }
  .which [aria-pressed="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
  }
  .which input {
    width: 200px;
    margin-left: auto;
  }
  main {
    overflow: auto;
    /* A column in the middle: on a wide window the sides grow, not it. */
    padding: 48px max(clamp(20px, 5vw, 72px), calc((100% - 1080px) / 2)) 80px;
  }
  main > :global(*) {
    max-width: 1080px;
  }
  main > :global(.temporary) {
    margin-bottom: 24px;
  }
  h1 {
    font: 700 28px var(--serif);
    margin: 0 0 18px;
  }
  h2 {
    font-size: 15px;
    margin: 0;
  }
  .error {
    color: var(--accent-ink);
  }
  .preview .wide {
    margin-top: 12px;
  }
  .plays {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    gap: 28px;
    margin-top: 32px;
  }
  .listhead {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 8px;
  }
  .listhead input {
    margin-left: auto;
    width: 200px;
  }
  .shelves {
    display: flex;
    gap: 2px;
    margin-bottom: 6px;
    border-bottom: 1px solid var(--chrome-line);
  }
  .shelves button {
    margin-bottom: -1px;
    padding: 6px 12px;
    color: var(--chrome-muted);
    background: none;
    border: 0;
    border-bottom: 2px solid transparent;
    cursor: pointer;
  }
  .shelves button.on {
    color: var(--chrome-fg);
    font-weight: 600;
    border-bottom-color: var(--accent-ink);
  }
  .shelves small {
    margin-left: 3px;
    opacity: 0.7;
  }
  .shelves .role {
    margin-left: 6px;
    padding: 0 6px;
    font-size: 11px;
    font-weight: 400;
    border: 1px solid currentColor;
    opacity: 0.7;
  }
  .lead {
    position: absolute;
    inset: 0 auto -1px 10px;
    display: flex;
    pointer-events: none;
  }
  .lead i {
    position: relative;
    width: 22px;
  }
  .lead .pipe::before,
  .lead .mid::before,
  .lead .top::before {
    content: "";
    position: absolute;
    left: 7px;
    top: 0;
    bottom: 0;
    border-left: 1px solid var(--chrome-muted);
  }
  .lead .top::before {
    top: 19px;
  }
  .lead .mid::after,
  .lead .top::after {
    content: "";
    position: absolute;
    left: 7px;
    top: 19px;
    width: 12px;
    border-top: 1px solid var(--chrome-muted);
  }
  .row {
    position: relative;
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-rows: auto auto;
    width: 100%;
    background: none;
    border: 0;
    border-bottom: 1px solid var(--chrome-line);
    text-align: left;
    padding: 9px 10px;
    cursor: pointer;
  }
  .row:hover {
    background: var(--chrome-2);
  }
  .row.on {
    background: color-mix(in srgb, var(--claret) 12%, transparent);
  }
  .row .t {
    font: 500 16px var(--serif);
  }
  .row .t em {
    font-size: 13px;
    color: var(--chrome-muted);
  }
  .row .m {
    grid-row: 2;
    font-size: 12px;
    color: var(--chrome-muted);
  }
  .row .d {
    grid-row: 1 / 3;
    grid-column: 2;
    align-self: center;
    font-size: 12px;
    color: var(--chrome-muted);
  }
  .preview .paper {
    background: #fbf8f1;
    color: #221f1b;
    aspect-ratio: 1 / 1.414;
    padding: 26px 22px;
    box-shadow: 0 4px 18px rgba(0, 0, 0, 0.15);
    font-family: var(--serif);
    overflow: hidden;
    text-align: center;
  }
  .ptitle {
    font-size: 21px;
    font-weight: 600;
    color: #932c34;
  }
  .pauthor {
    font-size: 13px;
    color: #6e665a;
    margin-bottom: 12px;
  }
  .pcast {
    text-align: left;
    list-style: none;
    padding: 0;
    margin: 0 0 12px;
    font-size: 11px;
    line-height: 1.5;
  }
  .pact {
    font: 700 10px var(--sans);
    letter-spacing: 0.12em;
    color: #932c34;
    margin-top: 8px;
  }
  .pscene {
    font-size: 11px;
  }
  .facts {
    margin-top: 10px;
    font-size: 12px;
    color: var(--chrome-muted);
  }
  .path {
    margin-top: 8px;
    font-size: 11px;
    color: var(--chrome-muted);
    word-break: break-all;
  }
  .muted {
    color: var(--chrome-muted);
  }
  @media (max-width: 720px) {
    .top {
      gap: 16px;
      padding: 0 calc(14px + var(--window-buttons, 0px)) 0 14px;
      overflow-x: auto;
    }
    .top nav {
      gap: 16px;
    }
    main {
      padding-top: 28px;
    }
    .plays {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
