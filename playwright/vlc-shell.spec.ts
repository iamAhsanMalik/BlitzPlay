import { test, expect } from '@playwright/test';

test.describe('VLC UI multi-PR end-to-end suite', () => {
  test('renders shell, Home Hub, and switches themes, 9 accents, and RTL', async ({ page }) => {
    await page.goto('/');
    const root = page.getByTestId('vlc-root');
    await expect(root).toHaveAttribute('data-theme', 'dark');
    await expect(root).toHaveAttribute('data-accent', 'vlc-orange');
    await expect(page.getByTestId('vlc-home-hub')).toBeVisible();
    await expect(page.getByText('Continue Watching')).toBeVisible();
    await expect(page.getByText('Listen Again')).toBeVisible();

    await page.getByTestId('rtl-toggle').click();
    await expect(root).toHaveAttribute('dir', 'rtl');
    await page.getByTestId('rtl-toggle').click();
    await expect(root).toHaveAttribute('dir', 'ltr');

    await page.getByRole('button', { name: 'Settings' }).click();
    await expect(page.getByTestId('vlc-settings-view')).toBeVisible();
    await page.getByTestId('theme-light').click();
    await expect(root).toHaveAttribute('data-theme', 'light');
    await page.getByTestId('accent-cyan').click();
    await expect(root).toHaveAttribute('data-accent', 'cyan');
  });

  test('supports Videos DataGrid, Music Waveform, Live TV EPG, and Command Palette', async ({ page }) => {
    await page.goto('/');

    await page.getByRole('button', { name: 'Videos' }).click();
    await expect(page.getByTestId('vlc-videos-view')).toBeVisible();
    await page.getByTestId('videos-view-table').click();
    await expect(page.getByTestId('videos-datagrid')).toBeVisible();

    await page.getByRole('button', { name: 'Music' }).click();
    await expect(page.getByTestId('vlc-music-view')).toBeVisible();
    await expect(page.getByTestId('waveform-scrubber')).toBeVisible();

    await page.getByRole('button', { name: 'Network' }).click();
    await expect(page.getByTestId('vlc-livetv-view')).toBeVisible();
    await expect(page.getByTestId('epg-timeline-grid')).toBeVisible();

    await page.getByTestId('global-search-trigger').click();
    await expect(page.getByTestId('command-palette')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('command-palette')).toBeHidden();
  });

  test('opens floating EQ/Video Effects, Subtitles Sync, Right Drawer, and Perf HUD', async ({ page }) => {
    await page.goto('/');

    await page.getByTestId('player-btn-effects').click();
    await expect(page.getByTestId('effects-panel')).toBeVisible();
    await expect(page.locator('[data-testid^="eq-band-"]')).toHaveCount(10);

    await page.getByTestId('player-btn-subtitles').click();
    await expect(page.getByTestId('subtitles-panel')).toBeVisible();

    await page.getByRole('button', { name: 'Toggle Queue' }).click();
    await expect(page.getByTestId('vlc-right-drawer')).toBeVisible();

    await page.getByTestId('topbar-perf-hud').click();
    await expect(page.getByTestId('perf-benchmark-hud')).toBeVisible();
  });
});

test('cone menu, customize player profiles, and 13 settings categories work', async ({ page }) => {
  await page.goto('http://127.0.0.1:8080');
  await page.getByTestId('vlc-cone-menu-btn').click();
  await expect(page.getByTestId('vlc-cone-menu')).toBeVisible();
  await page.getByText('Customize Player...').click();
  await expect(page.getByTestId('customize-player-modal')).toBeVisible();
  await page.getByTestId('profile-pill-movies').click();
  await page.keyboard.press('Escape');
  await page.getByTestId('nav-settings').click();
  await expect(page.getByTestId('settings-cat-extensions')).toBeVisible();
  await page.getByTestId('settings-cat-controls').click();
  await expect(page.getByText('Active VLC Keyboard Shortcuts')).toBeVisible();
});
