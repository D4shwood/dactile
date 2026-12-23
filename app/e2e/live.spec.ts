// A project's play, open on two people's pages at once.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { clickIn, expect, onDisk, PLAY, sheet, type Site, test, writeUnder } from "./site";

/// Ada makes a project with Baran as a writer in it, written `how`, and
/// both open its play.
async function together(site: Site, how: "Sırayla" | "Birlikte") {
  const ada = await site.enter("ada");
  await ada.getByRole("button", { name: "Projeler" }).click();
  await ada.getByLabel("Projenin adı").fill("Kış Oyunları");
  const made = ada.waitForResponse((r) => r.url().endsWith("/api/projects") && r.request().method() === "POST");
  await ada.getByRole("button", { name: "Yeni proje" }).click();
  expect((await made).ok()).toBe(true);
  await ada.getByLabel("Kişi", { exact: true }).selectOption("baran");
  await ada.getByLabel("Rol", { exact: true }).selectOption("writer");
  await ada.getByRole("button", { name: "Ekle", exact: true }).click();
  await expect(ada.getByLabel("Baran Deniz: rolü")).toHaveValue("writer");
  await ada.getByRole("radio", { name: how }).click();
  await expect(ada.getByRole("radio", { name: how })).toBeChecked();

  const projects: { id: string }[] = await ada.request.get(`${site.url}/api/projects`).then((r) => r.json());
  const dir = join(site.home, "projects", projects[0].id, "plays", "kar-masali");
  mkdirSync(dir, { recursive: true });
  const path = join(dir, "kar-masali.tex");
  writeFileSync(path, PLAY);

  const open = async (page: Page) => {
    await page.goto(site.url);
    await page.getByRole("tab", { name: /Kış Oyunları/ }).click();
    await page.getByRole("button", { name: /Kar Masalı/ }).last().dblclick();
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
