import { defineConfig, devices } from "@playwright/test";

export default defineConfig({
  testDir: "tests/browser",
  forbidOnly: !!process.env.CI,
  retries: 0,
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: "npx vite preview",
    url: "http://localhost:4173",
    reuseExistingServer: !process.env.CI,
  },
});
