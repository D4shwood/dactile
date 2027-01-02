// Makes night.webp, sails.webp and cover.webp, cut by linocut.html in a
// browser: `node web/door/art/linocut.mjs` in app/.
import { writeFileSync } from "node:fs";
import { chromium } from "@playwright/test";

/// What is drawn, how many dots to one, and the part of it that is kept.
const PICTURES = {
  night: ["plate", 1.5, 1040, 0, 1300, 1200],
  sails: ["sails", 1.2, 0, 0, 1000, 1000],
  cover: ["cover", 1, 1290, -60, 800, 1120],
};

const browser = await chromium.launch();
for (const [name, how] of Object.entries(PICTURES)) {
  const page = await browser.newPage();
  await page.goto(new URL("linocut.html", import.meta.url).href);
  const data = await page.evaluate((a) => make(...a), how);
  writeFileSync(new URL(`${name}.webp`, import.meta.url), Buffer.from(data.split(",")[1], "base64"));
  await page.close();
}
await browser.close();
