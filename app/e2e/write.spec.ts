// Writing as a person does it: keys, the menu, the commands, the clipboard.

import { writeFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import { clickIn, command, expect, onDisk, PLAY, sheet, type Site, test } from "./site";

async function open(site: Site) {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  return { path, page };
}

/// The cursor at the end of the line that says `text`.
async function endOf(page: Page, text: string) {
  await clickIn(page, text);
  await page.keyboard.press("End");
}

/// Saved with Ctrl+S, the play has `text` in it.
async function saved(page: Page, path: string, text: string) {
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toContain(text);
}

/// Long enough for the page to be read again.
const settle = (page: Page) => page.waitForTimeout(400);

test("a speaker picked from the menu is answered on Enter", async ({ site }) => {
  const { path, page } = await open(site);
  await endOf(page, "Rüzgâr açtı");
  await page.keyboard.press("Enter");
  await settle(page);
  // Enter in the empty line ends the dialogue.
  await page.keyboard.press("Enter");
  await settle(page);
  await page.keyboard.type("\\ba", { delay: 80 });
  await expect(page.locator(".cm-tooltip-autocomplete")).toBeVisible();
  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.type("Peki.", { delay: 60 });
  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.type("Hadi.");
  await saved(page, path, "\\ba Peki.\n\\ad Hadi.\n");
  // The line left reads as the page again, not as its source.
  await expect(page.locator(".cm-content")).not.toContainText("\\ba");
});

test("a name never stays on the page as its command", async ({ site }) => {
  const { path, page } = await open(site);
  const text = page.locator(".cm-content");
  await endOf(page, "Rüzgâr açtı");
  // Typed by hand, the menu waved away, and Enter: the name all the same.
  await page.keyboard.press("Enter");
  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.type("\\ba", { delay: 80 });
  await settle(page);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Enter");
  await settle(page);
  await expect(text).not.toContainText("\\ba");
  await expect(page.locator(".cm-raw")).toHaveCount(0);
  await page.keyboard.type("Peki.");
  await settle(page);
  // With a space it is the name at once, picked from the menu too.
  await page.keyboard.press("Enter");
  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.type("\\ad Hadi.", { delay: 80 });
  await settle(page);
  await expect(page.locator(".cm-raw")).toHaveCount(0);
  // A click on the name goes to what they say; Tab there changes who.
  await page.locator(".cm-c-name").last().click();
  await expect(page.locator(".cm-raw")).toHaveCount(0);
  await page.keyboard.press("Tab");
  await page.keyboard.type("E, ");
  await saved(page, path, "\\ba Peki.\n\\ba E, Hadi.\n");
  // Lines begun under a command left open are not its own.
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.type("\\zz", { delay: 80 });
  await page.keyboard.press("Escape");
  await page.keyboard.press("Enter");
  await settle(page);
  await expect(page.locator(".cm-raw")).toHaveCount(0);
});

test("Backspace takes back a line with no words", async ({ site }) => {
  const { path, page } = await open(site);
  await endOf(page, "Kapıyı kim açık bıraktı?");
  await page.keyboard.press("Enter");
  await settle(page);
  await page.keyboard.press("Backspace");
  await page.keyboard.type(" Ha?");
  await saved(page, path, "\\ad Kapıyı kim açık bıraktı? Ha?\n\\ba Rüzgâr");
});

test("bold goes on and off with the same key", async ({ site }) => {
  const { path, page } = await open(site);
  await endOf(page, "Rüzgâr açtı");
  await page.keyboard.type(" ");
  await page.keyboard.press("Control+b");
  await page.keyboard.type("Çok");
  await page.keyboard.press("Control+b");
  await page.keyboard.type(" soğuk");
  await saved(page, path, "getirdi. \\textbf{Çok} soğuk\n");
  await page.keyboard.press("Control+Shift+ArrowLeft");
  await page.keyboard.press("Control+i");
  await saved(page, path, "\\textit{soğuk}\n");
  await page.keyboard.press("Control+i");
  await saved(page, path, "getirdi. \\textbf{Çok} soğuk\n");
});

test("formats go one in another, are seen, and come off one by one", async ({ site }) => {
  const { path, page } = await open(site);
  await endOf(page, "Rüzgâr açtı");
  await page.keyboard.type(" Soğuk");
  await page.keyboard.press("Control+Shift+ArrowLeft");
  for (const k of ["b", "i", "u"]) await page.keyboard.press(`Control+${k}`);
  await saved(page, path, "getirdi. \\textbf{\\textit{\\underline{Soğuk}}}\n");
  // As it reads, not as it is written.
  for (const look of ["strong", "em", "under"]) await expect(sheet(page).locator(`.cm-m-${look}`, { hasText: "Soğuk" }).first()).toBeVisible();
  await expect(sheet(page)).not.toContainText("\\");
  await page.keyboard.press("Control+b");
  await saved(page, path, "getirdi. \\textit{\\underline{Soğuk}}\n");
  await command(page, "Biçimi temizle");
  await saved(page, path, "getirdi. Soğuk\n");
});

test("pasted text reads as it did, by the key and by the command", async ({ site }) => {
  const { path, page } = await open(site);
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.evaluate(() => navigator.clipboard.writeText(" %20 & #1"));
  await endOf(page, "Kapıyı kim açık bıraktı?");
  await page.keyboard.press("Control+v");
  await endOf(page, "Rüzgâr açtı");
  await command(page, "Yapıştır");
  await expect(page.locator(".cm-content")).toContainText("getirdi. ");
  await saved(page, path, "getirdi. \\%20 \\& \\#1\n");
  expect(onDisk(path)).toContain("bıraktı? \\%20 \\& \\#1\n");
});

test("a pasted note is applied and saved from the notes", async ({ site }) => {
  const { path, page } = await open(site);
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  await page.keyboard.press("Control+n");
  await command(page, "Panodan");
  await page.getByPlaceholder("Kimden (Claude, Atölye…)").fill("Atölye");
  await page.locator("aside.notes textarea").fill("1: “Kapıyı kim açık bıraktı?” → “Kapıyı kim açtı?”");
  await page.getByRole("button", { name: "Notlara çevir" }).click();
  await page.getByRole("button", { name: /Tümünü uygula/ }).click();
  await expect(page.locator(".cm-content")).toContainText("Kapıyı kim açtı?");
  // The keyboard is in the notes, not in the play.
  await page.keyboard.press("Control+s");
  await expect(page.getByText("Kaydedildi", { exact: false }).first()).toBeVisible({ timeout: 2500 });
  expect(onDisk(path)).toBe(PLAY.replace("açık bıraktı", "açtı"));
});

// What opens closes by itself, and a parenthesis is a direction where a play
// has one.
test("pairs close by themselves, and parentheses make directions", async ({ site }) => {
  const { path, page } = await open(site);
  await endOf(page, "Rüzgâr açtı");
  await page.keyboard.press("Enter");
  // A quote and a plain parenthesis: closed, gone over, taken back whole.
  await page.keyboard.type('Bana "gel" dedi (sanırım) dün');
  await page.keyboard.type(" (");
  await page.keyboard.press("Backspace");
  await page.keyboard.type("gece. Ada'nın sesi.");
  await page.keyboard.press("Enter");
  // (( within what is said; Enter from inside it still gives the turn.
  await page.keyboard.type("((gülerek) Hayır. ((susar");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Tamam.");
  // Twice Enter, and ( on the empty line: a direction of its own.
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.type("(Kapı kapanır.");
  await expect(page.locator(".cm-b-direction", { hasText: "Kapı kapanır." })).toHaveText("(Kapı kapanır.)");
  await page.keyboard.press("Enter");
  await page.keyboard.type("(");
  await page.keyboard.press("Backspace");
  await page.keyboard.type("BARAN:");
  await page.keyboard.type(" Son söz.");
  await saved(page, path, "Son söz.");
  const text = onDisk(path);
  expect(text).toContain('\\ad Bana "gel" dedi (sanırım) dün gece. Ada\'nın sesi.\n');
  expect(text).toContain("\\ba \\ic{gülerek} Hayır. \\ic{susar}\n\\ad Tamam.\n");
  expect(text).toContain("\\action{Kapı kapanır.}\n");
});

// The place goes beside the word, with no form in between.
test("a scene is written on its line, and Tab takes a suggestion", async ({ site }) => {
  const { path, page } = await open(site);
  await endOf(page, "Rüzgâr açtı");
  const menu = page.locator(".dactile-menu");
  // Tab picks the speaker, even before the menu shows, and does not go on to the next one.
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.type("\\b");
  await page.keyboard.press("Tab");
  await settle(page);
  await page.keyboard.type("Geldim.");
  await expect(page.locator(".cm-line", { hasText: "Geldim." }).locator(".cm-c-name")).toHaveText("BARAN");
  // The menu's scene waits for its place on the same line.
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.type("#sah");
  await expect(menu).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("heading", { name: "Yeni sahne" })).toHaveCount(0);
  await page.keyboard.type("Vagon");
  await page.keyboard.press("Enter");
  await expect(page.locator(".cm-c-scene", { hasText: "Vagon" })).toBeVisible();
  await saved(page, path, "#sahne Vagon\n");
  // From within a line: under it, on one of its own.
  await endOf(page, "Geldim.");
  await page.keyboard.type(" \\sahne");
  await expect(menu).toBeVisible();
  await page.keyboard.press("Tab");
  await page.keyboard.type("Gar");
  await saved(page, path, "\\ba Geldim. \n\n#sahne Gar\n");
});

// As in a page of notes: what is being written looks as it will, and nothing
// turns to code under the cursor.
test("a heading is a heading while its place is written", async ({ site }) => {
  const { path, page } = await open(site);
  const k = page.keyboard;
  const head = page.locator(".cm-head");
  await endOf(page, "Rüzgâr açtı");
  await k.press("Enter");
  await k.press("Enter");
  await k.type("#sahne V");
  await expect(head.locator(".cm-head-words")).toHaveText("V");
  await k.type("agon %5");
  // Enter in the middle of its words doesn't cut them.
  await k.press("ArrowLeft");
  await k.press("Enter");
  await k.type("ADA: Selam.");
  await expect(page.locator(".cm-c-scene").last()).toHaveText(/^Sahne 2 — Vagon %5\s*ADA$/);
  await expect(head).toHaveCount(0);

  await saved(page, path, "#sahne Vagon \\%5\n\\ad Selam.\n");
});

test("a heading's id is neither shown nor written into, and marks come off whole", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  writeFileSync(path, onDisk(path).replace("\n\\end{document}", "\n#sahne Vagon %@k7\n\\ad Selam.\n\n\\end{document}"));
  const page = await site.enter("ada");
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  const k = page.keyboard;
  const head = page.locator(".cm-head");
  await page.locator(".cm-c-scene", { hasText: "Vagon" }).click({ position: { x: 5, y: 10 } });
  await expect(head).toHaveText(/^#sahne Vagon$/);
  await k.press("End");
  await k.type(" — Gece");
  await saved(page, path, "#sahne Vagon — Gece %@k7\n");
  // From the line under it back up, and on down again, all stays.
  await k.press("ArrowRight");
  await k.press("Home");
  await k.press("Backspace");
  await k.type("!");
  await k.press("Delete");
  await saved(page, path, "#sahne Vagon — Gece! %@k7\n\\ad Selam.");

  // Backspace against a direction's parenthesis leaves its words.
  await clickIn(page, "Rüzgâr açtı");
  await k.press("End");
  await k.press("Enter");
  await k.press("Enter");
  await k.type("(Kar durur.");
  await settle(page);
  await k.press("Home");
  await k.press("ArrowRight");
  await k.press("Backspace");
  await saved(page, path, "\nKar durur.\n");
  // A macro in a line leaves the name where it is; a % in it is a %.
  await endOf(page, "Selam.");
  await k.type(" \\dipnot{Yüzde 5% az} Peki.");
  await expect(page.locator(".cm-line", { hasText: "Selam." }).locator(".cm-c-name")).toHaveText("ADA");
  await saved(page, path, "\\ad Selam. \\dipnot{Yüzde 5\\% az} Peki.");
});

// Every frame is watched, as the eye does: what is right at the end may have
// flickered on the way.
test("no command flashes by, and the cursor keeps to the words' edge", async ({ site }) => {
  const { page } = await open(site);
  const k = page.keyboard;
  await endOf(page, "Rüzgâr açtı");
  await k.press("Enter");
  await k.press("Enter");
  await settle(page);
  await page.evaluate(() => {
    const seen = { raw: new Set<string>(), left: new Set<number>(), head: new Set<number>() };
    (window as unknown as { seen: typeof seen }).seen = seen;
    const look = () => {
      for (const l of document.querySelectorAll(".cm-line")) if (/\\(action|ic|ad|ba)/.test(l.textContent!)) seen.raw.add(l.textContent!);
      const c = document.querySelector(".cm-cursor-primary");
      if (c) seen.left.add(Math.round(c.getBoundingClientRect().left));
      seen.head.add(Math.round(document.querySelector(".cm-c-scene")!.getBoundingClientRect().top));
      requestAnimationFrame(look);
    };
    look();
  });
  const seen = () =>
    page.evaluate(() => {
      const { raw, left, head } = (window as unknown as { seen: Record<string, Set<string | number>> }).seen;
      return { raw: [...raw], left: Math.min(...([...left] as number[])), head: [...head] };
    });
  const edge = (await seen()).left;
  await k.type("(");
  await settle(page);
  await k.press("Backspace");
  await settle(page);
  await k.type("#");
  await settle(page);
  await k.press("Escape");
  await k.press("Backspace");
  await settle(page);
  // The page stands still under what is typed.
  expect((await seen()).head).toHaveLength(1);
  await k.type("(Kapı açılır.", { delay: 40 });
  await k.press("Enter");
  await settle(page);
  await k.type("ADA: Kim (", { delay: 40 });
  await k.type("(gülerek", { delay: 40 });
  await settle(page);
  await k.press("End");
  await k.press("Enter");
  await k.type("Benim.", { delay: 40 });
  await settle(page);
  const after = await seen();
  expect(after.raw).toEqual([]);
  expect(after.left).toBeGreaterThanOrEqual(edge - 1);
});
