// A project's play, open on two people's pages at once.

import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { clickIn, expect, onDisk, PLAY, sheet, type Site, test, writeUnder } from "./site";

/// Ada makes a project with Baran as a writer in it, written `how`: her page
/// and the folder of its plays.
async function project(site: Site, how: "Sırayla" | "Birlikte") {
  const ada = await site.enter("ada");
  await ada.getByRole("button", { name: "Projeler" }).click();
  await ada.getByLabel("Projenin adı").fill("Kış Oyunları");
  const made = ada.waitForResponse((r) => r.url().endsWith("/api/projects") && r.request().method() === "POST");
  await ada.getByRole("button", { name: "Yeni proje" }).click();
  expect((await made).ok()).toBe(true);
  await ada.getByLabel("Kişi", { exact: true }).fill("baran");
  await ada.getByLabel("Rol", { exact: true }).selectOption("writer");
  await ada.getByRole("button", { name: "Ekle", exact: true }).click();
  await expect(ada.getByLabel("Baran Deniz: rolü")).toHaveValue("writer");
  await ada.getByRole("radio", { name: how }).click();
  await expect(ada.getByRole("radio", { name: how })).toBeChecked();

  const projects: { id: string }[] = await ada.request.get(`${site.url}/api/projects`).then((r) => r.json());
  return { ada, plays: join(site.home, "projects", projects[0].id, "plays") };
}

/// Such a project's play, open to both.
async function together(site: Site, how: "Sırayla" | "Birlikte") {
  const { ada, plays } = await project(site, how);
  const dir = join(plays, "kar-masali");
  mkdirSync(dir, { recursive: true });
  const path = join(dir, "kar-masali.tex");
  writeFileSync(path, PLAY);

  const open = async (page: Page) => {
    await page.goto(site.url);
    await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
    await expect(page.locator("footer.status")).toContainText("canlı");
  };
  await open(ada);
  const baran = await site.enter("baran");
  await open(baran);
  await expect(ada.locator("footer.status")).toContainText("Baran Deniz");
  return { ada, baran, path };
}

test("a live play opens at its first scene, past the cover", async ({ site }) => {
  const { baran } = await together(site, "Birlikte");
  await expect(sheet(baran).getByText("İç, Değirmen")).toBeInViewport();
  // The cursor too: what is typed goes there, not to the play's start.
  const at = () =>
    baran.evaluate(() => {
      const n = getSelection()?.anchorNode;
      return (n instanceof Element ? n : n?.parentElement)?.closest(".cm-line")?.textContent;
    });
  await expect.poll(at).toContain("Değirmen");
});

test("a project's old play goes into the new format once the others are out", async ({ site }) => {
  const { ada, baran, path } = await together(site, "Birlikte");
  const convert = async () => {
    await clickIn(ada, "Kapıyı kim açık bıraktı?");
    await ada.keyboard.press("Control+p");
    await ada.keyboard.type("yeni biçime");
    await ada.keyboard.press("Enter");
  };
  await convert();
  await expect(ada.getByText(/Herkes çıkınca/)).toBeVisible();
  const made = path.replace(/\.tex$/, ".dakt");
  expect(existsSync(made)).toBe(false);

  await writeUnder(ada, "Kapıyı kim açık bıraktı?", "Üşüdüm.");
  await baran.getByTitle("Bütün oyunlar").click();
  await expect(ada.locator("footer.status")).not.toContainText("Baran Deniz");
  await convert();
  await expect(ada.getByText(/Oyun yeni biçimde/)).toBeVisible();
  await expect(ada.locator("footer.status")).toContainText("canlı");
  await expect(sheet(ada)).toContainText("Üşüdüm.");
  expect(execFileSync("unzip", ["-p", made, "play.txt"]).toString()).toContain("Üşüdüm.");
  expect(onDisk(path)).toContain("\\ba Üşüdüm.\n");
});

test("together: each sees what the other writes, and it is saved", async ({ site }) => {
  const { ada, baran, path } = await together(site, "Birlikte");
  await writeUnder(ada, "Kapıyı kim açık bıraktı?", "Üşüdüm.");
  await expect(sheet(baran)).toContainText("Üşüdüm.");
  await writeUnder(baran, "Rüzgâr açtı, kar getirdi.", "Çay koyayım.");
  await expect(sheet(ada)).toContainText("Çay koyayım.");
  await expect.poll(() => onDisk(path)).toContain("\\ad Çay koyayım.\n");
  expect(onDisk(path)).toContain("\\ba Üşüdüm.\n");
});

test("in turns: only the pen's holder writes, and the pen changes hands", async ({ site }) => {
  const { ada, baran } = await together(site, "Sırayla");
  await expect(baran.locator("footer.status")).toContainText("şimdi Ada Yıldız yazıyor");
  await writeUnder(ada, "Kapıyı kim açık bıraktı?", "Önce ben.");
  await expect(sheet(baran)).toContainText("Önce ben.");

  // Without the pen, what Baran types goes nowhere.
  await clickIn(baran, "Rüzgâr açtı");
  await baran.keyboard.type("Sırasız");
  await expect(sheet(baran)).not.toContainText("Sırasız");

  // Given up, it goes to the one who waits.
  await ada.getByRole("button", { name: "Kalemi bırak" }).click();
  await expect(ada.locator("footer.status")).toContainText("şimdi Baran Deniz yazıyor");
  await writeUnder(baran, "Rüzgâr açtı, kar getirdi.", "Sıra bende.");
  await expect(sheet(ada)).toContainText("Sıra bende.");
  await expect(sheet(ada)).not.toContainText("Sırasız");
});

test("a note one leaves shows on the other's page", async ({ site }) => {
  const { ada, baran } = await together(site, "Birlikte");
  await baran.keyboard.press("Control+n");
  await clickIn(ada, "Rüzgâr açtı");
  await ada.keyboard.press("Alt+n");
  await ada.getByPlaceholder("“alıntı” ve not").fill("“Rüzgâr açtı” daha kısık söylensin");
  await ada.getByRole("button", { name: "Ekle", exact: true }).last().click();
  await expect(baran.getByText("daha kısık söylensin")).toBeVisible();
});

test("a project's new play left unwritten goes when no one else is in it", async ({ site }) => {
  const { ada, plays } = await project(site, "Birlikte");
  const files = () => (existsSync(plays) ? readdirSync(plays, { recursive: true }) : []).map(String).filter((f) => f.endsWith(".dakt"));
  const begin = async () => {
    await ada.goto(site.url);
    await ada.getByRole("button", { name: "Oyunlar", exact: true }).click();
    await ada.getByRole("button", { name: /Kış Oyunları/ }).first().click();
    await ada.getByRole("button", { name: "Yeni oyun", exact: true }).click();
    await expect(ada.locator("footer.status")).toContainText("canlı");
  };
  await begin();
  expect(files()).toHaveLength(1);
  await ada.locator("header .play").click();
  await expect.poll(files).toEqual([]);

  // Baran is in it: it stays.
  await begin();
  const baran = await site.enter("baran");
  await baran.goto(site.url);
  await baran.getByRole("button", { name: /Adsız oyun/ }).first().click();
  await expect(baran.locator("footer.status")).toContainText("canlı");
  await ada.locator("header .play").click();
  await expect(ada.getByRole("button", { name: "Yeni oyun", exact: true })).toBeVisible();
  expect(files()).toHaveLength(1);
  await expect(sheet(baran)).toBeVisible();
});

test("a new play of a project is written together from its first word", async ({ site }) => {
  const { ada, plays } = await project(site, "Birlikte");
  await ada.goto(site.url);
  await ada.getByRole("button", { name: "Oyunlar", exact: true }).click();
  await ada.getByRole("button", { name: /Kış Oyunları/ }).first().click();
  await ada.getByRole("button", { name: "Yeni oyun", exact: true }).click();
  await expect(ada.locator("footer.status")).toContainText("canlı");
  await expect(sheet(ada)).toBeFocused();
  for (const line of ["Kar Masalı", "Yazan: Ada Yıldız", "", "Kişiler", "ADA — Köy öğretmeni", "BARAN", "", "1. Perde: Kar Yağarken", "Sahne 1", "Değirmen", "ADA: Kapıyı kim açık bıraktı?"]) {
    await ada.keyboard.type(line);
    await ada.keyboard.press("Enter");
  }
  await ada.keyboard.type("Rüzgâr açtı.");
  const path = () => {
    const files = (existsSync(plays) ? readdirSync(plays, { recursive: true }) : []).map(String).filter((f) => f.endsWith(".dakt"));
    expect(files).toHaveLength(1);
    return join(plays, files[0]);
  };
  const inFile = () => execFileSync("unzip", ["-p", path(), "play.txt"]).toString();
  await expect.poll(inFile).toContain("BARAN: Rüzgâr açtı.");

  const baran = await site.enter("baran");
  await baran.goto(site.url);
  await baran.getByRole("button", { name: /Kar Masalı/ }).first().click();
  await expect(baran.locator("footer.status")).toContainText("canlı");
  await writeUnder(baran, "Rüzgâr açtı.", "Üşüdüm.");
  await expect(sheet(ada)).toContainText("Üşüdüm.");
  // Under each other's hands, each line stays whole.
  await writeUnder(ada, "Kapıyı kim açık bıraktı?", "Kar da getirdi.");
  await expect(sheet(baran)).toContainText("Kar da getirdi.");
  await expect.poll(inFile).toContain("ADA: Kapıyı kim açık bıraktı?\nBARAN: Kar da getirdi.\nBARAN: Rüzgâr açtı.\nADA: Üşüdüm.");

  // A note one leaves, on the other's page and in the one file.
  await baran.keyboard.press("Control+n");
  await clickIn(ada, "Rüzgâr açtı");
  await ada.keyboard.press("Alt+n");
  await ada.getByPlaceholder("“alıntı” ve not").fill("“Rüzgâr açtı” daha kısık söylensin");
  await ada.getByRole("button", { name: "Ekle", exact: true }).last().click();
  await expect(baran.getByText("daha kısık söylensin")).toBeVisible();
  await writeUnder(baran, "Üşüdüm.", "Çay koyayım.");
  await expect.poll(inFile).toContain("Çay koyayım.");
  expect(execFileSync("unzip", ["-p", path(), "notes.md"]).toString()).toContain("daha kısık söylensin");
});
