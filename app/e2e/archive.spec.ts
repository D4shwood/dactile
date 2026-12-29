// The archive: a play off the list, back from it, and gone for good.

import { existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect, sheet, test } from "./site";

test("a play is archived, brought back, and erased", async ({ site }) => {
  const file = site.play("ada", "kar-masali", undefined, true);
  site.play("ada", "yol", undefined, true);
  const page = await site.enter("ada");
  await page.reload();
  const play = page.locator(`[data-play="${file}"]`);
  const home = page.getByRole("navigation", { name: "Dactile" }).getByRole("button", { name: "Oyunlar", exact: true });
  const shelf = page.getByRole("button", { name: /^Arşiv \(\d+\)$/ });
  await expect(play).toBeVisible();
  await expect(shelf).toHaveCount(0);

  const archive = async () => {
    await play.getByRole("button").or(play).last().click({ button: "right" });
    await page.getByRole("menuitem", { name: "Arşivle", exact: true }).click();
    await page.getByRole("button", { name: "Arşivle", exact: true }).click();
    await expect(play).toHaveCount(0);
  };
  await archive();
  expect(existsSync(file)).toBe(false);
  // At once, from the notice.
  await page.getByRole("button", { name: "Geri al", exact: true }).click();
  await expect(play).toBeVisible();
  expect(existsSync(file)).toBe(true);
  await expect(shelf).toHaveCount(0);

  // Later, from the archive.
  await archive();
  await shelf.click();
  const row = page.locator("[data-archived]");
  await expect(row).toHaveCount(1);
  await row.getByRole("button", { name: "Geri al" }).click();
  await expect(page.getByText("Arşivde oyun yok.")).toBeVisible();
  await home.click();
  await expect(play).toBeVisible();

  // For good: asked first, and nothing of it is left.
  await archive();
  await shelf.click();
  await row.getByRole("button", { name: "Kalıcı sil" }).click();
  await expect(page.getByText("Şifreli yedeklerde bir kopyası kalabilir.")).toBeVisible();
  await page.getByRole("button", { name: "Vazgeç" }).click();
  await expect(row).toHaveCount(1);
  await row.getByRole("button", { name: "Kalıcı sil" }).click();
  await page.getByRole("button", { name: "Kalıcı sil" }).last().click();
  await expect(row).toHaveCount(0);
  const plays = dirname(dirname(file));
  expect(existsSync(file) || readdirSync(join(plays, ".arsiv")).length > 0).toBe(false);
  await page.reload();
  await expect(page.locator("[data-play]").first()).toBeVisible();
  await expect(play).toHaveCount(0);
  await expect(sheet(page)).toHaveCount(0);
});
