// Reads the latest published release of Phdhebde/Hirzla from the GitHub API and writes
// src/data/release.json. On any failure the committed release.json is kept and a warning
// is printed: the build goes on with the last known release.
//
// GITHUB_TOKEN (optional) raises the API quota in CI. Nothing here runs in the visitor's
// browser.
import { readFile, writeFile } from 'node:fs/promises';

const REPO = 'Phdhebde/Hirzla';
const OUT = new URL('../src/data/release.json', import.meta.url);
const DOWNLOAD_PREFIX = `https://github.com/${REPO}/releases/download/`;

const headers = {
  Accept: 'application/vnd.github+json',
  'X-GitHub-Api-Version': '2022-11-28',
  'User-Agent': 'hirzla-vitrine-build',
};
if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;

async function getJson(url) {
  const res = await fetch(url, { headers, signal: AbortSignal.timeout(20_000) });
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`);
  return res.json();
}

async function getText(url) {
  const res = await fetch(url, {
    headers: { 'User-Agent': headers['User-Agent'] },
    redirect: 'follow',
    signal: AbortSignal.timeout(20_000),
  });
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`);
  return res.text();
}

/** Parses a SHA256SUMS file: "<hex>  <name>" or "<hex> *<name>". */
export function parseSums(text) {
  const map = new Map();
  for (const line of text.split(/\r?\n/)) {
    const m = /^([0-9a-f]{64})\s+\*?(.+)$/.exec(line.trim());
    if (m) map.set(m[2].trim(), m[1]);
  }
  return map;
}

async function main() {
  const rel = await getJson(`https://api.github.com/repos/${REPO}/releases/latest`);
  if (rel.draft || rel.prerelease) throw new Error('latest release is a draft or a pre-release');
  const tag = String(rel.tag_name);
  if (!/^v\d+\.\d+\.\d+$/.test(tag)) throw new Error(`unexpected tag ${tag}`);

  let sums = new Map();
  const sumsAsset = rel.assets.find((a) => a.name === 'SHA256SUMS');
  const needSums = rel.assets.some((a) => !/^sha256:[0-9a-f]{64}$/.test(a.digest ?? ''));
  if (sumsAsset && needSums) {
    try {
      sums = parseSums(await getText(sumsAsset.browser_download_url));
    } catch (e) {
      console.warn(`[release] SHA256SUMS unreadable: ${e.message}`);
    }
  }

  const assets = rel.assets
    .filter((a) => a.state === undefined || a.state === 'uploaded')
    .map((a) => {
      const url = String(a.browser_download_url);
      if (!url.startsWith(DOWNLOAD_PREFIX)) throw new Error(`asset outside the releases: ${url}`);
      const digest = /^sha256:([0-9a-f]{64})$/.exec(a.digest ?? '')?.[1] ?? sums.get(a.name) ?? null;
      return { name: String(a.name), size: Number(a.size), url, sha256: digest };
    })
    .sort((x, y) => x.name.localeCompare(y.name));

  const data = {
    fetchedAt: new Date().toISOString(),
    tag,
    version: tag.slice(1),
    name: String(rel.name ?? tag),
    publishedAt: String(rel.published_at),
    htmlUrl: String(rel.html_url),
    hasAsc: assets.some((a) => a.name === 'SHA256SUMS.asc'),
    assets,
  };
  await writeFile(OUT, `${JSON.stringify(data, null, 2)}\n`);
  console.log(`[release] ${tag}, ${assets.length} files, GPG signature: ${data.hasAsc ? 'yes' : 'no'}`);
}

main().catch(async (e) => {
  try {
    const kept = JSON.parse(await readFile(OUT, 'utf8'));
    console.warn(`::warning::[release] GitHub API unavailable (${e.message}); keeping committed ${kept.tag}.`);
  } catch {
    console.error(`[release] GitHub API unavailable and no committed release.json: ${e.message}`);
    process.exit(1);
  }
});
