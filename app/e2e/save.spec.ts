// What is written stays written.

import { clickIn, expect, onDisk, PLAY, sheet, test, writeUnder } from "./site";

const resume = { name: /Kar Masalı.*Yazmaya devam/ };

test("a line written and saved is there when the play is opened again", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await writeUnder(page, "Kapıyı kim açık bıraktı?", "Şu ışığı söndür, üşüyorum.");
  await page.keyboard.press("Control+s");
  await expect(page.getByText("Kaydedildi", { exact: false }).first()).toBeVisible();

  // The line went in, and nothing else changed.
  const line = "\\ad Kapıyı kim açık bıraktı?\n";
  expect(onDisk(path)).toBe(PLAY.replace(line, `${line}\\ba Şu ışığı söndür, üşüyorum.\n`));

  await page.reload();
  await page.getByRole("button", resume).click();
  await expect(sheet(page)).toContainText("Şu ışığı söndür, üşüyorum.");
});

test("leaving the play saves it without being asked", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await writeUnder(page, "Rüzgâr açtı, kar getirdi.", "Kapat öyleyse.");
  await page.getByRole("button", { name: "⌂" }).click();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  expect(onDisk(path)).toContain("\\ad Kapat öyleyse.\n");
});

test("End goes to the end of its own line, and Home back", async ({ site }) => {
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  // Again and again: it stays there.
  for (const k of ["End", "End", "End"]) await page.keyboard.press(k);
  await page.keyboard.type(" Söyle!");
  await expect(sheet(page).getByText("Kapıyı kim açık bıraktı? Söyle!")).toBeVisible();
  for (const k of ["Home", "Home"]) await page.keyboard.press(k);
  await page.keyboard.press("Shift+End");
  expect(await page.evaluate(() => getSelection()!.toString())).toContain("Söyle!");
  expect(await page.evaluate(() => getSelection()!.toString())).not.toContain("Rüzgâr");
});
