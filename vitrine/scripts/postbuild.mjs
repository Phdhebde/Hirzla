// After `astro build`: points documentation links to DOCS_URL, writes sitemap.xml (real
// lastmod from git), llms.txt and llms-full.txt (generated from the built pages, never by
// hand), and 500.html. No network access.
import { readFile, writeFile, readdir, stat } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const dist = path.join(root, 'dist');
const SITE = 'https://hirzla.fr';
const LEGACY_DOCS = 'https://phdhebde.github.io/Hirzla';

const config = await readFile(path.join(root, 'src/config.ts'), 'utf8');
const DOCS_URL = /export const DOCS_URL = '([^']+)'/.exec(config)?.[1];
if (!DOCS_URL) throw new Error('DOCS_URL not found in src/config.ts');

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
  const r = route.replace(/^\/|\/$/g, '');
  if (!r) return ['src/pages/index.astro'];
  const c = [`src/pages/${r}.astro`, `src/pages/${r}/index.astro`];
  const g = /^guides\/([^/]+)$/.exec(r);
  if (g) c.push(`src/content/guides/${g[1]}.md`);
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
    .replace(/&quot;/g, '"').replace(/&#39;|&#x27;/g, "'").replace(/&#8209;/g, '-')
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)));

/** Rough HTML → Markdown for llms-full.txt: headings, paragraphs, list items, tables, links. */
function toText(html) {
  let m = /<main[^>]*>([\s\S]*?)<\/main>/.exec(html)?.[1] ?? '';
  m = m.replace(/<(script|style|svg|template|noscript|picture|button)[\s\S]*?<\/\1>/g, '')
    .replace(/<nav[^>]*aria-label="(Sommaire|Fil)[^"]*"[\s\S]*?<\/nav>/g, '')
    .replace(/<a [^>]*href="([^"]+)"[^>]*>([\s\S]*?)<\/a>/g, (_, href, t) => {
      const text = t.replace(/<[^>]+>/g, '').trim();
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
  return decode(m).replace(/[ \t]+\n/g, '\n').replace(/\n[ \t]+/g, '\n').replace(/\n{3,}/g, '\n\n').trim();
}

const pages = [];
for (const f of htmlFiles) {
  const route = routeOf(f);
  const html = await readFile(f, 'utf8');
  const noindex = /<meta name="robots" content="noindex/.test(html);
  if (noindex || route === '/404.html' || route === '/500.html') continue;
  const title = decode(/<title>([\s\S]*?)<\/title>/.exec(html)?.[1] ?? route);
  const description = decode(/<meta name="description" content="([^"]*)"/.exec(html)?.[1] ?? '');
  pages.push({ route, title, description, html, lastmod: lastmod(route, html) });
}
pages.sort((a, b) => (a.route === '/' ? -1 : b.route === '/' ? 1 : a.route.localeCompare(b.route)));

// 3. sitemap.xml
const priority = (r) => (r === '/' ? '1.0' : /^\/(telecharger|securite|serveur)\/$/.test(r) ? '0.9' : r.startsWith('/guides/') || r === '/faq/' ? '0.7' : '0.5');
const sitemap = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${pages.map((p) => `  <url><loc>${SITE}${p.route}</loc><lastmod>${p.lastmod}</lastmod><priority>${priority(p.route)}</priority></url>`).join('\n')}
</urlset>
`;
await writeFile(path.join(dist, 'sitemap.xml'), sitemap);

// 4. llms.txt (summary and key pages) and llms-full.txt (text of the main pages).
const desc = /export const ENTITY_DESCRIPTION =\s*'([^']+)'/.exec(config)?.[1] ?? '';
const groups = [
  ['Produit', (r) => /^\/(securite|serveur|telecharger)\/$/.test(r) || r === '/securite/signaler/'],
  ['Solutions', (r) => /^\/(gestionnaire-de-mots-de-passe-open-source|hors-ligne|entreprise|post-quantique|alternative-keepass)\/$/.test(r)],
  ['Guides', (r) => r.startsWith('/guides/')],
  ['Références', (r) => /^\/(faq|glossaire|comparatif|generateur-de-mot-de-passe)\/$/.test(r)],
  ['Informations', (r) => /^\/(contact|licence|code-signing-policy|confidentialite|mentions-legales|accessibilite)\/$/.test(r)],
];
const line = (p) => `- [${p.title.replace(/ · Hirzla$/, '')}](${SITE}${p.route}): ${p.description}`;
let llms = `# Hirzla\n\n> ${desc}\n\nHirzla est un logiciel libre (AGPL-3.0-or-later), gratuit, sans compte ni télémétrie. Toute l’asymétrie est hybride : ECDH P-384 + ML-KEM-1024 (FIPS 203) pour l’établissement de clé, ECDSA P-384 + ML-DSA-87 (FIPS 204) pour la signature ; il faut casser les deux. Conçu selon les recommandations de l’ANSSI ; ni certifié ni qualifié à ce jour.\n\n`;
for (const [name, test] of groups) {
  const list = pages.filter((p) => test(p.route));
  if (list.length) llms += `## ${name}\n\n${list.map(line).join('\n')}\n\n`;
}
llms += `## Documentation et code\n\n- [Documentation utilisateur et administrateur](${DOCS_URL}/): installation, utilisation, administration du serveur\n- [Code source et spécifications](https://github.com/Phdhebde/Hirzla): format du coffre, protocole, modèle de menace, ADR\n- [Notes de version](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md)\n\n## Optional\n\n- [Texte complet des pages principales](${SITE}/llms-full.txt)\n`;
await writeFile(path.join(dist, 'llms.txt'), llms);

const fullOrder = (p) => (p.route === '/' ? 0 : /^\/(securite|serveur|telecharger)\/$/.test(p.route) ? 1 : p.route.startsWith('/guides/') ? 3 : p.route === '/faq/' ? 2 : 4);
const full = pages
  .filter((p) => !/^\/(mentions-legales|accessibilite)\/$/.test(p.route))
  .sort((a, b) => fullOrder(a) - fullOrder(b) || a.route.localeCompare(b.route))
  .map((p) => `<!-- ${SITE}${p.route} -->\n\n${toText(p.html)}`)
  .join('\n\n---\n\n');
await writeFile(path.join(dist, 'llms-full.txt'), `# Hirzla — texte des pages de ${SITE}\n\n> ${desc}\n\n${full}\n`);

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

const st = await stat(path.join(dist, 'llms-full.txt'));
console.log(`[postbuild] ${pages.length} pages in sitemap.xml; llms.txt; llms-full.txt (${Math.round(st.size / 1024)} Ko); docs → ${DOCS_URL}`);
