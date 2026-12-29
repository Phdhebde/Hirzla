// Home page: search, profiles, blind server demonstration, and the animated opening.
import { test, expect, type Page } from '@playwright/test';
import { watch } from './helpers';

const HOMES = [
  { url: '/', query: 'keepass', answer: /KeePass/, none: 'zzzz' },
  { url: '/en/', query: 'team', answer: /team/i, none: 'zzzz' },
  { url: '/es/', query: 'equipo', answer: /equipo/i, none: 'zzzz' },
  { url: '/it/', query: 'team', answer: /team/i, none: 'zzzz' },
  { url: '/de/', query: 'team', answer: /team/i, none: 'zzzz' },
];

test.describe('still version', () => {
  test.beforeEach(async ({ page }) => { await page.emulateMedia({ reducedMotion: 'reduce' }); });

  for (const h of HOMES) {
    test(`${h.url} the search answers in the page and sends nothing`, async ({ page }) => {
      const w = await watch(page);
      await page.goto(h.url);
      const sent: string[] = [];
      page.on('request', (r) => { if (!/\/favicon[^/]*$|\/_astro\//.test(new URL(r.url()).pathname)) sent.push(r.url()); });
      const field = page.locator('[data-question]');
      const answers = page.locator('[data-reponses] li:not([hidden])');
      await field.fill(h.query);
      await expect(answers.first()).toBeVisible();
      await expect(page.locator('[data-reponses]')).toContainText(h.answer);
      expect(await answers.count()).toBeLessThanOrEqual(3);
      await field.fill(h.none);
      await expect(page.locator('[data-aucune]')).toBeVisible();
      await field.press('Escape');
      await expect(page.locator('[data-reponses]')).toBeHidden();
      expect(sent).toEqual([]);
      w.assertClean();
    });
  }

  test('Enter opens the first answer', async ({ page }) => {
    await page.goto('/');
    await page.locator('[data-question]').fill('keepass');
    const href = await page.locator('[data-reponses] li:not([hidden]) a').first().getAttribute('href');
    await page.locator('[data-question]').press('Enter');
    await expect(page).toHaveURL(new RegExp(`${href}$`));
  });

  test('one profile at a time', async ({ page }) => {
    await page.goto('/');
    const buttons = page.locator('[data-choix] button');
    await expect(page.locator('[data-profil]:visible')).toHaveCount(1);
    await buttons.nth(1).click();
    await expect(buttons.nth(1)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('[data-profil]').nth(1)).toBeVisible();
    await expect(page.locator('[data-profil]').first()).toBeHidden();
  });

  test('the blind server shows an encrypted block that changes with the text', async ({ page }) => {
    const w = await watch(page);
    await page.goto('/');
    const block = page.locator('[data-bloc]');
    await block.scrollIntoViewIfNeeded();
    await expect(block).toHaveText(/^([0-9a-f]{2} ){168}…$/);
    const before = await block.textContent();
    await page.locator('[data-secret]').fill('exemple');
    await expect(block).not.toHaveText(before ?? '');
    w.assertClean();
  });
});

/** Software rendering is refused by the page: the checks are lifted for this test. */
async function allowSoftwareGl(page: Page) {
  await page.addInitScript(() => {
    const get = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, type: string, options?: Record<string, unknown>) {
      if (options) delete options['failIfMajorPerformanceCaveat'];
      return get.call(this, type as '2d', options);
    } as unknown as typeof get;
    const ext = WebGL2RenderingContext.prototype.getExtension;
    WebGL2RenderingContext.prototype.getExtension = function (this: WebGL2RenderingContext, name: string) {
      return name === 'WEBGL_debug_renderer_info' ? null : ext.call(this, name as 'OCULUS_multiview');
    } as unknown as typeof ext;
    Object.defineProperty(navigator, 'hardwareConcurrency', { get: () => 8 });
    Object.defineProperty(navigator, 'deviceMemory', { get: () => 8 });
  });
}

test('the animated opening: scene, skip link, and still version on demand', async ({ page, isMobile }) => {
  test.skip(isMobile, 'covered on desktop');
  test.slow();
  await allowSoftwareGl(page);
  const w = await watch(page);
  await page.goto('/');
  const gl = await page.evaluate(() => !!document.createElement('canvas').getContext('webgl2'));
  test.skip(!gl, 'no WebGL 2 on this machine');
  const hero = page.locator('[data-heros]');
  await expect(hero).toHaveClass(/heros-anime/);
  await expect(hero).toHaveClass(/scene-prete/, { timeout: 30_000 });
  // The two layers can be broken by hand; both down is said in words.
  await page.evaluate(() => {
    const h = document.querySelector<HTMLElement>('[data-heros]')!;
    window.scrollTo(0, (h.offsetHeight - innerHeight) * 0.75);
  });
  const buttons = page.locator('[data-couche]');
  await expect(buttons.first()).toBeVisible();
  await buttons.nth(0).click();
  await expect(buttons.nth(0)).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('[data-etat="0"]')).toHaveClass(/cede/);
  await expect(page.locator('[data-etat="2"]')).not.toHaveClass(/cede/);
  await buttons.nth(1).click();
  await expect(page.locator('[data-etat="2"]')).toHaveClass(/cede/);
  // Asking for less motion brings the still page back at once.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect(hero).not.toHaveClass(/heros-anime/);
  await expect(page.locator('.scene-3d canvas')).toHaveCount(0);
  w.assertClean();
});

test('without a graphics card the page stays still', async ({ page }) => {
  await page.goto('/');
  const software = await page.evaluate(() => {
    const gl = document.createElement('canvas').getContext('webgl2');
    const info = gl?.getExtension('WEBGL_debug_renderer_info');
    return !!gl && !!info && /swiftshader|llvmpipe/i.test(String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)));
  });
  test.skip(!software, 'this machine draws with a graphics card');
  await page.waitForTimeout(3000); // the opening is set up when the page is idle, 2.5 s at most
  await expect(page.locator('[data-heros]')).not.toHaveClass(/heros-anime/);
  await expect(page.locator('img.affiche')).toBeVisible();
});
