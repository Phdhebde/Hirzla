import { test, expect } from '@playwright/test';

const PREFIX = 'https://github.com/Phdhebde/Hirzla/releases/download/';

async function checkCards(page: import('@playwright/test').Page) {
  for (const id of ['windows', 'macos', 'deb', 'rpm', 'cli', 'extension', 'server', 'android', 'ios']) {
    await expect(page.locator(`#${id}`)).toBeVisible();
  }
  const links = await page.locator('a[href*="/releases/download/"]').evaluateAll((as) => as.map((a) => (a as HTMLAnchorElement).href));
  expect(links.length).toBeGreaterThan(7);
  for (const l of links) expect(l.startsWith(PREFIX)).toBe(true);
  await expect(page.locator('#android')).toContainText('pas encore publiée');
  await expect(page.locator('#android a[href*="play.google"], #ios a[href*="apps.apple"]')).toHaveCount(0);
}

test('download page with JavaScript', async ({ page }) => {
  await page.goto('/telecharger/');
  await checkCards(page);
  await expect(page.locator('.empreinte-valeur').first()).toHaveText(/^[0-9a-f]{64}$/);
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  test('every card and link is there', async ({ page }) => {
    await page.goto('/telecharger/');
    await checkCards(page);
    await expect(page.locator('[data-verifier-version]')).toBeHidden();
  });
  test('home page keeps its content and download button', async ({ page }) => {
    await page.goto('/');
    await expect(page.locator('[data-telecharger]')).toHaveAttribute('href', '/telecharger/');
    await expect(page.locator('img.affiche')).toBeVisible();
  });
});

test('the visitor system is highlighted on desktop', async ({ page, isMobile }) => {
  test.skip(isMobile);
  await page.goto('/telecharger/');
  // Playwright's desktop Chrome reports Windows, macOS or Linux depending on the host.
  await expect(page.locator('.telechargement.mis-en-avant').first()).toBeVisible();
});
