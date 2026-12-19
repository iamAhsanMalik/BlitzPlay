import { defineConfig, devices } from "@playwright/test";

const staticDir = process.env.PLAYWRIGHT_STATIC_DIR ?? "../dist-web";

export default defineConfig({
  testDir: ".",
  timeout: 30_000,
  retries: process.env.CI ? 2 : 0,
  use: {
    baseURL: "http://127.0.0.1:8080/vlc-ui/",
    trace: "on-first-retry",
  },
  webServer: {
    command: `python3 -m http.server 8080 --directory ${staticDir}`,
    url: "http://127.0.0.1:8080/",
    reuseExistingServer: !process.env.CI,
    timeout: 60_000,
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
});
