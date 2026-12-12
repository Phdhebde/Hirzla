// Static server for the tests: serves dist/ with the security headers of public/.htaccess
// (read from the file, so the tests enforce the very CSP that production sends).
import { createServer } from 'node:http';
import { gzipSync } from 'node:zlib';
import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const dist = fileURLToPath(new URL('../dist/', import.meta.url));
const htaccess = await readFile(new URL('../public/.htaccess', import.meta.url), 'utf8');
const headers = {};
for (const m of htaccess.matchAll(/^\s*Header always set ([\w-]+) "([^"]*)"/gm)) headers[m[1]] = m[2];
// No HTTPS locally: drop what only makes sense over TLS.
delete headers['Strict-Transport-Security'];
headers['Content-Security-Policy'] = headers['Content-Security-Policy'].replace(/;\s*upgrade-insecure-requests/, '');

const TYPES = { '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.avif': 'image/avif', '.woff2': 'font/woff2', '.ico': 'image/x-icon', '.txt': 'text/plain; charset=utf-8', '.xml': 'application/xml', '.webmanifest': 'application/manifest+json', '.json': 'application/json' };
const port = Number(process.env.PORT ?? 4321);

createServer(async (req, res) => {
  const url = new URL(req.url ?? '/', 'http://localhost');
  let p = path.join(dist, decodeURIComponent(url.pathname));
  if (!p.startsWith(dist)) { res.writeHead(400).end(); return; }
  try {
    if ((await stat(p)).isDirectory()) p = path.join(p, 'index.html');
    let body = await readFile(p);
    const type = TYPES[path.extname(p)] ?? 'application/octet-stream';
    const h = { ...headers, 'Content-Type': type };
    // Like mod_deflate in production: compress text.
    if (/text|javascript|json|xml|svg/.test(type) && /gzip/.test(req.headers['accept-encoding'] ?? '')) {
      body = gzipSync(body);
      h['Content-Encoding'] = 'gzip';
    }
    res.writeHead(200, h);
    res.end(body);
  } catch {
    const body = await readFile(path.join(dist, '404.html')).catch(() => Buffer.from('404'));
    res.writeHead(404, { ...headers, 'Content-Type': 'text/html; charset=utf-8' });
    res.end(body);
  }
}).listen(port, () => console.log(`serving dist/ on http://localhost:${port}`));
