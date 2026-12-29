// An old play, asked once for the new format, and the old file beside it.

import { expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { clickIn, PLAY, sheet, test } from "./site";

const resume = { name: /Kar Masalı.*Yazmaya devam/ };
const inFile = (path: string) => (existsSync(path) ? execFileSync("unzip", ["-p", path, "play.txt"]).toString() : "");

test("an old play is asked once for the new format, and the old file stays", async ({ site }) => {
  const path = site.play("ada", "kar", PLAY, true);
  writeFileSync(path.replace(/\.tex$/, ".notlar.md"), "- [ ] 3 · **Deniz** · Burası kısalsın\n");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await expect(page.getByText("Yeni biçime çevireyim mi?")).toBeVisible();
  await page.getByRole("button", { name: "Çevir", exact: true }).click();
  await expect(page.getByText(/Oyun yeni biçimde/)).toBeVisible();
  await expect(sheet(page)).toContainText("ADA");
  const made = path.replace(/\.tex$/, ".dakt");
  expect(inFile(made)).toContain("Kar Masalı");
  expect(inFile(made)).not.toContain("\\");
  expect(readFileSync(path, "utf8")).toBe(PLAY);
  expect(execFileSync("unzip", ["-p", made, "notes.md"]).toString()).toContain("Burası kısalsın");

  // Home again: one play, not two, and it opens without a question.
  await page.getByTitle("Bütün oyunlar").click();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  await page.getByRole("button", resume).click();
  await expect(sheet(page)).toContainText("ADA");
  await expect(page.getByText("Yeni biçime çevireyim mi?")).toHaveCount(0);
});

test("a play kept old isn't asked about again, and the menu still converts it", async ({ site }) => {
  const path = site.play("ada", "kar", PLAY, true);
  const page = await site.enter("ada");
  const open = () => page.getByRole("button", resume).click();
  await open();
  await page.getByRole("button", { name: "Eski kalsın" }).click();
  await expect(sheet(page)).toContainText("ADA");
  expect(existsSync(path.replace(/\.tex$/, ".dakt"))).toBe(false);
  await page.getByTitle("Bütün oyunlar").click();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  await open();
  await expect(sheet(page)).toContainText("ADA");
  await expect(page.getByText("Yeni biçime çevireyim mi?")).toHaveCount(0);

  await page.keyboard.press("Control+p");
  await page.keyboard.type("yeni biçime");
  await page.keyboard.press("Enter");
  await expect(page.getByText(/Oyun yeni biçimde/)).toBeVisible();
  expect(inFile(path.replace(/\.tex$/, ".dakt"))).toContain("ADA");
});

test("what is typed right after Ctrl+P goes to the search, not into the play", async ({ site }) => {
  const path = site.play("ada", "kar", PLAY);
  const page = await site.enter("ada");
  // A slow machine: the next frame is long in coming.
  await page.evaluate(() => {
    const frame = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (f) => (setTimeout(() => frame(f), 400), 0);
  });
  await page.getByRole("button", resume).click();
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  await page.keyboard.press("Control+p");
  await page.keyboard.type("yeni");
  await expect(page.getByPlaceholder("Komut ara")).toHaveValue("yeni");
  expect(readFileSync(path, "utf8")).toBe(PLAY);
  await expect(sheet(page)).toContainText("Kapıyı kim açık bıraktı?");
});
