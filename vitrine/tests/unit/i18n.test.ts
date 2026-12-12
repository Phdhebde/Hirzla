// Language table, addresses and shared strings (src/i18n).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { LANGS, LANG_INFO, langFromPath } from '../../src/i18n/langs.ts';
import { ROUTES, ROUTE_KEYS, path, routeKeyOf, pageFileCandidates } from '../../src/i18n/routes.ts';
import { UI, fill } from '../../src/i18n/ui.ts';

test('language of a path', () => {
  assert.equal(langFromPath('/'), 'fr');
  assert.equal(langFromPath('/securite/'), 'fr');
  assert.equal(langFromPath('/en/'), 'en');
  assert.equal(langFromPath('/de/sicherheit/melden/'), 'de');
  assert.equal(langFromPath('/fr/'), 'fr');
  assert.equal(langFromPath('/entreprise/'), 'fr');
  assert.equal(langFromPath('/code-signing-policy/'), 'fr');
});

test('language metadata', () => {
  assert.deepEqual([...LANGS], ['fr', 'en', 'es', 'it', 'de']);
  assert.deepEqual(LANGS.map((l) => LANG_INFO[l].og), ['fr_FR', 'en_GB', 'es_ES', 'it_IT', 'de_DE']);
  assert.deepEqual(LANGS.map((l) => LANG_INFO[l].schema), ['fr-FR', 'en-GB', 'es-ES', 'it-IT', 'de-DE']);
});

test('the French addresses do not change', () => {
  assert.deepEqual(ROUTE_KEYS.map((k) => ROUTES[k].fr).sort(), [
    '/', '/accessibilite/', '/alternative-keepass/', '/code-signing-policy/', '/comparatif/', '/confidentialite/',
    '/contact/', '/entreprise/', '/faq/', '/generateur-de-mot-de-passe/', '/gestionnaire-de-mots-de-passe-open-source/',
    '/glossaire/', '/guides/', '/hors-ligne/', '/licence/', '/mentions-legales/', '/post-quantique/', '/securite/',
    '/securite/signaler/', '/serveur/', '/telecharger/',
  ]);
});

test('every address is unique, prefixed by its language and round-trips', () => {
  const seen = new Map<string, string>();
  for (const key of ROUTE_KEYS) {
    if (key === 'codeSigning') {
      for (const lang of LANGS) assert.equal(path(key, lang), '/code-signing-policy/');
      assert.deepEqual(routeKeyOf('/code-signing-policy/'), { key, lang: 'en' });
      continue;
    }
    for (const lang of LANGS) {
      const p = path(key, lang);
      assert.match(p, /^\/([a-z0-9-]+\/)*$/, p);
      if (lang !== 'fr') assert.ok(p.startsWith(`/${lang}/`), p);
      assert.equal(langFromPath(p), lang, p);
      assert.ok(!seen.has(p), `${p} used by ${seen.get(p)} and ${key}`);
      seen.set(p, key);
      assert.deepEqual(routeKeyOf(p), { key, lang });
    }
  }
  assert.equal(routeKeyOf('/nexiste-pas/'), undefined);
});

test('page files of an address', () => {
  assert.deepEqual(pageFileCandidates('/'), ['/src/pages/index.astro']);
  assert.deepEqual(pageFileCandidates('/en/download/'), ['/src/pages/en/download.astro', '/src/pages/en/download/index.astro']);
});

function shape(v: unknown): unknown {
  if (typeof v === 'function') return 'function';
  if (Array.isArray(v)) return `array:${v.length}`;
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).sort(([a], [b]) => a.localeCompare(b)).map(([k, x]) => [k, shape(x)]));
  return typeof v;
}

function strings(v: unknown, at = ''): [string, string][] {
  if (typeof v === 'string') return [[at, v]];
  if (v && typeof v === 'object') return Object.entries(v).flatMap(([k, x]) => strings(x, `${at}.${k}`));
  return [];
}

test('shared strings: same keys in every language, nothing empty', () => {
  for (const lang of LANGS) {
    assert.deepEqual(shape(UI[lang]), shape(UI.fr), lang);
    for (const [at, s] of strings(UI[lang])) assert.ok(s.trim(), `${lang}${at} is empty`);
  }
});

test('shared strings: never "certified", the application stays French', () => {
  for (const lang of LANGS) {
    for (const [at, s] of strings(UI[lang])) {
      // Only negative mentions ("neither certified nor qualified") are allowed, besides the
      // Authenticode certificate of the Windows installer.
      if (/certifi|zertifiziert/i.test(s) && !/Authenticode/.test(s)) assert.match(s, /(^|\s)(ni|neither|né|weder)\s/i, `${lang}${at}`);
    }
  }
  for (const lang of LANGS.filter((l) => l !== 'fr')) assert.ok(UI[lang].appInFrench.length > 10);
});

test('placeholders', () => {
  assert.equal(fill(UI.en.footer.downloadVersion, { version: '2.2.0' }), 'Download version 2.2.0');
  assert.equal(fill('{a} {b}', { a: 1 }), '1 {b}');
});
