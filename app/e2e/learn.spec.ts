// Someone who knows none of the marks: the rehearsal with the mouse and plain
// words, what it does for who is stuck, and the first play of their own.

import { expect, test } from "./site";
import type { Page } from "@playwright/test";

const sheet = (page: Page) => page.locator(".cm-content");
const asked = (page: Page) => page.locator(".cm-asked");
const bar = (page: Page) => page.getByRole("toolbar", { name: "Yazı çubuğu" });
const press = (page: Page, name: string) => bar(page).getByRole("button", { name, exact: true }).click();
const shot = (page: Page, name: string) => (process.env.RESIM ? page.screenshot({ path: `${process.env.RESIM}/${name}.png` }) : undefined);
const LONG = { timeout: 30_000 };

for (const finger of [false, true])
test(`the rehearsal is played with ${finger ? "a finger" : "the mouse"} and plain words`, async ({ site, browser }) => {
  let page = await site.enter("ada");
  if (finger) {
    const storageState = await page.context().storageState();
    page = await (await browser.newContext({ locale: "tr-TR", viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true, storageState })).newPage();
    await page.goto(site.url);
  }
  const bas = finger ? "dokun" : "bas";
  await page.getByRole("button", { name: "Üç dakikada öğren" }).click();
  const on = () => asked(page).getByRole("button", { name: "devam et" }).click();

  await expect(asked(page)).toContainText("Baran konuşacak", LONG);
  await page.keyboard.type("Buradayım, geç kaldım.");
  await on();

  await expect(asked(page)).toContainText(`Aşağıdan Cem'e ${bas}`, LONG);
  await press(page, "CEM");
  await expect(asked(page)).toContainText("Işıkçı Cem bu");
  await page.keyboard.type("Merdiven bendeydi.");
  await on();

  // Written before the button is pressed, it is what the button says.
  await expect(asked(page)).toContainText("hareket", LONG);
  await page.keyboard.type("Baran kapıyı zorlar.");
  await expect(asked(page)).toContainText("yazdığın söz değil, hareket olur");
  await shot(page, `egitim-hareket-${finger}`);
  await press(page, "Yönerge");
  await expect(page.locator(".cm-d-direction", { hasText: "Baran kapıyı" })).toHaveText("(Baran kapıyı zorlar.)");
  await on();

  await expect(asked(page)).toContainText(`Aşağıdan Sahne'ye ${bas}`, LONG);
  await press(page, "Sahne");
  await expect(asked(page)).toContainText("Burası neresi?");
  await page.keyboard.type("deniz kıyısı");
  await on();

  await expect(asked(page)).toContainText("nasıl söylüyor", LONG);
  await shot(page, `egitim-nasil-${finger}`);
  await press(page, "Yönerge");
  await page.keyboard.type("gülerek");
  await asked(page).getByRole("button", { name: "Şimdi sözünü yaz" }).click();
  await page.keyboard.type("Ayağım ıslandı.");
  await on();
  await expect(sheet(page).getByText("Gördün mü, gülerek dedi.")).toBeVisible(LONG);
  await expect(asked(page)).toContainText("Bitti", LONG);
  await expect(sheet(page)).toContainText("BARAN: (gülerek) Ayağım ıslandı.");
});

test("who is stuck is told what went wrong, and it is done for them", async ({ site }) => {
  const page = await site.enter("ada");
  await page.getByRole("button", { name: "Üç dakikada öğren" }).click();
  const help = asked(page).getByRole("button", { name: "Benim yerime yap" });

  // Nothing at all is written.
  await expect(asked(page)).toContainText("Baran konuşacak", LONG);
  await expect(help).toHaveCount(0);
  await help.click(LONG);
  await expect(sheet(page)).toContainText("Buradayım. Geç kaldım", LONG);

  // Somebody else's words, twice.
  await expect(asked(page)).toContainText("Aşağıdan Cem'e bas", LONG);
  await page.keyboard.type("Ben miyim?");
  await page.keyboard.press("Enter");
  await expect(help).toHaveCount(0);
  await press(page, "BARAN");
  await page.keyboard.type("Yine ben.");
  await help.click();
  await expect(sheet(page)).toContainText("Merdiven bendeydi.", LONG);

  // A speech where something is to be done.
  await expect(asked(page)).toContainText("hareket", LONG);
  await press(page, "BARAN");
  await page.keyboard.type("Kapıyı zorluyorum.");
  await expect(asked(page)).toContainText("Bu bir söz oldu");
  await shot(page, "egitim-yanlis");

  // Out of it, whenever they like: what is written stays, nothing more is asked.
  await bar(page).getByRole("button", { name: "Eğitimi bırak" }).click();
  await page.getByRole("button", { name: /Prova/ }).first().click();
  await expect(sheet(page)).toContainText("Kapıyı zorluyorum.");
  await expect(asked(page)).toHaveCount(0);
});

test("the first play of one's own is asked for a part at a time", async ({ site }) => {
  const page = await site.enter("ada");
  await page.getByRole("button", { name: "Yeni bir oyuna başla" }).click();
  await expect(asked(page)).toContainText("Oyununun adı ne?");
  await shot(page, "oyunum-ad");
  await page.keyboard.type("Kar Masalı");
  await page.keyboard.press("Enter");
  await expect(asked(page)).toContainText("Yazan sensin");
  await page.keyboard.type("Örnek Yazar");
  await page.keyboard.press("Enter");
  await expect(asked(page)).toContainText("Oyununda kim var?");
  await page.keyboard.type("Deniz");
  await page.keyboard.press("Enter");
  await expect(asked(page)).toContainText("Bir ad daha yaz");
  await shot(page, "oyunum-kisi");
  await page.keyboard.type("Ece");
  await page.keyboard.press("Enter");
  await asked(page).getByRole("button", { name: "sahneye geç" }).click();
  await expect(asked(page)).toContainText("İlk sahne nerede");
  await page.keyboard.type("Mutfak, gece");
  await page.keyboard.press("Enter");
  await expect(asked(page)).toContainText("Kim konuşuyor?");
  await shot(page, "oyunum-soz");
  await bar(page).getByRole("button", { name: /^Deniz$/i }).click();
  await page.keyboard.type("Uyumadın mı?");
  await page.keyboard.press("Enter");
  await expect(asked(page)).toContainText("İşte oyunun başladı");
  await page.keyboard.type("Sen uyudun mu?");
  await asked(page).getByRole("button", { name: "Tamam" }).click();
  await expect(asked(page)).toHaveCount(0);
  await expect(sheet(page)).toContainText(/Deniz: Uyumadın mı\?/i);
  await expect(sheet(page)).toContainText(/Ece: Sen uyudun mu\?/i);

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

  // With a play of their own, the next one is a blank page.
  await page.locator("header .play").click();
  await page.getByRole("button", { name: "Yeni bir oyuna başla" }).click();
  await expect(sheet(page)).toBeFocused();
  await expect(asked(page)).toHaveCount(0);
});
