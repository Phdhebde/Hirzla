import { expect, type Page } from '@playwright/test';

export const PAGES = [
  '/', '/securite/', '/serveur/', '/telecharger/', '/contact/', '/faq/', '/glossaire/', '/comparatif/',
  '/guides/', '/guides/choisir-un-gestionnaire-de-mots-de-passe/', '/generateur-de-mot-de-passe/',
  '/post-quantique/', '/entreprise/', '/hors-ligne/', '/alternative-keepass/',
  '/gestionnaire-de-mots-de-passe-open-source/', '/licence/', '/confidentialite/', '/mentions-legales/',
  '/code-signing-policy/', '/accessibilite/', '/securite/signaler/',
];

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
