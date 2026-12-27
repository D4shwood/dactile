// The new look and the old: each wears its own, and goes back to it.

import { type Page } from "@playwright/test";
import { clickIn, expect, onDisk, sheet, test } from "./site";

/// Settings changed as the interface does it, then the page opened again.
async function wear(page: Page, settings: Record<string, string>) {
  for (const [key, value] of Object.entries(settings)) {
    const status = await page.evaluate(
      ([key, value]) =>
        fetch("/api/call/set_setting", {
          method: "POST",
          headers: { "content-type": "application/json", "x-dactile": "1" },
          body: JSON.stringify({ key, value }),
        }).then((r) => r.status),
      [key, value],
    );
    expect(status).toBe(200);
  }
  await page.reload();
  await expect(page.getByRole("button", { name: "Örnek oyun" })).toBeVisible();
}

const style = (page: Page, name: string) => page.evaluate((n) => getComputedStyle(document.documentElement).getPropertyValue(n), name);
const loaded = (page: Page) =>
  page.evaluate(async () => {
    await document.fonts.ready;
    return [...document.fonts].filter((f) => f.status === "loaded").map((f) => f.family.replaceAll('"', ""));
  });

test("the new look brings its font and follows the system's day and night", async ({ site }) => {
  const page = await site.enter("ada");
  expect(await loaded(page)).toEqual([]);
  const old = await style(page, "--page");

  await wear(page, { screen: "new" });
  expect(await loaded(page)).toContain("Dactile Sans");
  const day = await style(page, "--page");
  await page.emulateMedia({ colorScheme: "dark" });
  await expect.poll(() => style(page, "--page")).not.toBe(day);
  await expect(page.locator("html")).toHaveAttribute("data-mode", "dark");

  await wear(page, { app_font: "literata", tone: "day" });
  expect(await loaded(page)).toContain("Dactile Literata");
  expect(await style(page, "--page")).toBe(day);

  await wear(page, { screen: "classic" });
  expect(await loaded(page)).toEqual([]);
  expect(await style(page, "--page")).toBe(old);
});

test("the new look writes, and every command is under More", async ({ site }) => {
  const path = site.play("ada", "kar-masali");
  const page = await site.enter("ada");
  await wear(page, { screen: "new", tone: "night" });
  await page.getByRole("button", { name: /Kar Masalı.*Yazmaya devam/ }).click();

  // What is said is marked where the cursor is; the name before it is not.
  await clickIn(page, "Rüzgâr açtı");
  await expect(page.locator(".cm-marker")).toHaveText("Rüzgâr açtı, kar getirdi.");
  await page.keyboard.press("End");
  await page.keyboard.type(" Bak.");
  await expect(page.locator(".cm-marker")).toHaveText("Rüzgâr açtı, kar getirdi. Bak.");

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
  await page.getByRole("button", { name: "Kartlar" }).click();
  await expect(page.locator(".board .card").first()).toBeVisible();
  await page.getByRole("button", { name: "Kişiler", exact: true }).click();
  await expect(page.locator(".board")).toHaveCount(0);
  await page.getByRole("button", { name: "Metin" }).click();
  await expect(sheet(page)).toBeVisible();
  await page.getByRole("button", { name: "Gündüz" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-mode", "light");

  // And the old look is one press away, over an open Find too.
  await page.getByRole("button", { name: "Bul", exact: true }).click();
  await page.getByRole("button", { name: "Daha" }).click();
  await page.getByRole("button", { name: "Soldur" }).click({ trial: true });
  await page.getByRole("button", { name: "Eski görünüme dön" }).click();
  await expect(page.getByRole("button", { name: "⌂" })).toBeVisible();
});
