// A play brought in from Word or a PDF, a question at a time, on the samples
// it is learnt with.

import { expect, test } from "./site";
import type { Page } from "@playwright/test";

const shot = (page: Page, name: string) => (process.env.RESIM ? page.screenshot({ path: `${process.env.RESIM}/${name}.png` }) : undefined);

for (const phone of [false, true])
test(`a Word file is brought in by answering what is asked${phone ? ", on a phone" : ""}`, async ({ site }) => {
  const page = await site.enter("ada");
  if (phone) await page.setViewportSize({ width: 390, height: 780 });
  const press = (name: string) => page.getByRole("button", { name, exact: true }).click();
  const asks = (words: string) => expect(page.getByRole("heading", { name: words })).toBeVisible();
  await shot(page, `getir-ilk-${phone}`);
  await press("örnek Word");
  await asks("SES bir kişi mi?");
  await shot(page, `getir-kisi-${phone}`);
  await press("Kişi değil");
  await asks("NIL ile NİL aynı kişi mi?");
  await press("Aynı kişi");
  await asks("Oyunda bunlar konuşuyor. Doğru mu?");
  await shot(page, `getir-kisiler-${phone}`);
  await press("Evet, doğru");
  await asks("Oyunun böyle olacak.");
  await shot(page, `getir-son-${phone}`);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await press("Oyunu oluştur");
  const sheet = page.locator(".cm-content");
  await expect(sheet).toContainText("NİL: Al işte. Şimdi de mi duymadın?");
  await expect(sheet).toContainText("Değirmenin içi. Gece");
  await expect(page.locator(".cm-d-person")).toHaveText(["NİL", "KEREM"]);
  await shot(page, `getir-oyun-${phone}`);
});

test("a PDF's foreword stays out, and the start is put right with a click", async ({ site }) => {
  const page = await site.enter("ada");
  const press = (name: string) => page.getByRole("button", { name, exact: true }).click();
  await press("örnek PDF");
  await expect(page.getByRole("heading", { name: "RİZA ile RIZA aynı kişi mi?" })).toBeVisible();
  await press("Aynı kişi");
  await press("Evet, doğru");
  await expect(page.getByRole("heading", { name: "Oyun boyalı satırda mı başlıyor?" })).toBeVisible();
  await expect(page.locator(".para.on")).toHaveText("SAHNE 1");
  await shot(page, "getir-baslangic");
  // Put wrong, and right again.
  await page.locator(".para", { hasText: "Oynayacak olanlara" }).click();
  await press("Burada başlıyor");
  await expect(page.getByRole("heading", { name: "Oyunun böyle olacak." })).toBeVisible();
  await press("Geri");
  await expect(page.locator(".para.on")).toHaveText("SAHNE 1");
  await press("Evet, burada");
  await expect(page.locator(".shows")).not.toContainText("Oynayacak olanlara");
  // The name is a while on its way: the play waits for it.
  await page.route(/import_edit/, async (r) => (await new Promise((done) => setTimeout(done, 1500)), r.continue()));
  await page.getByLabel("Oyunun adı").fill("Şemsiye");
  await press("Oyunu oluştur");
  await expect(page.locator(".cm-d-title")).toHaveText("Şemsiye");
  await expect(page.locator(".cm-content")).toContainText("LEYLA: Sizin mi?");
  await expect(page.locator(".cm-content")).not.toContainText("yaz akşamı");

  // And from the settings, once there are plays.
  await page.locator("header .play").click();
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await press("Örnek Word'ü getir");
  await expect(page.getByRole("heading", { name: "SES bir kişi mi?" })).toBeVisible();
});
