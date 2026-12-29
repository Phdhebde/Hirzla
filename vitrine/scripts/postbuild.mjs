// After `astro build`: points documentation links to DOCS_URL, writes one sitemap per
// language (sitemap-fr.xml, sitemap-en.xml…, with the hreflang alternates of every URL) and
// their index sitemap.xml (real lastmod from git), llms.txt and llms-full.txt per language
// (generated from the built pages, never by hand), and 500.html. No network access.
//
// Reads the language table and the strings from src/ (TypeScript, run with
// node --experimental-strip-types, see package.json).
import { readFile, writeFile, readdir, stat, mkdir } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { LANGS, DEFAULT_LANG, LANG_INFO, langFromPath } from '../src/i18n/langs.ts';
import { ROUTES, routeKeyOf, pageFileCandidates } from '../src/i18n/routes.ts';
import { UI, fill } from '../src/i18n/ui.ts';
import { DOCS_URL, ENTITY_DESCRIPTIONS, REPO_URL, CHANGELOG_URL } from '../src/config.ts';

const root = fileURLToPath(new URL('..', import.meta.url));
const dist = path.join(root, 'dist');
const SITE = 'https://hirzla.fr';
const LEGACY_DOCS = 'https://docs.hirzla.fr';

async function walk(dir) {
  const out = [];
  for (const e of await readdir(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...(await walk(p)));
    else out.push(p);
  }
  return out;
}

const htmlFiles = (await walk(dist)).filter((f) => f.endsWith('.html'));

// 1. Documentation links: guides and data files may carry the legacy GitHub Pages address.
if (DOCS_URL !== LEGACY_DOCS) {
  for (const f of htmlFiles) {
    const s = await readFile(f, 'utf8');
    if (s.includes(LEGACY_DOCS)) await writeFile(f, s.split(LEGACY_DOCS).join(DOCS_URL));
  }
}

// 2. Pages: route, metadata, source file.
function routeOf(file) {
  const rel = path.relative(dist, file).split(path.sep).join('/');
  if (rel === 'index.html') return '/';
  if (rel.endsWith('/index.html')) return `/${rel.slice(0, -'index.html'.length)}`;
  return `/${rel}`;
}

function sourceCandidates(route) {
  const c = pageFileCandidates(route).map((f) => f.slice(1));
  // Guides: src/content/guides/<slug>.md in French, src/content/guides/<lang>/<slug>.md otherwise.
  const lang = langFromPath(route);
  const prefix = ROUTES.guides[lang];
  if (route.startsWith(prefix)) {
    const slug = route.slice(prefix.length).replace(/\/$/, '');
    if (slug && !slug.includes('/')) c.push(lang === DEFAULT_LANG ? `src/content/guides/${slug}.md` : `src/content/guides/${lang}/${slug}.md`);
  }
  return c;
}

const today = new Date().toISOString().slice(0, 10);
function lastmod(route, html) {
  const modified = /"dateModified":"(\d{4}-\d{2}-\d{2})"/.exec(html)?.[1];
  if (modified) return modified;
  for (const c of sourceCandidates(route)) {
    try {
      const st = execFileSync('git', ['status', '--porcelain', '--', c], { cwd: root, encoding: 'utf8' }).trim();
      if (st) return today; // changed, not committed yet
      const d = execFileSync('git', ['log', '-1', '--format=%cs', '--', c], { cwd: root, encoding: 'utf8' }).trim();
      if (d) return d;
    } catch {
      /* not a git checkout */
    }
  }
  return today;
}

const decode = (s) =>
  s.replace(/&nbsp;|&#160;/g, ' ').replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"').replace(/&#39;|&#x27;/g, "'").replace(/&#8209;|\u2011/g, '-')
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)));

/** Rough HTML → Markdown for llms-full.txt: headings, paragraphs, list items, tables, links. */
function toText(html) {
  let m = /<main[^>]*>([\s\S]*?)<\/main>/.exec(html)?.[1] ?? '';
  m = m.replace(/<(script|style|svg|template|noscript|picture|button)[\s\S]*?<\/\1>/g, '')
    .replace(/<nav[^>]*(aria-label="(Sommaire|Fil)[^"]*"|data-sommaire)[^>]*>[\s\S]*?<\/nav>/g, '')
    // State of the home page animation: means nothing without it.
    .replace(/<div class="etats[^>]*>[\s\S]*?<\/div>\s*<\/div>/g, '')
    .replace(/<a [^>]*href="([^"]+)"[^>]*>([\s\S]*?)<\/a>/g, (_, href, t) => {
      const text = t.replace(/<\/(strong|span|p|h\d)>/g, ' ').replace(/<[^>]+>/g, '').replace(/\s+/g, ' ').trim();
      if (!text) return '';
      const url = href.startsWith('/') ? SITE + href : href;
      return url.startsWith('http') && !href.startsWith('#') ? `[${text}](${url})` : text;
    })
    .replace(/<h1[^>]*>([\s\S]*?)<\/h1>/g, '\n\n# $1\n\n')
    .replace(/<h2[^>]*>([\s\S]*?)<\/h2>/g, '\n\n## $1\n\n')
    .replace(/<h3[^>]*>([\s\S]*?)<\/h3>/g, '\n\n### $1\n\n')
    .replace(/<h4[^>]*>([\s\S]*?)<\/h4>/g, '\n\n#### $1\n\n')
    .replace(/<li[^>]*>/g, '\n- ')
    .replace(/<\/(td|th)>/g, ' | ')
    .replace(/<tr[^>]*>/g, '\n| ')
    .replace(/<(dt)[^>]*>/g, '\n\n**').replace(/<\/dt>/g, '**\n')
    .replace(/<(p|div|section|article|header|footer|dd|figure|figcaption|table|ul|ol|dl|pre|blockquote|aside)[^>]*>/g, '\n\n')
    .replace(/<br\s*\/?>/g, '\n')
    .replace(/<code[^>]*>([\s\S]*?)<\/code>/g, '`$1`')
    .replace(/<[^>]+>/g, '');
  return decode(m).replace(/[ \t]+\n/g, '\n').replace(/\n[ \t]+/g, '\n').replace(/\n-\s*\n+(#+ )?/g, '\n- ').replace(/\n{3,}/g, '\n\n').trim();
}

const pages = [];
for (const f of htmlFiles) {
  const route = routeOf(f);
  const html = await readFile(f, 'utf8');
  const noindex = /<meta name="robots" content="noindex/.test(html);
  if (noindex || route === '/404.html' || route === '/500.html') continue;
  const title = decode(/<title>([\s\S]*?)<\/title>/.exec(html)?.[1] ?? route);
  const description = decode(/<meta name="description" content="([^"]*)"/.exec(html)?.[1] ?? '');
  // Language versions, exactly as the page announces them (Base.astro).
  const alternates = [...html.matchAll(/<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"/g)].map((m) => ({ hreflang: m[1], href: m[2] }));
  pages.push({ route, lang: langFromPath(route), key: routeKeyOf(route)?.key, title, description, html, alternates, lastmod: lastmod(route, html) });
}
pages.sort((a, b) => (a.key === 'home' ? -1 : b.key === 'home' ? 1 : a.route.localeCompare(b.route)));
const isGuide = (p) => p.route.startsWith(ROUTES.guides[p.lang]);
const langs = LANGS.filter((l) => pages.some((p) => p.lang === l));
const home = (lang) => `${SITE}${ROUTES.home[lang]}`;

// 3. One sitemap per language, with every version of each URL; sitemap.xml is their index.
const priority = (p) => (p.key === 'home' ? '1.0' : ['telecharger', 'securite', 'serveur'].includes(p.key) ? '0.9' : isGuide(p) || p.key === 'faq' ? '0.7' : '0.5');
const xml = (v) => v.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;');
const sitemaps = [];
for (const lang of langs) {
  const list = pages.filter((p) => p.lang === lang);
  const body = list.map((p) => [
    `  <url>`,
    `    <loc>${xml(SITE + p.route)}</loc>`,
    `    <lastmod>${p.lastmod}</lastmod>`,
    `    <priority>${priority(p)}</priority>`,
    ...p.alternates.map((a) => `    <xhtml:link rel="alternate" hreflang="${a.hreflang}" href="${xml(a.href)}"/>`),
    `  </url>`,
  ].join('\n')).join('\n');
  const name = `sitemap-${lang}.xml`;
  await writeFile(path.join(dist, name), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${body}
</urlset>
`);
  sitemaps.push({ name, lastmod: list.map((p) => p.lastmod).sort().at(-1), count: list.length });
}
await writeFile(path.join(dist, 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${sitemaps.map((m) => `  <sitemap><loc>${SITE}/${m.name}</loc><lastmod>${m.lastmod}</lastmod></sitemap>`).join('\n')}
</sitemapindex>
`);

// 4. llms.txt (summary and key pages) and llms-full.txt (text of the main pages), per
// language: /llms.txt in French, /<lang>/llms.txt for the others.
const llmsDir = (lang) => (lang === DEFAULT_LANG ? '' : `/${lang}`);
const docsHome = (lang) => (lang === DEFAULT_LANG ? `${DOCS_URL}/` : `${DOCS_URL}/${lang}/`);
const GROUPS = [
  ['product', (p) => ['securite', 'serveur', 'telecharger', 'signaler'].includes(p.key)],
  ['solutions', (p) => ['openSource', 'horsLigne', 'entreprise', 'postQuantique', 'alternativeKeepass'].includes(p.key)],
  ['guides', (p) => isGuide(p)],
  ['references', (p) => ['faq', 'glossaire', 'comparatif', 'generateur'].includes(p.key)],
  ['information', (p) => ['contact', 'licence', 'codeSigning', 'confidentialite', 'mentionsLegales', 'accessibilite'].includes(p.key)],
];
const line = (p) => `- [${p.title.replace(/ · Hirzla$/, '')}](${SITE}${p.route}): ${p.description}`;
const fullOrder = (p) => (p.key === 'home' ? 0 : ['securite', 'serveur', 'telecharger'].includes(p.key) ? 1 : isGuide(p) ? 3 : p.key === 'faq' ? 2 : 4);
let fullSize = 0;
for (const lang of langs) {
  const L = UI[lang].llms;
  const desc = ENTITY_DESCRIPTIONS[lang];
  const list = pages.filter((p) => p.lang === lang);
  let llms = `# Hirzla\n\n> ${desc}\n\n${L.intro} ${L.appLanguage}\n\n`;
  for (const [name, test] of GROUPS) {
    const group = list.filter(test);
    if (group.length) llms += `## ${L[name]}\n\n${group.map(line).join('\n')}\n\n`;
  }
  llms += `## ${L.docsAndCode}\n\n- [${L.docs}](${docsHome(lang)}): ${L.docsText}\n- [${L.code}](${REPO_URL}): ${L.codeText}\n- [${L.releaseNotes}](${CHANGELOG_URL})\n\n`;
  const others = langs.filter((l) => l !== lang);
  if (others.length) {
    llms += `## ${L.otherLanguages}\n\n${others.map((l) => `- [${LANG_INFO[l].name}](${SITE}${llmsDir(l)}/llms.txt): ${home(l)}`).join('\n')}\n\n`;
  }
  llms += `## Optional\n\n- [${L.fullText}](${SITE}${llmsDir(lang)}/llms-full.txt)\n`;
  const dir = path.join(dist, llmsDir(lang));
  await mkdir(dir, { recursive: true });
  await writeFile(path.join(dir, 'llms.txt'), llms);

  const full = list
    .filter((p) => !['mentionsLegales', 'accessibilite'].includes(p.key))
    .sort((a, b) => fullOrder(a) - fullOrder(b) || a.route.localeCompare(b.route))
    .map((p) => `<!-- ${SITE}${p.route} -->\n\n${toText(p.html)}`)
    .join('\n\n---\n\n');
  await writeFile(path.join(dir, 'llms-full.txt'), `# ${fill(L.fullTitle, { site: home(lang) })}\n\n> ${desc}\n\n${full}\n`);
  fullSize += (await stat(path.join(dir, 'llms-full.txt'))).size;
}

// 5. 500.html: same page as 404, with its own wording, for Apache's ErrorDocument 500.
try {
  const p404 = await readFile(path.join(dist, '404.html'), 'utf8');
  const p500 = p404
    .replace(/<title>[^<]*<\/title>/, '<title>Erreur du serveur · Hirzla</title>')
    .replace(/data-erreur="404"[^>]*>[\s\S]*?<\/h1>/, 'data-erreur="500">Le serveur a rencontré une erreur.</h1>')
    .replace(/<p class="chapeau"[^>]*data-erreur-texte[^>]*>[\s\S]*?<\/p>/, '<p class="chapeau" data-erreur-texte>Réessayez dans un instant. Si le problème persiste, écrivez à contact@hirzla.fr.</p>');
  await writeFile(path.join(dist, '500.html'), p500);
} catch {
  console.warn('[postbuild] 404.html missing: 500.html not written');
}

console.log(`[postbuild] ${pages.length} pages; ${sitemaps.map((m) => `${m.name} (${m.count})`).join(', ')}; llms.txt for ${langs.join(', ')} (llms-full ${Math.round(fullSize / 1024)} Ko); docs → ${DOCS_URL}`);
