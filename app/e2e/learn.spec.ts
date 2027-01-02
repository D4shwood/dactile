// Someone new, in the first play of their own: the boxes that say what to
// write, what they do for who is stuck, and the parts of the screen.

import { expect, test } from "./site";
import type { Page } from "@playwright/test";

const sheet = (page: Page) => page.locator(".cm-content");
const asked = (page: Page) => page.locator(".cm-asked");
const spot = (page: Page) => page.locator(".coach.spot");
const bar = (page: Page) => page.getByRole("toolbar", { name: "Yazı çubuğu" });
const press = (page: Page, name: string) => bar(page).getByRole("button", { name, exact: true }).click();
const shot = (page: Page, name: string) => (process.env.RESIM ? page.screenshot({ path: `${process.env.RESIM}/${name}.png` }) : undefined);

/// Around the screen, a part at a time, to the last.
async function around(page: Page, parts: string[], name: string) {
  for (const [i, part] of parts.entries()) {
    await expect(spot(page)).toContainText(`${i + 1} / ${parts.length}`);
    await expect(spot(page)).toContainText(part);
    // The box is on the screen whole, and points at something.
    const box = (await spot(page).boundingBox())!;
    const { width, height } = page.viewportSize()!;
    expect(box.x >= 0 && box.y >= 0 && box.x + box.width <= width && box.y + box.height <= height).toBe(true);
    await shot(page, `${name}-${i + 1}`);
    await spot(page).getByRole("button", { name: i < parts.length - 1 ? "Devam" : "Tamam, yazıyorum" }).click();
  }
  await expect(spot(page)).toHaveCount(0);
  await expect(sheet(page)).toBeFocused();
}

test("the first play of one's own is asked for a part at a time, then the screen is shown", async ({ site }) => {
  const page = await site.enter("ada");
  await shot(page, "ilk-ekran");
  await page.getByRole("button", { name: "Yazmaya başla" }).click();
  await expect(asked(page)).toContainText("Oyununun adı ne?");
  await expect(asked(page)).toContainText("1 / 6");
  await shot(page, "oyunum-ad");
  const type = (words: string) => page.keyboard.type(words);
  const enter = () => page.keyboard.press("Enter");
  await type("Kar Masalı");
  await enter();
  await expect(asked(page)).toContainText("Bildiğin gibi yaz");
  await shot(page, "oyunum-sahne");
  await type("Sahne 1");
  await enter();
  await expect(asked(page)).toContainText("Burası neresi?");
  await type("Mutfak, gece");
  await enter();
  await expect(asked(page)).toContainText("Kim konuşuyor?");
  await type("Deniz: Uyumadın mı?");
  await shot(page, "oyunum-soz");
  await enter();
  await expect(asked(page)).toContainText("Kim cevap veriyor?");
  await type("Ece: Sen uyudun mu?");
  await enter();
  await expect(asked(page)).toContainText("Parantez içinde");
  await shot(page, "oyunum-yonerge");
  await type("(Kapı çalar.)");
  await enter();
  await expect(asked(page)).toHaveCount(0);
  // The screen is shown once they rest, and what is written goes on the page.
  await type("Ece: Kim ki bu saatte?");
  await expect(spot(page)).toBeVisible();
  await type(" Açma!");
  await expect(sheet(page)).toContainText("ECE: Kim ki bu saatte? Açma!");
  await page.getByRole("button", { name: "Pano", exact: true }).click();
  await expect(spot(page)).toBeHidden();
  await page.getByRole("button", { name: "Metin", exact: true }).click();
  await expect(spot(page)).toBeVisible();
  await around(page, ["basabilirsin", "Sahnelerin", "kişilerin", "kâğıttaki", "bağlantı", "oyunlarına"], "tur");
  await expect(sheet(page)).toContainText("DENİZ: Uyumadın mı?");
  await expect(sheet(page)).toContainText("ECE: Sen uyudun mu?");
  await expect(page.locator(".cm-d-direction", { hasText: "Kapı çalar" })).toHaveText("(Kapı çalar.)");

  // The bar closes with one click and stays closed; the settings bring it back.
  await press(page, "Kapat");
  await expect(bar(page)).toHaveCount(0);
  await page.locator("header .play").click();
  await page.getByRole("button", { name: /Kar Masalı/ }).first().click();
  await expect(sheet(page)).toContainText("Uyumadın mı?");
  await expect(asked(page)).toHaveCount(0);
  await expect(bar(page)).toHaveCount(0);
  await page.locator("header .play").click();
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await page.getByRole("group", { name: "Yazı düğmeleri" }).getByRole("button", { name: "Göster" }).click();
  await page.getByRole("button", { name: "Oyunlar", exact: true }).click();
  await page.getByRole("button", { name: /Kar Masalı/ }).first().click();
  await expect(bar(page)).toBeVisible();

  // With a play of their own, the next one is a blank page; asked for, the
  // boxes come back.
  await page.locator("header .play").click();
  await page.getByRole("button", { name: "Yeni bir oyuna başla" }).click();
  await expect(sheet(page)).toBeFocused();
  await expect(asked(page)).toHaveCount(0);
  await page.locator("header .play").click();
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await page.getByRole("button", { name: "Yol göstererek yeni oyun aç" }).click();
  await expect(asked(page)).toContainText("Oyununun adı ne?");
  await asked(page).getByRole("button", { name: "Atla" }).click();
  await expect(asked(page)).toHaveCount(0);
  await expect(spot(page)).toHaveCount(0);
  await expect(sheet(page)).toBeFocused();
});

test("who writes nothing has it written for them, to the end, with a finger", async ({ site, browser }) => {
  test.setTimeout(150_000);
  const storageState = await (await site.enter("ada")).context().storageState();
  const page = await (await browser.newContext({ locale: "tr-TR", viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true, storageState })).newPage();
  await page.goto(site.url);
  await expect(page.getByRole("button", { name: "Yazmaya başla" })).toBeVisible();
  await shot(page, "ilk-ekran-telefon");
  await page.getByRole("button", { name: "Yazmaya başla" }).tap();
  const help = asked(page).getByRole("button", { name: "Benim yerime yaz" });
  for (const [i, words] of ["Oyununun adı ne?", "Bildiğin gibi yaz", "Burası neresi?", "Kim konuşuyor?", "Kim cevap veriyor?", "Parantez içinde"].entries()) {
    await expect(asked(page)).toContainText(words);
    await expect(help).toHaveCount(0);
    if (i === 3) await shot(page, "oyunum-telefon");
    await help.tap({ timeout: 20_000 });
  }
  for (const words of ["Kar Masalı", "Mutfak, gece", "DENİZ: Uyumadın mı?", "ECE: Sen uyudun mu?", "(Kapı çalar.)"]) await expect(sheet(page)).toContainText(words);
  await expect(spot(page)).toBeVisible();
  const parts = Number((await spot(page).locator("small").textContent())!.split("/")[1]);
  for (let i = 1; i <= parts; i++) {
    await expect(spot(page)).toContainText(`${i} / ${parts}`);
    const box = (await spot(page).boundingBox())!;
    expect(box.x >= 0 && box.y >= 0 && box.x + box.width <= 390 && box.y + box.height <= 780).toBe(true);
    await shot(page, `tur-telefon-${i}`);
    await spot(page).getByRole("button").first().tap();
  }
  await expect(spot(page)).toHaveCount(0);
});
