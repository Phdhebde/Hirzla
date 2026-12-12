// Screenshots for the pull request: main pages, light and dark, desktop and mobile.
// Usage: node scripts/screenshots.mjs <output dir> (needs a built dist/).
import { spawn } from 'node:child_process';
import { chromium, devices } from '@playwright/test';

const out = process.argv[2] ?? 'captures';
const server = spawn(process.execPath, ['tests/serve-dist.mjs'], { env: { ...process.env, PORT: '4377' }, stdio: 'ignore' });
await new Promise((r) => setTimeout(r, 800));
const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
const pages = [['accueil', '/'], ['securite', '/securite/'], ['serveur', '/serveur/'], ['telecharger', '/telecharger/'], ['generateur', '/generateur-de-mot-de-passe/'], ['guide', '/guides/choisir-un-gestionnaire-de-mots-de-passe/']];
try {
  for (const [vp, opts] of [['bureau', { viewport: { width: 1440, height: 900 } }], ['mobile', devices['Pixel 7']]]) {
    for (const scheme of ['dark', 'light']) {
      const ctx = await browser.newContext({ ...opts, colorScheme: scheme, reducedMotion: 'no-preference' });
      const page = await ctx.newPage();
      for (const [name, path] of pages) {
        await page.goto(`http://localhost:4377${path}`);
        await page.waitForLoadState('load');
        await page.waitForTimeout(name === 'accueil' ? 3000 : 400);
        await page.screenshot({ path: `${out}/${name}-${vp}-${scheme === 'dark' ? 'sombre' : 'clair'}.png`, fullPage: name !== 'accueil' });
      }
      await ctx.close();
    }
  }
} finally {
  await browser.close();
  server.kill();
}
console.log(`screenshots in ${out}`);
