// A play written, or pasted in, by someone who knows only Word: no mark, no
// list to fill in, no button.

import { expect, test, type Site } from "./site";
import type { Page } from "@playwright/test";

/// What the page took each line for, and what is on it; the empty ones out.
const lines = (page: Page) =>
  page.locator(".cm-content > .cm-line").evaluateAll((all) =>
    all
      .map((n) => {
        const own = n.cloneNode(true) as HTMLElement;
        own.querySelectorAll(".cm-ghost, .cm-new-name, .cm-asked").forEach((g) => g.remove());
        return [/cm-d-(\w+)/.exec(n.className)?.[1] ?? "", own.textContent!.replaceAll("\u200b", "").trim()].join(" | ");
      })
      .filter((s) => !/\| $|^blank/.test(s)),
  );

async function begin(site: Site) {
  const page = await site.enter("ada");
  await page.getByRole("button", { name: "Yeni oyun", exact: true }).click();
  await expect(page.locator(".cm-content")).toBeFocused();
  return page;
}
const HEAD = ["title | Kar Masalı", "people | Kişiler:", "person | DENİZ", "person | ECE"];

test("names with a colon, or over what they say, make the same play", async ({ site }) => {
  const page = await begin(site);
  const type = (words: string) => page.keyboard.type(words);
  await type("Kar Masalı\n\nSahne 1\nMutfak. Gece.\nDeniz: Uyumadın mı?\nEce: Sen uyudun mu?\n(Kapı çalar.)\n");
  await type("DENİZ\nKim o?\n2. Sahne: Bahçe\nEce: Kar!\nNot: kar yağacak\n2. Perde\nSahne 1\nYol\nDeniz: Üşüdüm.");
  await expect.poll(() => lines(page)).toEqual([
    ...HEAD,
    "act | I. Perde",
    "scene | Sahne 1Mutfak. Gece.",
    "line | DENİZ: Uyumadın mı?",
    "line | ECE: Sen uyudun mu?",
    "direction | (Kapı çalar.)",
    "line | DENİZ: Kim o?",
    "scene | Sahne 2Bahçe",
    "line | ECE: Kar!",
    "prose | Not: kar yağacak",
    "act | II. Perde",
    "scene | Sahne 1Yol",
    "line | DENİZ: Üşüdüm.",
  ]);
});

test("someone taken for a character by mistake is taken out again", async ({ site }) => {
  const page = await begin(site);
  await page.keyboard.type("Kar Masalı\nSahne 1\nMutfak\nDeniz: Kar.\n\nEşya: bir masa");
  await expect(page.locator(".cm-d-person")).toHaveCount(2);
  await page.getByRole("button", { name: "Geri al", exact: true }).click();
  await expect(page.locator(".cm-d-person")).toHaveText(["DENİZ"]);
  await expect.poll(() => lines(page)).toContain("prose | Eşya: bir masa");
});

test("with the title passed over, a scene is no title", async ({ site }) => {
  const page = await begin(site);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.type("Sahne 1\nMutfak\nDeniz: Kar.");
  await expect.poll(() => lines(page)).toEqual(["people | Kişiler:", "person | DENİZ", "scene | Sahne 1Mutfak", "line | DENİZ: Kar."]);
});

test("a play pasted from Word is read as one, and a paragraph is left alone", async ({ site }) => {
  const page = await begin(site);
  const paste = (text: string) =>
    page.evaluate((t) => {
      const d = new DataTransfer();
      d.setData("text/plain", t);
      document.querySelector(".cm-content")!.dispatchEvent(new ClipboardEvent("paste", { clipboardData: d, bubbles: true, cancelable: true }));
    }, text);
  await paste("Kar Masalı\r\n\r\nSAHNE 1\r\nMutfak. Gece.\r\n\r\nDENİZ\r\nUyumadın mı?\r\n\r\nECE\r\nSen uyudun mu?\r\n\r\nDENİZ\r\nHayır.");
  await expect.poll(() => lines(page)).toEqual([...HEAD, "scene | Sahne 1Mutfak. Gece.", "line | DENİZ: Uyumadın mı?", "line | ECE: Sen uyudun mu?", "line | DENİZ: Hayır."]);
  await page.keyboard.press("Control+z");
  await expect.poll(() => lines(page)).toEqual([]);
});
