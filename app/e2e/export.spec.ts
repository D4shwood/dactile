// The copies a play goes out as, each opened in a tab of its own: Word, and
// PDF and Word with the notes. Read here with unzip and pdftotext.

import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import { clickIn, expect, test } from "./site";

/// Presses `name` in the ribbon and takes the file it gives to `to`.
async function exported(page: Page, name: string, to: string) {
  const asked = page.waitForRequest((r) => r.method() === "HEAD" && r.url().includes("/api/file"), { timeout: 60_000 });
  await page.getByRole("button", { name }).click();
  const r = await page.request.get((await asked).url());
  expect(r.ok()).toBe(true);
  writeFileSync(to, await r.body());
  return to;
}

const word = (f: string) =>
  execFileSync("unzip", ["-p", f, "word/*.xml"]).toString().replace(/<[^>]+>/g, "");
const pdf = (f: string) => execFileSync("pdftotext", ["-layout", f, "-"]).toString();

test("Word, and PDF and Word with notes, have the play and its note", async ({ site }, info) => {
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();

  const plain = word(await exported(page, "Word'e aktar ve aç", info.outputPath("play.docx")));
  expect(plain).toContain("Kapıyı kim açık bıraktı?");
  expect(plain).toContain("Rüzgâr açtı, kar getirdi.");

  await clickIn(page, "Rüzgâr açtı");
  await page.keyboard.press("Alt+n");
  await page.getByPlaceholder("“alıntı” ve not").fill("“Rüzgâr açtı” fısıltıyla");
  await page.getByRole("button", { name: "Ekle", exact: true }).last().click();
  await expect(page.locator("aside").getByText("fısıltıyla")).toBeVisible();

  await page.getByRole("navigation").getByRole("button", { name: "Notlar", exact: true }).click();
  const noted = word(await exported(page, "Notlu Word", info.outputPath("notes.docx")));
  expect(noted).toContain("Kapıyı kim açık bıraktı?");
  expect(noted).toContain("fısıltıyla");

  const printed = pdf(await exported(page, "Notlu PDF", info.outputPath("notes.pdf")));
  expect(printed).toContain("Kapıyı kim açık bıraktı?");
  expect(printed).toContain("fısıltıyla");
});
