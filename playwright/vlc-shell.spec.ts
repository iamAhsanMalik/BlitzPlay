import { test, expect } from "@playwright/test";

test("renders VLC shell, switches sections, toggles playback and panels", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/");

  await expect(page.getByRole("navigation", { name: "Library navigation" })).toBeVisible({
    timeout: 30_000,
  });

  // Switch to Videos view
  await page.getByRole("button", { name: "Videos" }).click();
  await expect(page.getByRole("heading", { name: "Videos" })).toBeVisible();

  // Toggle Play / Pause in the bottom player bar
  const playBtn = page.getByRole("button", { name: /^(Play|Pause)$/ });
  await playBtn.click();

  // Open 10-band Equalizer floating panel
  await page.getByRole("button", { name: "Equalizer" }).click();
  await expect(page.getByText("10-Band Equalizer")).toBeVisible();

  // Toggle Right Queue Drawer
  await page.getByRole("button", { name: "Toggle Queue" }).click();
  await expect(page.getByRole("tab", { name: "Queue" })).toBeVisible();
});
