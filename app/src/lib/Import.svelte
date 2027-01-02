<script lang="ts">
  // The preview of an imported document: the names found to put right, the
  // document's parts to mark (a book's cover, its contents, where the play
  // starts), and the play as it was read, before anything is written.
  import { onMount, tick, untrack } from "svelte";
  import { fileName } from "./paths";
  import ImportSteps from "./ImportSteps.svelte";
  import { api, type ImportEdit, type PlayLine, type Shown, type Written } from "./api";

  let {
    tr,
    start,
    steps,
    sample,
    open,
    close,
    own,
  }: {
    tr: boolean;
    start: Shown;
    /// A question at a time, for who hasn't done it before.
    steps: boolean;
    /// The document to learn it on.
    sample: boolean;
    /// On to a file of their own.
    own: () => void;
    /// The play is written: on to it.
    open: (path: string) => void;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let s = $state(untrack(() => start));
  let error = $state("");
  let asking = $state(untrack(() => steps));
  /// A volume of several has its list instead.
  const guided = $derived(asking && s.plays.length < 2);
  /// Remounts the fields: a refused name goes back to what it was.
  let round = $state(0);

  /// Pages read of how many, while the book is read from its images.
  let ocr = $state<[number, number] | null>(null);

  async function readAgain() {
    ocr = [0, 0];
    const off = await api.onOcr((done, total) => (ocr = [done, total]));
    try {
      s = await api.importRead(s.file, true);
      doc = await api.importDoc();
      overview = s.plays.length > 1;
      if (overview) await list();
      error = "";
      round++;
    } catch (err) {
      error = String(err);
    }
    off();
    ocr = null;
  }

  async function pickPlay(e: Event) {
    await edit({ kind: "play", i: Number((e.currentTarget as HTMLSelectElement).value) });
    doc = await api.importDoc();
  }

  /// The volume's list: first on view for a book of several plays.
  let volume = $state<PlayLine[]>([]);
  let overview = $state(untrack(() => start.plays.length > 1));
  /// The plays to write; none is left out until asked.
  let chosen = $state<boolean[]>([]);
  let written = $state<Written[] | null>(null);
  let writing = $state(false);
  /// The plays go under one book; what stands before them only if asked.
  let asBook = $state(true);
  let front = $state(false);
  let bookTitle = $state(
    untrack(() => fileName(start.file).replace(/\.[^.]*$/, "").replaceAll("_", " ")),
  );
  const count = $derived(chosen.filter(Boolean).length);

  async function list() {
    const was = chosen;
    const same = was.length === s.plays.length;
    volume = await api.importVolume();
    chosen = volume.map((_, i) => (same ? was[i] : true));
  }

  async function toOverview() {
    await list();
    overview = true;
  }

  async function openPlay(i: number) {
    await edit({ kind: "play", i });
    doc = await api.importDoc();
    overview = false;
  }

  async function dropPlay(i: number) {
    await edit({ kind: "drop-play", i });
    doc = await api.importDoc();
    if (s.plays.length < 2) overview = false;
    else await list();
  }

  async function writeAll() {
    await sent;
    writing = true;
    try {
      const picked = chosen.flatMap((on, i) => (on ? [i] : []));
      written = await api.importWriteAll(picked, asBook ? { title: bookTitle, front } : null);
      error = "";
    } catch (err) {
      error = String(err);
    }
    writing = false;
  }

  function openWritten(path: string) {
    void api.importDrop();
    open(path);
  }

  /// The name of the play to start at the chosen paragraph, being asked.
  let naming = $state<string | null>(null);

  async function addPlay() {
    if (naming === null || !sel) return;
    const was = s.plays.length;
    await edit({ kind: "add-play", i: lo, title: naming });
    if (s.plays.length > was) {
      naming = null;
      doc = await api.importDoc();
      await list();
    }
  }

  /// The changes on their way, one after the other: over a slow line a later
  /// one could arrive first, and the play be written without the last.
  let sent: Promise<void> = Promise.resolve();
  function edit(e: ImportEdit): Promise<void> {
    return (sent = sent.then(async () => {
      try {
        s = await api.importEdit(e);
        error = "";
      } catch (err) {
        error = String(err);
      }
      round++;
    }));
  }

  async function write() {
    await sent;
    try {
      open(await api.importWrite());
    } catch (err) {
      error = String(err);
    }
  }

  function drop() {
    void api.importDrop();
    close();
  }

  const DETAILS: [string, string, string][] = [
    ["editedby", "Düzenleyen", "Edited by"],
    ["copyrightnotice", "Telif", "Copyright"],
    ["address", "Adres", "Address"],
    ["email", "E-posta", "Email"],
    ["telephone", "Telefon", "Telephone"],
  ];
  /// Asked here for every play of the import; all may stay empty.
  let details = $state<Record<string, string>>({});
  let last = $state<Record<string, string>>({});
  void api.settings().then((s) => (last = s.cover_last ?? {}));
  function setDetail(k: string, value: string) {
    details[k] = value;
    void edit({ kind: "detail", name: k, value });
    if (value.trim()) {
      last = { ...last, [k]: value.trim() };
      void api.set("cover_last", last);
    }
  }
  function useLast() {
    for (const [k, v] of Object.entries(last)) if (!details[k]?.trim()) setDetail(k, v);
  }

  const PAGES: [string, string, string][] = [
    ["play", "Oyun", "Play"],
    ["cover", "Kapak", "Cover"],
    ["imprint", "Künye", "Imprint"],
    ["contents", "İçindekiler", "Contents"],
    ["preface", "Önsöz", "Preface"],
    ["author", "Yazar", "Author"],
    ["cast", "Kişiler", "Cast"],
    ["others", "Diğer kişiler", "Others in the cast"],
    ["notes", "Notlar", "Notes"],
    ["back", "Kitabın sonu", "End of book"],
    ["footnotes", "Dipnotlar", "Footnotes"],
    ["other", "Diğer", "Other"],
  ];
  const pageName = (p: string) => {
    const e = PAGES.find((x) => x[0] === p);
    return e ? l(e[1], e[2]) : p;
  };

  let doc = $state<{ text: string; page: string | null }[]>([]);
  let tab = $state<"doc" | "cast" | "play">("doc");
  /// The list being written, until it is put in.
  let castText = $state("");

  function toCast() {
    castText = s.cast_text;
    tab = "cast";
  }

  async function castPage() {
    if (!sel) return;
    await edit({ kind: "cast-page", from: lo, to: hi });
    toCast();
  }

  const putCast = () => edit({ kind: "cast-list", text: castText });

  async function nextPlay() {
    await openPlay(((s.picked ?? -1) + 1) % s.plays.length);
    if (tab === "cast") toCast();
  }
  /// The paragraphs chosen: from where it was started to where it reached.
  let sel = $state<{ a: number; b: number } | null>(null);
  /// Marking a part goes on to the next, as replacing does in a search.
  let onward = $state(true);
  let pane = $state<HTMLElement>();
  const lo = $derived(sel ? Math.min(sel.a, sel.b) : -1);
  const hi = $derived(sel ? Math.max(sel.a, sel.b) : -1);

  /// The document in runs of one label.
  const parts = $derived.by(() => {
    const out: { from: number; to: number; page: string }[] = [];
    s.labels.forEach((page, i) => {
      const last = out[out.length - 1];
      if (last && last.page === page) last.to = i;
      else out.push({ from: i, to: i, page });
    });
    return out;
  });

  function where(i: number) {
    const from = doc[i]?.page;
    const to = doc.slice(i).find((p) => p.page)?.page;
    return from ?? to ?? null;
  }

  function pagesOf(p: { from: number; to: number }) {
    const a = where(p.from);
    const b = doc[p.to]?.page;
    if (!a) return "";
    return a === b || !b ? l(`s. ${a}`, `p. ${a}`) : l(`s. ${a}–${b}`, `pp. ${a}–${b}`);
  }

  async function show(i: number) {
    tab = "doc";
    await tick();
    pane?.querySelector(`[data-i="${i}"]`)?.scrollIntoView({ block: "center" });
  }

  function pick(i: number, e: MouseEvent) {
    sel = e.shiftKey && sel ? { a: sel.a, b: i } : { a: i, b: i };
  }

  function pickPart(p: { from: number; to: number }, e: MouseEvent) {
    if (e.shiftKey && sel) sel = { a: sel.a, b: p.to >= sel.a ? p.to : p.from };
    else sel = { a: p.from, b: p.to };
    void show(p.from);
  }

  /// The part after (or before) the chosen paragraphs.
  function step(by: 1 | -1) {
    const at = by > 0 ? parts.find((p) => p.from > hi) : [...parts].reverse().find((p) => p.to < Math.max(lo, 0));
    if (!at) return;
    sel = { a: at.from, b: at.to };
    void show(at.from);
  }

  async function mark(page: string) {
    if (!sel) return;
    const end = hi;
    await edit({ kind: "mark", from: lo, to: hi, page });
    if (!onward) return;
    const next = parts.find((p) => p.from > end);
    if (next) {
      sel = { a: next.from, b: next.to };
      void show(next.from);
    }
  }

  const startHere = () => sel && edit({ kind: "start", i: lo });
  const endHere = () => sel && edit({ kind: "end", i: hi });

  onMount(async () => {
    doc = await api.importDoc();
    if (s.plays.length > 1) await list();
    const play = s.labels.indexOf("play");
    if (play > 0) {
      const p = parts.find((x) => x.from === play);
      if (p) sel = { a: p.from, b: p.from };
      // On a phone the document is under the fields, which come first.
      if (!matchMedia("(max-width: 860px)").matches) void show(play);
    }
  });

  function onkey(e: KeyboardEvent) {
    if (e.key === "Escape") {
      if (naming !== null) naming = null;
      else drop();
    }
    if (e.key === "F3") {
      e.preventDefault();
      step(e.shiftKey ? -1 : 1);
    }
  }

  const name = (e: Event) => (e.currentTarget as HTMLInputElement).value;
  const file = $derived(fileName(s.file));
</script>

<svelte:window onkeydown={onkey} />

<div class="import">
  <div class="head" data-tauri-drag-region="deep">
    {#if s.plays.length > 1 && !overview}
      <button class="ghost" onclick={toOverview}>← {l("Cilt", "Volume")}</button>
    {/if}
    <div class="what">
      <strong>{l("İçe aktar", "Import")}</strong>
      <span class="muted file" title={file}>{file}</span>
    </div>
    {#if s.plays.length > 1 && !overview}
      <div class="stepper">
        <select aria-label={l("Bu ciltte", "In this volume")} value={s.picked} onchange={pickPlay}>
          {#each s.plays as p, i}<option value={i}>{p}</option>{/each}
        </select>
        <button class="ghost" title={l("Sonraki oyun", "Next play")} aria-label={l("Sonraki oyun", "Next play")} onclick={nextPlay}>→</button>
      </div>
    {/if}
    <span class="grow"></span>
    {#if ocr}
      <span class="muted">{l(`OCR ${ocr[0]}/${ocr[1]} sayfa`, `OCR ${ocr[0]}/${ocr[1]} pages`)}</span>
      <button class="ghost" onclick={() => api.importStop()}>{l("Durdur", "Stop")}</button>
    {:else if s.ocr && !guided}
      <button
        class="ghost"
        title={l("Sayfa görüntülerini baştan okur; işaretlediğin bölümler sıfırlanır", "Reads the page images afresh; the parts you marked start over")}
        onclick={readAgain}>{l("OCR ile yeniden oku", "Read again with OCR")}</button
      >
    {/if}
    {#if s.plays.length < 2}
      <button class="ghost" onclick={() => (asking = !asking)}>{guided ? l("Bütün ayarlar", "All the settings") : l("Adım adım", "Step by step")}</button>
    {/if}
    <button class="ghost" onclick={drop}>{written ? l("Kapat", "Close") : l("Vazgeç", "Cancel")}</button>
    {#if overview}
      <button class="primary" disabled={!count || writing || !!written} onclick={writeAll}>
        {l(`Seçilenleri oluştur (${count})`, `Make the chosen (${count})`)}
      </button>
    {:else if !guided}
      <button class="primary" onclick={write}>{l("Oyunu oluştur", "Make the play")}</button>
    {/if}
  </div>
  {#if error}<div class="error">{error}</div>{/if}
  {#if guided}
    <ImportSteps {tr} {s} {doc} {sample} {edit} {write} own={() => (drop(), own())} again={s.ocr && !ocr ? () => void readAgain() : null} />
  {:else if overview}
    <div class="volume">
      <div class="sheet">
      {#if written}
        <h3>{l("Oluşturulanlar", "Made")}</h3>
        <ul class="made">
          {#each written as w, i (i)}
            <li>
              <b>{w.title}</b>
              {#if w.path}
                <button onclick={() => openWritten(w.path!)}>{l("Aç", "Open")}</button>
                <span class="muted">{w.path}</span>
              {:else}
                <span class="fail">{w.error}</span>
              {/if}
            </li>
          {/each}
        </ul>
      {:else}
        <h2>{l(`${volume.length} oyun bulundu`, `${volume.length} plays found`)}</h2>
        <p class="muted">{l("Almak istediklerini seç. Bakmak ve düzeltmek için oyunun adına tıkla.", "Choose those to take. Click a play's name to look it over.")}</p>
        <div class="bookopts">
          <label><input type="checkbox" bind:checked={asBook} /> {l("Tek kitap altında topla", "Gather them under one book")}</label>
          {#if asBook}
            <input class="naming" aria-label={l("Kitabın adı", "The book's title")} bind:value={bookTitle} />
            <label
              title={l("Girişi, kronolojiyi ve oyunlardan önce gelen öteki sayfaları kitabın kendi dosyasına alır", "Takes the introduction, the chronology and the other pages before the plays into the book's own file")}
            >
              <input type="checkbox" bind:checked={front} /> {l("Çevre sayfalarını da al", "Take the pages around them too")}
            </label>
          {/if}
        </div>
        <table>
          <thead>
            <tr>
              <th></th>
              <th>{l("Oyun", "Play")}</th>
              <th>{l("Sayfalar", "Pages")}</th>
              <th>{l("Replik", "Lines")}</th>
              <th>{l("Kişi", "People")}</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#each volume as p, i (i)}
              <tr>
                <td><input type="checkbox" aria-label={p.title} bind:checked={chosen[i]} /></td>
                <td>
                  <button class="name" onclick={() => openPlay(i)}>{p.title}</button>
                  {#if p.guess}
                    <span class="guess" title={l("İçindekilerde yok, sayfalardan tahmin edildi", "Not in the contents: a guess from the pages")}>{l("tahmin", "guess")}</span>
                  {/if}
                </td>
                <td class="num">{p.pages ? (p.pages[0] === p.pages[1] ? p.pages[0] : `${p.pages[0]}–${p.pages[1]}`) : ""}</td>
                <td class="num">{p.lines}</td>
                <td class="num">{p.people}</td>
                <td class="acts">
                  <button
                    class="ghost"
                    title={l("Yanlış bulundu: metni bir öncekine katılır", "Wrongly found: its text joins the one before")}
                    onclick={() => dropPlay(i)}>{l("Oyun değil", "Not a play")}</button
                  >
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
      </div>
    </div>
  {:else}
  <div class="body">
    <div class="left">
      {#key round}
        <div class="info">
          <label>
            {l("Başlık", "Title")}
            <input value={s.title} placeholder={l("(başlıksız)", "(no title)")} onchange={(e) => edit({ kind: "info", title: name(e), author: s.author })} />
          </label>
          <label>
            {l("Yazar", "Author")}
            <input value={s.author} onchange={(e) => edit({ kind: "info", title: s.title, author: name(e) })} />
          </label>
          {#each DETAILS as [k, t, e]}
            <label>
              {l(t, e)}
              <input value={details[k] ?? ""} onchange={(ev) => setDetail(k, ev.currentTarget.value)} />
            </label>
          {/each}
          {#if Object.values(last).some((v) => v.trim())}
            <button type="button" class="plain" onclick={useLast}>{l("Son girilenleri kullan", "Use the last ones")}</button>
          {/if}
        </div>
      {/key}
      <ul class="stats">
        <li><b>{s.lines}</b> {l("replik", "lines")}</li>
        <li><b>{s.directions}</b> {l("yönerge", "directions")}</li>
        <li>{#if s.acts}<b>{s.acts}</b> {l("perde", "acts")}{:else}<b>{l("Tek Perde", "One act")}</b>{/if}</li>
        <li><b>{s.scenes}</b> {l("sahne", "scenes")}</li>
        {#if s.plain}<li class="warn"><b>{s.plain}</b> {l("düz paragraf", "plain paragraphs")}</li>{/if}
      </ul>
      <h3>{l("Bölümler", "Parts")}</h3>
      <div class="parts">
        {#each parts as p (p.from)}
          <button class={[`part ${p.page}`, { on: p.from <= hi && p.to >= lo }]} onclick={(e) => pickPart(p, e)}>
            <b>{pageName(p.page)}</b>
            <span class="muted">{pagesOf(p)}</span>
            <span class="first">{doc[p.from]?.text.split("\n")[0] ?? ""}</span>
            <span class="muted">{p.to - p.from + 1}</span>
          </button>
        {/each}
      </div>
      <h3>{l("Karakterler", "Characters")}</h3>
      {#if s.people.length === 0}
        <p class="muted">{l("Hiç konuşmacı bulunamadı; metin düz paragraf olarak gelecek.", "No speakers found; the text comes in as plain paragraphs.")}</p>
      {:else}
        <table>
          <thead>
            <tr>
              <th>{l("Ad", "Name")}</th>
              <th>{l("Kısaltma", "Alias")}</th>
              <th>{l("Replik", "Lines")}</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#key round}
              {#each s.people as p, i (i)}
                <tr class={{ off: p.not_character || p.merged }}>
                  <td><input class="who" value={p.name} disabled={!!p.merged || p.not_character} onchange={(e) => edit({ kind: "person", i, name: name(e), alias: p.alias })} /><div class="sample" title={p.sample}>{p.sample}</div></td>
                  <td><input class="alias" value={p.alias} disabled={!!p.merged || p.not_character} onchange={(e) => edit({ kind: "person", i, name: p.name, alias: name(e) })} /></td>
                  <td class="num">{p.lines}</td>
                  <td class="acts">
                    {#if p.merged}
                      <span class="muted">→ {p.merged}</span>
                      <button onclick={() => edit({ kind: "unmerge", i })}>{l("Ayır", "Split")}</button>
                    {:else}
                      <select
                        title={l("Aynı karakter: repliklerini ona ver", "The same person: give their lines to")}
                        onchange={(e) => edit({ kind: "merge", from: i, into: Number(e.currentTarget.value) })}
                      >
                        <option value="" selected disabled>{l("Birleştir…", "Merge…")}</option>
                        {#each s.people as o, j (j)}
                          {#if j !== i && !o.merged && !o.not_character}<option value={j}>{o.name}</option>{/if}
                        {/each}
                      </select>
                      <button
                        title={l("Ad sanıldı ama değil: satırları düz metin kalır", "Caught as a name, but isn't: its lines stay text")}
                        onclick={() => edit({ kind: "not-character", i })}>{p.not_character ? l("Karakter", "Character") : l("Karakter değil", "Not a character")}</button
                      >
                    {/if}
                  </td>
                </tr>
              {/each}
            {/key}
          </tbody>
        </table>
      {/if}
    </div>
    <div class="right">
      <div class="tabs">
        <div class="seg">
        <button class={{ on: tab === "doc" }} onclick={() => (tab = "doc")}>{l("Belge", "Document")}</button>
        <button class={{ on: tab === "cast" }} onclick={toCast}>{l("Kişi listesi", "Cast list")}</button>
        <button class={{ on: tab === "play" }} onclick={() => (tab = "play")}>{l("Oyun", "Play")}</button>
        </div>
        <span class="grow"></span>
        <button class="ghost" title="Shift+F3" onclick={() => step(-1)}>← {l("Önceki", "Previous")}</button>
        <button class="ghost" title="F3" onclick={() => step(1)}>{l("Sonraki", "Next")} →</button>
      </div>
      {#if tab === "doc"}
        <div class="tools">
          {#if sel}
            <div class="toolhead">
              <b>{l(`${hi - lo + 1} paragraf seçili`, `${hi - lo + 1} paragraphs chosen`)}</b>
              <label class="onward"><input type="checkbox" bind:checked={onward} /> {l("İşaretleyince sonrakine geç", "Go on to the next after marking")}</label>
            </div>
            <div class="toolrow">
              <span class="lbl">{l("Bu bölüm", "This part")}</span>
              <span class="row">
              {#each PAGES as [id, t, e] (id)}
                <button class="tag {id}" onclick={() => mark(id)}>{l(t, e)}</button>
              {/each}
            </span>
            </div>
            <div class="toolrow">
              <span class="lbl">{l("Oyun", "Play")}</span>
              <span class="row">
              <button onclick={startHere}>{l("Oyun buradan başlıyor", "The play starts here")}</button>
            <button
              title={l("Seçili paragraflar sahne başlığı sayılır", "The chosen paragraphs count as scene headings")}
              onclick={() => edit({ kind: "scene", from: lo, to: hi, on: true })}>{l("Sahne başlığı", "Scene heading")}</button
            >
            <button onclick={() => edit({ kind: "scene", from: lo, to: hi, on: false })}>{l("Sahne başlığı değil", "Not a scene heading")}</button>
            <button onclick={endHere}>{l("Oyun burada bitiyor", "The play ends here")}</button>
            <button
              title={l("Seçili paragraflar kişi sayfası sayılır, listesi onlardan çıkarılır", "The chosen paragraphs are the cast page, and a list is made from them")}
              onclick={castPage}>{l("Kişi sayfası bu", "This is the cast page")}</button
            >
            {#if naming === null}
              <button onclick={() => (naming = doc[lo]?.text.split("\n")[0] ?? "")}>
                {l("Burada yeni oyun başlıyor", "A new play starts here")}
              </button>
            {:else}
              <span class="row">
                <input
                  class="naming"
                  aria-label={l("Yeni oyunun adı", "The new play's name")}
                  bind:value={naming}
                  onkeydown={(e) => e.key === "Enter" && addPlay()}
                />
                <button class="primary" onclick={addPlay}>{l("Ekle", "Add")}</button>
                <button onclick={() => (naming = null)}>{l("Vazgeç", "Cancel")}</button>
              </span>
            {/if}
              </span>
            </div>
          {:else}
            <span class="muted">{l("Bir paragrafa ya da soldaki bir bölüme tıkla; Shift ile toplu seç.", "Click a paragraph or a part on the left; Shift chooses many.")}</span>
          {/if}
        </div>
        <div class="doc" bind:this={pane}>
          {#each doc as p, i (i)}
            {#if p.page && p.page !== doc[i - 1]?.page}<div class="pageno">{l(`Sayfa ${p.page}`, `Page ${p.page}`)}</div>{/if}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
            <p data-i={i} class={[s.labels[i], { on: i >= lo && i <= hi }]} onclick={(e) => pick(i, e)}>{p.text}</p>
          {/each}
        </div>
      {:else if tab === "cast"}
        <div class="castlist">
          <p class="muted">
            {l(
              "Her satırda bir kişi. Kişi sayfasını Belge'de seçip \"Kişi sayfası bu\" dersen liste oradan çıkar; burada düzelt.",
              "A person a line. Choose the cast page under Document and say \"This is the cast page\" for a list from it; put it right here.",
            )}
          </p>
          <details class="syntax">
            <summary>{l("Yazım kuralları", "How to write it")}</summary>
            <pre class="muted">{l(
              "AD | hakkında not\nLİSTEDEKİ AD = REPLİKTEKİ AD | not\n\\chargroup Grubun adı\n\\gkarakter AD | not\n+ yalnızca toplu anılanlar\n# yorum",
              "NAME | a note on them\nNAME ON THE LIST = NAME OVER THE LINES | note\n\\chargroup The group's name\n\\gkarakter NAME | note\n+ those named only in a group\n# a comment",
            )}</pre>
          </details>
          <textarea aria-label={l("Kişi listesi", "Cast list")} spellcheck="false" bind:value={castText}></textarea>
          <div class="castfoot">
            <button class="primary" disabled={castText === s.cast_text} onclick={putCast}>{l("Uygula", "Put it in")}</button>
            <button disabled={castText === s.cast_text} onclick={() => (castText = s.cast_text)}>{l("Geri al", "Undo")}</button>
          </div>
          {#if s.silent.length}
            <p class="muted"><b>{l("Listede ama hiç konuşmuyor", "Listed, never speaks")}:</b> {s.silent.join(", ")}</p>
          {/if}
          {#if s.missing.length}
            <p class="muted"><b>{l("Konuşuyor ama listede yok", "Speaks, not listed")}:</b> {s.missing.join(", ")}</p>
          {/if}
        </div>
      {:else}
        <div class="reading">
          <div class="column">
            {#each s.play as line, i (i)}
              <p class={line.kind}>
                {#if line.who}<b>{line.who}</b>{/if}
                {line.text}
              </p>
            {/each}
            {#if s.more}
              <p class="muted">{l(`… ve ${s.more} satır daha`, `… and ${s.more} more`)}</p>
            {/if}
          </div>
        </div>
      {/if}
    </div>
  </div>
  {/if}
</div>

<style>
  .bookopts {
    display: flex;
    gap: 14px;
    align-items: center;
    flex-wrap: wrap;
    margin: 14px 0;
    padding: 10px 12px;
    border: 1px solid var(--chrome-line);
    background: var(--chrome-2);
  }
  .bookopts label,
  .onward {
    flex-direction: row;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    color: var(--chrome-fg);
  }
  .castlist {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
  }
  .castlist p {
    margin: 0;
  }
  .syntax summary {
    font-size: 13px;
    color: var(--chrome-muted);
    cursor: pointer;
  }
  .syntax pre {
    margin: 6px 0 0;
    padding: 8px 10px;
    background: var(--chrome-2);
    font: 12px/1.5 var(--mono);
    white-space: pre-wrap;
  }
  .castlist textarea {
    flex: 1;
    min-height: 260px;
    resize: none;
    padding: 8px;
    font: 13px/1.5 var(--mono);
  }
  .castfoot {
    display: flex;
    gap: 8px;
  }
  .volume {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 28px 20px;
  }
  .sheet {
    max-width: 860px;
    margin: 0 auto;
  }
  h2 {
    margin: 0 0 4px;
    font: 600 22px var(--serif);
  }
  .sheet > p {
    margin: 0;
  }
  .volume th {
    text-align: left;
    font-weight: 500;
    color: var(--chrome-muted);
  }
  .volume th,
  .volume td {
    padding: 8px;
    border-bottom: 1px solid var(--chrome-line);
  }
  .volume tbody tr:hover {
    background: var(--chrome-2);
  }
  .volume .num {
    font-variant-numeric: tabular-nums;
  }
  .volume .name {
    border: none;
    background: none;
    padding: 0;
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
    text-align: left;
  }
  .volume .name:hover {
    text-decoration: underline;
  }
  .guess {
    margin-left: 6px;
    padding: 0 6px;
    border: 1px solid var(--accent-ink);
    color: var(--accent-ink);
    font-size: 11px;
  }
  .made {
    list-style: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .made li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    flex-wrap: wrap;
  }
  .fail {
    color: var(--accent-ink);
  }
  .naming {
    min-width: 220px;
  }
  .import {
    position: fixed;
    inset: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    background: var(--chrome);
    color: var(--chrome-fg);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--chrome-line);
  }
  .what {
    display: flex;
    flex-direction: column;
    min-width: 0;
    max-width: 34vw;
    line-height: 1.2;
  }
  .head strong {
    font: 600 17px var(--serif);
    color: var(--accent-ink);
  }
  .file {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 12px;
  }
  .stepper {
    display: flex;
    gap: 4px;
    min-width: 0;
    margin-left: 8px;
  }
  .stepper select {
    min-width: 0;
    max-width: 280px;
  }
  .stats {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 12px 0 0;
    padding: 0;
    list-style: none;
  }
  .stats li {
    padding: 2px 10px;
    background: var(--chrome-2);
    color: var(--chrome-muted);
    font-size: 12px;
  }
  .stats b {
    color: var(--chrome-fg);
    font-variant-numeric: tabular-nums;
  }
  .stats .warn b {
    color: var(--accent-ink);
  }
  .grow {
    flex: 1;
  }
  .muted {
    color: var(--chrome-muted);
    font-size: 13px;
  }
  h3 {
    margin: 20px 0 6px;
    font: 600 12px var(--sans);
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--chrome-muted);
  }
  .parts {
    max-height: 38vh;
    overflow: auto;
    border: 1px solid var(--chrome-line);
  }
  .part {
    display: grid;
    grid-template-columns: 88px 74px minmax(0, 1fr) 36px;
    gap: 8px;
    width: 100%;
    padding: 5px 8px;
    border: 0;
    border-left: 3px solid var(--chrome-line);
    border-radius: 0;
    text-align: left;
    font-size: 13px;
  }
  .part.play {
    border-left-color: var(--accent-ink);
  }
  .part:hover {
    background: var(--chrome-2);
  }
  .part.on {
    background: var(--chrome-line);
  }
  .part .first {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .right {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-left: 1px solid var(--chrome-line);
  }
  .tabs,
  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border-bottom: 1px solid var(--chrome-line);
    font-size: 13px;
  }
  .seg {
    display: flex;
    gap: 2px;
    padding: 2px;
    background: var(--chrome-2);
  }
  .seg button {
    border-color: transparent;
    background: none;
    color: var(--chrome-muted);
  }
  .seg .on {
    background: var(--chrome);
    color: var(--chrome-fg);
    font-weight: 600;
  }
  .tools {
    flex-direction: column;
    align-items: stretch;
    flex-wrap: nowrap;
    gap: 8px;
    padding: 10px 12px;
  }
  .toolhead {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .toolrow {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
  }
  .lbl {
    width: 64px;
    flex: none;
    color: var(--chrome-muted);
    font-size: 12px;
  }
  .tools .row {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 4px;
    min-width: 0;
  }
  .tag {
    padding: 2px 9px;
  }
  .tag.play {
    border-color: var(--accent-ink);
    color: var(--accent-ink);
  }
  .doc {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 16px 24px;
    background: var(--page);
    font: 15px/1.45 var(--serif);
    user-select: none;
  }
  .doc p {
    margin: 0 0 6px;
    padding: 2px 8px;
    border-left: 3px solid transparent;
    white-space: pre-wrap;
    color: var(--chrome-muted);
    cursor: pointer;
    content-visibility: auto;
    contain-intrinsic-size: auto 24px;
  }
  .doc p.play {
    border-left-color: var(--accent-ink);
    color: var(--fg);
  }
  .doc p.on {
    background: var(--selection);
    color: var(--fg);
  }
  .pageno {
    margin: 10px 0 6px;
    font: 11px var(--sans, sans-serif);
    letter-spacing: 0.04em;
    color: var(--muted);
    border-bottom: 1px dashed var(--faint);
  }
  .error {
    padding: 6px 16px;
    color: var(--on-claret);
    background: var(--claret);
    font-size: 13px;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
  }
  .left {
    overflow: auto;
    padding: 16px;
  }
  .info {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
    color: var(--chrome-muted);
  }
  input,
  select,
  button {
    border: 1px solid var(--chrome-line);
    padding: 4px 9px;
    background: var(--chrome);
    color: var(--chrome-fg);
  }
  input:focus-visible,
  select:focus-visible,
  button:focus-visible,
  textarea:focus-visible {
    outline: 2px solid var(--accent-ink);
    outline-offset: 1px;
  }
  input[type="checkbox"] {
    accent-color: var(--accent-ink);
  }
  button {
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--chrome-2);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .ghost {
    border-color: transparent;
    background: none;
  }
  .primary,
  .primary:hover:not(:disabled) {
    background: var(--claret);
    color: var(--on-claret);
    border-color: var(--claret);
  }
  .primary:hover:not(:disabled) {
    background: var(--claret-deep);
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: 3px 6px;
    text-align: left;
  }
  th {
    font-size: 12px;
    font-weight: 600;
    color: var(--chrome-muted);
  }
  .who {
    width: 100%;
    min-width: 120px;
    font-weight: 700;
  }
  .alias {
    width: 56px;
  }
  .num {
    text-align: right;
  }
  .sample {
    max-width: 240px;
    padding: 2px 2px 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: var(--chrome-muted);
    font-size: 12px;
  }
  .left td {
    padding: 5px 6px;
    border-bottom: 1px solid var(--chrome-line);
    vertical-align: top;
  }
  .acts {
    white-space: nowrap;
    text-align: right;
  }
  .left .acts select,
  .left .acts button {
    display: block;
    width: 100%;
    margin-bottom: 3px;
  }
  tbody .acts > * {
    opacity: 0.55;
  }
  tr:hover .acts > *,
  .acts > *:focus-visible {
    opacity: 1;
  }
  .acts select,
  .acts button {
    font-size: 12px;
    padding: 1px 5px;
  }
  .off .who,
  .off .alias,
  .off .sample {
    opacity: 0.5;
  }
  .reading {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 20px 24px;
    background: var(--page);
    color: var(--fg);
  }
  .column {
    max-width: 62ch;
    margin: 0 auto;
    font: 15px/1.45 var(--serif);
  }
  .column p {
    margin: 0 0 0.5em;
  }
  .column b {
    margin-right: 0.4em;
    font-size: 0.85em;
  }
  .act,
  .scene,
  .section {
    margin-top: 1em !important;
    font-weight: 700;
    color: var(--accent-ink);
  }
  .direction {
    font-style: italic;
    color: var(--muted);
  }
  .plain {
    color: var(--muted);
  }

  /* Flat and in plain words; the play's own paragraphs in
     full ink, the rest faint, what is chosen marked. */
  .import {
    --edge: var(--chrome-line);
    font: 15px/1.45 var(--sans);
    background: var(--page);

    & .head {
      gap: 8px 20px;
      flex-wrap: wrap;
      padding: 10px calc(20px + var(--window-buttons, 0px)) 10px 20px;
    }
    & .head strong {
      color: var(--chrome-fg);
      font: 700 15px var(--sans);
    }
    & :is(.muted, .file) {
      font-size: 14px;
    }
    & :is(h2, h3) {
      color: var(--chrome-fg);
      font: 700 17px/1.3 var(--sans);
      letter-spacing: 0;
      text-transform: none;
    }
    & h2 {
      font-size: 24px;
    }
    & h3 {
      margin: 28px 0 8px;
    }
    & :is(button, select, input, textarea) {
      font-size: 14px;
      background: none;
      border-color: var(--edge);
      border-radius: 0;
    }
    & :is(input, textarea):focus {
      border-color: var(--chrome-fg);
      outline: none;
    }
    & select {
      background: var(--page);
    }
    & label {
      font-size: 14px;
    }
    & button:hover:not(:disabled) {
      border-color: var(--chrome-fg);
      background: none;
    }
    & :is(button, select):focus-visible {
      outline-color: var(--chrome-fg);
    }
    & .ghost,
    & .ghost:hover:not(:disabled) {
      padding-inline: 0;
      color: var(--chrome-muted);
      border-color: transparent;
    }
    & .ghost:hover:not(:disabled) {
      color: var(--chrome-fg);
    }
    & .primary,
    & .primary:hover:not(:disabled) {
      padding: 7px 16px;
      font-weight: 700;
      background: var(--claret);
      border-color: var(--claret);
    }
    & .bookopts {
      padding: 0;
      background: none;
      border: 0;
    }
    & .bookopts label,
    & .onward {
      font-size: 14px;
    }
    & .volume tbody tr:hover {
      background: none;
    }
    & .volume .name:hover {
      background: none;
    }
    & .guess {
      padding: 0;
      color: var(--chrome-muted);
      font-size: 13px;
      border: 0;
    }
    & .left {
      padding: 24px 24px 48px 20px;
    }
    & .stats {
      gap: 4px 20px;
      margin-top: 20px;
    }
    & .stats li {
      padding: 0;
      font-size: 14px;
      background: none;
    }
    & .stats .warn b {
      color: var(--warn);
    }
    & .parts {
      border: solid var(--edge);
      border-width: 1px 0;
      border-radius: 0;
    }
    & .part {
      grid-template-columns: 100px 78px minmax(0, 1fr) 40px;
      padding: 6px 4px;
      border: 0;
    }
    & .part .muted {
      font-size: 13px;
    }
    & .part:not(.play) b {
      font-weight: 400;
    }
    & .part:hover {
      background: var(--chrome-2);
    }
    & .part.on {
      background: var(--marker);
    }
    & .part > :last-child {
      text-align: right;
    }
    & th {
      font-size: 13px;
      font-weight: 400;
    }
    & .who {
      font-size: 15px;
    }
    & .left :is(th, td):first-child {
      padding-left: 0;
    }
    & .left :is(th, td):last-child {
      padding-right: 0;
    }
    & .sample {
      font-size: 13px;
    }
    & .acts :is(select, button) {
      padding: 3px 6px;
      font-size: 13px;
    }
    & tbody .acts > * {
      opacity: 1;
      color: var(--chrome-muted);
    }
    & tr:hover .acts > * {
      color: var(--chrome-fg);
    }
    & .tabs {
      gap: 8px 20px;
      padding: 0 24px;
      font-size: 15px;
    }
    & .seg {
      gap: 20px;
      padding: 0;
      background: none;
    }
    & .seg button {
      padding: 10px 0;
      font-size: 15px;
      border: 0;
    }
    & .seg .on {
      color: var(--chrome-fg);
      font-weight: 700;
      background: none;
      box-shadow: inset 0 -4px var(--mark);
    }
    & .tools {
      padding: 14px 24px;
    }
    & .toolrow {
      gap: 6px 16px;
    }
    & .toolrow .row {
      gap: 6px 16px;
    }
    & .lbl {
      width: 72px;
      font-size: 14px;
    }
    & .toolrow button:not(.primary) {
      padding: 2px 0;
      font-size: 14px;
      text-decoration: underline;
      text-decoration-color: var(--chrome-muted);
      text-underline-offset: 3px;
      border: 0;
    }
    & .toolrow button:not(.primary):hover {
      text-decoration-color: var(--mark);
      text-decoration-thickness: 3px;
    }
    & .tag.play {
      color: var(--chrome-fg);
      font-weight: 700;
    }
    & .doc,
    & .column {
      font: 16px/1.55 var(--page-font);
    }
    & .doc p {
      padding: 2px 10px;
      border: 0;
    }
    & .doc p.on {
      background: var(--marker);
    }
    & .pageno {
      font: 13px var(--sans);
      letter-spacing: 0;
      border-bottom-style: solid;
      border-bottom-color: var(--edge);
    }
    & .castlist {
      padding: 20px 24px;
    }
    & .castlist textarea {
      padding: 12px;
      font: 15px/1.6 var(--sans);
    }
    & .syntax pre {
      padding: 0;
      font: 14px/1.6 var(--sans);
      background: none;
    }
    & :is(.act, .scene, .section) {
      color: var(--fg);
    }
    & .direction {
      font-style: normal;
    }
    & .error {
      padding: 10px 20px;
      color: var(--danger);
      font-size: 14px;
      background: none;
      border-bottom: 1px solid var(--danger);
    }
  }
  /* On a phone, one under the other. */
  @media (max-width: 860px) {
    .body {
      display: block;
      overflow: auto;
    }
    .left {
      overflow: visible;
    }
    .right {
      height: 85vh;
      border-top: 1px solid var(--chrome-line);
      border-left: 0;
    }
    .left .who {
      min-width: 0;
    }
    .left .sample {
      max-width: 34vw;
    }
    .tabs .grow {
      display: none;
    }
    .what {
      max-width: 60vw;
    }
    .info {
      grid-template-columns: minmax(0, 1fr);
    }
    .volume {
      padding-inline: 16px;
    }
  }
</style>
