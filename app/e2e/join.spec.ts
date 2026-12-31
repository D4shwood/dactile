// An account of one's own: asked for on the door, opened from the mail.

import { expect, test } from "./site";

test("someone with no invitation opens an account from the mail", async ({ browser, site }) => {
  const page = await (await browser.newContext({ locale: "tr-TR", viewport: { width: 1100, height: 760 } })).newPage();
  await page.goto(site.url);
  await page.getByRole("button", { name: "Hesap aç" }).click();
  await expect(page).toHaveURL(/\/kayit$/);
  await page.getByLabel("E-posta").fill("deniz@example.com");
  await page.getByRole("button", { name: "Bağlantı gönder" }).click();
  await expect(page.getByText("deniz@example.com adresine bir bağlantı gönderdik")).toBeVisible();

  const mail = site.mails().find((m) => m.includes("To: deniz@example.com"))!;
  await page.goto(mail.match(/http:\S+\/davet\/\S+/)![0]);
  await expect(page.getByText("deniz@example.com adresiyle hesabını aç")).toBeVisible();
  // The address is settled: it isn't asked again.
  await expect(page.getByLabel("E-posta")).toHaveCount(0);
  await page.getByLabel("Kullanıcı adı").fill("deniz");
  await page.getByLabel("Görünen ad").fill("Deniz Ak");
  await page.getByLabel("Parola", { exact: false }).first().fill("deniz için parola");
  await page.getByLabel("Parola (yeniden)").fill("deniz için parola");
  // The browser itself asks for the box to be ticked.
  await page.getByRole("button", { name: "Hesabı aç" }).click();
  await expect(page.getByRole("checkbox")).toBeFocused();
  const [text] = await Promise.all([
    page.context().waitForEvent("page"),
    page.getByRole("link", { name: "kullanım koşullarını" }).click(),
  ]);
  await expect(text.getByRole("heading", { name: "Kullanım" })).toHaveAttribute("id", "kullanim");
  await expect(text.locator("b")).toHaveText("Neyi saklıyoruz.");
  await expect(text.getByText("15 Ocak 2027 gününden beri geçerli.")).toBeVisible();
  await text.close();
  await page.getByRole("checkbox").check();
  await page.getByRole("button", { name: "Hesabı aç" }).click();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
});
