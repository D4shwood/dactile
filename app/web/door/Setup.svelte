<script lang="ts">
  // What an account still lacks, asked of its person as they come in,
  // whatever page they came to: a password first, where a link was all they
  // had; then an address, by Google or by a mail, to find the way back with
  // when the password is forgotten. The page they came to stays behind it.
  import { onMount } from "svelte";
  import Logo from "../../src/lib/Logo.svelte";
  import { post } from "../shim/core";
  import G from "./G.svelte";
  import type { Lacking } from "./setup";
  import "./form.css";

  let { me, leaves, done }: { me: Lacking; leaves: () => void; done: () => void } = $props();

  // svelte-ignore state_referenced_locally
  const steps = [...(me.password ? [] : ["parola"]), ...(me.address ? ["adres"] : [])];
  let at = $state(0);
  const step = $derived(steps[at]);

  let fresh = $state("");
  let again = $state("");
  let mail = $state("");
  /// The address a link was sent to; the form for one is open.
  let sent = $state("");
  // svelte-ignore state_referenced_locally
  let byMail = $state(!me.google);
  let error = $state("");
  let busy = $state(false);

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

  const on = () => (at + 1 < steps.length ? (at += 1) : done());

  const setPassword = () =>
    act(async () => {
      if (fresh !== again) throw "İki parola aynı değil.";
      await post("/api/hesap/parola", { new: fresh });
      on();
    });

  const toGoogle = () =>
    act(async () => {
      const { to } = await post<{ to: string }>("/api/hesap/google", {});
      leaves();
      location.href = to;
    });

  const sendMail = () =>
    act(async () => {
      await post("/api/hesap/eposta", { mail });
      sent = mail.trim();
    });

  let side: HTMLElement;
  onMount(() => side.querySelector<HTMLElement>("h1")?.focus());
</script>

<div class="over">
  <div class="way-in" role="dialog" aria-modal="true" aria-labelledby="setup" bind:this={side}>
    <Logo height={38} />
    <section class="card">
      {#if steps.length > 1}<p class="muted">{at + 1} / {steps.length}</p>{/if}
      {#if step === "parola"}
        <h1 id="setup" tabindex="-1">Kendine bir parola seç</h1>
        <p class="lead">
          Merhaba {me.name}. Bundan sonra kullanıcı adın ve parolanla girebilirsin. Oyunların olduğu gibi duruyor.
        </p>
        <form
          onsubmit={(e) => {
            e.preventDefault();
            void setPassword();
          }}
        >
          <label>Kullanıcı adın <input value={me.id} autocomplete="username" readonly /></label>
          <label>
            Parola
            <input bind:value={fresh} type="password" autocomplete="new-password" minlength="10" required />
            <small>En az 10 karakter.</small>
          </label>
          <label>
            Parola (yeniden)
            <input bind:value={again} type="password" autocomplete="new-password" minlength="10" required />
          </label>
          {#if error}<p class="error" role="alert">{error}</p>{/if}
          <button class="primary" disabled={busy}>Kaydet ve devam et</button>
        </form>
      {:else if sent}
        <h1 id="setup">Postana bak</h1>
        <p class="lead">{sent} adresine bir bağlantı gönderdik. Açınca adresin hesabına eklenir.</p>
        <p class="muted">Gelmediyse istenmeyen postalara da bak.</p>
        <button class="primary" onclick={on}>Devam et</button>
        <button class="link" onclick={() => (sent = "")}>Başka bir adres yaz</button>
      {:else}
        <h1 id="setup">{byMail ? "E-posta adresini ekle" : "Google hesabını bağla"}</h1>
        <p class="lead">
          Parolanı unutursan hesabına buradan dönersin.{byMail ? "" : " Dactile yalnızca adresini görür."}
        </p>
        {#if byMail}
          <form
            onsubmit={(e) => {
              e.preventDefault();
              void sendMail();
            }}
          >
            <label>E-posta <input bind:value={mail} type="email" autocomplete="email" required /></label>
            {#if error}<p class="error" role="alert">{error}</p>{/if}
            <button class="primary" disabled={busy}>Bağlantı gönder</button>
          </form>
        {:else}
          {#if error}<p class="error" role="alert">{error}</p>{/if}
          <button class="google" disabled={busy} onclick={toGoogle}><G /> Google hesabımı bağla</button>
        {/if}
        {#if me.google && me.sends}
          <button
            class="link"
            onclick={() => {
              byMail = !byMail;
              error = "";
            }}>{byMail ? "Google hesabımı bağlayayım" : "Google kullanmıyorum, e-posta ekleyeyim"}</button
          >
        {/if}
      {/if}
    </section>
  </div>
</div>

<style>
  .over {
    position: fixed;
    inset: 0;
    z-index: 99990;
    background: color-mix(in srgb, var(--page) 62%, transparent);
    animation: in 0.35s;
  }
  .way-in {
    width: clamp(380px, 32vw, 480px);
    height: 100%;
    overflow: auto;
    border-right: 1px solid var(--chrome-line);
    animation: slide 0.35s ease-out;
  }
  h1:focus {
    outline: none;
  }
  @keyframes in {
    from {
      opacity: 0;
    }
  }
  @keyframes slide {
    from {
      transform: translateX(-40px);
    }
  }
  @media (max-width: 860px) {
    .way-in {
      width: 100%;
      border: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .over,
    .way-in {
      animation: none;
    }
  }
</style>
