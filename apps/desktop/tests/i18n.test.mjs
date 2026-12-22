// Catalogs of the desktop and Android interfaces (ADR 0096). Fails when a key is missing in a language, when a
// translation's placeholders differ from the French text, when the code or the markup uses a
// key that the French catalog lacks, or when the French catalog keeps a key nothing uses.
//
// Keys built at run time (`t(\`role.${name}\`)`) are declared next to their use with a comment
// `// i18n-keys: role.` naming their prefix: every key under it counts as used.

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const desktop = fileURLToPath(new URL("../ui/", import.meta.url));
const mobile = fileURLToPath(new URL("../../mobile/ui/", import.meta.url));
const LOCALES = ["fr", "en", "es", "it", "de"];

/** Desktop: the two groups of a language, merged; a key in both groups, or a key of the wrong
 * group, is an error (`server.` keys live in locales/serveur, the others in locales/app).
 * @param {string} l */
async function loadDesktop(l) {
  const ui = desktop;
  const app = (await import(join(ui, "locales", "app", `${l}.js`))).default;
  const srv = (await import(join(ui, "locales", "serveur", `${l}.js`))).default;
  for (const k of Object.keys(app)) if (k.startsWith("server.")) throw new Error(`${l}: ${k} belongs in locales/serveur`);
  for (const k of Object.keys(srv)) if (!k.startsWith("server.")) throw new Error(`${l}: ${k} belongs in locales/app`);
  return { ...app, ...srv };
}

/** Android: one catalog per language. @param {string} l */
async function loadMobile(l) {
  return (await import(join(mobile, "locales", `${l}.js`))).default;
}

/** @param {string} text */
function placeholders(text) {
  const out = new Set();
  const stripped = text.replace(/\{\{|\}\}/g, "");
  for (const m of stripped.matchAll(/\{([A-Za-z0-9_]+)\}/g)) out.add(m[1]);
  const left = stripped.replace(/\{[A-Za-z0-9_]+\}/g, "");
  if (/[{}]/.test(left)) throw new Error(`malformed braces in « ${text} »`);
  return [...out].sort().join(",");
}

/** @param {string} name @param {string} ui @param {(l: string) => Promise<Record<string, string>>} load */
function checkInterface(name, ui, load) {
  const sources = readdirSync(join(ui, "js"))
    .filter((f) => f.endsWith(".js"))
    .map((f) => ({ name: f, text: readFileSync(join(ui, "js", f), "utf8") }));
  const html = readFileSync(join(ui, "index.html"), "utf8");

  test(`${name}: every language has exactly the French keys, with the same placeholders`, async () => {
    const fr = await load("fr");
    assert.ok(Object.keys(fr).length > 0, "empty French catalog");
    const problems = [];
    for (const [k, v] of Object.entries(fr)) {
      try {
        placeholders(v);
      } catch (e) {
        problems.push(`fr: ${k}: ${/** @type {Error} */ (e).message}`);
      }
      if (typeof v !== "string" || !v.trim()) problems.push(`fr: ${k}: empty text`);
      for (const [a, b] of [[".one", ".other"], [".other", ".one"]]) {
        if (k.endsWith(a) && !(k.slice(0, -a.length) + b in fr)) problems.push(`fr: ${k} without ${b}`);
      }
    }
    for (const l of LOCALES.slice(1)) {
      const cat = await load(l);
      for (const [k, v] of Object.entries(fr)) {
        if (!(k in cat)) {
          problems.push(`${l}: missing key ${k}`);
          continue;
        }
        if (typeof cat[k] !== "string" || !cat[k].trim()) problems.push(`${l}: ${k}: empty text`);
        try {
          if (placeholders(cat[k]) !== placeholders(v)) problems.push(`${l}: ${k}: placeholders differ`);
        } catch (e) {
          problems.push(`${l}: ${k}: ${/** @type {Error} */ (e).message}`);
        }
      }
      for (const k of Object.keys(cat)) if (!(k in fr)) problems.push(`${l}: key ${k} is not in the French catalog`);
    }
    assert.deepEqual(problems, []);
  });

  test(`${name}: every key used by the code and the markup exists, and every key is used`, async () => {
    const fr = await load("fr");
    const used = new Set();
    const prefixes = [];
    const problems = [];
    for (const { name, text } of sources) {
      for (const m of text.matchAll(/\bt\(\s*"([^"]+)"/g)) used.add(m[1]);
      for (const m of text.matchAll(/\btp\(\s*"([^"]+)"/g)) {
        for (const s of [".one", ".other"]) used.add(m[1] + s);
      }
      for (const m of text.matchAll(/i18n-keys:\s*([A-Za-z0-9_.-]+)/g)) prefixes.push(m[1]);
      void name;
    }
    for (const m of html.matchAll(/data-i18n="([^"]+)"/g)) used.add(m[1]);
    for (const m of html.matchAll(/data-i18n-attr="([^"]+)"/g)) {
      for (const pair of m[1].split(";")) {
        const key = pair.split(":")[1]?.trim();
        if (key) used.add(key);
      }
    }
    for (const k of used) if (!(k in fr)) problems.push(`used but not in fr: ${k}`);
    for (const k of Object.keys(fr)) {
      if (!used.has(k) && !prefixes.some((p) => k.startsWith(p))) problems.push(`never used: ${k}`);
    }
    assert.deepEqual(problems, []);
  });

  test(`${name}: the French text left in the markup is the French catalog's`, async () => {
    const fr = await load("fr");
    const problems = [];
    // An element carrying data-i18n holds text only: its French text must match the catalog,
    // so that the markup and the catalog never drift apart.
    for (const m of html.matchAll(/<([a-z0-9]+)\b[^>]*\bdata-i18n="([^"]+)"[^>]*>([^<]*)<\/\1>/g)) {
      const text = m[3]
        .replace(/\s+/g, " ")
        .trim()
        .replace(/&amp;/g, "&")
        .replace(/&lt;/g, "<")
        .replace(/&gt;/g, ">")
        .replace(/&nbsp;/g, " ");
      if (text && fr[m[2]] !== undefined && text !== fr[m[2]]) problems.push(`${m[2]}: « ${text} » ≠ « ${fr[m[2]]} »`);
    }
    assert.deepEqual(problems, []);
  });
}

checkInterface("desktop", desktop, loadDesktop);
checkInterface("android", mobile, loadMobile);
