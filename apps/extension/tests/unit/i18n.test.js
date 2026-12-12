// The extension's catalogs (ADR 0096): every language has exactly the keys of French with the
// same placeholders, every key used in the code or the pages exists, every key is used, and
// no French text is left in the code or the pages (node --test).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

import { ERROR_MESSAGES } from '../../src/lib/decide.js';
import { catalogTranslator, formatList, LANGUAGES, plural, setTranslator, t, uiLanguage } from '../../src/lib/i18n.js';
import { catalog, LOCALES, useLanguage } from './catalog.js';

const SRC = path.resolve(LOCALES, '..');
const KEY = /^[A-Za-z0-9_]+$/;

/** The files of `dir`, recursively, `_locales` excepted. */
function files(dir, ext) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) {
      if (e.name !== '_locales') out.push(...files(p, ext));
    } else if (e.name.endsWith(ext)) {
      out.push(p);
    }
  }
  return out.sort();
}

const JS = files(SRC, '.js');
const HTML = files(SRC, '.html');
const read = (p) => fs.readFileSync(p, 'utf8');
const rel = (p) => path.relative(SRC, p);

const fr = catalog('fr');
const frKeys = Object.keys(fr).sort();

/** The named placeholders of an entry, with their content, and the `$name$` used in its text. */
function placeholders(entry) {
  const declared = Object.fromEntries(
    Object.entries(entry.placeholders ?? {}).map(([k, v]) => [k.toLowerCase(), v.content]),
  );
  const used = [...entry.message.matchAll(/\$([A-Za-z0-9_@]+)\$/g)].map((m) => m[1].toLowerCase()).sort();
  return { declared, used };
}

/**
 * The string literals of a JavaScript source, comments left out. A small lexer: strings,
 * templates (with their `${}` parts) and regular expressions are told apart well enough for
 * the sources of the extension.
 */
function literals(source) {
  const out = [];
  let i = 0;
  let last = '';
  while (i < source.length) {
    const c = source[i];
    const n = source[i + 1];
    if (c === '/' && n === '/') {
      i = source.indexOf('\n', i);
      if (i < 0) break;
    } else if (c === '/' && n === '*') {
      i = source.indexOf('*/', i + 2) + 2;
    } else if (c === "'" || c === '"' || c === '`') {
      let j = i + 1;
      let text = '';
      while (j < source.length && source[j] !== c) {
        if (source[j] === '\\') {
          text += source[j + 1];
          j += 2;
        } else {
          text += source[j];
          j += 1;
        }
      }
      out.push(text);
      i = j + 1;
      last = c;
    } else if (c === '/' && (last === '' || '(,=:[!&|?{};'.includes(last))) {
      // A regular expression.
      let j = i + 1;
      let inClass = false;
      while (j < source.length && (inClass || source[j] !== '/')) {
        if (source[j] === '\\') j += 1;
        else if (source[j] === '[') inClass = true;
        else if (source[j] === ']') inClass = false;
        j += 1;
      }
      i = j + 1;
      last = '/';
    } else {
      if (!/\s/.test(c)) last = c;
      i += 1;
    }
  }
  return out;
}

/** The keys a call to `fn(…)` names, in each JavaScript file: its literal arguments. */
function calls(source, fn) {
  const out = [];
  const re = new RegExp(`(?<![\\w.$])${fn}\\(`, 'g');
  for (const m of source.matchAll(re)) {
    let depth = 1;
    let j = m.index + m[0].length;
    const start = j;
    while (j < source.length && depth > 0) {
      if (source[j] === '(') depth += 1;
      else if (source[j] === ')') depth -= 1;
      j += 1;
    }
    for (const lit of literals(source.slice(start, j - 1))) if (KEY.test(lit)) out.push(lit);
  }
  return out;
}

/** Keys used by the code, the pages and the manifest. */
function usedKeys() {
  const used = new Map();
  const add = (key, where) => used.set(key, where);
  for (const p of JS) {
    const s = read(p);
    for (const k of calls(s, 't')) add(k, rel(p));
    for (const k of calls(s, 'fillWith')) add(k, rel(p));
    for (const k of calls(s, 'plural')) {
      add(`${k}_one`, rel(p));
      add(`${k}_other`, rel(p));
    }
  }
  for (const k of Object.values(ERROR_MESSAGES)) add(k, 'lib/decide.js');
  for (const p of HTML) {
    for (const m of read(p).matchAll(/data-i18n(?:-[a-z-]+)?="([^"]*)"/g)) add(m[1], rel(p));
  }
  for (const m of read(path.join(SRC, 'manifest.json')).matchAll(/__MSG_([A-Za-z0-9_@]+)__/g)) add(m[1], 'manifest.json');
  return used;
}

test('the catalogs are the five languages of ADR 0096', () => {
  const dirs = fs.readdirSync(LOCALES).sort();
  assert.deepEqual(dirs, [...LANGUAGES].sort());
  const manifest = JSON.parse(read(path.join(SRC, 'manifest.json')));
  assert.equal(manifest.default_locale, 'en');
  assert.equal(manifest.name, '__MSG_ext_name__');
  for (const lang of LANGUAGES) {
    assert.equal(catalog(lang).ext_name.message, 'Hirzla', lang);
    assert.ok(catalog(lang).ext_description.message.length <= 132, `${lang}: description too long`);
  }
});

test('every language has exactly the keys of French, with the same placeholders', () => {
  for (const key of frKeys) assert.match(key, KEY, `malformed key ${key}`);
  for (const key of frKeys.filter((k) => k.endsWith('_one'))) {
    assert.ok(fr[key.replace(/_one$/, '_other')], `${key} without its _other form`);
  }
  for (const lang of LANGUAGES) {
    const c = catalog(lang);
    const keys = Object.keys(c).sort();
    assert.deepEqual(
      keys.filter((k) => !fr[k]),
      [],
      `${lang}: keys absent from French`,
    );
    assert.deepEqual(
      frKeys.filter((k) => !c[k]),
      [],
      `${lang}: keys missing`,
    );
    for (const key of frKeys) {
      const e = c[key];
      assert.equal(typeof e.message, 'string', `${lang}.${key}`);
      assert.notEqual(e.message.trim(), '', `${lang}.${key} is empty`);
      assert.equal(typeof e.description, 'string', `${lang}.${key} has no description`);
      const mine = placeholders(e);
      const ref = placeholders(fr[key]);
      assert.deepEqual(mine.declared, ref.declared, `${lang}.${key}: placeholders differ from French`);
      assert.deepEqual(mine.used, ref.used, `${lang}.${key}: placeholders used differ from French`);
      for (const name of mine.used) assert.ok(name in mine.declared, `${lang}.${key}: $${name}$ undeclared`);
      // Positional substitutions only through named placeholders, as in French.
      const positional = (m) => [...m.matchAll(/\$\d/g)].length;
      assert.equal(positional(e.message), positional(fr[key].message), `${lang}.${key}: $1…$9 differ`);
    }
  }
});

test('every key used in the code, the pages or the manifest exists in French', () => {
  const missing = [...usedKeys()].filter(([k]) => !fr[k]).map(([k, where]) => `${k} (${where})`);
  assert.deepEqual(missing, []);
});

test('the translator is not shadowed where it is imported', () => {
  const found = [];
  for (const p of JS) {
    const s = read(p);
    if (!/import\s*\{[^}]*\bt\b[^}]*\}\s*from\s*'[^']*i18n\.js'/.test(s)) continue;
    if (/\b(const|let|var)\s+t\b|\(\s*t\s*[,)]|\bfor\s*\(\s*const\s+t\b/.test(s)) found.push(rel(p));
  }
  assert.deepEqual(found, []);
});

test('every French key is used', () => {
  const used = usedKeys();
  assert.deepEqual(
    frKeys.filter((k) => !used.has(k)),
    [],
  );
});

/** French letters and punctuation, and frequent French words. */
const FRENCH = /[àâçéèêëîïôûùüÿœæ«»’]|\b(le|la|les|des|du|une|est|pour|dans|avec|vous|votre|aucun|aucune|cette|ouvrez|identifiants?|coffre|mot de passe)\b/i;
/** Literals that look French but are not shown to the user. */
const ALLOWED = new Set([]);

test('no French text is left in the code', () => {
  const found = [];
  for (const p of JS) {
    for (const lit of literals(read(p))) {
      if (FRENCH.test(lit) && !ALLOWED.has(lit)) found.push(`${rel(p)}: ${JSON.stringify(lit)}`);
    }
  }
  assert.deepEqual(found, []);
});

test('the pages take every text from the catalogs', () => {
  const found = [];
  for (const p of HTML) {
    const s = read(p).replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, '');
    // An element filled from the catalog: its text in the file is only a fallback.
    const text = s.replace(/(<([a-z0-9]+)[^>]*\sdata-i18n="[^"]*"[^>]*>)[^<]*(<\/\2>)/g, '$1$3');
    for (const m of text.matchAll(/>([^<]+)</g)) {
      const words = m[1].trim();
      if (words !== '' && words !== 'HIRZLA' && words !== 'Hirzla') found.push(`${rel(p)}: ${JSON.stringify(words)}`);
    }
    for (const m of s.matchAll(/\s(aria-label|title|placeholder|alt)="([^"]+)"/g)) {
      found.push(`${rel(p)}: ${m[1]}=${JSON.stringify(m[2])}`);
    }
  }
  assert.deepEqual(found, []);
});

test('substitutions and plurals follow the browser', () => {
  setTranslator(catalogTranslator(fr), 'fr');
  assert.equal(t('entry_vault', 'Pro'), 'Coffre : Pro');
  assert.equal(t('no_such_key'), 'no_such_key');
  // In French 0 and 1 are singular; in English only 1.
  assert.match(plural('locked_vaults', 0, 'A'), /^Coffre verrouillé : A\./);
  assert.match(plural('locked_vaults', 2, formatList(['A', 'B'])), /^Coffres verrouillés : A et B\./);
  useLanguage('en');
  assert.equal(uiLanguage(), 'en');
  assert.match(plural('locked_vaults', 0, 'A'), /^Locked vaults: A\./);
  assert.match(plural('locked_vaults', 1, 'A'), /^Locked vault: A\./);
  assert.equal(t('saved_not_filled', 'x'), 'Login saved, but not filled: x');
  const dollar = catalogTranslator({ k: { message: 'US$$ $a$', placeholders: { a: { content: '$1' } } } });
  assert.equal(dollar('k', ['5']), 'US$ 5');
  setTranslator(null);
});
