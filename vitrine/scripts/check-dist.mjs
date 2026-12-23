// Checks the built site (dist/) against the security, privacy and SEO rules of the site.
// Fails (exit 1) on any violation. `--production` also fails while a «À REMPLIR» legal field
// is left (used by the deployment job).
//
//  - no inline script (JSON-LD data blocks excepted), no inline style, no event handler attribute;
//  - no third-party resource: everything a page loads comes from the site itself;
//  - scripts, stylesheets and fonts come from /_astro/ (fingerprinted names, cached for a year);
//  - scripts: no cookie, no storage but the theme key, no network call but api.github.com;
//  - download links only under https://github.com/Phdhebde/Hirzla/releases/download/;
//  - one h1, a unique <title> ≤ 60 characters and a unique description ≤ 155 per page;
//  - no "http://" link, no internal link to a missing page, no link to a missing page of the
//    documentation (docs.hirzla.fr, sources in website/docs);
//  - every <img> has a non-empty alt;
//  - languages: <html lang> matches the address (/en/… is English), every indexable page has
//    hreflang links including x-default, and each hreflang points to an existing page of
//    that language which links back.
import { existsSync } from 'node:fs';
import { readFile, readdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { LANG_INFO, langFromPath } from '../src/i18n/langs.ts';
import { ROUTES, CODE_SIGNING_LANG } from '../src/i18n/routes.ts';

const dist = fileURLToPath(new URL('../dist/', import.meta.url));
const production = process.argv.includes('--production');
const errors = [];
const warnings = [];
const err = (f, m) => errors.push(`${f}: ${m}`);

async function walk(dir) {
  const out = [];
  for (const e of await readdir(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...(await walk(p)));
    else out.push(p);
  }
  return out;
}
const files = await walk(dist);
const rel = (f) => path.relative(dist, f).split(path.sep).join('/');
const html = files.filter((f) => f.endsWith('.html'));
const js = files.filter((f) => /\.(m?js)$/.test(f));
const css = files.filter((f) => f.endsWith('.css'));

const DOWNLOAD_PREFIX = 'https://github.com/Phdhebde/Hirzla/releases/download/';
const decode = (s) => s.replace(/&amp;/g, '&').replace(/&#39;/g, "'").replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>');
const titles = new Map();
const descs = new Map();
const linkDomains = new Map();
const internalLinks = [];
const docsLinks = [];
const hreflangs = new Map(); // URL → { file, lang, links: [{ hreflang, href }] }
let todo = 0;
const SITE = 'https://hirzla.fr';
const routeOf = (r) => (r === 'index.html' ? '/' : r.endsWith('/index.html') ? `/${r.slice(0, -'index.html'.length)}` : `/${r}`);

for (const f of html) {
  const s = await readFile(f, 'utf8');
  const r = rel(f);

  // Inline scripts and styles.
  for (const m of s.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/g)) {
    const attrs = m[1];
    if (/type="application\/ld\+json"/.test(attrs)) {
      try { JSON.parse(m[2]); } catch { err(r, 'invalid JSON-LD'); }
      continue;
    }
    if (!/\bsrc="/.test(attrs)) err(r, 'inline <script>');
    else if (m[2].trim()) err(r, '<script src> with inline content');
    const src = /\bsrc="([^"]+)"/.exec(attrs)?.[1] ?? '';
    if (/^(https?:)?\/\//.test(src)) err(r, `third-party script ${src}`);
    else if (src && !src.startsWith('/_astro/')) err(r, `script without a fingerprint: ${src}`);
  }
  if (/<style[\s>]/.test(s)) err(r, 'inline <style>');
  if (/\sstyle="/.test(s)) err(r, 'style="" attribute');
  if (/\son[a-z]+="/i.test(s.replace(/<script[\s\S]*?<\/script>/g, ''))) err(r, 'event handler attribute');
  if (/(href|src|action)="\s*javascript:/i.test(s)) err(r, 'javascript: URL');
  if (/<iframe|<object|<embed/i.test(s)) err(r, 'embedded third-party frame or object');

  // Loaded resources must be local.
  for (const m of s.matchAll(/<(link|img|source|video|audio|track|image|use)\b[^>]*>/g)) {
    const tag = m[0];
    if (/^<link/.test(tag) && /rel="(canonical|alternate)"/.test(tag)) continue;
    if (/rel="(stylesheet|preload|modulepreload)"/.test(tag) && !/href="\/_astro\//.test(tag)) err(r, `file without a fingerprint in ${tag.slice(0, 90)}`);
    for (const a of tag.matchAll(/\b(?:src|href|srcset|poster|xlink:href)="([^"]+)"/g)) {
      const v = a[1];
      if (/(^|,\s*)(https?:)?\/\//.test(v)) err(r, `third-party resource in ${tag.slice(0, 60)}…`);
      if (/^data:/.test(v)) err(r, `data: URI in ${tag.slice(0, 40)}`);
    }
  }
  if (/<meta[^>]+http-equiv="refresh"/i.test(s)) err(r, 'meta refresh');

  // Links.
  for (const m of s.matchAll(/<a\b[^>]*\bhref="([^"]+)"/g)) {
    const href = decode(m[1]);
    if (href.startsWith('http://')) err(r, `insecure link ${href}`);
    if (href.includes('/releases/download/') && !href.startsWith(DOWNLOAD_PREFIX)) err(r, `download link outside the releases: ${href}`);
    if (href.startsWith('/') && !href.startsWith('//')) internalLinks.push([r, href]);
    if (/^https:\/\//.test(href)) {
      const host = new URL(href).host;
      linkDomains.set(host, (linkDomains.get(host) ?? 0) + 1);
      if (host === 'docs.hirzla.fr') docsLinks.push([r, href]);
    }
  }

  for (const m of s.matchAll(/<img\b[^>]*>/g)) {
    if (!/\balt="[^"]*[^"\s][^"]*"/.test(m[0])) err(r, `image without alt text: ${m[0].slice(0, 90)}`);
  }

  // SEO basics (404/500 excepted from uniqueness).
  const h1 = (s.match(/<h1[\s>]/g) ?? []).length;
  if (h1 !== 1) err(r, `${h1} h1 elements`);
  // Language of the page: from its address; the code signing policy is an English page at the root.
  const route = routeOf(r);
  const htmlLang = /<html lang="([^"]+)"/.exec(s)?.[1];
  const expected = route === ROUTES.codeSigning.fr ? CODE_SIGNING_LANG : langFromPath(route);
  if (!htmlLang) err(r, 'missing lang');
  else if (!/^(404|500)\.html$/.test(r) && htmlLang !== LANG_INFO[expected].html) err(r, `<html lang="${htmlLang}"> but the address is in "${expected}"`);
  const noindex = /<meta name="robots" content="noindex/.test(s);
  if (!noindex && !/^(404|500)\.html$/.test(r)) {
    const links = [...s.matchAll(/<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"/g)].map((m) => ({ hreflang: m[1], href: m[2] }));
    if (!links.some((l) => l.hreflang === 'x-default')) err(r, 'no hreflang x-default');
    if (!links.some((l) => l.href === SITE + route)) err(r, 'no hreflang to the page itself');
    hreflangs.set(SITE + route, { file: r, lang: htmlLang, links });
  }
  const title = decode(/<title>([\s\S]*?)<\/title>/.exec(s)?.[1] ?? '');
  const desc = decode(/<meta name="description" content="([^"]*)"/.exec(s)?.[1] ?? '');
  if (!title) err(r, 'missing <title>');
  if (title.length > 60) err(r, `title ${title.length} > 60: ${title}`);
  if (!desc) err(r, 'missing description');
  if (desc.length > 155) err(r, `description ${desc.length} > 155`);
  if (!/^(404|500)\.html$/.test(r)) {
    if (titles.has(title)) err(r, `duplicate title with ${titles.get(title)}`);
    if (descs.has(desc)) err(r, `duplicate description with ${descs.get(desc)}`);
    titles.set(title, r);
    descs.set(desc, r);
  }
  if (!/<link rel="canonical" href="https:\/\/hirzla\.fr\//.test(s)) err(r, 'missing canonical');

  const n = (s.match(/À REMPLIR/g) ?? []).length;
  if (n) { todo += n; warnings.push(`${r}: ${n} «À REMPLIR»`); }
}

// hreflang: each version exists, has the announced language, and links back.
for (const [url, page] of hreflangs) {
  for (const l of page.links) {
    if (l.hreflang === 'x-default') {
      if (!hreflangs.has(l.href)) err(page.file, `x-default ${l.href} is not an indexable page`);
      continue;
    }
    const target = hreflangs.get(l.href);
    if (!target) { err(page.file, `hreflang ${l.hreflang} → ${l.href}: no such indexable page`); continue; }
    if (target.lang !== l.hreflang) err(page.file, `hreflang ${l.hreflang} → ${l.href}, whose <html lang> is ${target.lang}`);
    if (!target.links.some((b) => b.href === url && b.hreflang === page.lang)) err(page.file, `hreflang ${l.hreflang} → ${l.href}, which does not link back`);
  }
}

// Internal links: the target exists in dist/.
const exists = new Set(files.map(rel));
for (const [r, href] of internalLinks) {
  const p = decodeURIComponent(href.split(/[?#]/)[0]).replace(/^\//, '');
  if (!p) continue;
  const ok = exists.has(p) || exists.has(`${p.replace(/\/$/, '')}/index.html`) || exists.has(p.replace(/\/$/, ''));
  if (!ok) err(r, `internal link to a missing page: ${href}`);
}

// Documentation links: the source page exists in website/ (translations keep the French paths).
const website = fileURLToPath(new URL('../../website/', import.meta.url));
for (const [r, href] of docsLinks) {
  const [, lang = '', p] = /^\/(?:(en|es|it|de)(?=\/|$))?\/?(.*?)\/?$/.exec(decodeURIComponent(new URL(href).pathname));
  const base = path.join(website, lang, 'docs', p);
  if (![`${base}.md`, path.join(base, 'index.md')].some((f) => existsSync(f))) err(r, `link to a missing page of the documentation: ${href}`);
}

// Stylesheets: no remote import, font or image.
for (const f of css) {
  const s = await readFile(f, 'utf8');
  if (/@import\s+(url\()?["']?(https?:)?\/\//.test(s)) err(rel(f), 'remote @import');
  if (/url\(\s*["']?(https?:)?\/\//.test(s)) err(rel(f), 'remote url()');
  for (const m of s.matchAll(/url\(\s*["']?([^"')]+\.woff2)/g)) if (!m[1].startsWith('/_astro/')) err(rel(f), `font without a fingerprint: ${m[1]}`);
}

// Scripts: storage, cookies, network.
const ALLOWED_URLS = [
  /^https:\/\/api\.github\.com\/repos\/Phdhebde\/Hirzla\/releases\/latest$/,
  /^https:\/\/github\.com\/Phdhebde\/Hirzla\/releases\/$/,
  /^http:\/\/www\.w3\.org\//, // XML namespaces used by three.js (no request)
];
for (const f of js) {
  const s = await readFile(f, 'utf8');
  const r = rel(f);
  if (/document\.cookie|cookieStore/.test(s)) err(r, 'cookie access');
  if (/sessionStorage|indexedDB|openDatabase|caches\.open|serviceWorker\.register/.test(s)) err(r, 'storage other than the theme');
  for (const m of s.matchAll(/localStorage\.(setItem|getItem|removeItem)\(\s*["'`]?([\w$-]*)/g)) {
    // The key is a literal "hirzla-theme" or a constant holding it.
    if (m[2] !== 'hirzla-theme' && !new RegExp(`\\b${m[2]}\\s*=\\s*["'\`]hirzla-theme["'\`]`).test(s)) err(r, `localStorage key ${m[2]}`);
  }
  if (/\b(eval|new Function)\s*\(/.test(s)) err(r, 'eval / new Function');
  if (/navigator\.sendBeacon|new WebSocket|new EventSource|importScripts/.test(s)) err(r, 'network API other than fetch');
  for (const m of s.matchAll(/["'`](https?:\/\/[^"'`\s]+)["'`]/g)) {
    if (!ALLOWED_URLS.some((re) => re.test(m[1]))) err(r, `URL in script: ${m[1]}`);
  }
}

// Report.
console.log(`[check-dist] ${html.length} pages, ${js.length} scripts, ${css.length} stylesheets`);
console.log(`[check-dist] external link domains: ${[...linkDomains.keys()].sort().join(', ')}`);
for (const w of warnings) console.warn(`::warning::${w}`);
if (production && todo) errors.push(`${todo} «À REMPLIR» field(s) left: complete src/data/legal.ts before going live`);
if (errors.length) {
  for (const e of errors) console.error(`::error::${e}`);
  console.error(`[check-dist] ${errors.length} problem(s)`);
  process.exit(1);
}
console.log('[check-dist] OK');
