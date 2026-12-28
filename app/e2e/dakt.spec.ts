// The new format: a play begun from its title, written as a person types it,
// and what is in its file.

import { expect, type Page } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { sheet, test, type Site } from "./site";

const plays = (site: Site) => join(site.home, "people/ada/plays");
const inFile = (path: string) => (existsSync(path) ? execFileSync("unzip", ["-p", path, "play.txt"]).toString() : "");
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
  await page.getByRole("button", { name: "Pano", exact: true }).click();
  await expect(page.getByText("henüz yok")).toBeVisible();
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
