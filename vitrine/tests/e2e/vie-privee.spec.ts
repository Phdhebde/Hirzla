// RGPD / CNIL: no cookie, no storage but the theme choice, no third-party request, no tracker.
import { test, expect } from '@playwright/test';
import { openTools, PAGES, watch } from './helpers';

test('browsing every page sets no cookie and no storage, and calls no third party', async ({ page, context }) => {
  const w = await watch(page);
  for (const path of PAGES) {
    await page.goto(path);
    await page.waitForLoadState('load');
  }
  expect(await context.cookies()).toEqual([]);
  const storage = await page.evaluate(() => ({
    local: Object.keys(localStorage),
    session: Object.keys(sessionStorage),
    cookie: document.cookie,
  }));
  expect(storage).toEqual({ local: [], session: [], cookie: '' });
  w.assertClean();
});

test('the theme switch stores only "hirzla-theme"', async ({ page, context }) => {
  await page.goto('/');
  await openTools(page);
  const btn = page.locator('[data-bascule-theme]');
  await btn.click();
  expect(await page.evaluate(() => Object.keys(localStorage))).toEqual(['hirzla-theme']);
  await btn.click();
  await btn.click(); // back to automatic: the key is removed
  expect(await page.evaluate(() => Object.keys(localStorage))).toEqual([]);
  expect(await context.cookies()).toEqual([]);
});

test('the version check calls GitHub only on click', async ({ page }) => {
  const calls: string[] = [];
  await page.route('https://api.github.com/**', (route) => {
    calls.push(route.request().url());
    return route.fulfill({ json: { tag_name: 'v99.0.0', html_url: 'https://github.com/Phdhebde/Hirzla/releases/tag/v99.0.0' } });
  });
  await page.goto('/telecharger/');
  await page.waitForTimeout(500);
  expect(calls).toEqual([]);
  await page.locator('[data-verifier-version]').click();
  await expect(page.locator('[data-resultat-version] a')).toHaveAttribute('href', 'https://github.com/Phdhebde/Hirzla/releases/tag/v99.0.0');
  expect(calls).toEqual(['https://api.github.com/repos/Phdhebde/Hirzla/releases/latest']);
});

test('the generator sends nothing', async ({ page }) => {
  const w = await watch(page);
  const requests: string[] = [];
  await page.goto('/generateur-de-mot-de-passe/');
  // The browser may fetch the favicon late (it depends on the colour scheme): not a request
  // made by the generator.
  page.on('request', (r) => { if (!/\/favicon[^/]*$/.test(new URL(r.url()).pathname)) requests.push(r.url()); });
  await page.locator('[data-generer]').click();
  await page.locator('input[value="passphrase"]').check({ force: true });
  await page.locator('[data-generer]').click();
  expect(requests).toEqual([]);
  w.assertClean();
});
