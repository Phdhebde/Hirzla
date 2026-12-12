// One-off: builds the PNG and ICO icons of public/ from brand/logo (run after a logo change:
// `node scripts/make-icons.mjs`). Outputs are committed.
import sharp from 'sharp';
import { readFile, writeFile } from 'node:fs/promises';

const small = await readFile(new URL('../../brand/logo/hirzla-symbole-petit-fond-sombre.svg', import.meta.url));
const big = await readFile(new URL('../../brand/logo/hirzla-symbole-fond-sombre.svg', import.meta.url));
const pub = (f) => new URL(`../public/${f}`, import.meta.url);
const FONTE = { r: 0x1b, g: 0x20, b: 0x23, alpha: 1 };

async function onFonte(svg, size, pad) {
  const inner = Math.round(size * (1 - 2 * pad));
  const logo = await sharp(svg, { density: 1200 }).resize(inner, inner).png().toBuffer();
  return sharp({ create: { width: size, height: size, channels: 4, background: FONTE } })
    .composite([{ input: logo, gravity: 'center' }]).png({ compressionLevel: 9 }).toBuffer();
}

await writeFile(pub('apple-touch-icon.png'), await onFonte(big, 180, 0.14));
await writeFile(pub('icon-192.png'), await onFonte(big, 192, 0.14));
await writeFile(pub('icon-512.png'), await onFonte(big, 512, 0.14));
await writeFile(pub('icon-maskable-512.png'), await onFonte(big, 512, 0.22));

// favicon.ico holding one 32x32 PNG (ICO allows PNG payloads).
const png32 = await onFonte(small, 32, 0.04);
const header = Buffer.alloc(6); header.writeUInt16LE(0, 0); header.writeUInt16LE(1, 2); header.writeUInt16LE(1, 4);
const entry = Buffer.alloc(16);
entry.writeUInt8(32, 0); entry.writeUInt8(32, 1); entry.writeUInt8(0, 2); entry.writeUInt8(0, 3);
entry.writeUInt16LE(1, 4); entry.writeUInt16LE(32, 6); entry.writeUInt32LE(png32.length, 8); entry.writeUInt32LE(22, 12);
await writeFile(pub('favicon.ico'), Buffer.concat([header, entry, png32]));
console.log('icons written');
