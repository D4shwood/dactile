// A play written elsewhere too while its page is open (its writer's computer,
// kept in step with the site): what both wrote is in it, and where both
// changed the same words the page asks.

import { execFileSync } from "node:child_process";
import { clickIn, expect, sheet, test } from "./site";

const read = (play: string) => execFileSync("unzip", ["-p", play, "play.txt"]).toString();

const PUT = `
import os, sys, zipfile
play = sys.argv[1]
with zipfile.ZipFile(play) as z:
    all = [(i, z.read(i)) for i in z.infolist()]
with zipfile.ZipFile(play + ".new", "w") as z:
    for i, was in all:
        z.writestr(i, sys.stdin.buffer.read() if i.filename == "play.txt" else was)
os.replace(play + ".new", play)
`;

/// As a computer's copy comes in: the file written anew.
function elsewhere(play: string, change: (text: string) => string) {
  const was = read(play);
  const now = change(was);
  expect(now).not.toBe(was);
  execFileSync("python3", ["-I", "-c", PUT, play], { input: now });
}

test("what was written elsewhere comes in, and the same line is chosen from", async ({ site }, info) => {
  const old = site.play("ada", "kar-masali", undefined, true);
  const page = await site.enter("ada");
  await page.reload();
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  await page.getByRole("button", { name: "Çevir", exact: true }).click();
  await expect(sheet(page)).toContainText("Kapıyı kim açık bıraktı?");
  const play = old.replace(/\.tex$/, ".dakt");

  // Nothing typed here: it comes in as one comes back to the window.
  elsewhere(play, (t) => t.replace("Kapıyı kim açık bıraktı?", "Kapıyı yine kim açık bıraktı?"));
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(sheet(page)).toContainText("Kapıyı yine kim açık bıraktı?");
  await expect(page.getByRole("region", { name: "İki yerde değişenler" })).toHaveCount(0);

  // The same line in both, and another there alone.
  elsewhere(play, (t) => t.replace("Rüzgâr açtı, kar getirdi.", "Tipi açtı.").replace("Kapıyı yine kim", "Pencereyi kim"));
  await clickIn(page, "Rüzgâr açtı, kar getirdi.");
  await page.keyboard.press("End");
  await page.keyboard.type(" Bak!");
  await page.keyboard.press("Control+s");
  await expect(sheet(page)).toContainText("Pencereyi kim açık bıraktı?");
  const asked = page.getByRole("region", { name: "İki yerde değişenler" });
  await expect(asked).toContainText("1 yer");
  await asked.getByRole("button", { name: "Bak ve seç" }).click();
  await page.screenshot({ path: info.outputPath("choose.png") });
  await expect(asked).toContainText("Tipi açtı.");
  await expect(asked).toContainText("Rüzgâr açtı, kar getirdi. Bak!");
  const theirs = asked.locator(".side").nth(1);
  await theirs.getByRole("button").click();
  await expect(asked).toHaveCount(0);
  await expect(sheet(page)).toContainText("Tipi açtı.");
  await expect(sheet(page)).not.toContainText("Rüzgâr açtı");
  await page.keyboard.press("Control+s");
  await expect.poll(() => read(play)).toContain("Tipi açtı.");
  expect(read(play)).not.toContain("Rüzgâr açtı");
  expect(read(play)).toContain("Pencereyi kim açık bıraktı?");
});
