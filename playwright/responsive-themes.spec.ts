import { test, expect } from "@playwright/test";

const ALL_ACCENTS = [
  "vlc-orange", "crimson", "amber", "emerald", "cyan",
  "cobalt", "violet", "pink", "silver",
] as const;

test.describe("Themes, 9 Accents, RTL, and Mobile Responsive", () => {
  test("cycles Dark / Light / System and switches all 9 accents", async ({ page }) => {
    await page.goto("./");
    const root = page.getByTestId("vlc-root");
    await expect(root).toBeVisible({ timeout: 20_000 });

    await expect(root).toHaveAttribute("data-theme", "dark");
    await page.getByTestId("theme-cycle-btn").click();
    await expect(root).toHaveAttribute("data-theme", "light");
    await page.getByTestId("theme-cycle-btn").click();
    await expect(root).toHaveAttribute("data-theme", "system");
    await page.getByTestId("theme-cycle-btn").click();
    await expect(root).toHaveAttribute("data-theme", "dark");

    await page.getByTestId("nav-settings").click();
    for (const accent of ALL_ACCENTS) {
      await page.getByTestId(`accent-${accent}`).click();
      await expect(root).toHaveAttribute("data-accent", accent);
    }
  });

  test("toggles RTL / LTR via topbar and Settings language switcher", async ({ page }) => {
    await page.goto("./");
    const root = page.getByTestId("vlc-root");
    await expect(root).toBeVisible({ timeout: 20_000 });

    const topbarRtl = page.getByTestId("vlc-topbar").getByTestId("rtl-toggle");
    await topbarRtl.click();
    await expect(root).toHaveAttribute("dir", "rtl");
    await topbarRtl.click();
    await expect(root).toHaveAttribute("dir", "ltr");

    await page.getByTestId("nav-settings").click();
    await page.getByRole("button", { name: "Arabic (RTL)" }).click();
    await expect(root).toHaveAttribute("dir", "rtl");
    await page.getByRole("button", { name: "English (US)" }).click();
    await expect(root).toHaveAttribute("dir", "ltr");
  });

  test("mobile viewport (390x844) has zero horizontal overflow and working More sheet", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("./");
    await expect(page.getByTestId("vlc-root")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("mobile-bottom-nav")).toBeVisible();

    const checkNoOverflow = async () => {
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth > window.innerWidth + 1,
      );
      expect(overflow).toBe(false);
    };

    await checkNoOverflow();
    await page.getByTestId("mobile-tab-more").click();
    await expect(page.getByTestId("mobile-more-sheet")).toBeVisible();
    await page.getByTestId("mobile-more-sheet").getByRole("button", { name: "Downloads" }).click();
    await expect(page.getByTestId("downloads-view")).toBeVisible();
    await checkNoOverflow();

    await page.getByTestId("mobile-bottom-nav").getByRole("button", { name: "Settings" }).click();
    await page.getByTestId("settings-cat-video").click();
    await expect(page.getByTestId("settings-view")).toHaveAttribute("data-mobile-detail", "true");
    await checkNoOverflow();
    await page.getByTestId("settings-mobile-back").click();
    await expect(page.getByTestId("settings-view")).toHaveAttribute("data-mobile-detail", "false");
  });
});
