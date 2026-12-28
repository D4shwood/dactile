// Scenes dragged to another place in the list beside the writing.

import { expect, onDisk, PLAY, test } from "./site";

const THREE = PLAY.replace(
  "\\end{document}",
  "#sahne Köprü\n\n\\ad Köprü buz tutmuş.\n\n#perde Buzlar Erirken\n\n#sahne Çeşme\n\n\\ba Su akıyor.\n\n\\end{document}",
);
const order = (path: string) => [...onDisk(path).matchAll(/^#(?:sahne|perde) (\S+)/gm)].map((m) => m[1].replace(",", ""));

test("a scene dragged in the list goes where it is let go", async ({ site }) => {
  const path = site.play("ada", "kar-masali", THREE);
  const page = await site.enter("ada");
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();
  const row = (title: string) => page.locator(".scene-list .row", { hasText: title });
  await row("Değirmen").dragTo(row("Köprü"));
  await expect.poll(() => order(path)).toEqual(["Kar", "Köprü", "İç", "Buzlar", "Çeşme"]);
  await row("Çeşme").dragTo(row("Köprü"));
  await expect.poll(() => order(path)).toEqual(["Kar", "Çeşme", "Köprü", "İç", "Buzlar"]);
  // An act takes its scenes along.
  await row("Buzlar").dragTo(row("Kar Yağarken"));
  await expect.poll(() => order(path)).toEqual(["Buzlar", "Kar", "Çeşme", "Köprü", "İç"]);
});
