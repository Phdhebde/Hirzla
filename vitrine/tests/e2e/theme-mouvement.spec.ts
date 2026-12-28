import { test, expect } from '@playwright/test';
import { openTools } from './helpers';

test('light and dark themes, automatic by default', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/');
  const bg = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
  expect(await bg()).toBe('rgb(255, 255, 255)');
  await openTools(page);
  await page.locator('[data-bascule-theme]').click(); // light
  await page.locator('[data-bascule-theme]').click(); // dark
  expect(await bg()).toBe('rgb(27, 32, 35)');
  await page.reload();
  expect(await bg()).toBe('rgb(27, 32, 35)');
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  expect(await bg()).toBe('rgb(27, 32, 35)');
});

test('reduced motion: no 3D scene, the still image stays', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/');
  await page.waitForLoadState('load');
  await page.waitForTimeout(2500);
  await expect(page.locator('.scene-3d canvas')).toHaveCount(0);
  await expect(page.locator('img.affiche')).toBeVisible();
  await expect(page.locator('[data-heros]')).not.toHaveClass(/heros-anime/);
});

test('motion allowed: the scene may load, without any error', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto('/');
  await page.waitForTimeout(3500);
  await page.mouse.wheel(0, 1200);
  await page.waitForTimeout(800);
  expect(errors).toEqual([]);
});
