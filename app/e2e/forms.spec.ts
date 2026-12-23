// What is typed for a field goes into the field, not into the play under it.

import { clickIn, expect, onDisk, sheet, test } from "./site";

test("a scene's summary, asked for from the play, has the keyboard", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  const before = onDisk(path);
  await page.keyboard.press("Alt+e");
  const field = page.getByPlaceholder("Ne olur bu sahnede?");
  await expect(field).toBeFocused();
  await page.keyboard.type("Kapı açık kalır.");
  await expect(field).toHaveValue("Kapı açık kalır.");
  await page.locator("form").getByRole("button", { name: "Kaydet" }).click();
  await expect(page.locator(".cm-summary")).toHaveText("Kapı açık kalır.");
  await expect(sheet(page).getByText("Kapıyı kim açık bıraktı?")).toBeVisible();
  // In the play, only the mark that ties the summary to its scene.
  await page.keyboard.press("Control+s");
  await expect(page.getByText("Kaydedildi", { exact: false }).first()).toBeVisible();
  expect(onDisk(path).replace(/ %@k\d+$/m, "")).toBe(before);
});

test("a note asked for from the play has the keyboard", async ({ site }) => {
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  await page.keyboard.press("Alt+n");
  await expect(page.getByPlaceholder("“alıntı” ve not")).toBeFocused();
});
