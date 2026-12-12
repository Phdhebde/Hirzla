// Renders the static image of the vault from the very same scene (src/scripts/vault3d.ts):
// starts the Astro dev server, imports the scene module in a headless Chromium, sets the
// final (sealed) state and screenshots the transparent canvas to src/assets/coffre-scelle.png.
// Run after any change to the scene: `npm run poster`. The PNG is committed; astro:assets
// turns it into AVIF and WebP at build time.
import { spawn, execFileSync } from 'node:child_process';
import { chromium } from '@playwright/test';

const PORT = 4399;
const server = spawn(process.platform === 'win32' ? 'npx.cmd' : 'npx', ['astro', 'dev', '--port', String(PORT)], {
  stdio: ['ignore', 'pipe', 'inherit'], shell: process.platform === 'win32',
});
await new Promise((resolve, reject) => {
  const t = setTimeout(() => reject(new Error('dev server timeout')), 60_000);
  server.stdout.on('data', (d) => { if (String(d).includes(`${PORT}`)) { clearTimeout(t); resolve(); } });
});

const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 1400 }, deviceScaleFactor: 1 });
  await page.goto(`http://localhost:${PORT}/?sans-3d`);
  await page.evaluate(async () => {
    document.body.innerHTML = '<div id="affiche" style="width:1100px;height:1100px;position:fixed;left:0;top:0"></div>';
    document.body.style.background = 'transparent';
    const m = await import('/src/scripts/vault3d.ts');
    const v = m.createVaultScene(document.getElementById('affiche'));
    v.setProgress(1);
    await new Promise((r) => setTimeout(r, 2600)); // let the intro settle
    v.setProgress(0.999); v.setProgress(1);
    await new Promise((r) => setTimeout(r, 300));
  });
  await page.locator('#affiche canvas').screenshot({ path: 'src/assets/coffre-scelle.png', omitBackground: true });
  console.log('src/assets/coffre-scelle.png written');
} finally {
  await browser.close();
  if (process.platform === 'win32') {
    try { execFileSync('taskkill', ['/pid', String(server.pid), '/f', '/t'], { stdio: 'ignore' }); } catch { /* already gone */ }
  } else server.kill();
}
process.exit(0);
