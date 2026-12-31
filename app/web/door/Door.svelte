<script lang="ts">
  // The site's door, for someone not signed in: signing in, an invitation
  // taken up, a forgotten password, an address checked. Which of them, the
  // address says. Turkish: the site is.
  import { onMount } from "svelte";
  import Agree from "../terms/Agree.svelte";
  import Logo from "../../src/lib/Logo.svelte";
  import G from "./G.svelte";
  import Scene from "./Scene.svelte";
  import { MediaQuery } from "svelte/reactivity";
  import "./form.css";

  /// `terms`: the day of the text on privacy and use that holds, if any.
  type Way = { google: boolean; mail: boolean; joins: boolean; terms: string };
  let { way }: { way: Way } = $props();

  const path = location.pathname;
  const code = (prefix: string) => {
    const m = path.match(new RegExp(`^/${prefix}/([0-9a-f]+)$`));
    return m ? m[1] : "";
  };
  const davet = code("davet");
  const parola = code("parola") || code("giris");
  const dogrula = code("dogrula");
  const kal = code("kal");
  /// A desktop asking to be linked: the code it shows.
  const cihaz = path.match(/^\/cihaz\/([A-Za-z0-9-]{4,16})$/)?.[1] ?? "";
  type Screen = "giris" | "davet" | "kayit" | "unuttum" | "parola" | "dogrula" | "kal" | "cihaz";
  const at = (to: string): Screen => (to === "/parola" ? "unuttum" : to === "/kayit" ? "kayit" : "giris");
  const narrow = new MediaQuery("(max-width: 860px)");
  let screen = $state<Screen>(
    cihaz ? "cihaz" : davet ? "davet" : parola ? "parola" : dogrula ? "dogrula" : kal ? "kal" : at(path),
  );

  let error = $state("");
  let busy = $state(false);
  /// A screen whose link was no good: what to say instead of it.
  let gone = $state(false);

  class SignedOut extends Error {}

  async function ask<T>(url: string, body?: unknown): Promise<T> {
    const r = await fetch(url, {
      method: body === undefined ? "GET" : "POST",
      headers: body === undefined ? {} : { "content-type": "application/json", "x-dactile": "1" },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    if (r.status === 401) throw new SignedOut();
    const said = await r.json().catch(() => null);
    if (!r.ok) throw typeof said === "string" ? said : "Bir şeyler ters gitti; biraz sonra yine dene.";
    return said as T;
  }

  async function act(f: () => Promise<void>) {
    error = "";
    busy = true;
    try {
      await f();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  function go(to: string) {
    history.pushState(null, "", to);
    error = "";
    gone = false;
    screen = at(to);
  }

  // Signing in.
  let who = $state("");
  let password = $state("");
  const signIn = () =>
    act(async () => {
      await ask("/api/giris", { who, password });
      // Signed in on the way to linking a desktop: back to that.
      location.href = cihaz ? path : "/";
    });

  // An invitation.
  type Invited = { mail: string; name: string; by: string; own: boolean };
  let invited = $state<Invited | null>(null);
  let id = $state("");
  let name = $state("");
  let mail = $state("");
  let again = $state("");
  let agrees = $state(false);
  const agreed = $derived(agrees ? way.terms : "");
  const idOk = $derived(/^[a-z0-9][a-z0-9-]{0,31}$/.test(id));
  const accept = () =>
    act(async () => {
      if (password !== again) throw "İki parola aynı değil.";
      await ask(`/api/davet/${davet}`, { id, name, mail, password, agreed });
      location.href = "/";
    });
  const acceptWithGoogle = () =>
    act(async () => {
      if (!idOk) throw "Önce bir kullanıcı adı seç.";
      if (way.terms && !agrees) throw "Önce aşağıdaki kutuyu işaretle.";
      const r = await ask<{ to: string }>(`/api/davet/${davet}/google`, { id, name, agreed });
      location.href = r.to;
    });

  // An account of one's own.
  let newMail = $state("");
  let asked = $state(false);
  const join = () =>
    act(async () => {
      await ask("/api/kayit", { mail: newMail });
      asked = true;
    });

  // A forgotten password.
  let forgotMail = $state("");
  let sent = $state(false);
  const forgot = () =>
    act(async () => {
      await ask("/api/parola", { mail: forgotMail });
      sent = true;
    });

  // A new password.
  let whose = $state<{ name: string } | null>(null);
  const reset = () =>
    act(async () => {
      if (password !== again) throw "İki parola aynı değil.";
      await ask(`/api/parola/${parola}`, { password });
      location.href = "/";
    });

  // An address.
  let checkedMail = $state("");

  // An account not erased after all. Asked with a button: a mail program that
  // opens every link would undo what they meant.
  let stayed = $state(false);
  const stay = () =>
    act(async () => {
      await ask(`/api/kal/${kal}`, {});
      stayed = true;
    });

  // A desktop to link.
  let desk = $state<{ name: string; code: string } | null>(null);
  let linked = $state<boolean | null>(null);
  const answerDesk = (yes: boolean) =>
    act(async () => {
      await ask(`/api/cihaz/${yes ? "onay" : "ret"}/${cihaz}`, {});
      linked = yes;
    });

  onMount(async () => {
    try {
      if (screen === "davet") {
        const got = await ask<Invited>(`/api/davet/${davet}`);
        invited = got;
        mail = got.mail;
        name = got.name;
      } else if (screen === "parola") {
        whose = await ask(`/api/parola/${parola}`);
      } else if (screen === "dogrula") {
        checkedMail = (await ask<{ mail: string }>(`/api/dogrula/${dogrula}`, {})).mail;
      } else if (screen === "cihaz") {
        desk = await ask(`/api/cihaz/bak/${cihaz}`);
      }
    } catch (e) {
      // Linking wants someone signed in: first that, then back here.
      if (e instanceof SignedOut) {
        screen = "giris";
        return;
      }
      gone = true;
      error = String(e);
    }
  });
</script>

<main>
  <div class="way-in">
    <a class="brand" href="/" aria-label="Dactile"><Logo height={38} /></a>

    <section class="card">
      {#if gone}
        <h1>Bu bağlantı artık geçerli değil</h1>
        <p class="muted">Kullanılmış ya da süresi dolmuş olabilir.</p>
        <div class="row">
          <button class="primary" onclick={() => go("/giris")}>Girişe dön</button>
          {#if screen === "parola" && way.mail}
            <button onclick={() => go("/parola")}>Yeni bağlantı iste</button>
          {/if}
        </div>
      {:else if screen === "giris"}
        <h1>Giriş yap</h1>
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
          {#if error}<p class="error" role="alert">{error}</p>{/if}
          <button class="primary" disabled={busy}>Gir</button>
        </form>
        {#if way.google}<a class="button google" href="/giris/google"><G /> Google ile gir</a>{/if}
        <button class="link" onclick={() => go("/parola")}>Parolamı unuttum</button>
      {:else if screen === "davet"}
        {#if invited}
          <h1>Dactile'a hoş geldin</h1>
          <p class="lead">
            {#if invited.own}
              {invited.mail} adresiyle hesabını aç.
            {:else}
              {invited.by || "Site sahibi"} seni Dactile'a çağırıyor. Hesabını aç; kullanıcı adın klasörünün adı da olacak.
            {/if}
          </p>
          <form
            onsubmit={(e) => {
              e.preventDefault();
              void accept();
            }}
          >
            <label>
              Kullanıcı adı
              <input
                bind:value={id}
                autocomplete="username"
                autocapitalize="none"
                spellcheck="false"
                maxlength="32"
                placeholder="ornek-ad"
                required
              />
              <small class={{ bad: id !== "" && !idOk }}>Küçük harf, rakam ve tire; sonradan değişmez.</small>
            </label>
            <label>
              Görünen ad
              <input bind:value={name} autocomplete="name" placeholder="Adın Soyadın" />
            </label>
            {#if way.google}
              <button type="button" class="google" disabled={busy} onclick={acceptWithGoogle}>
                <G /> Google hesabımla devam et
              </button>
              <div class="or"><span>ya da parolayla</span></div>
            {/if}
            {#if !invited.own}
              <label>
                E-posta
                <input bind:value={mail} type="email" autocomplete="email" required />
                {#if mail.trim().toLowerCase() !== invited.mail}
                  <small>Bu adrese bir doğrulama bağlantısı gidecek.</small>
                {/if}
              </label>
            {/if}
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
            {#if error}<p class="error" role="alert">{error}</p>{/if}
            <button class="primary" disabled={busy || !idOk}>Hesabı aç</button>
          </form>
        {:else}
          <p class="muted">Davet açılıyor…</p>
        {/if}
      {:else if screen === "kayit"}
        <h1>Hesap aç</h1>
        {#if !way.joins}
          <p>Şu anda yeni hesap açılmıyor. Bir davetin varsa postandaki bağlantıyı aç.</p>
        {:else if asked}
          <p>{newMail.trim()} adresine bir bağlantı gönderdik. Hesabını oradan açacaksın; bir gün geçerli.</p>
          <p class="muted">Gelmediyse istenmeyen postalara da bak.</p>
        {:else}
          <form
            onsubmit={(e) => {
              e.preventDefault();
              void join();
            }}
          >
            <label>
              E-posta
              <input bind:value={newMail} type="email" autocomplete="email" required />
              <small>Hesabını açacağın bağlantı bu adrese gelecek.</small>
            </label>
            {#if error}<p class="error" role="alert">{error}</p>{/if}
            <button class="primary" disabled={busy}>Bağlantı gönder</button>
          </form>
        {/if}
        <button class="link" onclick={() => go("/giris")}>Girişe dön</button>
      {:else if screen === "unuttum"}
        <h1>Parolamı unuttum</h1>
        {#if !way.mail}
          <p>Bu site posta göndermiyor. Yeni bir parola bağlantısı için site sahibine yaz.</p>
        {:else if sent}
          <p>Bu adresle bir hesap varsa yeni parola bağlantısını gönderdik. Bir saat geçerli.</p>
          <p class="muted">Gelmediyse istenmeyen postalara da bak.</p>
        {:else}
          <form
            onsubmit={(e) => {
              e.preventDefault();
              void forgot();
            }}
          >
            <label>
              Hesabının e-posta adresi
              <input bind:value={forgotMail} type="email" autocomplete="email" required />
            </label>
            {#if error}<p class="error" role="alert">{error}</p>{/if}
            <button class="primary" disabled={busy}>Bağlantı gönder</button>
          </form>
        {/if}
        <button class="link" onclick={() => go("/giris")}>Girişe dön</button>
      {:else if screen === "parola"}
        {#if whose}
          <h1>Yeni parola</h1>
          <p class="lead">Merhaba {whose.name}. Yeni parolanı seç; öteki cihazlardaki oturumların kapanacak.</p>
          <form
            onsubmit={(e) => {
              e.preventDefault();
              void reset();
            }}
          >
            <label>
              Yeni parola
              <input bind:value={password} type="password" autocomplete="new-password" minlength="10" required />
              <small>En az 10 karakter.</small>
            </label>
            <label>
              Yeni parola (yeniden)
              <input bind:value={again} type="password" autocomplete="new-password" minlength="10" required />
            </label>
            {#if error}<p class="error" role="alert">{error}</p>{/if}
            <button class="primary" disabled={busy}>Parolayı kaydet ve gir</button>
          </form>
        {:else}
          <p class="muted">Bağlantı açılıyor…</p>
        {/if}
      {:else if screen === "cihaz"}
        {#if linked === true}
          <h1>Bilgisayar bağlandı</h1>
          <p>Masaüstündeki Dactile'a dönebilirsin; sitedeki oyunların orada da görünecek.</p>
          <p class="muted">Bağlı bilgisayarları Ayarlar &gt; Hesabım'dan kaldırabilirsin.</p>
        {:else if linked === false}
          <h1>Bağlanmadı</h1>
          <p>Bu bilgisayar hesabına bağlanmadı.</p>
          <a class="button" href="/">Dactile'a git</a>
        {:else if desk}
          <h1>Bu bilgisayar bağlansın mı?</h1>
          <p class="lead"><b>{desk.name || "Adı olmayan bir bilgisayar"}</b> hesabına bağlanmak istiyor.</p>
          <p class="code" aria-label="Kod">{desk.code.slice(0, 4)}-{desk.code.slice(4)}</p>
          <p class="muted">
            Bu kod masaüstündeki Dactile'da görünenle aynı değilse ya da bağlanmayı sen istemediysen Hayır de. Bağlanan bilgisayar
            oyunlarını açıp yazabilir.
          </p>
          {#if error}<p class="error" role="alert">{error}</p>{/if}
          <div class="row">
            <button class="primary" disabled={busy} onclick={() => answerDesk(true)}>Evet, bağla</button>
            <button disabled={busy} onclick={() => answerDesk(false)}>Hayır</button>
          </div>
        {:else}
          <p class="muted">Açılıyor…</p>
        {/if}
      {:else if screen === "dogrula"}
        {#if checkedMail}
          <h1>Adresin doğrulandı</h1>
          <p>{checkedMail} artık hesabının adresi.</p>
          <a class="button primary" href="/">Dactile'a git</a>
        {:else}
          <p class="muted">Doğrulanıyor…</p>
        {/if}
      {:else if screen === "kal"}
        {#if stayed}
          <h1>Hesabın duruyor</h1>
          <p>Silme durduruldu; oyunların yerinde.</p>
          <a class="button primary" href="/">Dactile'a git</a>
        {:else}
          <h1>Hesabın kalsın mı?</h1>
          <p class="lead">Hesabın silinmek üzere. Vazgeçersen hesabın da oyunların da olduğu gibi kalır.</p>
          {#if error}<p class="error" role="alert">{error}</p>{/if}
          <button class="primary" disabled={busy} onclick={stay}>Silmekten vazgeç</button>
        {/if}
      {/if}
    </section>

    {#if screen === "giris" && !gone}
      {#if way.joins}
        <p class="foot">Hesabın yok mu? <button class="link here" onclick={() => go("/kayit")}>Hesap aç</button></p>
      {:else}
        <p class="foot">Hesabın yok mu? Dactile yalnızca davetle açılır: seni çağıracak kişiye yaz.</p>
      {/if}
      {#if way.terms}<p class="foot"><a href="/gizlilik">Gizlilik ve kullanım</a></p>{/if}
    {/if}
  </div>
  <div class="art">
    <Scene at={0.55} near={narrow.current ? 0.95 : 1} low={0.6} />
    <div class="said" aria-hidden="true">
      <p><b>ADA</b> Kapıyı kim açık bıraktı?</p>
      <p><b>BARAN</b> Rüzgâr açtı, kar getirdi.</p>
    </div>
  </div>
</main>

<style>
  :global(body) {
    overflow: auto;
    user-select: auto;
    background: var(--page);
    color: var(--fg);
  }
  main {
    display: grid;
    grid-template-columns: clamp(380px, 32vw, 480px) minmax(0, 1fr);
  }
  .way-in {
    min-height: 100vh;
  }
  .art {
    position: sticky;
    top: 0;
    height: 100vh;
  }
  .said {
    position: absolute;
    top: 7%;
    left: 7%;
    color: #f6efe0;
    font: 500 clamp(19px, 1.9vw, 28px) / 1.4 "Dactile Literata", serif;
  }
  .said p {
    margin: 0;
    color: inherit;
    animation: said 0.7s 0.6s backwards;
  }
  .said p + p {
    animation-delay: 2.2s;
  }
  .said b {
    margin-right: 0.5em;
    font: 700 0.58em var(--sans);
    color: #ff5a3a;
  }
  @keyframes said {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .said p {
      animation: none;
    }
  }
  .brand {
    align-self: flex-start;
  }
  .code {
    margin: 4px 0 10px;
    font: 600 26px var(--mono);
    text-align: center;
  }
  .or {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--muted);
    font-size: 13px;
  }
  .or::before,
  .or::after {
    content: "";
    flex: 1;
    border-top: 1px solid var(--chrome-line);
  }
  .row {
    display: flex;
    gap: 10px;
  }
  .way-in .here {
    margin: 0;
    font-size: inherit;
  }
  .foot {
    margin: 0 0 8px;
    font-size: 14px;
    color: var(--chrome-muted);
  }
  .foot a {
    color: inherit;
  }
  @media (max-width: 860px) {
    main {
      grid-template-columns: minmax(0, 1fr);
    }
    .art {
      position: relative;
      order: -1;
      height: 230px;
    }
    .said {
      top: 14px;
      left: 18px;
      font-size: 15px;
    }
    .way-in {
      min-height: 0;
    }
  }
</style>
