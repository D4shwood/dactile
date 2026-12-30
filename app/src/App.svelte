<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { api, type Home, type Opened } from "./lib/api";
  import { applyLook } from "./lib/look";
  import Start from "./lib/Start.svelte";
  import Writer from "./lib/Writer.svelte";
  import WindowButtons from "./lib/WindowButtons.svelte";
  import Ask from "./lib/Ask.svelte";
  import { isOnSite, SITE_OUT, siteUpdate, siteUpdateInstall, useSite } from "./lib/site/desk";
  import { openFrom } from "./lib/opening";
  import { ask, notify } from "./lib/asking.svelte";
  import { converted } from "./lib/converted";
  import { askStep, lookAtStep, step, stepNow, wordOf } from "./lib/site/step.svelte";

  let home = $state<Home | null>(null);
  let opened = $state<Opened | null>(null);
  /// Counts the plays opened: each has a writer of its own, which stays
  /// when its file is renamed.
  let session = $state(0);
  let error = $state("");
  /// The desktop's window; the browser has none of ours.
  const own = "__TAURI_INTERNALS__" in window;
  /// Where the start screen opens, back from a play.
  let at = $state<"home" | "new">("home");

  const tr = $derived((home?.settings.lang ?? "tr") === "tr");

  async function reload() {
    home = await api.home();
    applyLook(home.settings);
    if (home.notice) error = home.notice;
  }

  /// `here`: this computer's file, even when the play is shared on the site.
  async function open(path: string, here = false) {
    try {
      // Shared there, it is written live there: this computer's file is only
      // what it was before that.
      const word = here || isOnSite() ? null : wordOf(path);
      if (word?.kind === "shared") {
        await useSite(true);
        path = word.why;
      }
      let play = await api.open(path);
      if (play.ask_convert) play = await inNewFormat(play);
      // The play's language may differ from the home screen's.
      if (home) home.settings = await api.settings();
      openFrom(play.path);
      opened = play;
      session++;
    } catch (e) {
      error = String(e);
      // A site's play that didn't open: home stays this computer's.
      if (!opened && isOnSite()) await useSite(false);
    }
  }

  /// An old play asks once for the new format; the old file stays.
  async function inNewFormat(play: Opened): Promise<Opened> {
    const yes = await ask({
      title: tr ? "Yeni biçime çevireyim mi?" : "Put it into the new format?",
      detail: tr
        ? "Bu oyun eski biçimde. Yenisinde sayfada ne yazıyorsa dosyada da o var; notlar, kartlar ve pano oyunun içinde gelir. Eski dosya olduğu gibi yanında kalır."
        : "This play is in the old format. In the new one the file holds what the page shows; the notes, the cards and the corkboard come along inside it. The old file stays beside it as it is.",
      yes: tr ? "Çevir" : "Convert",
      no: tr ? "Eski kalsın" : "Keep the old one",
    });
    if (!yes) {
      await api.playKeepOld(play.path).catch(() => {});
      return play;
    }
    let made;
    try {
      made = await api.playConvert(play.path);
    } catch (e) {
      error = String(e);
      return play;
    }
    const now = await api.open(made.path);
    notify(converted(made, tr));
    return now;
  }

  // What came from the site is on the list at once.
  $effect(() => {
    if (step.rounds && untrack(() => !opened)) untrack(() => void reload());
  });

  onMount(async () => {
    // A linked site let this computer go while one of its plays was open.
    window.addEventListener(SITE_OUT, async () => {
      if (!isOnSite()) return;
      opened = null;
      await useSite(false);
      await reload();
      error = tr
        ? "Site bu bilgisayarı artık tanımıyor: Sitede bölümünden yeniden bağlan."
        : "The site no longer knows this computer: link it again from On the site.";
    });
    await reload();
    // A linked site's desktop, newer than this one: offered once, quietly.
    // (In the browser, and with no site linked, nothing.)
    void siteUpdate()
      .then((v) => {
        if (!v) return;
        notify({
          text: tr ? "Sitenin Dactile'ı daha yeni: güncellensin mi?" : "The site's Dactile is newer: update?",
          action: {
            label: tr ? "Güncelle" : "Update",
            run: () =>
              void siteUpdateInstall().catch(
                (e) => (error = (tr ? "Güncelleme olmadı: " : "The update didn't go through: ") + String(e)),
              ),
          },
          ms: 60_000,
        });
      })
      .catch(() => {});
    const first = await api.startup();
    if (first) return open(first);
    // Linked before there was anything to ask: asked once.
    await lookAtStep();
    if (step.now?.can && !step.now.asked && !opened) await askStep(tr);
  });
</script>

<!-- Back at the window: what was written elsewhere comes in now. -->
<svelte:window onfocus={() => step.now?.agreed && void stepNow().catch(() => {})} />

{#if opened && home}
  {#key session}
    <Writer
      {opened}
      settings={home.settings}
      {tr}
      moved={(path, name) => {
        if (opened) Object.assign(opened, { path, name });
      }}
      close={async (next, to = "home") => {
        opened = null;
        at = to;
        // Back home: the commands are this computer's again. The next play
        // of a site's play (a draft of it) is the site's too.
        if (!next) await useSite(false);
        await reload();
        if (next) await open(next);
        // A new play is its page, not a form.
        else if (to === "new") {
          at = "home";
          await api.begin(null).then(open, (e) => (error = String(e)));
        }
      }}
    />
  {/key}
{:else if home}
  <Start {home} {tr} {open} {reload} {at} />
{/if}

{#if own}<WindowButtons {tr} />{/if}

<Ask />

{#if error}
  <div class="error" role="alert">
    {error}
    <button onclick={() => (error = "")}>✕</button>
  </div>
{/if}

<style>
  .error {
    position: fixed;
    bottom: 16px;
    left: 50%;
    transform: translateX(-50%);
    background: var(--claret);
    color: var(--on-claret);
    max-width: 80vw;
    overflow-wrap: anywhere;
    padding: 8px 14px;
    z-index: 50;
  }
  .error button {
    background: none;
    border: 0;
    color: inherit;
    margin-left: 10px;
    cursor: pointer;
  }
</style>
