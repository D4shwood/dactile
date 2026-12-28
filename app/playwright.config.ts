import { defineConfig } from "@playwright/test";
import type { Wears } from "./e2e/site";

// The interface in a real browser, against a real gate (e2e/site.ts):
// `npm run e2e`, which builds both first. Everything a play needs is tried in
// both looks; what only the new one has is in look.spec.ts.
export default defineConfig<Wears>({
  testDir: "./e2e",
  outputDir: "../target/e2e",
  timeout: 90_000,
  expect: { timeout: 15_000 },
  workers: 1,
  forbidOnly: !!process.env.CI,
  reporter: "list",
  projects: [
    { name: "new" },
    { name: "old", use: { wears: "classic" }, testIgnore: ["look.spec.ts", "dakt.spec.ts"] },
  ],
  use: { browserName: "chromium", trace: "retain-on-failure", screenshot: "only-on-failure" },
});
