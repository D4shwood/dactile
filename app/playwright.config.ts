import { defineConfig } from "@playwright/test";

// The interface in a real browser, against a real gate (e2e/site.ts):
// `npm run e2e`, which builds both first.
export default defineConfig({
  testDir: "./e2e",
  outputDir: "../target/e2e",
  timeout: 90_000,
  expect: { timeout: 15_000 },
  workers: 1,
  forbidOnly: !!process.env.CI,
  reporter: "list",
  use: { browserName: "chromium", trace: "retain-on-failure", screenshot: "only-on-failure" },
});
