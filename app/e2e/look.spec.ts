// The new look and the old: each wears its own, and goes back to it.

import { type Page } from "@playwright/test";
import { expect, test } from "./site";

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
