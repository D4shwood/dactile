// The site's first page, the way in from it, and what an account lacks asked
// for over whatever page its person came to.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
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
  await page.goto(site.url);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Tiyatro oyunu yazmak için");
  await expect(page.getByRole("link", { name: "Hesap aç" })).toBeInViewport({ ratio: 1 });

  // In at the door: the scene there is one's own to go on with.
  await page.getByRole("link", { name: "Neler yapar" }).click();
  await page.getByPlaceholder("Sıra sende").fill("Belki de biri gelsin istedim.");
  await page.keyboard.press("Enter");
  await expect(page.getByLabel("ADA konuşuyor").last()).toBeFocused();
  await page.keyboard.type("Kim gelecekti ki bu havada, bu saatte, bu değirmene?");
  // The shares below go with it: 41 of the 116 words.
  const share = page.locator("#kadro .share").first();
  await share.scrollIntoViewIfNeeded();
  await expect(share).toHaveText("%35");

  const card = page.getByRole("button", { name: "Köprü — Gece" });
  await card.scrollIntoViewIfNeeded();
  const was = (await card.boundingBox())!;
  await page.mouse.move(was.x + 40, was.y + 40);
  await page.mouse.down();
  await page.mouse.move(was.x + 100, was.y + 90, { steps: 5 });
  await page.mouse.up();
  await expect.poll(async () => Math.round((await card.boundingBox())!.x - was.x)).toBe(60);

  await page.evaluate(() => scrollTo({ top: document.body.scrollHeight, behavior: "instant" }));
  await expect(page.getByRole("link", { name: "Linux ve Windows için indir" })).toBeInViewport();
  await page.getByRole("link", { name: "Kaynak kodu" }).click({ trial: true });
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 800 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
  }
  await page.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
  await page.getByRole("link", { name: "Giriş yap" }).click();
  await expect(page).toHaveURL(/\/giris$/);
  await expect(page.getByRole("heading", { name: "Giriş yap" })).toBeVisible();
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
