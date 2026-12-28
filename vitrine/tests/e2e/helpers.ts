import { expect, type Page } from '@playwright/test';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const DIST = fileURLToPath(new URL('../../dist/', import.meta.url));

/** Translated pages found in dist/ (/en/…, /es/…, /it/…, /de/…). */
export function translatedPages(lang?: string): string[] {
  const out: string[] = [];
  const walk = (dir: string, url: string) => {
    if (!existsSync(dir)) return;
    if (existsSync(path.join(dir, 'index.html'))) out.push(url);
    for (const e of readdirSync(dir, { withFileTypes: true })) if (e.isDirectory()) walk(path.join(dir, e.name), `${url}${e.name}/`);
  };
  for (const l of lang ? [lang] : ['en', 'es', 'it', 'de']) walk(path.join(DIST, l), `/${l}/`);
  return out;
}

export const FRENCH_PAGES = [
  '/', '/securite/', '/serveur/', '/telecharger/', '/contact/', '/faq/', '/glossaire/', '/comparatif/',
  '/guides/', '/guides/choisir-un-gestionnaire-de-mots-de-passe/', '/generateur-de-mot-de-passe/',
  '/post-quantique/', '/entreprise/', '/hors-ligne/', '/alternative-keepass/',
  '/gestionnaire-de-mots-de-passe-open-source/', '/licence/', '/confidentialite/', '/mentions-legales/',
  '/code-signing-policy/', '/accessibilite/', '/securite/signaler/',
];

/** Every page tested: the French pages, then each translated page that is built. */
export const PAGES = [...FRENCH_PAGES, ...translatedPages()];

/** Records console errors, CSP violations and any request leaving the local site. */
export async function watch(page: Page) {
  const problems: string[] = [];
  page.on('console', (m) => { if (m.type() === 'error') problems.push(`console: ${m.text()}`); });
  page.on('pageerror', (e) => problems.push(`pageerror: ${e.message}`));
  page.on('request', (r) => {
    const u = new URL(r.url());
    if (u.hostname !== 'localhost' && u.protocol !== 'data:' && u.protocol !== 'blob:') problems.push(`third-party request: ${r.url()}`);
  });
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (e) => {
      console.error(`CSP violation: ${e.violatedDirective} ${e.blockedURI}`);
    });
  });
  return {
    problems,
    assertClean: () => expect(problems, problems.join('\n')).toEqual([]),
  };
}

/** On a phone the language and theme switches sit in the opened menu. */
export async function openTools(page: Page): Promise<void> {
  const menu = page.locator('.menu-mobile');
  if ((await menu.isVisible()) && (await menu.getAttribute('open')) === null) await menu.locator(':scope > summary').click();
}
