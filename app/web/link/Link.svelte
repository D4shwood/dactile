<script lang="ts">
  // A play read by its link. Nobody's name is on this page: those writing
  // and reading are animals here, and the site sends nothing else
  // (server/src/room.rs, `Guest`). Turkish, as the door is.
  import Agree from "../terms/Agree.svelte";
  import { onDestroy, onMount } from "svelte";
  import { EditorState } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { yCollab } from "y-codemirror.next";
  import Page from "../../src/lib/Page.svelte";
  import type { Role } from "../../src/lib/api";
  import { daktExtensions } from "../../src/lib/dakt";
  import { setNumbers } from "../../src/lib/editor";
  import { Live, setRoomAddress, type Link as Line, type RoomInfo } from "../../src/lib/live";
  import { applyLook, lookSeed } from "../../src/lib/look";
  import { setView } from "../../src/lib/pageView";
  import { loaded, readIn, readNow, readSlowly } from "../../src/lib/reader";
  import { LOOK } from "./look";

  let { code, way }: { code: string; way: { google: boolean; terms: string } } = $props();

  interface Info {
    title: string;
    role: Role;
    notes: boolean;
    invites: boolean;
  }
  interface Note {
    id: string;
    author: string;
    text: string;
    replies: [string, string][];
    from: number | null;
    line: number | null;
  }

  let info = $state<Info | null>(null);
  let gone = $state("");
  let room = $state<RoomInfo | null>(null);
  let line = $state<Line>("connecting");
  let notes = $state<Note[]>([]);
  let side = $state<"" | "notes" | "account" | "enter">("");
  let look = $state({ ...LOOK });
  const dark = $derived(lookSeed(look).mode === "dark");

  let error = $state("");
  let busy = $state(false);
  let id = $state("");
  let name = $state("");
  let mail = $state("");
  let password = $state("");
  let again = $state("");
  let agrees = $state(false);
  let who = $state("");
  const idOk = $derived(/^[a-z0-9][a-z0-9-]{0,31}$/.test(id));

  let host: HTMLDivElement | undefined = $state();
  let view: EditorView | undefined;
  let live: Live | undefined;

  async function ask<T>(url: string, body?: unknown): Promise<T> {
    const r = await fetch(url, {
      method: body === undefined ? "GET" : "POST",
      headers: body === undefined ? {} : { "content-type": "application/json", "x-dactile": "1" },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    const said = await r.json().catch(() => null);
    if (!r.ok) throw typeof said === "string" ? said : "Bir şeyler ters gitti; biraz sonra yine dene.";
    return said as T;
  }

  /// To the play itself, as someone with an account.
  function enter(path: string) {
    sessionStorage.setItem("dactile-open", path);
    location.replace("/");
  }

  async function act(f: () => Promise<void>) {
    error = "";
    busy = true;
    try {
      await f();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
  const openAccount = () =>
    act(async () => {
      if (password !== again) throw "İki parola aynı değil.";
      enter((await ask<{ path: string }>(`/api/link/${code}/hesap`, { id, name, mail, password, agreed: agrees ? way.terms : "" })).path);
    });
  const signIn = () =>
    act(async () => {
      await ask("/api/giris", { who, password });
      location.reload();
    });

  async function readNotes() {
    notes = info?.notes ? await ask<Note[]>(`/api/link/${code}/notlar`).catch(() => notes) : [];
  }

  /// A play too long to be read at each letter: a moment after them.
  let later: ReturnType<typeof setTimeout> | undefined;
  function reread() {
    clearTimeout(later);
    later = setTimeout(() => {
      const v = view && readSlowly(view.state.doc.toString());
      if (v) view!.dispatch({ effects: setView.of(v) });
    }, 200);
  }

  /// The link looked at, and the play's room behind it; again when the room
  /// says the link was changed.
  async function join() {
    live?.destroy();
    try {
      info = await ask<Info>(`/api/link/${code}`);
    } catch (e) {
      gone = String(e);
      return;
    }
    document.title = info.title || "Dactile";
    const now = new Live(code, {
      info: (i) => (room = i),
      link: (l) => (line = l),
      bye: () => void join(),
      lost: () => location.reload(),
      notes: () => void readNotes(),
    });
    live = now;
    // They only watch: no cursor of theirs.
    now.awareness.setLocalState(null);
    await now.synced;
    if (live !== now || !host) return;
    const top = view?.scrollDOM.scrollTop ?? 0;
    view?.destroy();
    view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: now.text.toString(),
        extensions: [
          daktExtensions({ tr: true, changed: reread, save: () => {}, shared: [] }),
          EditorState.readOnly.of(true),
          EditorView.editable.of(false),
          yCollab(now.text, now.awareness, { undoManager: false }),
        ],
      }),
    });
    view.dispatch({ effects: setNumbers.of(false) });
    view.scrollDOM.scrollTop = top;
    if (!readNow(now.text.toString(), "page")) reread();
    void readNotes();
  }

  onMount(async () => {
    // Someone signed in goes in, as the link says; one whose link is only to
    // read a play of a project reads it here with everyone.
    if (await fetch("/api/me").then((r) => r.ok, () => false)) {
      const at = await ask<{ path: string | null }>(`/api/link/${code}/gir`, {}).catch(() => null);
      if (at?.path) return enter(at.path);
    }
    setRoomAddress(async (code) => `${location.protocol === "https:" ? "wss:" : "ws:"}//${location.host}/api/link/${code}/oda`);
    readIn(true);
    await loaded.catch(() => {});
    await join();
  });
  onDestroy(() => {
    live?.destroy();
    view?.destroy();
  });

  function goTo(n: Note) {
    if (n.from === null || !view) return;
    view.dispatch({ effects: EditorView.scrollIntoView(n.from, { y: "center" }) });
    if (matchMedia("(max-width: 900px)").matches) side = "";
  }
  const more = $derived(info?.role === "writer" ? "Yazmak istiyorum" : "Not bırakmak istiyorum");
</script>

<div class="read">
  <header>
    <strong>{info?.title || "Dactile"}</strong>
    {#if info && !gone}
      <span class="who">{line === "live" ? (room?.people.join(", ") ?? "") : line === "offline" ? "Bağlantı koptu, yeniden bağlanıyor" : "Bağlanıyor"}</span>
      {#if info.notes}<button aria-pressed={side === "notes"} onclick={() => (side = side === "notes" ? "" : "notes")}>Notlar{notes.length ? ` (${notes.length})` : ""}</button>{/if}
      <button
        onclick={() => {
          look = { ...look, tone: dark ? "day" : "night" };
          applyLook(look);
        }}>{dark ? "Gündüz" : "Gece"}</button
      >
      {#if info.invites}<button class="ui-btn primary" onclick={() => ((side = "account"), (error = ""))}>{more}</button>{/if}
    {/if}
  </header>

  {#if gone}
    <main class="gone">
      <h1>Bu oyun açılmıyor</h1>
      <p>{gone}</p>
      <a href="/">Dactile'a git</a>
    </main>
  {:else}
    <main class={{ split: side !== "" }}>
      <div class="paper">
        <Page
          bind:host
          dakt
          bandLook="ruler"
          gone={false}
          plain={false}
          source={false}
          numbers={false}
          typewriter={false}
          sceneAlign="center"
          zoom={100}
          onwheel={() => {}}
          onclick={() => {}}
          onmouseup={() => {}}
        />
      </div>
      {#if side === "notes"}
        <aside aria-label="Notlar">
          {#each notes as n (n.id)}
            <article>
              <button disabled={n.from === null} onclick={() => goTo(n)}><b>{n.author || "Adsız"}</b>{n.line ? ` satır ${n.line}` : ""}</button>
              <p>{n.text}</p>
              {#each n.replies as [by, text], i (i)}<p class="reply"><b>{by}</b> {text}</p>{/each}
            </article>
          {:else}
            <p class="quiet">Açık not yok.</p>
          {/each}
        </aside>
      {:else if side === "account" || side === "enter"}
        <aside aria-label={side === "account" ? "Hesap aç" : "Giriş"}>
          <div class="head">
            <h2>{side === "account" ? "Hesap aç" : "Giriş"}</h2>
            <button onclick={() => (side = "")}>Kapat</button>
          </div>
          {#if side === "account"}
            <form
              onsubmit={(e) => {
                e.preventDefault();
                void openAccount();
              }}
            >
              <label>
                Kullanıcı adı
                <input bind:value={id} autocomplete="username" autocapitalize="none" spellcheck="false" maxlength="32" required />
                <small class={{ bad: id !== "" && !idOk }}>Küçük harf, rakam ve tire; sonradan değişmez.</small>
              </label>
              <label>
                Görünen ad
                <input bind:value={name} autocomplete="name" />
                <small>Oyunu yazanlar seni bu adla görür.</small>
              </label>
              <label>
                E-posta
                <input bind:value={mail} type="email" autocomplete="email" required />
                <small>Parolanı unutursan yenisi buraya gelir.</small>
              </label>
              <label>
                Parola
                <input bind:value={password} type="password" autocomplete="new-password" minlength="10" required />
                <small>En az 10 karakter.</small>
              </label>
              <label>
                Parola (yeniden)
                <input bind:value={again} type="password" autocomplete="new-password" minlength="10" required />
              </label>
              {#if way.terms}<Agree bind:on={agrees} />{/if}
              {#if error}<p class="bad" role="alert">{error}</p>{/if}
              <button class="ui-btn primary" disabled={busy || !idOk}>Hesabı aç</button>
            </form>
            <button onclick={() => ((side = "enter"), (error = ""), (password = ""))}>Hesabım var</button>
          {:else}
            <form
              onsubmit={(e) => {
                e.preventDefault();
                void signIn();
              }}
            >
              <label>
                Kullanıcı adı ya da e-posta
                <input bind:value={who} autocomplete="username" autocapitalize="none" spellcheck="false" required />
              </label>
              <label>
                Parola
                <input bind:value={password} type="password" autocomplete="current-password" required />
              </label>
              {#if error}<p class="bad" role="alert">{error}</p>{/if}
              <button class="ui-btn primary" disabled={busy}>Gir</button>
            </form>
            {#if way.google}
              <a href="/giris/google" onclick={() => sessionStorage.setItem("dactile-link", code)}>Google ile gir</a>
            {/if}
            <button onclick={() => ((side = "account"), (error = ""), (password = ""))}>Hesabım yok</button>
          {/if}
        </aside>
      {/if}
    </main>
  {/if}
</div>

<style>
  :global(body) {
    margin: 0;
  }
  .read {
    display: flex;
    flex-direction: column;
    height: 100dvh;
    color: var(--chrome-fg);
    font: 15px/1.5 var(--sans);
    background: var(--page);
  }
  header {
    display: flex;
    flex: none;
    gap: 20px;
    align-items: center;
    height: 48px;
    padding: 0 20px;
    white-space: nowrap;
    border-bottom: 1px solid var(--chrome-line);
  }
  header strong {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .who {
    flex: 1 1 0;
    min-width: 0;
    overflow: hidden;
    color: var(--chrome-muted);
    text-overflow: ellipsis;
  }
  button:not(.ui-btn),
  a {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:not(.ui-btn):hover:not(:disabled) {
    color: var(--chrome-fg);
  }
  header [aria-pressed="true"] {
    height: 100%;
    color: var(--chrome-fg);
    box-shadow: inset 0 -4px var(--chrome-fg);
  }
  main {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
    min-height: 0;
  }
  main.split {
    grid-template-columns: minmax(0, 1fr) 360px;
  }
  .paper {
    position: relative;
    min-width: 0;
    overflow: hidden;
  }
  .gone {
    display: block;
    max-width: 480px;
    padding: 12vh 20px;
  }
  aside {
    padding: 16px 20px 40px;
    overflow: auto;
    border-left: 1px solid var(--chrome-line);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  h1,
  h2 {
    margin: 0 0 12px;
    font-size: 19px;
  }
  article {
    padding: 10px 0;
    border-bottom: 1px solid var(--chrome-line);
  }
  article p {
    margin: 4px 0 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  article b {
    color: var(--chrome-fg);
  }
  .reply {
    padding-left: 14px;
  }
  .quiet,
  small {
    color: var(--chrome-muted);
  }
  form {
    display: grid;
    gap: 14px;
    margin-bottom: 14px;
  }
  label {
    display: grid;
    gap: 4px;
  }
  input {
    box-sizing: border-box;
    width: 100%;
    height: 40px;
    padding: 0 10px;
    color: var(--chrome-fg);
    font: inherit;
    background: var(--page);
    border: 1px solid var(--chrome-line);
    border-radius: 0;
  }
  .bad {
    margin: 0;
    color: var(--danger);
  }
  aside > a,
  aside > button {
    display: block;
    margin-top: 10px;
    text-decoration: underline;
  }
  @media (max-width: 900px) {
    header {
      gap: 14px;
      padding: 0 14px;
    }
    .who {
      visibility: hidden;
    }
    main.split {
      grid-template-columns: minmax(0, 1fr);
    }
    main.split .paper {
      display: none;
    }
    aside {
      border: 0;
    }
  }
</style>
