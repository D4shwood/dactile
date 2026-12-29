// The new format: a play begun from its title, written as a person types it,
// and what is in its file.

import { expect, type Page } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { sheet, test, type Site } from "./site";

const plays = (site: Site) => join(site.home, "people/ada/plays");
/// Nothing while the file is taking its title's name.
const inFile = (path: string) => {
  try {
    return existsSync(path) ? execFileSync("unzip", ["-p", path, "play.txt"], { stdio: ["ignore", "pipe", "ignore"] }).toString() : "";
  } catch {
    return "";
  }
};
const ghosts = (page: Page) => page.locator(".cm-ghost").allTextContents();

async function begin(site: Site) {
  const page = await site.enter("ada");
  await page.getByRole("button", { name: "Yeni oyun", exact: true }).click();
  await expect(sheet(page)).toBeFocused();
  return page;
}

test("a play is written from its title on, and its file has what is on the page", async ({ site }, info) => {
  const page = await begin(site);
  const shot = (name: string) => page.screenshot({ path: info.outputPath(`${name}.png`) });
  const type = (words: string) => page.keyboard.type(words);
  const enter = () => page.keyboard.press("Enter");
  expect(await ghosts(page)).toEqual(["Başlık ya da proje adı", "adın", "ADA — kim olduğu", "Perdenin adı, varsa", "Yer — Zaman", "(Ne görüyoruz?) ya da ADA: ne diyor"]);
  await shot("1-begun");

  await type("Kar Masalı");
  await enter();
  await type("Ada Yıldız");
  await enter();
  await type("ADA — Köy öğretmeni");
  await enter();
  await type("BARAN");
  await enter();
  await enter();
  await type("Kar Yağarken");
  await enter();
  await type("Değirmen — Akşam");
  await enter();
  await shot("2-headings");
  // The parenthesis closes by itself, and Enter goes out of it.
  await type("(Dışarıda kar.");
  await enter();
  // Three letters are enough of a name.
  await type("ada");
  await expect(page.locator(".cm-tooltip-autocomplete li")).toHaveText(["ADA"]);
  await enter();
  await type("Kapıyı kim *açık* bıraktı?");
  await enter();
  await type("(güler) Rüzgâr.");
  await enter();
  // Not ADA: the next of the cast says it.
  await page.keyboard.press("Tab");
  await type("Kar da getirdi.");
  await enter();
  // Nothing more to say.
  await enter();
  await type("CEM: Kim var orada?");
  await expect(page.locator(".cm-new-name")).toHaveText("Kişilerde yok: kişilere ekle");
  await shot("3-new-name");
  await page.keyboard.press("Tab");
  await expect(page.locator(".cm-new-name")).toHaveCount(0);
  await page.keyboard.press("Control+s");
  await shot("4-written");

  const written = `Kar Masalı
Yazan: Ada Yıldız

Kişiler:
ADA — Köy öğretmeni
BARAN
CEM

# Kar Yağarken
## Değirmen — Akşam
(Dışarıda kar.)
ADA: Kapıyı kim *açık* bıraktı?
BARAN: (güler) Rüzgâr.
BARAN: Kar da getirdi.

CEM: Kim var orada?
`;
  const path = join(plays(site), "kar-masali/kar-masali.dakt");
  await expect.poll(() => inFile(path)).toBe(written);
  expect(readdirSync(plays(site)).filter((n) => n.startsWith("adsiz"))).toEqual([]);
  await expect(page.locator("header .play")).toContainText("Kar Masalı");

  // As it is read: no mark of the writing but where the cursor is.
  const line = page.locator(".cm-line", { hasText: "Kapıyı kim" });
  await expect(line).toHaveText("ADA: Kapıyı kim açık bıraktı?");
  await expect(line.locator(".cm-m-em")).toHaveText("açık");

  // The menu's own, in the new format.
  await page.locator(".cm-line", { hasText: "Kim var" }).click();
  await page.keyboard.press("End");
  const more = async (name: string) => {
    await page.keyboard.press("Alt");
    await page.getByPlaceholder("Komut ara").fill(name);
    await enter();
  };
  await more("Dipnot");
  await type("Kapıdan.");
  await more("Kalın");
  await more("Sahne yönergesi");
  await type("Karanlık.");
  await page.keyboard.press("Control+s");
  const whole = written.replace("orada?\n", "orada?^[Kapıdan.****]\n\n> Karanlık. <\n");
  await expect.poll(() => inFile(path)).toBe(whole);

  // Opened again it is the same, and has a new name with its title.
  await page.locator("header .play").click();
  await page.getByRole("button", { name: /Kar Masalı/ }).first().click();
  await expect(sheet(page)).toContainText("Kim var orada?");
  await page.locator(".cm-d-title").click();
  await page.keyboard.press("End");
  await type(" II");
  await page.locator(".cm-line", { hasText: "Kar da" }).click();
  await page.keyboard.press("Control+s");
  await expect.poll(() => inFile(join(plays(site), "kar-masali-ii/kar-masali-ii.dakt"))).toBe(whole.replace("Masalı", "Masalı II"));
});

test("the typewriter's band stays and the paper moves", async ({ site }, info) => {
  const page = await begin(site);
  await page.keyboard.type("Kar Masalı");
  await page.locator(".cm-line").last().click();
  for (let i = 0; i < 12; i++) await page.keyboard.type(`(Kar yağar, ${i + 1}. gece.\n`);
  await expect(page.locator(".band")).toHaveCount(0);
  await page.keyboard.press("F3");
  const band = page.locator(".band.ruler");
  await expect(band).toBeVisible();
  const middle = async (what: ReturnType<Page["locator"]>) => {
    const b = (await what.boundingBox())!;
    return b.y + b.height / 2;
  };
  const line = (n: number) => page.locator(".cm-line", { hasText: `, ${n}. gece` });
  await line(6).click();
  await expect.poll(async () => Math.abs((await middle(line(6))) - (await middle(band)))).toBeLessThan(3);
  const stood = await middle(band);
  await page.keyboard.press("End");
  await page.keyboard.type(" Rüzgâr diner, değirmenin kanatları durur ve uzaktan bir köpek havlar; kimse dönüp bakmaz, herkes ateşe biraz daha sokulur.");
  await expect.poll(async () => Math.abs((await middle(line(6))) - (await middle(band)))).toBeLessThan(3);
  expect(Math.abs((await middle(band)) - stood)).toBeLessThan(2);
  // Its ruler is under what is written, from the edge on.
  const [ruler, text] = await Promise.all([band.locator("i").boundingBox(), sheet(page).boundingBox()]);
  expect(Math.abs(ruler!.x - text!.x - 8.5 * 17)).toBeLessThan(2);
  await page.screenshot({ path: info.outputPath("band.png") });
  await page.keyboard.press("F3");
  await expect(band).toHaveCount(0);
});

test("notes, the corkboard, the people and the copies work on it", async ({ site }, info) => {
  test.setTimeout(120_000);
  const page = await begin(site);
  const shot = (name: string) => page.screenshot({ path: info.outputPath(`${name}.png`) });
  const words = "Kar Masalı\n\nKişiler:\nADA — Öğretmen\nBARAN\n\n## Köprü\nADA: Kapıyı kim açık bırakti?\n\nBARAN: (güler) Rüzgâr.\n\n## Köprü\nBARAN: Kar yağdı.\n\nADA: Peki.\n";
  await page.keyboard.press("Control+a");
  await page.keyboard.insertText(words);
  const path = join(plays(site), "kar-masali/kar-masali.dakt");
  await page.keyboard.press("Control+s");
  await expect.poll(() => inFile(path)).toContain("BARAN: Kar yağdı.");
  // Spelling marks the word, not the names.
  await expect(page.locator(".cm-misspelt")).toHaveText(["bırakti"]);

  // A note on the word at the cursor, in the file with the play; its
  // correction is made on the page.
  await page.locator(".cm-misspelt").dblclick();
  await page.getByRole("button", { name: /^Notlar/ }).click();
  const more = async (name: string) => {
    await page.keyboard.press("Alt");
    await page.getByPlaceholder("Komut ara").fill(name);
    await page.keyboard.press("Enter");
  };
  await more("Buraya not");
  await page.keyboard.press("End");
  await page.keyboard.type("→ “bıraktı”");
  await page.getByRole("button", { name: "Ekle", exact: true }).click();
  const note = page.locator("aside.notes article").first();
  await expect(note).toContainText("bıraktı");
  await expect(page.locator(".cm-note")).toHaveText("bırakti");
  await expect(page.locator(".cm-note-dot")).toHaveCount(1);
  await shot("notes");
  await expect.poll(() => execFileSync("unzip", ["-l", path]).toString()).toContain("not");
  // Copies with the notes, while there is one open.
  await more("Notlu Word");
  const folder = join(plays(site), "kar-masali");
  await expect.poll(() => readdirSync(folder).filter((n) => /notlu.*docx$/.test(n)).length, { timeout: 20_000 }).toBe(1);
  await more("Notlu PDF");
  await expect.poll(() => readdirSync(folder).filter((n) => /notlu.*pdf$/.test(n)).length, { timeout: 60_000 }).toBe(1);
  await note.click();
  await note.getByRole("button", { name: "Uygula" }).click();
  await expect(sheet(page)).toContainText("Kapıyı kim açık bıraktı?");

  // Two scenes in one place: a colour given to the second is its own.
  await page.getByRole("button", { name: "Pano", exact: true }).click();
  await expect(page.locator(".board .card b")).toHaveText(["1. Köprü", "2. Köprü"]);
  await page.locator(".board .pin").nth(1).click();
  await page.getByRole("menuitemradio", { name: "Yeşil" }).click();
  await expect(page.locator(".board .pin").nth(1)).toHaveAttribute("style", /--scene-green/);
  await expect(page.locator(".board .pin").nth(0)).not.toHaveAttribute("style", /--scene-green/);
  await shot("board");

  // The people: what each says, one's part by heart, one's name changed.
  await page.getByRole("button", { name: "Karakterler", exact: true }).click();
  await expect(page.getByRole("table")).toContainText("BARAN");
  await shot("people");
  await page.getByRole("button", { name: "Ezberle" }).first().click();
  await expect(page.locator(".memo .asked")).toBeVisible();
  await page.keyboard.press(" ");
  await page.keyboard.press(" ");
  await expect(page.locator(".memo .asked")).toContainText("Kapıyı kim açık bıraktı?");
  await page.getByRole("button", { name: "Kapat" }).first().click();
  // Another name, before all they say.
  await page.getByRole("button", { name: "ADA", exact: true }).first().click();
  await page.getByRole("button", { name: "Değiştir" }).click();
  await expect(page.getByText("Kısaltma")).toHaveCount(0);
  await page.getByLabel("Ad (replikte görünen)").fill("Işıl");
  await shot("form");
  await page.getByRole("button", { name: "Kaydet", exact: true }).click();
  await expect(page.getByText("2 replikte değişecek")).toBeVisible();
  await page.getByRole("button", { name: "Kaydet", exact: true }).click();
  await page.getByRole("button", { name: "Metin" }).click();
  await expect(sheet(page)).toContainText("IŞIL — Öğretmen");
  // The cursor is where it was.
  await expect(page.locator("footer.status")).toContainText("Sahne 1");
  await shot("renamed");
  await more("Word'e aktar");
  await expect.poll(() => readdirSync(folder).filter((n) => /\.docx$/.test(n)).length, { timeout: 20_000 }).toBe(2);
  await page.keyboard.press("Control+s");
  await expect.poll(() => inFile(path)).toContain("## Köprü\nBARAN: Kar yağdı.\n\nIŞIL: Peki.");
});

test("the cover's form writes the page's own lines, and its look goes into the file", async ({ site }, info) => {
  const page = await begin(site);
  const more = async (name: string) => {
    await page.keyboard.press("Alt");
    await page.getByPlaceholder("Komut ara").fill(name);
    await page.keyboard.press("Enter");
  };
  await page.keyboard.type("Kar Masalı");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Ada Yıldız");
  await more("Kapak");
  const panel = page.getByRole("complementary", { name: "Kapak" });
  await expect(panel.getByLabel("Başlık", { exact: true })).toHaveValue("Kar Masalı");
  await expect(panel.getByLabel("Yazar", { exact: true })).toHaveValue("Ada Yıldız");
  await panel.getByRole("button", { name: "Düzenleyen" }).click();
  await panel.getByLabel("Düzenleyen").fill("Baran Deniz");
  await panel.getByLabel("Taslak no").fill("0.2");
  await expect(sheet(page)).toContainText("Düzenleyen: Baran Deniz");
  await expect(sheet(page)).toContainText("Taslak: 0.2");
  await panel.getByLabel("Kapaktan sonra içindekiler").check();
  await panel.getByLabel("Taslak no").fill("");
  await expect(sheet(page)).not.toContainText("Taslak:");
  await page.screenshot({ path: info.outputPath("cover.png") });
  // Written on the page, the form follows.
  await page.locator(".cm-line", { hasText: "Baran Deniz" }).click();
  await page.keyboard.press("End");
  await page.keyboard.type("el");
  await expect(panel.getByLabel("Düzenleyen")).toHaveValue("Baran Denizel");
  await page.keyboard.press("Control+s");
  const file = () => {
    const path = readdirSync(plays(site), { recursive: true }).map(String).find((n) => n.endsWith(".dakt"));
    return path ? join(plays(site), path) : "";
  };
  await expect.poll(() => (file().includes("kar-masali") ? inFile(file()) : "")).toContain("Kar Masalı\nYazan: Ada Yıldız\nDüzenleyen: Baran Denizel\n");
  expect(execFileSync("unzip", ["-p", file(), "play.toml"]).toString()).toContain("contents = true");
});

test("a new play left unwritten isn't kept, and one with no title has a name to call it by", async ({ site }) => {
  const page = await begin(site);
  const name = page.locator("header .play");
  await expect(name).toContainText("Adsız oyun");
  await name.click();
  await expect(page.getByRole("button", { name: "Yeni oyun", exact: true })).toBeVisible();
  await expect.poll(() => readdirSync(plays(site)).filter((n) => n.startsWith("adsiz"))).toEqual([]);
  await expect(page.getByText("Adsız oyun")).toHaveCount(0);

  await page.getByRole("button", { name: "Yeni oyun", exact: true }).click();
  await expect(sheet(page)).toBeFocused();
  for (let i = 0; i < 2; i++) await page.keyboard.press("ArrowDown");
  await page.keyboard.type("ADA");
  await expect(page.locator("footer.status")).toContainText("kaydedildi", { timeout: 15_000 });
  await name.click();
  await expect(page.getByRole("button", { name: /Adsız oyun.*Yazmaya devam/ })).toBeVisible();
  expect(readdirSync(plays(site)).filter((n) => n.startsWith("adsiz"))).toEqual(["adsiz-oyun"]);
});

test("a name typed after the one Enter wrote is the speaker, once", async ({ site }) => {
  const page = await begin(site);
  const enter = () => page.keyboard.press("Enter");
  await page.keyboard.type("Kar");
  for (let i = 0; i < 2; i++) await enter();
  await page.keyboard.type("ADA");
  await enter();
  await page.keyboard.type("BARAN");
  for (let i = 0; i < 4; i++) await enter();
  await page.keyboard.type("ADA: Kapıyı kim açtı?");
  await enter();
  const said = page.locator(".cm-d-line").last();
  await expect(said).toHaveText(/^BARAN: ?$/);
  // The one it offers, and then another.
  await page.keyboard.type("BARAN: Rüzgâr.");
  await expect(said).toHaveText("BARAN: Rüzgâr.");
  await enter();
  await page.keyboard.type("baran: Yalan değil.");
  await expect(said).toHaveText("BARAN: Yalan değil.");
});

test("a parenthesis opened by its button on a tablet is typed out of", async ({ site, browser }) => {
  const signedIn = await (await site.enter("ada")).context().storageState();
  const tablet = await browser.newContext({ locale: "tr-TR", viewport: { width: 1400, height: 860 }, hasTouch: true, isMobile: true, storageState: signedIn });
  const page = await tablet.newPage();
  await page.goto(site.url);
  await page.getByRole("button", { name: "Yeni oyun", exact: true }).tap();
  await expect(sheet(page)).toBeFocused();
  await page.keyboard.type("Kar");
  for (let i = 0; i < 2; i++) await page.keyboard.press("Enter");
  await page.keyboard.type("ADA");
  for (let i = 0; i < 4; i++) await page.keyboard.press("Enter");
  const bar = page.getByRole("toolbar", { name: "Yazı çubuğu" });
  await bar.getByRole("button", { name: "ADA" }).tap();
  await bar.getByRole("button", { name: "Yönerge" }).tap();
  await page.keyboard.type("güler) Kar.");
  await expect(page.locator(".cm-d-line")).toHaveText("ADA: (güler) Kar.");
});

test("the line being written stays in sight as a tablet's keyboard opens", async ({ site, browser }) => {
  const signedIn = await (await site.enter("ada")).context().storageState();
  const tablet = await browser.newContext({ locale: "tr-TR", viewport: { width: 1400, height: 860 }, hasTouch: true, isMobile: true, storageState: signedIn });
  const page = await tablet.newPage();
  await page.goto(site.url);
  await page.getByRole("button", { name: "Yeni oyun", exact: true }).tap();
  await expect(sheet(page)).toBeFocused();
  await page.keyboard.type("Kar");
  for (let i = 0; i < 2; i++) await page.keyboard.press("Enter");
  await page.keyboard.type("ADA");
  for (let i = 0; i < 4; i++) await page.keyboard.press("Enter");
  // Down to the lower half of the page, which the keyboard will take.
  for (let i = 1; i < 12; i++) {
    await page.keyboard.type(`ADA: Söz ${i}.`);
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
  }
  await page.keyboard.type("ADA: Son söz.");
  const last = page.locator(".cm-d-line").last();
  const bar = page.getByRole("toolbar", { name: "Yazı çubuğu" });
  await page.setViewportSize({ width: 1400, height: 430 });
  await expect
    .poll(async () => {
      const [line, keys] = [await last.boundingBox(), await bar.boundingBox()];
      return !!line && !!keys && keys.y < 430 && line.y > 40 && line.y + line.height <= keys.y;
    })
    .toBe(true);
});

test("reading on a tablet, no touch but one on the text brings the keyboard", async ({ site, browser }) => {
  const signedIn = await (await site.enter("ada")).context().storageState();
  const tablet = await browser.newContext({ locale: "tr-TR", viewport: { width: 1400, height: 860 }, hasTouch: true, isMobile: true, storageState: signedIn });
  const page = await tablet.newPage();
  await page.goto(site.url);
  await page.getByRole("button", { name: "Yeni oyun", exact: true }).tap();
  await expect(sheet(page)).toBeFocused();
  await page.keyboard.insertText("Kar\nYazan: Ada Yıldız\n\nKişiler:\nADA\nBARAN\n\n## Köy\n\nADA: Kar.\n\n## Yol\n\nBARAN: Rüzgâr.");
  const typing = () => page.evaluate(() => !!document.activeElement?.closest("input, textarea, [contenteditable=true]"));
  const top = (name: string) => page.locator("header").getByRole("button", { name, exact: true });
  const scene = (name: string) => page.getByRole("navigation", { name: "Sahneler" }).getByRole("button", { name }).first();

  await scene("Köy").tap();
  await expect(sheet(page)).not.toBeFocused();
  // Touched to write, and left for another scene.
  await page.locator(".cm-d-line").first().tap();
  await expect(sheet(page)).toBeFocused();
  await scene("Yol").tap();
  await expect.poll(typing).toBe(false);
  for (const name of ["Notlar", "Görünüm", "Tek sahne", "Tek sahne", "Ad üstte", "Gece", "Pano", "Metin", "Karakterler", "Metin", "Daha"]) {
    const b = top(name).or(top("Gündüz").filter({ hasText: name === "Gece" ? "Gündüz" : "-" }));
    await b.first().tap();
    await page.waitForTimeout(250);
    expect(await typing(), name).toBe(false);
  }
  await expect(page.getByPlaceholder("Komut ara")).toBeVisible();
  await page.getByRole("button", { name: /^Bilgi/ }).first().tap();
  await page.waitForTimeout(250);
  expect(await typing(), "Bilgi").toBe(false);

  // Come back to, the play opens to be read.
  await page.goto(site.url);
  await page.getByRole("button", { name: /Kar/ }).first().dblclick();
  await expect(page.locator(".cm-d-line").first()).toBeVisible();
  await page.waitForTimeout(500);
  expect(await typing(), "opened").toBe(false);
  await page.locator(".cm-d-line").first().tap();
  await expect(sheet(page)).toBeFocused();
});
