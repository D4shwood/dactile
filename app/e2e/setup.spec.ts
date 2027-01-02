// The site's first page, the way in from it, and what an account lacks asked
// for over whatever page its person came to.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { devices } from "@playwright/test";
import { expect, test, type Site } from "./site";

/// `who` as one who only ever came by a link: no password, no address.
function onlyALink(site: Site, who: string) {
  const secrets = join(site.home, "gate/secret/passwords");
  writeFileSync(secrets, readFileSync(secrets, "utf8").split("\n").filter((l) => !l.startsWith(`${who}\t`)).join("\n"));
  const list = join(site.home, "gate/people.json");
  const people = JSON.parse(readFileSync(list, "utf8")).map((p: { id: string }) => (p.id === who ? { ...p, mail: "", checked: false } : p));
  writeFileSync(list, JSON.stringify(people));
}

test("someone new reads what it is, and goes in from there", async ({ browser, site }) => {
  const page = await (await browser.newContext({ locale: "tr-TR", viewport: { width: 1280, height: 800 } })).newPage();
  const wrong: string[] = [];
  page.on("pageerror", (e) => wrong.push(String(e)));
  await page.goto(site.url);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Tiyatro oyunu yazmak için.");
  await expect(page.getByRole("link", { name: "Hesap aç" })).toBeInViewport({ ratio: 1 });

  // The play beside it is written and goes on to its cards by itself.
  const state = (name: string) => page.getByRole("button", { name, exact: true });
  await expect(state("Yaz")).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".written.settled")).toContainText("Hepsi kâğıtta.", { timeout: 10_000 });
  await expect(state("Diz")).toHaveAttribute("aria-pressed", "true", { timeout: 15_000 });

  // One chosen stays; the words are all there, and a card goes where it is put.
  await state("Ölç").click();
  await expect(page.locator(".shares.settled")).toContainText("%43");
  await state("Diz").click();
  const card = page.getByRole("button", { name: /^2\. Köprü/ });
  await expect(page.locator(".board.settled")).toBeVisible();
  const was = (await card.boundingBox())!;
  await page.mouse.move(was.x + 40, was.y + 40);
  await page.mouse.down();
  await page.mouse.move(was.x - 20, was.y + 90, { steps: 5 });
  await page.mouse.up();
  await expect.poll(async () => Math.round((await card.boundingBox())!.x - was.x)).toBe(-60);
  await expect(state("Diz")).toHaveAttribute("aria-pressed", "true");
  await state("Oynat").click();
  await expect(state("Ölç")).toHaveAttribute("aria-pressed", "true");
  await state("Durdur").click();

  await page.getByRole("link", { name: "Sorular" }).click();
  await expect(page.getByText("Kaç para?")).toBeInViewport();
  const load = page.getByRole("link", { name: "Linux için indir" }).last();
  await load.scrollIntoViewIfNeeded();
  await load.click({ trial: true });
  await page.getByRole("link", { name: "Kaynak kodu" }).click({ trial: true });
  for (const width of [1920, 1366, 820, 390]) {
    await page.setViewportSize({ width, height: 800 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
  }
  await page.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
  await page.getByRole("link", { name: "Giriş yap" }).click();
  await expect(page).toHaveURL(/\/giris$/);
  await expect(page.getByRole("heading", { name: "Giriş yap" })).toBeVisible();
  expect(wrong).toEqual([]);
});

test("nothing to download is offered on a phone, and nothing moves unasked", async ({ browser, site }) => {
  const phone = await browser.newContext({ ...devices["Pixel 7"], locale: "tr-TR", reducedMotion: "reduce" });
  const page = await phone.newPage();
  await page.goto(site.url);
  await expect(page.getByRole("link", { name: "Hesap aç" }).first()).toBeInViewport();
  await expect(page.getByText("Tarayıcıda çalışır", { exact: false }).first()).toBeVisible();
  await expect(page.getByRole("link", { name: "indir" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Oynat" })).toBeVisible();
  await expect(page.locator(".written.settled")).toContainText("Hepsi kâğıtta.");
  await page.getByRole("button", { name: "Bas", exact: true }).click();
  await expect(page.locator(".printed.settled")).toContainText("Kar Masalı");
});

test("a password, then an address, are asked for before anything else", async ({ site }) => {
  const page = await site.enter("baran");
  // Signed in: the door's page has nothing to ask.
  await page.goto(`${site.url}/giris`);
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);

  onlyALink(site, "baran");
  await page.reload();
  const step = page.getByRole("dialog", { name: "Kendine bir parola seç" });
  await expect(step).toBeVisible();
  await expect(step.getByLabel("Kullanıcı adın")).toHaveValue("baran");
  // The page is there behind it, and out of reach.
  await expect(page.locator("#app")).toHaveAttribute("inert", "");
  await step.getByLabel("Parola", { exact: false }).first().fill("yeni bir parola");
  await step.getByLabel("Parola (yeniden)").fill("başka bir parola");
  await step.getByRole("button", { name: "Kaydet ve devam et" }).click();
  await expect(step.getByRole("alert")).toHaveText("İki parola aynı değil.");
  await step.getByLabel("Parola (yeniden)").fill("yeni bir parola");
  await step.getByRole("button", { name: "Kaydet ve devam et" }).click();

  const address = page.getByRole("dialog", { name: "E-posta adresini ekle" });
  await address.getByLabel("E-posta").fill("baran@yeni.example.com");
  await address.getByRole("button", { name: "Bağlantı gönder" }).click();
  await page.getByRole("button", { name: "Devam et" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await page.getByRole("button", { name: "Örnek oyun" }).click({ trial: true });

  // The mail is on its way: not asked again meanwhile.
  await page.reload();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const again = await page.context().newPage();
  const mail = site.mails().find((m) => m.includes("To: baran@yeni.example.com"))!;
  await again.goto(mail.match(/http:\S+\/dogrula\/\S+/)![0]);
  await expect(again.getByRole("heading", { name: "Adresin doğrulandı" })).toBeVisible();
  await again.goto(site.url);
  await expect(again.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  await expect(again.getByRole("dialog")).toHaveCount(0);

  // And the password is theirs.
  const other = await (await page.context().browser()!.newContext({ locale: "tr-TR" })).newPage();
  await other.goto(`${site.url}/giris`);
  await other.getByLabel("Kullanıcı adı ya da e-posta").fill("baran");
  await other.getByLabel("Parola", { exact: true }).fill("yeni bir parola");
  await other.getByRole("button", { name: "Gir", exact: true }).click();
  await expect(other.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
});

test("back from Google, the play one was going to is there", async ({ site }) => {
  const play = site.play("cem", "Kar Masalı");
  const page = await site.enter("cem");
  // Google itself isn't here: the site says it has it, and the trip there and
  // back is one page load.
  let bound = false;
  await page.route("**/api/hesap", async (route) => {
    const r = await route.fetch();
    await route.fulfill({ response: r, json: { ...(await r.json()), google: true, checked: bound } });
  });
  await page.route("**/api/hesap/google", (route) => {
    bound = true;
    return route.fulfill({ json: { to: `${site.url}/` } });
  });
  await page.evaluate((p) => sessionStorage.setItem("dactile-open", p), play);
  await page.reload();
  const step = page.getByRole("dialog", { name: "Google hesabını bağla" });
  await expect(step.getByRole("button", { name: "Google kullanmıyorum, e-posta ekleyeyim" })).toBeVisible();
  await step.getByRole("button", { name: "Google hesabımı bağla" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(page.locator(".cm-content")).toContainText("Kapıyı kim açık bıraktı?");
});
