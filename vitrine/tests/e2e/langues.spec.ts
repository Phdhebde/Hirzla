// Language switcher (header and footer), hreflang and the single 404 page.
import { test, expect } from '@playwright/test';
import { openTools, translatedPages } from './helpers';

const OTHERS = ['en', 'es', 'it', 'de'].filter((l) => translatedPages(l).includes(`/${l}/`));

test('every page announces x-default, in French', async ({ page }) => {
  await page.goto('/telecharger/');
  await expect(page.locator('html')).toHaveAttribute('lang', 'fr');
  await expect(page.locator('link[rel="alternate"][hreflang="x-default"]')).toHaveAttribute('href', 'https://hirzla.fr/telecharger/');
  await expect(page.locator('link[rel="alternate"][hreflang="fr"]')).toHaveAttribute('href', 'https://hirzla.fr/telecharger/');
});

test('a single language: no switcher', async ({ page }) => {
  test.skip(OTHERS.length > 0, 'translated pages are built');
  await page.goto('/');
  await expect(page.locator('[data-langues]')).toHaveCount(0);
  await expect(page.locator('.langues-pied')).toHaveCount(0);
});

test.describe('several languages', () => {
  test.skip(OTHERS.length === 0, 'no translated page is built yet');

  test('the header switcher lists the languages and goes to the same page', async ({ page }) => {
    await page.goto('/');
    const sw = page.locator('[data-langues]');
    await expect(sw).toHaveCount(1);
    await openTools(page);
    await sw.locator('summary').click();
    const links = sw.locator('a');
    await expect(links).toHaveCount(OTHERS.length + 1);
    const fr = sw.locator('a[hreflang="fr"]');
    await expect(fr).toHaveAttribute('aria-current', 'true');
    await expect(fr).toHaveAttribute('lang', 'fr');
    await expect(fr).toHaveText('Français');
    const lang = OTHERS[0]!;
    const other = sw.locator(`a[hreflang="${lang}"]`);
    await expect(other).toHaveAttribute('href', `/${lang}/`);
    await expect(other).toHaveAttribute('lang', lang);
    await other.click();
    await expect(page).toHaveURL(new RegExp(`/${lang}/$`));
    await expect(page.locator('html')).toHaveAttribute('lang', lang);
    await expect(page.locator(`[data-langues] a[hreflang="${lang}"]`)).toHaveAttribute('aria-current', 'true');
    await expect(page.locator('[data-langues] a[hreflang="fr"]')).toHaveAttribute('href', '/');
    // Reciprocal hreflang.
    await expect(page.locator('link[rel="alternate"][hreflang="fr"]')).toHaveAttribute('href', 'https://hirzla.fr/');
    await expect(page.locator(`link[rel="alternate"][hreflang="${lang}"]`)).toHaveAttribute('href', `https://hirzla.fr/${lang}/`);
    await expect(page.locator('link[rel="alternate"][hreflang="x-default"]')).toHaveAttribute('href', 'https://hirzla.fr/');
  });

  test('the switcher works from the keyboard and closes on Escape', async ({ page, isMobile }) => {
    test.skip(isMobile);
    await page.goto('/');
    const summary = page.locator('[data-langues] summary');
    await summary.focus();
    await page.keyboard.press('Enter');
    await expect(page.locator('[data-langues]')).toHaveAttribute('open', '');
    await page.keyboard.press('Escape');
    await expect(page.locator('[data-langues]')).not.toHaveAttribute('open', '');
    await expect(summary).toBeFocused();
  });

  test('the footer lists the languages', async ({ page }) => {
    await page.goto('/');
    const foot = page.locator('.langues-pied a');
    await expect(foot).toHaveCount(OTHERS.length + 1);
    await expect(page.locator('.langues-pied a[aria-current="true"]')).toHaveAttribute('hreflang', 'fr');
  });

  test('the 404 page links to the home page of every language', async ({ page }) => {
    await page.goto('/nexiste-pas/');
    for (const l of OTHERS) await expect(page.locator(`main a[hreflang="${l}"]`)).toHaveAttribute('href', `/${l}/`);
  });
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });
  test('the switcher opens', async ({ page }) => {
    test.skip(OTHERS.length === 0, 'no translated page is built yet');
    await page.goto('/');
    await openTools(page);
    await page.locator('[data-langues] summary').click();
    await expect(page.locator(`[data-langues] a[hreflang="${OTHERS[0]}"]`)).toBeVisible();
  });
});
