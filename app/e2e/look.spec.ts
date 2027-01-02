// The look, and every screen in it.

import { readFileSync, writeFileSync } from "node:fs";
import { type Locator, type Page } from "@playwright/test";
import { clickIn, expect, onDisk, PLAY, set, sheet, test } from "./site";

/// Settings changed as the interface does it, then the page opened again.
async function wear(page: Page, settings: Record<string, string | boolean>) {
  for (const [key, value] of Object.entries(settings)) await set(page, key, value);
  await page.reload();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
}

const style = (page: Page, name: string) => page.evaluate((n) => getComputedStyle(document.documentElement).getPropertyValue(n), name);
const loaded = (page: Page) =>
  page.evaluate(async () => {
    await document.fonts.ready;
    return [...document.fonts].filter((f) => f.status === "loaded").map((f) => f.family.replaceAll('"', ""));
  });

test("the look brings its font and follows the system's day and night", async ({ site }) => {
  const page = await site.enter("ada");
  expect(await loaded(page)).toContain("Dactile Sans");
  const day = await style(page, "--page");
  await page.emulateMedia({ colorScheme: "dark" });
  await expect.poll(() => style(page, "--page")).not.toBe(day);
  await expect(page.locator("html")).toHaveAttribute("data-mode", "dark");

  await wear(page, { app_font: "literata", tone: "day" });
  expect(await loaded(page)).toContain("Dactile Literata");
  expect(await style(page, "--page")).toBe(day);
});

test("the play is written, and every command is under More", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { tone: "night" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();

  await clickIn(page, "Rüzgâr açtı");
  await page.keyboard.press("End");
  await page.keyboard.type(" Bak.");

  // Alt alone opens the list, with the search ready.
  await page.keyboard.press("Alt");
  await expect(page.getByPlaceholder("Komut ara")).toBeFocused();
  await expect(page.getByRole("button", { name: "Sahne yönergesi" })).toBeVisible();
  await page.keyboard.type("replik içi");
  await page.keyboard.press("Enter");
  await page.keyboard.type("güler");
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toContain("\\ba Rüzgâr açtı, kar getirdi. Bak.\\ic{güler}\n");

  await page.getByRole("button", { name: "Ad üstte" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-names", "top");
  await page.getByRole("button", { name: "Pano", exact: true }).click();
  await expect(page.locator(".board .card").first()).toBeVisible();
  await page.getByRole("button", { name: "Karakterler", exact: true }).click();
  await expect(page.locator(".board")).toHaveCount(0);
  // Back on the page, the keyboard is the play's again.
  for (const back of [() => page.getByRole("button", { name: "Metin" }).click(), () => page.keyboard.press("Control+g")]) {
    await back();
    await expect(sheet(page)).toBeFocused();
    await page.getByRole("button", { name: "Pano", exact: true }).click();
    await expect(sheet(page)).toBeHidden();
  }
  await page.getByRole("button", { name: "Metin" }).click();
  await expect(sheet(page)).toBeVisible();
  await page.getByRole("button", { name: "Gündüz" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-mode", "light");

  // The keys worth knowing stand beside the page, and the rest a press away.
  await page.keyboard.press("F1");
  const keys = page.getByRole("complementary", { name: "Tuşlar" });
  await expect(keys).toContainText("Sırayı öteki konuşana verir");
  await keys.getByRole("button", { name: "Daha'yı aç" }).click();
  await expect(page.getByPlaceholder("Komut ara")).toBeFocused();
  await page.keyboard.press("Escape");
  await page.keyboard.press("F1");
  await expect(keys).toHaveCount(0);

  // More opens over an open Find too.
  await page.getByRole("button", { name: "Bul", exact: true }).click();
  await page.getByRole("button", { name: "Daha" }).click();
  await page.getByRole("button", { name: "Soldur" }).click({ trial: true });
  await expect(page.getByRole("button", { name: /[Ee]ski görünüm/ })).toHaveCount(0);
});

const SCENES = String.raw`\begin{document}

#perde

#sahne Ev
\ad Bir iki üç dört beş altı yedi sekiz dokuz on.
\ba Olur.

#sahne Bahçe
\ba Kısa bir söz.

#sahne Yol
\ad Son söz bu.

\end{document}
`;

test("the start screen, the scene list and the map draw the play's scenes", async ({ site }) => {
  const path = site.play("ada", "kar-masali", PLAY.slice(0, PLAY.indexOf("\\begin{document}")) + SCENES);
  site.play("ada", "ikinci", PLAY.replace("Kar Masalı", "İkinci Oyun"));
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı/ }).click();

  // Each scene once in the list and once on the map; the longer the taller.
  const rows = page.locator(".row.scene");
  const map = page.locator(".map button");
  await expect(rows).toHaveCount(3);
  await expect(rows.nth(1)).toContainText("2. Bahçe");
  await expect(rows.nth(1)).toContainText("Kısa bir söz.");
  await expect(map).toHaveCount(3);
  const tall = await Promise.all([0, 1].map(async (i) => (await map.nth(i).boundingBox())!.height));
  expect(tall[0]).toBeGreaterThan(tall[1] * 1.5);

  // The map goes to its scene.
  await map.nth(1).click();
  await expect(rows.nth(1)).toHaveClass(/ on/);
  await expect(map.nth(1)).toHaveAttribute("aria-current", "true");

  // A colour of its own, kept beside the play and never in it.
  await rows.nth(1).click({ button: "right" });
  await page.getByRole("menuitemradio", { name: "Yeşil" }).click();
  await expect.poll(() => rows.nth(1).getAttribute("style")).toContain("--scene-green");
  await clickIn(page, "Kısa bir söz");
  await page.keyboard.press("End");
  await page.keyboard.type(" Evet.");
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toContain("Kısa bir söz. Evet.");
  expect(onDisk(path)).not.toContain("green");

  // The plays again: where one left off, and back to it.
  await page.getByRole("button", { name: "Kar Masalı", exact: true }).or(page.locator("header .play")).first().click();
  // The picture of the way in may still be going.
  const last = page.locator(".start:not([inert]) .last");
  await expect(last.getByRole("heading")).toHaveText("Kar Masalı");
  // In the middle, however wide the window.
  await page.setViewportSize({ width: 1920, height: 1000 });
  const box = (await last.boundingBox())!;
  expect(Math.abs(box.x + box.width / 2 - 960)).toBeLessThan(12);
  await expect(last).toContainText("Kısa bir söz. Evet.");
  await expect(last).not.toContainText("Son söz bu.");
  await expect(last.locator(".shape i").nth(1)).toHaveAttribute("style", /--scene-green/);
  await expect(page.locator("button.play")).toHaveCount(1);
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await expect(page.locator(".cm-line", { hasText: "Kısa bir söz. Evet." })).toBeInViewport();
});

test("one scene shows alone, and what is hidden is safe", async ({ site }) => {
  const path = site.play("ada", "kar-masali", PLAY.slice(0, PLAY.indexOf("\\begin{document}")) + SCENES);
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  const text = page.locator(".cm-content");
  const near = page.locator(".near");
  await page.locator(".row.scene").nth(1).locator("button").click();
  await page.keyboard.press("F4");
  await expect(text).not.toContainText("Son söz bu.");
  await expect(text).not.toContainText("Olur.");
  await expect(text).toContainText("Kısa bir söz.");
  await expect(page.locator(".cm-cover")).toHaveCount(0);
  await expect(page.locator(".cm-line", { hasText: "Kısa bir söz." })).toBeInViewport();
  await expect(near).toContainText("Ev");
  await expect(near).toContainText("Yol");

  // The keys stay in the scene: to its ends, and taking back from its start.
  await page.keyboard.press("Control+End");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Control+Delete");
  await page.keyboard.press("Control+Home");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Control+Backspace");
  await page.keyboard.press("Backspace");
  await expect(text).toContainText("Kısa bir söz.");
  await page.keyboard.press("Control+s");
  await page.waitForTimeout(400);
  expect(onDisk(path)).toContain("\\ba Olur.\n\n#sahne Bahçe\n\\ba Kısa bir söz.\n\n#sahne Yol\n\\ad Son söz bu.");

  // Typed at the scene's end, it stays in view.
  await clickIn(page, "Kısa bir söz");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Yeni söz.");
  await expect(text).toContainText("Yeni söz.");

  // Everything selected is this scene; deleted, the others are there.
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Delete");
  await expect(text).not.toContainText("Kısa bir söz.");
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).not.toContain("Kısa bir söz.");
  expect(onDisk(path)).toContain("\\ba Olur.");
  expect(onDisk(path)).toContain("\\ad Son söz bu.");
  await page.keyboard.press("Control+z");
  await expect(text).toContainText("Yeni söz.");

  // On to the next, and by the search to the first, with its act's heading.
  await near.getByRole("button", { name: /Sonraki/ }).click();
  await expect(text).toContainText("Son söz bu.");
  await expect(text).not.toContainText("Yeni söz.");
  await expect(near.getByRole("button")).toHaveCount(1);
  await page.keyboard.press("Control+f");
  await page.keyboard.type("Olur.");
  await page.keyboard.press("Enter");
  await expect(text).toContainText("Olur.");
  await expect(text).not.toContainText("Son söz bu.");
  await expect(text).toContainText("PERDE");

  // The cover's side, and all of it back.
  await near.getByRole("button", { name: /Önceki/ }).click();
  await expect(text).not.toContainText("Olur.");
  await expect(page.locator(".cm-cover")).toBeVisible();
  await page.getByRole("button", { name: "Tek sahne" }).click();
  await expect(near).toHaveCount(0);
  await expect(text).toContainText("Olur.");
  await expect(text).toContainText("Son söz bu.");
});

test("several notes are chosen and deleted together", async ({ site }, info) => {
  const path = site.play("ada", "kar-masali");
  const file = path.replace(/\.tex$/, ".notlar.md");
  writeFileSync(file, ["Bir", "İki", "Üç", "Dört", "Beş"].map((t) => `- [ ] 1 · **Ada** · ${t} numaralı not.\n`).join(""));
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: /^Notlar/ }).click();
  await page.getByRole("button", { name: /^Hepsi/ }).click();
  const notes = page.locator("aside.notes article");
  const note = (t: string) => notes.filter({ hasText: `${t} numaralı` });
  const foot = page.locator("aside.notes footer");
  await expect(notes).toHaveCount(5);

  // From one to another with Shift; Esc lets them go.
  await note("Bir").click();
  await note("Üç").click({ modifiers: ["Shift"] });
  await expect(foot).toContainText("3 not seçili");
  await foot.getByRole("button", { name: "Vazgeç" }).click();
  await expect(foot.getByRole("button", { name: "Yeni not" })).toBeVisible();

  // By touch: Seç, then a tap on each.
  await foot.getByRole("button", { name: "Seç", exact: true }).click();
  for (const t of ["Bir", "Üç", "Dört", "Beş", "Beş"]) await note(t).click();
  await expect(foot).toContainText("3 not seçili");
  await page.screenshot({ path: info.outputPath("chosen.png") });
  await foot.getByRole("button", { name: "Sil" }).click();
  await expect(page.getByText("3 not silinsin mi?")).toBeVisible();
  await page.screenshot({ path: info.outputPath("ask.png") });
  await page.getByRole("alertdialog").getByRole("button", { name: "Sil" }).click();
  await expect(notes).toHaveCount(2);
  await expect.poll(() => readFileSync(file, "utf8").match(/\S+ numaralı/g)).toEqual(["İki numaralı", "Beş numaralı"]);
});

test("notes stand beside their lines, and a word on the page picks its own", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  writeFileSync(
    path.replace(/\.tex$/, ".notlar.md"),
    `- [ ] 1 · **Atölye** · “Kapıyı kim açık bıraktı?” → “Kapıyı kim açtı?”
- [ ] 1 · **Deniz** · “Rüzgâr açtı” yalan mı, gerçekten rüzgâr mı?
- [ ] 1 · **Cem** · “kar getirdi” kalsın.
`,
  );
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: /^Notlar/ }).click();
  const note = (who: string) => page.locator("aside.notes article", { hasText: who });
  const level = async (who: string, words: string) => {
    const a = await note(who).boundingBox();
    const b = await page.locator(".cm-note", { hasText: words }).boundingBox();
    return Math.abs(a!.y - b!.y);
  };

  // A click on the words picks their note, and it comes to their line.
  await page.locator(".cm-note", { hasText: "kar getirdi" }).click();
  await expect(note("Cem")).toHaveAttribute("aria-current", "true");
  await expect.poll(() => level("Cem", "kar getirdi")).toBeLessThan(16);
  await note("Deniz").click();
  await expect.poll(() => level("Deniz", "Rüzgâr açtı")).toBeLessThan(16);
  // None lies over another.
  const boxes = await Promise.all(["Atölye", "Deniz", "Cem"].map((w) => note(w).boundingBox()));
  expect(boxes[0]!.y + boxes[0]!.height).toBeLessThan(boxes[1]!.y);
  expect(boxes[1]!.y + boxes[1]!.height).toBeLessThan(boxes[2]!.y);

  // They go with the page.
  const before = (await note("Deniz").boundingBox())!.y;
  await note("Deniz").hover();
  await page.mouse.wheel(0, 60);
  await expect.poll(async () => before - (await note("Deniz").boundingBox())!.y).toBeGreaterThan(40);
  await expect.poll(() => level("Deniz", "Rüzgâr açtı")).toBeLessThan(16);

  await note("Deniz").getByRole("button", { name: "Cevapla" }).click();
  await page.keyboard.type("Yalan.");
  await note("Deniz").getByRole("button", { name: "Gönder" }).click();
  await expect(note("Deniz")).toContainText("Yalan.");
  await note("Deniz").getByRole("button", { name: "Yapıldı" }).click();
  await expect(note("Deniz")).toHaveCount(0);
  await note("Atölye").click();
  await note("Atölye").getByRole("button", { name: "Uygula" }).click();
  await expect(sheet(page)).toContainText("Kapıyı kim açtı?");
  await expect(note("Atölye")).toHaveCount(0);
  await page.getByRole("button", { name: /^Hepsi/ }).click();
  await expect(note("Atölye")).toContainText("yapıldı");
});

test("the PDF opens on its words, and is searched on one line", async ({ site }) => {
  test.setTimeout(120_000);
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "PDF", exact: true }).click();
  const pdf = page.locator("aside.pdf");
  const paper = pdf.locator(".sheet").first();
  await expect(paper.locator("canvas")).toBeVisible({ timeout: 90_000 });
  // The paper runs past the panel on both sides: its margins are out of sight.
  await expect
    .poll(async () => {
      const [a, b] = [await paper.boundingBox(), await pdf.locator(".pages").boundingBox()];
      return a!.x < b!.x && a!.x + a!.width > b!.x + b!.width;
    })
    .toBe(true);

  await pdf.getByRole("button", { name: "Ara", exact: true }).click();
  await page.keyboard.type("kar getirdi");
  await expect(pdf.getByRole("search")).toContainText("1 / 1");
  await expect(pdf.locator(".marks .now")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(pdf.getByRole("search")).toHaveCount(0);

  // The magnifier, held down on the page.
  const glass = pdf.getByRole("button", { name: "Büyüteç" });
  await glass.click();
  await expect(glass).toHaveAttribute("aria-pressed", "true");
  const at = (await pdf.locator(".pages").boundingBox())!;
  await page.mouse.move(at.x + at.width / 2, at.y + at.height / 2);
  await page.mouse.down();
  await expect(pdf.locator("div.lens")).toBeVisible();
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/lens.png` });
  await page.mouse.up();
  await expect(pdf.locator("div.lens")).toHaveCount(0);
  await glass.click();

  await pdf.getByRole("button", { name: "Daha" }).click();
  await pdf.getByRole("menuitemcheckbox", { name: "Gece renkleri" }).click();
  await expect(pdf.locator(".pages")).toHaveClass(/invert/);
  await expect(pdf.getByRole("menu")).toHaveCount(0);
  await pdf.getByRole("button", { name: "Kapat" }).click();
  await expect(pdf).toHaveCount(0);
});

test("the corkboard keeps cards, notes and threads where they are hung", async ({ site }) => {
  const path = site.play("ada", "kar-masali", PLAY.slice(0, PLAY.indexOf("\\begin{document}")) + SCENES);
  const page = await site.enter("ada");
  await wear(page, { tone: "night" });
  const board = async () => {
    await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
    await page.getByRole("button", { name: "Pano", exact: true }).click();
  };
  await board();
  const card = (title: string) => page.locator(".board .card", { hasText: title });
  const pin = (title: string) => page.getByRole("button", { name: new RegExp(`${title}: `) });
  const thread = (words: string) => page.getByRole("list", { name: "İpler" }).getByRole("button", { name: words, exact: true });
  const middle = async (l: Locator) => {
    const b = (await l.boundingBox())!;
    return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  };
  type At = { x: number; y: number };
  const drag = async (a: At, b: At) => {
    await page.mouse.move(a.x, a.y);
    await page.mouse.down();
    await page.mouse.move(b.x, b.y, { steps: 8 });
    await page.mouse.up();
  };
  const order = () => [...onDisk(path).matchAll(/^#sahne (\S+)/gm)].map((m) => m[1]);
  // Plain until cork is asked for.
  await expect(page.locator(".board")).toHaveClass(/plain/);
  await page.getByRole("button", { name: "Mantar", exact: true }).click();
  await expect(page.locator(".board")).toHaveClass(/cork/);
  await expect(page.locator(".board .card b")).toHaveText(["1. Ev", "2. Bahçe", "3. Yol"]);
  await expect(card("Bahçe")).toContainText("Kısa bir söz.");

  // Hung elsewhere, it stays there, and the play's order is as it was.
  const from = await middle(card("Yol"));
  await drag(from, { x: from.x + 60, y: from.y + 230 });
  const near = async (title: string, at: At) => {
    const m = await middle(card(title));
    return Math.hypot(m.x - at.x, m.y - at.y) < 6;
  };
  await expect.poll(() => near("Yol", { x: from.x + 60, y: from.y + 230 })).toBe(true);

  // From pin to pin a thread, all of it kept though done at one go.
  await drag(await middle(pin("Ev")), await middle(pin("Yol")));
  await expect(page.getByRole("textbox", { name: "İpin yazısı" })).toBeFocused();
  await page.keyboard.type("Kapı açık");
  await page.getByRole("button", { name: "Mavi" }).click();
  await expect(page.locator("svg.front path")).toHaveCount(0);
  await page.getByRole("button", { name: "Kartların önüne al" }).click();
  await expect(page.getByRole("button", { name: "Kartların arkasına at" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog", { name: "İp" })).toHaveCount(0);
  await expect(page.locator(".board")).toHaveCount(1);
  await expect(thread("1. Ev – 3. Yol: Kapı açık")).toBeAttached();

  // A note, by a double click where there is nothing; emptied, it goes.
  const wall = (await page.locator(".wall").boundingBox())!;
  const at = { x: wall.x + 200, y: wall.y + wall.height - 90 };
  await page.mouse.dblclick(at.x, at.y);
  await page.keyboard.type("Buzu kim kırdı?");
  await page.keyboard.press("Enter");
  await expect(page.locator(".card.note")).toHaveText("Buzu kim kırdı?");
  await page.getByRole("button", { name: "+ Not" }).click();
  await page.keyboard.press("Escape");
  await expect(page.locator(".card.note")).toHaveCount(1);

  // The pin's menu: colour and summary.
  await pin("Bahçe").click();
  await page.getByRole("menuitemradio", { name: "Yeşil" }).click();
  await expect(pin("Bahçe")).toHaveAttribute("style", /--scene-green/);
  await pin("Bahçe").click();
  await page.getByRole("menuitem", { name: "Özet yaz" }).click();
  await expect(page.locator("form textarea")).toBeFocused();
  await page.keyboard.type("Ada bahçeye çıkar.");
  await page.getByRole("button", { name: "Kaydet", exact: true }).click();
  await expect(card("Bahçe")).toContainText("Ada bahçeye çıkar.");
  await expect(card("Bahçe")).not.toContainText("Kısa bir söz.");

  // The other wall, and everything where it was when the play is opened again.
  await page.getByRole("button", { name: "Sade", exact: true }).click();
  await expect(page.locator(".board")).toHaveClass(/plain/);
  const yol = await middle(card("Yol"));
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toMatch(/^#sahne Yol %@k/m);
  await page.reload();
  await board();
  await expect(page.locator(".board")).toHaveClass(/plain/);
  await expect(thread("1. Ev – 3. Yol: Kapı açık")).toBeAttached();
  await expect(page.locator("svg.front path")).toHaveCount(1);
  await expect(page.locator(".card.note")).toHaveText("Buzu kim kırdı?");
  await expect.poll(() => near("Yol", yol)).toBe(true);
  expect(order()).toEqual(["Ev", "Bahçe", "Yol"]);

  // Taken off, it goes; a double click goes to the scene.
  await thread("1. Ev – 3. Yol: Kapı açık").evaluate((b: HTMLElement) => b.click());
  await page.getByRole("button", { name: "İpi çıkar" }).click();
  await expect(page.getByRole("list", { name: "İpler" })).toHaveCount(0);
  await card("Yol").dblclick();
  await expect(page.locator(".board")).toHaveCount(0);
  await expect(page.locator(".row.scene").nth(2)).toHaveClass(/ on/);
});

test("a thread on the corkboard is pulled by hand and swings back", async ({ site }) => {
  site.play("ada", "kar-masali", PLAY.slice(0, PLAY.indexOf("\\begin{document}")) + SCENES);
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "Pano", exact: true }).click();
  const middle = async (l: Locator) => {
    const b = (await l.boundingBox())!;
    return [b.x + b.width / 2, b.y + b.height / 2] as const;
  };
  const a = await middle(page.locator(".pin").nth(0));
  const b = await middle(page.locator(".pin").nth(2));
  await page.mouse.move(...a);
  await page.mouse.down();
  await page.mouse.move(...b, { steps: 8 });
  await page.mouse.up();
  // It goes behind the cards, one of them in the middle; brought in front.
  await page.getByRole("button", { name: "Kartların önüne al" }).click();
  await page.keyboard.press("Escape");
  const path = () => page.locator("svg.front path").first().getAttribute("d");
  const still = await path();
  // Its middle, found by the cursor.
  const x = (a[0] + b[0]) / 2;
  let y = a[1];
  await expect(async () => {
    y += 3;
    await page.mouse.move(x, y);
    await expect(page.locator(".wall")).toHaveClass(/over/, { timeout: 60 });
  }).toPass({ intervals: [0] });
  await page.mouse.down();
  await page.mouse.move(x, y + 90, { steps: 5 });
  await expect.poll(path).not.toBe(still);
  await expect(page.getByRole("dialog", { name: "İp" })).toHaveCount(0);
  await page.mouse.up();
  await expect.poll(path).toBe(still);
  // A click opens it; let go over a card, it goes behind the cards.
  await page.mouse.click(x, y);
  await expect(page.getByRole("dialog", { name: "İp" })).toBeVisible();
  await page.keyboard.press("Escape");
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x, y - 30, { steps: 5 });
  await expect(page.locator(".card.under")).toHaveCount(1);
  await page.mouse.up();
  await expect(page.locator("svg.front path")).toHaveCount(0);
  await expect(page.locator(".hint")).toContainText("İp kartların arkasına geçti");
});

test("the characters stand against the scenes, as long as those run", async ({ site }) => {
  site.play("ada", "kar-masali", PLAY.slice(0, PLAY.indexOf("\\begin{document}")) + SCENES);
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "Karakterler", exact: true }).click();
  const chart = page.getByRole("table");
  const row = (name: string) => chart.getByRole("row").filter({ has: page.getByRole("rowheader", { name }) });
  const wide = await Promise.all([1, 2].map(async (i) => (await chart.getByRole("columnheader").nth(i).boundingBox())!.width));
  expect(wide[0]).toBeGreaterThan(wide[1] * 1.5);
  await expect(row("ADA").getByRole("cell").nth(0)).toContainText("konuşur, ilk kez");
  await expect(row("ADA").getByRole("cell").nth(1)).toBeEmpty();
  await expect(row("ADA")).toContainText("2 replik");

  // Who plays whom is written in the same place, and stays.
  await row("ADA").getByRole("combobox").fill("Deniz Kaya");
  await page.keyboard.press("Enter");
  await expect(page.locator(".castings .chip")).toHaveText("A");
  await page.getByRole("button", { name: "Metin" }).click();
  await page.getByRole("button", { name: "Karakterler", exact: true }).click();
  await expect(row("ADA").getByRole("combobox")).toHaveValue("Deniz Kaya");
  await chart.getByRole("button", { name: /Bahçe/ }).click();
  await expect(page.locator(".row.scene").nth(1)).toHaveClass(/ on/);
});

test("a character's page opens from the chart and stays beside the play", async ({ site }) => {
  const path = site.play("ada", "kar-masali", PLAY.slice(0, PLAY.indexOf("\\begin{document}")) + SCENES);
  const before = onDisk(path);
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "Karakterler", exact: true }).click();
  const names = page.getByRole("table").getByRole("rowheader");
  // Counting doesn't wait for the chart to be there.
  await expect(names.first()).toBeVisible();
  const all = await names.count();
  await page.getByRole("button", { name: "ADA", exact: true }).click();
  await expect(page.getByLabel("Ne istiyor?")).toBeVisible();
  await expect(names).toHaveCount(1);
  await page.getByLabel("Ne istiyor?").fill("Kar durmadan gitmek.");

  // What was just written is kept on the way out; Esc goes back to the chart.
  await page.keyboard.press("Escape");
  await expect(names).toHaveCount(all);
  await expect(page.getByLabel("Ne istiyor?")).toHaveCount(0);
  await expect.poll(() => onDisk(path.replace(/\.tex$/, ".dactile.toml"))).toContain("Kar durmadan gitmek.");
  expect(onDisk(path)).toBe(before);
  await page.getByRole("button", { name: "ADA", exact: true }).click();
  await expect(page.getByLabel("Ne istiyor?")).toHaveValue("Kar durmadan gitmek.");

  // What they are is changed in the play, and read again.
  await page.getByRole("button", { name: "Değiştir" }).click();
  await page.getByLabel("Açıklama").fill("Köyün postacısı");
  await page.getByRole("button", { name: "Kaydet" }).click();
  await expect(page.locator(".person")).toContainText("Köyün postacısı");
  await expect(page.getByLabel("Ne istiyor?")).toHaveValue("Kar durmadan gitmek.");
});

test("a play is started and set up", async ({ site }) => {
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: "Yeni bir oyuna başla" }).click();
  await expect(sheet(page)).toBeFocused();
  await page.keyboard.type("Kar Masalı");
  await expect(sheet(page)).toContainText("Kar Masalı");

  // The play's own settings stand beside it; Esc closes them.
  await page.getByRole("button", { name: "Daha", exact: true }).click();
  await page.getByText("Oyun ayarları", { exact: true }).first().click();
  const panel = page.getByRole("complementary").filter({ has: page.getByLabel("Dakikada kelime") });
  await panel.getByLabel("Dakikada kelime").fill("150");
  await page.keyboard.press("Tab");
  await expect(panel.getByRole("button", { name: "130 olsun" })).toBeVisible();
  await expect(sheet(page)).toBeVisible();
  await panel.getByRole("button", { name: "Kapat" }).click();
  await expect(panel).toHaveCount(0);
});

test("a role is learnt with the buttons as with the keys", async ({ site }) => {
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "Karakterler", exact: true }).click();
  await page.getByRole("button", { name: "Ezberle" }).first().click();
  const asked = page.locator(".memo .asked");
  await expect(asked).not.toContainText("Kapıyı kim");
  await page.getByRole("button", { name: "İlk harfleri göster" }).click();
  await page.keyboard.press(" ");
  await expect(asked).toContainText("Kapıyı kim açık bıraktı?");
  await page.getByRole("button", { name: "Kapat" }).click();
  await expect(page.getByRole("table")).toBeVisible();
});

test("a text is brought in on the import screen", async ({ site }) => {
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  const chooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: "Word ya da PDF'ten getir" }).click();
  const text = "KAR MASALI\n\nSAHNE 1\n\nADA: Kapıyı kim açık bıraktı?\nBARAN: Rüzgâr açtı.\nADA: Kilidi de mi?\nBARAN: Kilidi de.\n";
  await (await chooser).setFiles({ name: "kar.txt", mimeType: "text/plain", buffer: Buffer.from(text) });
  await page.getByRole("button", { name: "Bütün ayarlar" }).click();
  await expect(page.getByLabel("Başlık", { exact: true })).toHaveValue("KAR MASALI");
  await page.getByRole("button", { name: "Oyunu oluştur" }).click();
  await expect(sheet(page)).toContainText("Rüzgâr açtı.");
});

test("a theme is tried by pointing, and day and night keep their own", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await clickIn(page, "Rüzgâr açtı");
  await page.getByRole("button", { name: "Görünüm", exact: true }).click();
  const theme = (side: string, name: string) => page.getByRole("radiogroup", { name: `${side} teması` }).getByRole("radio", { name, exact: true });
  const html = page.locator("html");
  const plain = await style(page, "--page");

  // Pointed at, it shows on the play; left alone, it goes.
  await theme("Gece", "Yüksek kontrast").hover();
  await expect(html).toHaveAttribute("data-mode", "dark");
  await sheet(page).hover();
  await expect(html).toHaveAttribute("data-mode", "light");
  await expect.poll(() => style(page, "--page")).toBe(plain);

  // Each side keeps the one pressed; the top line's word goes between them.
  await theme("Gece", "Yüksek kontrast").click();
  await theme("Gündüz", "Yüksek kontrast").click();
  await sheet(page).hover();
  const bright = "#ffffff";
  expect(bright).not.toBe(plain);
  await expect.poll(() => style(page, "--page")).toBe(bright);
  await page.getByRole("button", { name: "Gece", exact: true }).click();
  await expect(html).toHaveAttribute("data-mode", "dark");
  const black = "#010101";
  await expect.poll(() => style(page, "--page")).toBe(black);
  await page.getByRole("button", { name: "Gündüz", exact: true }).click();
  await expect.poll(() => style(page, "--page")).toBe(bright);

  // They are there after a reload, each marked on its side.
  await wear(page, { tone: "night" });
  expect(await style(page, "--page")).toBe(black);
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "Görünüm", exact: true }).click();
  await expect(theme("Gündüz", "Yüksek kontrast")).toBeChecked();
  await expect(theme("Gece", "Yüksek kontrast")).toBeChecked();
  await theme("Gündüz", "Beyaz").click();
  await sheet(page).hover();
  await expect.poll(() => style(page, "--page")).toBe(plain);
  expect(onDisk(path)).toContain("Rüzgâr açtı");
});

test("the screen goes from white to black slowly, but at once without animations", async ({ site }) => {
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  /// The page's brightness, frame by frame, once the night is pressed.
  const steps = (press: string) =>
    page.evaluate(async (press) => {
      const read = () => parseInt(getComputedStyle(document.documentElement).getPropertyValue("--page").trim().slice(1, 3), 16);
      const seen = [read()];
      [...document.querySelectorAll("button")].find((b) => b.textContent === press)!.click();
      for (const end = performance.now() + 1200; performance.now() < end; ) {
        await new Promise(requestAnimationFrame);
        seen.push(read());
      }
      return seen;
    }, press);
  const slow = await steps("Gece");
  expect(slow.at(-1)).toBeLessThan(60);
  // Down all the way, and never a leap.
  expect(slow.every((v, i) => !i || v <= slow[i - 1])).toBe(true);
  expect(new Set(slow).size).toBeGreaterThan(8);
  expect(Math.max(...slow.slice(1).map((v, i) => slow[i] - v))).toBeLessThan(70);

  await wear(page, { animations: false });
  expect(new Set(await steps("Gündüz")).size).toBe(2);
});

test("the cover is written beside its page, a line's look under it", async ({ site }) => {
  const play = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).last().click();
  await page.locator(".cm-cover-part").first().click();
  const panel = page.locator("aside.beside");
  await expect(panel.getByLabel("Başlık", { exact: true })).toBeFocused();
  await page.keyboard.press("End");
  await page.keyboard.type(" ğiı");
  await expect(page.locator(".cm-cover-part.picked")).toHaveText("KAR MASALI ĞİI");
  // A rarer line is asked for, and is ready to be written in.
  await expect(panel.getByLabel("Telif")).toHaveCount(0);
  await panel.getByRole("button", { name: "Telif", exact: true }).click();
  await expect(panel.getByLabel("Telif")).toBeFocused();
  await page.keyboard.type("2026 Örnek Yazar");
  await expect(page.locator(".cm-cover-part.picked")).toHaveText("© 2026 Örnek Yazar");
  // On the page the cover stands at the scenes' own edge.
  const left = async (sel: string) => Math.round((await page.locator(sel).first().boundingBox())!.x);
  expect(await left(".cm-cover-title")).toBe(await left(".cm-cover-part .cm-cover-text"));
  expect(await left(".cm-cover-desc")).toBe(await left(".cm-cover-part .cm-cover-text"));
  const look = panel.getByRole("group", { name: "Görünüşü" });
  await expect(look.getByRole("button", { name: "Sağ" })).toHaveAttribute("aria-pressed", "true");
  await look.getByRole("button", { name: "Orta" }).click();
  await look.getByRole("button", { name: "Büyüt" }).click();
  await look.getByRole("button", { name: "Kalın" }).click();
  await expect.poll(() => onDisk(play)).toContain("\\coverstyle{copyright}{align=center, size=normal, style=bold}");
  expect(onDisk(play)).toContain("\\copyrightnotice{2026 Örnek Yazar}");
  // Back to the class's own, nothing of it is left in the play.
  await look.getByRole("button", { name: "Eski hâline döndür" }).click();
  await expect.poll(() => onDisk(play)).not.toContain("\\coverstyle");
});

test("the settings are kept as they are changed, on the start screen and beside the page", async ({ site }) => {
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await page.getByLabel("Yazar", { exact: true }).fill("Örnek Yazar");
  await page.getByLabel("Yazar", { exact: true }).press("Tab");
  await page.getByRole("group", { name: "Yazı boyutu" }).getByRole("button", { name: "Büyüt" }).click();
  await page.getByRole("group", { name: "Satır aralığı" }).getByRole("button", { name: "Geniş" }).click();
  // The language changes the screen at once, and back.
  await page.getByRole("button", { name: "English" }).click();
  await expect(page.getByRole("heading", { name: "Settings" })).toBeVisible();
  await page.getByRole("button", { name: "Türkçe" }).click();
  await expect(page.getByRole("heading", { name: "Ayarlar", exact: true })).toBeVisible();

  await page.reload();
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await expect(page.getByLabel("Yazar", { exact: true })).toHaveValue("Örnek Yazar");
  await expect(page.getByRole("group", { name: "Satır aralığı" }).getByRole("button", { name: "Geniş" })).toHaveAttribute("aria-pressed", "true");
  const size = Number(await page.getByRole("group", { name: "Yazı boyutu" }).getByRole("status").textContent());

  await page.getByRole("button", { name: "Oyunlar", exact: true }).click();
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).last().click();
  await page.getByRole("button", { name: "Görünüm", exact: true }).click();
  const beside = page.getByRole("complementary", { name: "Görünüm" });
  await beside.getByRole("button", { name: "Büyüt" }).click();
  await expect.poll(() => style(page, "--page-size")).toBe(`${size + 1}px`);
  await beside.getByRole("button", { name: "Kapat" }).click();
  await expect(beside).toHaveCount(0);
});

test("someone with no plays learns it inside the rehearsal", async ({ site }) => {
  const page = await site.enter("ada");
  await wear(page, { tone: "day" });
  await page.getByRole("button", { name: "Üç dakikada öğren" }).click();
  const asked = page.locator(".cm-asked");
  await expect(asked).toContainText("Baran konuşacak", { timeout: 20_000 });
  await expect(sheet(page).getByText("Yazar? Orada mısın?")).toBeInViewport();
  await page.keyboard.type("Buradayım, geç kaldım.");
  await page.keyboard.press("Enter");

  // Tab until Cem; Baran's own line would not do.
  await expect(asked).toContainText("ışıkçı Cem", { timeout: 20_000 });
  for (let i = 0; i < 3 && !(await asked.textContent())?.includes("Işıkçı Cem"); i++) {
    await page.keyboard.press("Tab");
    await page.waitForTimeout(400);
  }
  await expect(asked).toContainText("Işıkçı Cem bu");
  await page.keyboard.type("Merdiven bendeydi.");
  await page.keyboard.press("Enter");

  await expect(asked).toContainText("hareket", { timeout: 20_000 });
  // Something else written there stops nothing: it waits.
  await page.keyboard.type("(Baran kapıyı zorlar.");
  await page.keyboard.press("Enter");

  await expect(asked).toContainText("Sahne 2 yaz", { timeout: 20_000 });
  await page.keyboard.type("## deniz kıyısı");
  await page.keyboard.press("Enter");
  await expect(sheet(page).getByText("Deniz kıyısı. Şaka yapıyorsun.")).toBeVisible({ timeout: 20_000 });

  // Left midway, it is gone on with from there.
  await expect(asked).toContainText("nasıl söylüyor", { timeout: 20_000 });
  await page.getByRole("button", { name: "Prova", exact: true }).click();
  await page.getByRole("button", { name: "Oyunlar", exact: true }).click();
  await page.getByRole("button", { name: "Üç dakikada öğren" }).or(page.getByRole("button", { name: /Prova.*Yazmaya devam/ })).first().click();
  await expect(asked).toContainText("nasıl söylüyor");
  // The cursor is on the line that waits.
  await page.keyboard.type("(gülerek) Ayağım ıslandı.");
  await page.keyboard.press("Enter");
  await expect(sheet(page).getByText("Gördün mü, gülerek dedi.")).toBeVisible({ timeout: 20_000 });
  await expect(asked).toContainText("Bitti", { timeout: 30_000 });
  await expect(sheet(page).getByText("Buradayım, geç kaldım.")).toHaveCount(2);
  await asked.getByRole("button", { name: "oyununu kâğıtta gör" }).click();
  await asked.getByRole("button", { name: "Kendi oyunuma başla" }).click({ timeout: 60_000 });
  await expect(sheet(page)).toBeFocused();
  await expect(page.locator(".cm-ghost").first()).toHaveText("Başlık ya da proje adı");

  // Behind them: opened again, nothing is asked; from the settings a new one is.
  await page.locator("header .play").click();
  // Nothing was written in it: it isn't kept.
  await expect(page.getByRole("button", { name: /Prova/ }).first()).toBeVisible();
  await expect(page.getByText("Adsız oyun")).toHaveCount(0);
  await page.getByRole("button", { name: /Prova/ }).first().click();
  await expect(sheet(page)).toContainText("Buradayım, geç kaldım.");
  await expect(asked).toHaveCount(0);
  await page.getByRole("button", { name: "Prova", exact: true }).click();
  await page.getByRole("button", { name: "Ayarlar" }).click();
  await page.getByRole("button", { name: "Tuşları göster" }).click();
  await expect(page.getByRole("heading", { name: "Tuşlar" })).toBeVisible();
  await page.getByRole("main").getByRole("button", { name: "Ayarlar" }).click();
  await page.getByRole("button", { name: "Tanıtma oyununu aç" }).click();
  await expect(asked).toContainText("Baran konuşacak", { timeout: 20_000 });
});

// A tablet held upright, with fingers: no Tab, no F5, no wheel.
test("a play is written on a tablet", async ({ site, browser }) => {
  site.play("ada", "kar-masali");
  const signedIn = await (await site.enter("ada")).context().storageState();
  const tablet = await browser.newContext({ locale: "tr-TR", viewport: { width: 920, height: 1400 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true, storageState: signedIn });
  const page = await tablet.newPage();
  await page.goto(site.url);
  await page.getByRole("button", { name: /Yazmaya devam/ }).tap();

  const line = page.locator(".cm-line", { hasText: "Rüzgâr açtı" });
  const name = line.locator(".cm-c-name");
  await expect(name).toHaveText("BARAN");
  // Touched once the name brings the cursor, twice it changes who speaks.
  await name.tap();
  await expect(name).toHaveText("BARAN");
  await name.tap();
  await expect(name).toHaveText("ADA");
  await name.tap();
  await expect(name).toHaveText("BARAN");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.insertText("Tabletten yazdım.");
  await expect(page.locator(".cm-line", { hasText: "Tabletten yazdım." }).locator(".cm-c-name")).toHaveText("ADA");

  // Over the keyboard: who speaks, a direction, a scene.
  const bar = page.getByRole("toolbar", { name: "Yazı çubuğu" });
  await expect(bar.getByRole("button", { name: "ADA" })).toHaveAttribute("aria-pressed", "true");
  await bar.getByRole("button", { name: "Yönerge" }).tap();
  await page.keyboard.insertText("susar");
  await expect(page.locator(".cm-line", { hasText: "Tabletten yazdım." })).toContainText("(susar)");
  await page.keyboard.press("Enter");
  await bar.getByRole("button", { name: "BARAN" }).tap();
  await expect(bar.getByRole("button", { name: "BARAN" })).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.insertText("Gördüm.");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await bar.getByRole("button", { name: "Yönerge" }).tap();
  await page.keyboard.insertText("Kar durur.");
  await expect(page.locator(".cm-b-direction", { hasText: "Kar durur." })).toHaveText("(Kar durur.)");
  await page.keyboard.press("Enter");
  await bar.getByRole("button", { name: "Sahne" }).tap();
  await page.keyboard.insertText("Çatı");
  await expect(page.locator(".cm-line", { hasText: "Çatı" })).toContainText("#sahne Çatı");

  // The PDF's line keeps its way out on the screen.
  await page.getByRole("button", { name: "PDF", exact: true }).tap();
  const out = page.getByRole("toolbar", { name: "PDF araçları" }).getByRole("button", { name: "Kapat" });
  await expect(out).toBeInViewport({ ratio: 1 });
  await out.tap();
  await expect(out).toHaveCount(0);
  await page.getByRole("button", { name: "Notlar", exact: true }).tap();
  await expect(page.getByText("Yeni not'a dokun")).toBeVisible();
});

test("a PDF left wide on a computer leaves the text its room on a tablet", async ({ site, browser }) => {
  site.play("ada", "kar-masali");
  const desk = await site.enter("ada");
  await set(desk, "pdf_width", 1500);
  const signedIn = await desk.context().storageState();
  const tablet = await browser.newContext({ locale: "tr-TR", viewport: { width: 1200, height: 740 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true, storageState: signedIn });
  const page = await tablet.newPage();
  await page.goto(site.url);
  await page.getByRole("button", { name: /Yazmaya devam/ }).tap();
  const bar = page.getByRole("toolbar", { name: "Yazı çubuğu" });
  await expect(bar).toBeVisible();
  await page.getByRole("button", { name: "PDF", exact: true }).tap();
  const pdf = page.locator("aside.pdf");
  await expect(pdf).toBeVisible();
  const right = async (of: Locator) => {
    const b = (await of.boundingBox())!;
    return Math.round(b.x + b.width);
  };
  expect(await page.evaluate(() => [innerWidth, document.documentElement.scrollWidth])).toEqual([1200, 1200]);
  expect((await pdf.boundingBox())!.x).toBeGreaterThanOrEqual(360);
  expect([await right(pdf), await right(bar)]).toEqual([1200, 1200]);
  // No line reaches under the PDF.
  const edge = (await pdf.boundingBox())!.x;
  await expect.poll(async () => right(page.locator(".cm-line", { hasText: "Rüzgâr açtı" }))).toBeLessThanOrEqual(edge);
  // And none is cut at its end.
  expect(await page.locator(".cm-scroller").first().evaluate((e) => [e.scrollWidth <= e.clientWidth, e.scrollLeft])).toEqual([true, 0]);
  if (process.env.SHOT) { await expect(page.locator("aside.pdf canvas").first()).toBeVisible({ timeout: 30000 }); await page.waitForTimeout(1500); await page.screenshot({ path: `${process.env.SHOT}-yatay.png`, scale: "css" }); }

  // Turned upright and narrow, the PDF lies over the text: no writing bar.
  await page.setViewportSize({ width: 960, height: 1200 });
  await expect.poll(async () => (await pdf.boundingBox())!.x).toBe(360);
  await page.setViewportSize({ width: 740, height: 1200 });
  await expect(bar).toBeHidden();
  expect(await right(pdf)).toBe(740);
  if (process.env.SHOT) await page.screenshot({ path: `${process.env.SHOT}-dik.png` });
  await page.getByRole("toolbar", { name: "PDF araçları" }).getByRole("button", { name: "Kapat" }).tap();
  await expect(bar).toBeVisible();
});
