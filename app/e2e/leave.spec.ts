// An account closed: the copy first, then thirty days, and the way back.

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "./site";

test("one's account is erased only after a copy, and can be kept", async ({ browser, site }) => {
  site.play("baran", "Kar Masalı");
  // Baran has an address, for the mail about it.
  const list = join(site.home, "gate/people.json");
  const people = JSON.parse(readFileSync(list, "utf8")) as { id: string; mail: string; checked: boolean }[];
  Object.assign(people.find((p) => p.id === "baran")!, { mail: "baran@example.com", checked: true });
  writeFileSync(list, JSON.stringify(people));
  const page = await site.enter("baran");
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await expect(page.getByRole("heading", { name: "Hesabım" })).toBeVisible();

  await page.getByRole("button", { name: "Hesabını sil…" }).click();
  await expect(page.getByText("Önce bütün oyunlarını indir")).toBeVisible();
  await expect(page.getByRole("button", { name: "Hesabımı 30 gün sonra sil" })).toHaveCount(0);

  const coming = page.waitForEvent("download");
  await page.getByRole("button", { name: "Bütün oyunlarını indir" }).click();
  const zip = await coming;
  expect(zip.suggestedFilename()).toBe("Dactile-baran.zip");
  expect(readFileSync((await zip.path())!).toString("latin1")).toContain("Kar Masal");

  await page.getByLabel("Parolan").fill("baran için parola");
  await page.getByRole("button", { name: "Hesabımı 30 gün sonra sil" }).click();
  await expect(page.getByText(/günü oyunlarınla birlikte silinecek/)).toBeVisible();
  if (process.env.LOOK) await page.screenshot({ path: process.env.LOOK });
  await page.getByRole("button", { name: "Silmekten vazgeç" }).click();
  await expect(page.getByText("Hesabın kalıyor.")).toBeVisible();
  await expect(page.getByText(/günü oyunlarınla birlikte silinecek/)).toHaveCount(0);

  // Once more, and back by the mail's link with no one signed in.
  await page.getByRole("button", { name: "Hesabını sil…" }).click();
  await page.getByLabel("Parolan").fill("baran için parola");
  await page.getByRole("button", { name: "Hesabımı 30 gün sonra sil" }).click();
  await expect(page.getByText(/günü oyunlarınla birlikte silinecek/)).toBeVisible();
  const links = site.mails().flatMap((m) => m.match(/http:\S+\/kal\/\S+/) ?? []);
  const door = await (await browser.newContext({ locale: "tr-TR" })).newPage();
  let stayed = false;
  // The mails have no order here; the newest one's link is the good one.
  for (const link of links) {
    await door.goto(link);
    await door.getByRole("button", { name: "Silmekten vazgeç" }).click();
    const says = door.getByRole("heading", { name: "Hesabın duruyor" }).or(door.getByRole("alert"));
    await expect(says).toBeVisible();
    stayed ||= await door.getByRole("heading", { name: "Hesabın duruyor" }).isVisible();
  }
  expect(stayed).toBe(true);
  await page.reload();
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await expect(page.getByRole("button", { name: "Hesabını sil…" })).toBeVisible();
  expect(site.blocked).toEqual([]);
});
