// Weight budgets of the built site (dist/). Prints the total and the weight of each page,
// and fails when a budget is exceeded:
//   - whole site: target 20 Mo (five languages) (warning), failure above 50 Mo (the host's ceiling is 100 Mo);
//   - each page, without the 3D scene: HTML + CSS + JS ≤ 150 Ko compressed (gzip);
//   - 3D scene (three.js + scene code), loaded on demand: ≤ 400 Ko compressed;
//   - heaviest image: ≤ 300 Ko.
import { readFile, readdir, stat } from 'node:fs/promises';
import { gzipSync } from 'node:zlib';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const dist = fileURLToPath(new URL('../dist/', import.meta.url));
const KO = 1024;
const MO = 1024 * 1024;
const BUDGET = { siteTarget: 20 * MO, siteMax: 50 * MO, page: 150 * KO, scene: 400 * KO, image: 300 * KO };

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
const gz = async (f) => gzipSync(await readFile(f), { level: 9 }).length;
const fmt = (n) => (n >= MO ? `${(n / MO).toFixed(2)} Mo` : `${(n / KO).toFixed(1)} Ko`);
const errors = [];

let total = 0;
for (const f of files) total += (await stat(f)).size;
console.log(`Total dist/: ${fmt(total)} (${files.length} files)`);
if (total > BUDGET.siteMax) errors.push(`site ${fmt(total)} > ${fmt(BUDGET.siteMax)}`);
else if (total > BUDGET.siteTarget) console.warn(`::warning::site ${fmt(total)} above the ${fmt(BUDGET.siteTarget)} target`);

// The 3D scene chunk: the module imported dynamically by the hero script, and what it imports.
const sceneFiles = files.filter((f) => /\/_astro\/vault3d[.-][^/]*\.js$/.test(f.split(path.sep).join('/')));
let scene = 0;
for (const f of sceneFiles) scene += await gz(f);
console.log(`3D scene (on demand): ${fmt(scene)} gzip`);
if (!sceneFiles.length) console.warn('::warning::3D scene chunk not found');
if (scene > BUDGET.scene) errors.push(`3D scene ${fmt(scene)} > ${fmt(BUDGET.scene)}`);
const sceneSet = new Set(sceneFiles.map(rel));

const pages = files.filter((f) => f.endsWith('.html'));
const rows = [];
for (const p of pages) {
  const html = await readFile(p, 'utf8');
  let size = await gz(p);
  const deps = new Set();
  for (const m of html.matchAll(/<(?:link[^>]+rel="stylesheet"[^>]+href|script[^>]+src)="(\/[^"]+)"/g)) deps.add(m[1].slice(1));
  // Static imports of the page scripts (modulepreload and import statements), not dynamic ones.
  const queue = [...deps].filter((d) => d.endsWith('.js'));
  while (queue.length) {
    const d = queue.pop();
    const src = await readFile(path.join(dist, d), 'utf8').catch(() => '');
    for (const m of src.matchAll(/(?:^|[;\s])import\s*(?:[\w${},\s*]+from\s*)?["'](\.\/[^"']+|\/[^"']+)["']/g)) {
      const target = m[1].startsWith('./') ? path.posix.join(path.posix.dirname(d), m[1]) : m[1].slice(1);
      if (!deps.has(target) && !sceneSet.has(target)) { deps.add(target); queue.push(target); }
    }
  }
  for (const d of deps) if (!sceneSet.has(d)) size += await gz(path.join(dist, d)).catch(() => 0);
  rows.push([rel(p), size]);
  if (size > BUDGET.page) errors.push(`${rel(p)}: ${fmt(size)} > ${fmt(BUDGET.page)}`);
}
rows.sort((a, b) => b[1] - a[1]);
console.log('\nPage (HTML + CSS + JS, gzip, without the 3D scene):');
for (const [p, s] of rows) console.log(`  ${fmt(s).padStart(10)}  ${p}`);

let heaviest = ['', 0];
for (const f of files.filter((x) => /\.(avif|webp|png|jpe?g|gif|svg)$/i.test(x))) {
  const s = (await stat(f)).size;
  if (s > heaviest[1]) heaviest = [rel(f), s];
}
console.log(`\nHeaviest image: ${heaviest[0]} (${fmt(heaviest[1])})`);
if (heaviest[1] > BUDGET.image) errors.push(`image ${heaviest[0]} ${fmt(heaviest[1])} > ${fmt(BUDGET.image)}`);

if (errors.length) {
  for (const e of errors) console.error(`::error::${e}`);
  process.exit(1);
}
console.log('\n[size] all budgets met');
