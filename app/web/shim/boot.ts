// The page's start: signed in, the interface comes; signed out, a page on
// what Dactile is (web/intro/) and, from it, the door: the gate's sign-in
// page (web/door/), or a password where one server runs
// for one person. Signed out later, the page asks again.

import { post } from "./core";

async function signedIn() {
  const r = await fetch("/api/version");
  return r.ok;
}

function askPassword(wrong = false) {
  document.body.innerHTML = `
    <form id="login" style="max-width:20rem;margin:20vh auto;font-family:system-ui,sans-serif;display:grid;gap:.75rem">
      <h1 style="font-family:serif;letter-spacing:.3em;margin:0 0 .5rem">DACTILE</h1>
      <label>Parola <input name="password" type="password" autocomplete="current-password" autofocus required
        style="width:100%;padding:.5rem;font:inherit;box-sizing:border-box"></label>
      <button style="padding:.5rem;font:inherit">Gir</button>
      <p id="wrong" style="color:#a33;margin:0" ${wrong ? "" : "hidden"}>Parola yanlış.</p>
    </form>`;
  const form = document.getElementById("login") as HTMLFormElement;
  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    const password = new FormData(form).get("password");
    try {
      await post("/api/login", { password });
      location.reload();
    } catch {
      askPassword(true);
    }
  });
}

/// What an account lacks is asked for on whatever page its person came to.
/// Where they were on their way to is kept for the way back from Google.
const complete = async (kept: [string, string | null]) => {
  if ((await door)?.kind === "accounts") await (await import("../door/setup")).setup(kept);
};

/// The links mail brings: an invitation, a new password, an address; and
/// the page a desktop opens to be linked. They open the door's page whether or not this browser is signed in.
const DOOR = /^\/(davet|parola|giris|dogrula|kal)(\/[0-9a-f]+)?$|^\/cihaz\/[A-Za-z0-9-]+$/;

/// A play's link, for whoever has it (web/link/).
const LINK = /^\/p\/([0-9a-f]+)$/;

/// The text on privacy and use, for anyone (web/terms/).
const TERMS = /^\/gizlilik(\/[0-9-]+)?$/;

const door = fetch("/api/door")
  .then((r) => r.json())
  .catch(() => null);

/// The trial site says so on every page, the door's and the app's. Kept
/// outside <body>, which the door and the password page write over; low on
/// the page, clear of the top line, above the status bar; under a finger,
/// above the writing bar too.
void door.then((d) => {
  if (d?.stage !== "pbe") return;
  const mark = document.createElement("div");
  mark.textContent = "DENEME SİTESİ";
  mark.setAttribute("role", "note");
  mark.style.cssText =
    `position:fixed;bottom:${matchMedia("(pointer: coarse)").matches ? 78 : 30}px;left:50%;transform:translateX(-50%);z-index:99999;pointer-events:none;` +
    "background:#8a2a2a;color:#fff;font:600 11px/1 system-ui,sans-serif;letter-spacing:.08em;" +
    "padding:4px 12px;border-radius:6px;opacity:.85";
  document.documentElement.appendChild(mark);
});

async function ask() {
  const d = await door;
  if (d?.kind === "accounts") {
    const { open } = await import("../door/main");
    open({ google: d.google === true, mail: d.mail === true, joins: d.joins === true, terms: d.terms ?? "" });
  } else askPassword();
}

window.addEventListener("dactile-signed-out", () => void ask());

/// The link one was reading by, gone to Google to sign in: back to it.
const reading = sessionStorage.getItem("dactile-link");

const link = location.pathname.match(LINK)?.[1];
if (TERMS.test(location.pathname)) {
  const { open } = await import("../terms/main");
  open();
} else if (link) {
  const { open } = await import("../link/main");
  const d = await door;
  open(link, { google: d?.google === true, terms: d?.terms ?? "" });
  void complete(["dactile-link", link]);
} else if ((!DOOR.test(location.pathname) || location.pathname === "/giris") && (await signedIn())) {
  if (location.pathname === "/giris") history.replaceState(null, "", "/");
  sessionStorage.removeItem("dactile-link");
  if (reading) location.replace(`/p/${reading}`);
  else {
    const play = sessionStorage.getItem("dactile-open");
    await import("../../src/main");
    void complete(["dactile-open", play]);
  }
} else if (location.pathname === "/" && (await door)?.kind === "accounts") {
  // Someone new, or signed out: what this is, and the way in.
  const { open } = await import("../intro/main");
  open({ joins: (await door).joins === true, terms: (await door).terms ?? "" });
} else await ask();
