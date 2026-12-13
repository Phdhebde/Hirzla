import { test, expect } from '@playwright/test';
import { PAGES, watch } from './helpers';

for (const path of PAGES) {
  test(`${path} loads cleanly under the CSP`, async ({ page }) => {
    const w = await watch(page);
    const res = await page.goto(path);
    expect(res?.status()).toBe(200);
    await expect(page.locator('h1')).toHaveCount(1);
    await expect(page.locator('main')).toBeVisible();
    await page.waitForLoadState('load');
    await page.waitForTimeout(300);
    w.assertClean();
  });
}

test('unknown page answers 404 with the site page', async ({ page }) => {
  const res = await page.goto('/nexiste-pas/');
  expect(res?.status()).toBe(404);
  await expect(page.locator('h1')).toContainText('n’existe pas');
});

test('skip link moves focus to the content', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium');
  await page.goto('/');
  await page.keyboard.press('Tab');
  await expect(page.locator('.lien-evitement')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('#contenu')).toBeFocused();
});
