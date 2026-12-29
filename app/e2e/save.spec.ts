// What is written stays written.

import { clickIn, command, expect, onDisk, PLAY, sheet, test, writeUnder } from "./site";

const resume = { name: /Kar Masalı.*Yazmaya devam/ };

test("a line written and saved is there when the play is opened again", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await writeUnder(page, "Kapıyı kim açık bıraktı?", "Şu ışığı söndür, üşüyorum.");
  await page.keyboard.press("Control+s");
  await expect(page.getByText("Kaydedildi", { exact: false }).first()).toBeVisible();

  // The line went in, and nothing else changed.
  const line = "\\ad Kapıyı kim açık bıraktı?\n";
  expect(onDisk(path)).toBe(PLAY.replace(line, `${line}\\ba Şu ışığı söndür, üşüyorum.\n`));

  await page.reload();
  await page.getByRole("button", resume).click();
  await expect(sheet(page)).toContainText("Şu ışığı söndür, üşüyorum.");
});

test("leaving the play saves it without being asked", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await writeUnder(page, "Rüzgâr açtı, kar getirdi.", "Kapat öyleyse.");
  await page.getByRole("button", { name: "⌂" }).or(page.getByTitle("Bütün oyunlar")).click();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
  expect(onDisk(path)).toContain("\\ad Kapat öyleyse.\n");
});

test("End goes to the end of its own line, and Home back", async ({ site }) => {
  site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  // Again and again: it stays there.
  for (const k of ["End", "End", "End"]) await page.keyboard.press(k);
  await page.keyboard.type(" Söyle!");
  await expect(sheet(page).getByText("Kapıyı kim açık bıraktı? Söyle!")).toBeVisible();
  for (const k of ["Home", "Home"]) await page.keyboard.press(k);
  await page.keyboard.press("Shift+End");
  expect(await page.evaluate(() => getSelection()!.toString())).toContain("Söyle!");
  expect(await page.evaluate(() => getSelection()!.toString())).not.toContain("Rüzgâr");
});

test("Enter and Tab right after a letter name the speaker all the same", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await clickIn(page, "Rüzgâr açtı");
  await page.keyboard.press("End");
  // No pause between the keys: faster than the page is read again.
  await page.keyboard.type(" Bak.\nGördüm.\nNe gördün?\n");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Kurt.");
  await page.keyboard.press("Control+s");
  await expect
    .poll(() => onDisk(path))
    .toContain("\\ba Rüzgâr açtı, kar getirdi. Bak.\n\\ad Gördüm.\n\\ba Ne gördün?\n\\ba Kurt.\n");
});

test("a % typed right after a new line is a % in print too", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await clickIn(page, "Rüzgâr açtı");
  await page.keyboard.press("End");
  await page.keyboard.type("\nYüzde %50, #3 & bitti.\n%100 mü?");
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toContain("\\ad Yüzde \\%50, \\#3 \\& bitti.\n\\ba \\%100 mü?\n");
});

test("a macro typed by hand stays a macro, slowly or quickly", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await writeUnder(page, "Rüzgâr açtı", "Bak ");
  await page.keyboard.type("\\textbf{şuna} bir");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Neye? ");
  await page.keyboard.type("\\textbf{Kurda} mı", { delay: 200 });
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toContain("\\textbf{şuna} bir");
  expect(onDisk(path)).toContain("Neye? \\textbf{Kurda} mı\n");
});

test("a direction from the commands goes in whole, on a line of its own or in a speech", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await page.getByRole("button", resume).click();
  await clickIn(page, "Kapıyı kim açık bıraktı?");
  await page.keyboard.press("End");
  await command(page, "Eylem");
  await page.keyboard.type("Işık {yavaşça} söner.", { delay: 60 });
  await clickIn(page, "Rüzgâr açtı");
  await page.keyboard.press("End");
  await page.keyboard.type(" ");
  await command(page, "Replik içi");
  await page.keyboard.type("güler", { delay: 60 });
  await page.keyboard.press("Control+s");
  await expect.poll(() => onDisk(path)).toContain("güler}");
  const text = onDisk(path);
  expect(text).toContain("bıraktı?\n\n\\action{Işık \\{yavaşça\\} söner.}\n");
  expect(text).toContain("kar getirdi. \\ic{güler}\n");
});

test("a script that isn't the site's own doesn't run", async ({ site }) => {
  const page = await site.enter("ada");
  const ran = await page.evaluate(async () => {
    const box = document.createElement("div");
    box.innerHTML = `<img src="/yok.png" onerror="window.ran = 1">`;
    document.body.append(box);
    const s = document.createElement("script");
    s.textContent = "window.ran = 2";
    document.body.append(s);
    await new Promise((done) => setTimeout(done, 500));
    return (window as any).ran ?? 0;
  });
  expect(ran).toBe(0);
  // Both were stopped, and said so.
  expect(site.blocked.length).toBe(2);
  site.blocked.length = 0;
});
