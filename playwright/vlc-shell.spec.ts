import { test, expect, type Page } from "@playwright/test";

async function openApp(page: Page) {
  await page.goto("./");
  await expect(page.getByTestId("vlc-root")).toBeVisible({ timeout: 20_000 });
}

test.describe("VLC UI shell & flows", () => {
  test("navigates all 9 sidebar sections and updates stage heading", async ({ page }) => {
    await openApp(page);
    const sections = [
      ["nav-home", "Home", "vlc-home-hub"],
      ["nav-videos", "Videos", "vlc-videos-view"],
      ["nav-music", "Music", "vlc-music-view"],
      ["nav-playlists", "Playlists", "playlists-view"],
      ["nav-folders", "Folders", "folders-view"],
      ["nav-network", "Network", "vlc-livetv-view"],
      ["nav-recent", "Recent", "recent-view"],
      ["nav-downloads", "Downloads", "downloads-view"],
      ["nav-settings", "Settings", "settings-view"],
    ] as const;

    for (const [navId, heading, viewTestId] of sections) {
      await page.getByTestId(navId).click();
      await expect(page.locator("h1.vlc-stage-title")).toHaveText(heading);
      await expect(page.getByTestId(viewTestId)).toBeVisible();
    }
  });

  test("playback bar controls, mute, and resume pill", async ({ page }) => {
    await openApp(page);
    await expect(page.getByTestId("resume-pill")).toBeVisible();
    await page.getByRole("button", { name: "Continue", exact: true }).click();
    await expect(page.getByTestId("resume-pill")).toBeHidden();
    await expect(page.getByRole("button", { name: "Pause", exact: true })).toBeVisible();

    await page.getByRole("button", { name: "Mute toggle" }).click();
    await expect(page.getByTestId("cone-volume-slider")).toBeVisible();
    await page.getByRole("button", { name: "Mute toggle" }).click();
  });

  test("Videos DataGrid, Music Waveform, Live TV EPG, and Downloads", async ({ page }) => {
    await openApp(page);

    await page.getByTestId("nav-videos").click();
    await page.getByTestId("videos-view-table").click();
    await expect(page.getByTestId("videos-datagrid")).toBeVisible();

    await page.getByTestId("nav-music").click();
    const wf = page.getByTestId("waveform-scrubber");
    await expect(wf).toBeVisible();
    await wf.focus();
    await page.keyboard.press("ArrowRight");

    await page.getByTestId("nav-network").click();
    await expect(page.getByTestId("epg-timeline-grid")).toBeVisible();

    await page.getByTestId("nav-downloads").click();
    await page.getByTestId("dl-url-input").fill("https://example.org/demo.mp4");
    await page.getByTestId("dl-add-btn").click();
    await expect(page.getByText("Stream · demo.mp4")).toBeVisible();
  });

  test("Equalizer (10 bands + 3 tabs), Subtitles (RTL + sync), and Queue Drawer", async ({ page }) => {
    await openApp(page);

    await page.getByTestId("player-btn-effects").click();
    await expect(page.getByTestId("effects-panel")).toBeVisible();
    await expect(page.locator('[data-testid^="eq-band-"]')).toHaveCount(10);
    await page.getByRole("tab", { name: "Video Effects" }).click();
    await expect(page.getByTestId("video-fx-reset-btn")).toBeVisible();
    await page.getByRole("tab", { name: "Spatializer" }).click();
    await expect(page.getByRole("switch", { name: "Enable Spatializer" })).toBeVisible();

    await page.getByTestId("player-btn-subtitles").click();
    await expect(page.getByTestId("subtitles-panel")).toBeVisible();
    await expect(page.getByTestId("effects-panel")).toBeHidden();
    await page.getByRole("button", { name: /Urdu/i }).click();
    await expect(page.getByTestId("stage-subtitle-overlay")).toHaveAttribute("dir", "rtl");
    await page.getByRole("button", { name: "+50ms" }).click();
    await expect(page.getByText("+50 ms")).toBeVisible();

    await page.getByRole("button", { name: "Toggle Queue" }).click();
    await expect(page.getByTestId("vlc-right-drawer")).toBeVisible();
    await page.getByRole("tab", { name: "Bookmarks" }).click();
    await page.getByTestId("add-bookmark-btn").click();
  });

  test("Command Palette, Cone Menu, Customize Player, Onboarding Wizard, and Perf HUD", async ({ page }) => {
    await openApp(page);

    await page.getByTestId("global-search-trigger").click();
    await expect(page.getByTestId("command-palette")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("command-palette")).toBeHidden();

    await page.getByTestId("vlc-cone-menu-btn").click();
    await expect(page.getByTestId("vlc-cone-menu")).toBeVisible();
    await page.getByText("Customize Player...").click();
    await expect(page.getByTestId("customize-player-modal")).toBeVisible();
    await page.getByTestId("profile-pill-movies").click();
    await page.keyboard.press("Escape");

    await page.getByTestId("vlc-cone-menu-btn").click();
    await page.getByText("Welcome Setup Wizard").click();
    await expect(page.getByTestId("onboarding-wizard")).toBeVisible();
    await page.getByRole("button", { name: "Continue" }).click();
    await expect(page.getByText("Pick Your Accent Color")).toBeVisible();
    await page.getByRole("button", { name: "Continue" }).click();
    await expect(page.getByText("Choose a Player Profile")).toBeVisible();
    await page.getByRole("button", { name: "Continue" }).click();
    await expect(page.getByText("You're All Set")).toBeVisible();
    await page.getByRole("button", { name: "Start Watching" }).click();
    await expect(page.getByTestId("onboarding-wizard")).toBeHidden();

    await page.getByTestId("topbar-perf-hud").click();
    await expect(page.getByTestId("perf-benchmark-hud")).toBeVisible();
  });

  test("all 13 Settings categories render cleanly", async ({ page }) => {
    await openApp(page);
    await page.getByTestId("nav-settings").click();
    const cats = [
      "general", "interface", "privacy", "controls", "playback", "video",
      "audio", "subtitles", "library", "network", "performance", "recording", "extensions",
    ];
    for (const c of cats) {
      await page.getByTestId(`settings-cat-${c}`).click();
    }
    await page.getByTestId("settings-cat-controls").click();
    await expect(page.getByText("Active VLC Keyboard Shortcuts")).toBeVisible();
  });
});
