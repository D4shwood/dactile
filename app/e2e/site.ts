// A site of their own for the end-to-end tests: `dactile-gate` over a
// temporary folder, with Ada, Baran and Cem signed up, serving the built
// interface (dist-web). Nothing outside that folder is read or written:
// the gate gets a HOME and settings inside it.

import { test as base, expect, type Browser, type Page } from "@playwright/test";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const at = (f: string) => fileURLToPath(new URL(f, import.meta.url));
const GATE = at("../../target/debug/dactile-gate");
const WEB = at("../dist-web");

const PEOPLE = { ada: "Ada Yıldız", baran: "Baran Deniz", cem: "Cem Ak" };
export type Who = keyof typeof PEOPLE;
const password = (who: Who) => `${who} için parola`;

/// A short play in the class, with two people and one line each.
export const PLAY = String.raw`\documentclass[draft]{tiyatro}

\title{Kar Masalı}
\author{Örnek Yazar}

\karakter[Ada][Köy öğretmeni]{ADA}{ad}
\karakter[Baran][Değirmenci]{BARAN}{ba}

\begin{document}

\maketitle

#perde Kar Yağarken

#sahne İç, Değirmen — Akşam

\ad Kapıyı kim açık bıraktı?
\ba Rüzgâr açtı, kar getirdi.

\end{document}
`;

export interface Site {
  url: string;
  home: string;
  /// A page of its own, with `who` signed in through the door.
  enter: (who: Who) => Promise<Page>;
  /// A play put in `who`'s own folder; where it is. With `asks`, it asks for
  /// the new format as it opens.
  play: (who: Who, name: string, text?: string, asks?: boolean) => string;
  /// The mails the site sent.
  mails: () => string[];
  /// What the site's own policy kept a page from loading: a test fails on it.
  blocked: string[];
}

function freePort(): Promise<number> {
  return new Promise((done, fail) => {
    const s = createServer();
    s.once("error", fail);
    s.listen(0, "127.0.0.1", () => {
      const a = s.address();
      s.close(() => (a && typeof a === "object" ? done(a.port) : fail(new Error("no port"))));
    });
  });
}

/// A setting changed as the interface does it.
export async function set(page: Page, key: string, value: string | boolean | number) {
  const status = await page.evaluate(
    ([key, value]) =>
      fetch("/api/call/set_setting", {
        method: "POST",
        headers: { "content-type": "application/json", "x-dactile": "1" },
        body: JSON.stringify({ key, value }),
      }).then((r) => r.status),
    [key, value],
  );
  expect(status).toBe(200);
}

const TERMS = `# Gizlilik

**Neyi saklıyoruz.** Yazdığın
oyunları.

# Kullanım

- Yazdıkların senindir.
- Parolanı paylaşma.
`;

async function start(browser: Browser): Promise<{ site: Site; stop: () => Promise<void> }> {
  for (const f of [GATE, WEB]) if (!existsSync(f)) throw new Error(`${f} is not there: npm run e2e builds it`);
  const root = mkdtempSync(join(tmpdir(), "dactile-e2e-"));
  const home = join(root, "site");
  const own = join(root, "home");
  mkdirSync(home);
  mkdirSync(own);
  mkdirSync(join(root, "terms"));
  writeFileSync(join(root, "terms/2027-01-15.md"), TERMS);
  const port = await freePort();
  const url = `http://127.0.0.1:${port}`;
  const env = {
    PATH: process.env.PATH ?? "",
    LANG: "C.UTF-8",
    HOME: own,
    XDG_CONFIG_HOME: join(own, "config"),
    DACTILE_CONFIG: join(own, "config.toml"),
    DACTILE_HOME: home,
    DACTILE_WEB: WEB,
    DACTILE_ADDR: `127.0.0.1:${port}`,
    DACTILE_SITE: url,
    // Anyone may sign up, and the mail for it is written to a folder.
    DACTILE_MAIL_URL: `file://${join(root, "mail")}`,
    DACTILE_OPEN: "50",
    DACTILE_TERMS: join(root, "terms"),
    // Boxed as on the real site, when asked: DACTILE_SANDBOX=bwrap npm run e2e
    DACTILE_SANDBOX: process.env.DACTILE_SANDBOX ?? "",
  };
  const codes = Object.entries(PEOPLE).map(([id, name]) => {
    execFileSync(GATE, ["add", id, name, "--mail", `${id}@example.com`, ...(id === "ada" ? ["--owner"] : [])], { env });
    const link = execFileSync(GATE, ["reset", id], { env, stdio: ["ignore", "pipe", "ignore"] });
    return [id as Who, link.toString().trim().split("/").pop()!] as const;
  });

  let said = "";
  const gate = spawn(GATE, [], { env, stdio: ["ignore", "ignore", "pipe"] });
  gate.stderr.on("data", (d) => (said += d));
  const gone = new Promise<void>((done) => gate.once("exit", () => done()));
  const stop = async () => {
    gate.kill("SIGTERM");
    // An open page's socket would keep it from closing by itself.
    const hard = setTimeout(() => gate.kill("SIGKILL"), 3000);
    await gone;
    clearTimeout(hard);
    rmSync(root, { recursive: true, force: true });
  };

  try {
    await expect
      .poll(() => fetch(`${url}/api/door`).then((r) => r.ok, () => false), { message: `the gate starts: ${said}` })
      .toBe(true);
    for (const [who, code] of codes) {
      const r = await fetch(`${url}/api/parola/${code}`, {
        method: "POST",
        headers: { "content-type": "application/json", "x-dactile": "1", origin: url },
        body: JSON.stringify({ password: password(who) }),
      });
      if (!r.ok) throw new Error(`${who}'s password: ${r.status} ${await r.text()}`);
    }
  } catch (e) {
    await stop();
    throw e;
  }

  const blocked: string[] = [];
  const site: Site = {
    url,
    mails: () => readdirSync(join(root, "mail")).map((f) => readFileSync(join(root, "mail", f), "utf8")),
    blocked,
    home,
    async enter(who) {
      const page = await (await browser.newContext({ locale: "tr-TR", viewport: { width: 1400, height: 860 } })).newPage();
      page.on("console", (m) => m.text().startsWith("blocked: ") && blocked.push(m.text()));
      await page.addInitScript(() =>
        document.addEventListener("securitypolicyviolation", (e) => console.error(`blocked: ${e.violatedDirective} ${e.blockedURI} ${e.sourceFile}`)),
      );
      await page.goto(`${url}/giris`);
      await page.getByLabel("Kullanıcı adı ya da e-posta").fill(who);
      await page.getByLabel("Parola", { exact: true }).fill(password(who));
      await page.getByRole("button", { name: "Gir", exact: true }).click();
      const home = page.getByRole("button", { name: "Örnek oyun" });
      await expect(home).toBeVisible();
      return page;
    },
    play(who, name, text = PLAY, asks = false) {
      const dir = join(home, "people", who, "plays", name);
      mkdirSync(dir, { recursive: true });
      const path = join(dir, `${name}.tex`);
      writeFileSync(path, text);
      // Kept old: these aren't asked for the new format as they open.
      if (!asks) writeFileSync(join(dir, `${name}.dactile.toml`), "stays_tex = true\n");
      return path;
    },
  };
  return { site, stop };
}

export const test = base.extend<{ site: Site }>({
  site: async ({ browser }, use) => {
    const { site, stop } = await start(browser);
    await use(site);
    for (const c of browser.contexts()) await c.close();
    await stop();
    expect(site.blocked).toEqual([]);
  },
});

/// The play's text on the page.
export const sheet = (page: Page) => page.locator(".cm-content");

/// A command by its name, under "Daha".
export async function command(page: Page, name: string) {
  await expect(sheet(page)).toBeVisible();
  await page.locator("header .more > button").click();
  await page.getByRole("dialog", { name: "Bütün komutlar" }).getByRole("button", { name }).first().click();
}

/// The cursor put in the line that says `text`. A play just opened scrolls to
/// its first scene, and a click meanwhile can land a line off: once more then.
export async function clickIn(page: Page, text: string) {
  await expect(async () => {
    await sheet(page).getByText(text).click({ position: { x: 150, y: 10 } });
    const line = await page.evaluate(() => {
      const n = getSelection()?.anchorNode;
      return (n instanceof Element ? n : n?.parentElement)?.closest(".cm-line")?.textContent;
    });
    expect(line).toContain(text);
  }).toPass();
}

/// A new line under the one that says `after`, as a person writes it: End,
/// Enter (which names the next to speak by itself), and the words.
export async function writeUnder(page: Page, after: string, words: string) {
  await clickIn(page, after);
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.type(words);
  await expect(sheet(page)).toContainText(words);
}

export const onDisk = (path: string) => readFileSync(path, "utf8");
export { expect };
