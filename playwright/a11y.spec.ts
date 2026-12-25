import { test, expect, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const WCAG_TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"];

async function assertNoSeriousViolations(page: Page) {
  const results = await new AxeBuilder({ page }).withTags(WCAG_TAGS).analyze();
  const blocking = results.violations.filter(
    (v) => v.impact === "critical" || v.impact === "serious",
  );
  expect(blocking, JSON.stringify(blocking, null, 2)).toEqual([]);
}

test.describe("WCAG 2.1 AA Accessibility (Axe-core)", () => {
  test("Home Hub (dark default) has zero critical/serious violations", async ({ page }) => {
    await page.goto("./");
    await expect(page.getByTestId("vlc-root")).toBeVisible({ timeout: 20_000 });
    await assertNoSeriousViolations(page);
  });

  test("Settings view (light + high-contrast) has zero critical/serious violations", async ({ page }) => {
    await page.goto("./");
    await expect(page.getByTestId("vlc-root")).toBeVisible({ timeout: 20_000 });
    await page.getByTestId("nav-settings").click();
    await page.getByTestId("theme-mode-light").click();
    await page.getByTestId("settings-cat-interface").click();
    await page.getByRole("switch", { name: "Increase text contrast" }).click();
    await assertNoSeriousViolations(page);
  });

  test("Videos DataGrid, Equalizer, Subtitles, and Queue Drawer have zero critical/serious violations", async ({ page }) => {
    await page.goto("./");
    await expect(page.getByTestId("vlc-root")).toBeVisible({ timeout: 20_000 });
    await page.getByTestId("nav-videos").click();
    await page.getByTestId("videos-view-table").click();
    await assertNoSeriousViolations(page);

    await page.getByTestId("player-btn-effects").click();
    await assertNoSeriousViolations(page);

    await page.getByTestId("player-btn-subtitles").click();
    await assertNoSeriousViolations(page);

    await page.getByRole("button", { name: "Toggle Queue" }).click();
    await assertNoSeriousViolations(page);
  });
});
