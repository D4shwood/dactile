// A play shared: its link opened by someone with no account, who then opens
// one on the same page; and a play shared with someone by name.

import type { Browser, Page } from "@playwright/test";
import { expect, sheet, type Site, test, writeUnder } from "./site";

/// Ada's own play, open on her page in the new format.
async function adas(site: Site): Promise<Page> {
  site.play("ada", "kar-masali", undefined, true);
  const ada = await site.enter("ada");
  await ada.reload();
  await ada.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await ada.getByRole("button", { name: "Çevir", exact: true }).click();
  await expect(sheet(ada)).toContainText("Kapıyı kim açık bıraktı?");
  return ada;
}

const share = (page: Page) => page.getByRole("dialog", { name: "Paylaş" });

/// Someone who isn't signed in here.
async function stranger(browser: Browser, url: string): Promise<Page> {
  const page = await (await browser.newContext({ locale: "tr-TR", viewport: { width: 1400, height: 860 } })).newPage();
  await page.goto(url);
  return page;
}

test("whoever has the link reads it live, and opens an account to write", async ({ site, browser }) => {
  const ada = await adas(site);
  await ada.getByRole("button", { name: "Paylaş", exact: true }).click();
  await share(ada).getByLabel("Linkle kim girer").selectOption("writer");
  // Moved, opened again live, and the window with it.
  const box = share(ada).getByLabel("Oyunun linki");
  await expect(box).toHaveValue(/\/p\/[0-9a-f]+$/);
  await expect(ada.locator("footer.status")).toContainText("canlı");
  const link = await box.inputValue();
  await share(ada).getByRole("button", { name: "Kapat" }).click();

  const guest = await stranger(browser, link);
  await expect(sheet(guest)).toContainText("Kapıyı kim açık bıraktı?");
  await writeUnder(ada, "Rüzgâr açtı, kar getirdi.", "Demek kar da geldi.");
  await expect(sheet(guest)).toContainText("Demek kar da geldi.");
  // An animal to each other, and no name.
  await expect(guest.locator("header .who")).toHaveText(/^\S+ \S+, \S+ \S+$/);
  await expect(guest.locator("body")).not.toContainText("Yıldız");

  await guest.getByRole("button", { name: "Yazmak istiyorum" }).click();
  await guest.getByLabel("Kullanıcı adı").fill("deniz");
  await guest.getByLabel("Görünen ad").fill("Deniz Er");
  await guest.getByLabel("E-posta").fill("deniz@ornek.com");
  await guest.locator("input[autocomplete=new-password]").first().fill("uzun bir parola");
  await guest.getByLabel("Parola (yeniden)").fill("uzun bir parola");
  await guest.getByRole("checkbox").check();
  await guest.getByRole("button", { name: "Hesabı aç" }).click();
  await expect(guest.locator("footer.status")).toContainText("canlı");
  await writeUnder(guest, "Demek kar da geldi.", "Hoş geldi.");
  await expect(sheet(ada)).toContainText("Hoş geldi.");

  // Closed, it lets no one else in; Deniz stays.
  await ada.getByRole("button", { name: "Paylaş", exact: true }).click();
  await expect(share(ada)).toContainText("hesabını kendi açtı");
  const other = await stranger(browser, link);
  await expect(sheet(other)).toBeVisible();
  await share(ada).getByLabel("Linkle kim girer").selectOption("");
  await expect(other.getByRole("heading", { name: "Bu oyun açılmıyor" })).toBeVisible();
  await expect(guest.locator("footer.status")).toContainText("canlı");
});

test("a play shared with someone by name is among those shared with them", async ({ site }) => {
  const ada = await adas(site);
  await ada.getByRole("button", { name: "Paylaş", exact: true }).click();
  await share(ada).getByLabel("Kullanıcı adı ya da e-posta").fill("baran");
  await share(ada).getByLabel("Ne yapar").selectOption("viewer");
  await share(ada).getByRole("button", { name: "Ekle" }).click();
  await expect(share(ada).getByLabel("Baran Deniz: ne yapar")).toHaveValue("viewer");
  await share(ada).getByLabel("Kullanıcı adı ya da e-posta").fill("yok-boyle-biri");
  await share(ada).getByRole("button", { name: "Ekle" }).click();
  await expect(share(ada).getByRole("alert")).toContainText("bulunamadı");

  const baran = await site.enter("baran");
  await baran.getByRole("button", { name: /Kar Masalı.*Oku/ }).click();
  await expect(baran.locator("footer.status")).toContainText("canlı");
  await baran.getByRole("button", { name: /^Notlar/ }).click();
  await expect(baran.getByRole("button", { name: "Yeni not" })).toHaveCount(0);
  await baran.goto(site.url);
  await expect(baran.getByRole("button", { name: "Benimle paylaşılanlar" })).toBeVisible();

  // Ada's stays where it was, among her own.
  await ada.goto(site.url);
  await expect(ada.getByText("paylaşılıyor").first()).toBeVisible();
});
