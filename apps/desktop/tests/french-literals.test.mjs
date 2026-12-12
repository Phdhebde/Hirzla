// The interface outside server mode takes every visible text from the catalogs (ADR 0096).
// Fails when a string literal of these modules still looks like French: an accented letter or
// a common French word (except in lowercase identifiers without spaces, such as element ids:
// the markup's ids are French). Comments are not literals and are ignored. A literal that matches but
// is not interface text (an identifier, a storage key) goes in ALLOWED with its file.

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const js = fileURLToPath(new URL("../ui/js/", import.meta.url));

// server.js belongs to server mode; i18n.js holds the languages' own names (« Français »).
const FILES = ["api.js", "app.js", "autotype.js", "dom.js", "folders.js", "form.js", "home.js", "palette.js", "prefs.js", "tools.js", "vault.js", "vaults.js"];

/** Literals that look French but are not shown: `file: [literal, …]`. */
const ALLOWED = {
  "form.js": ["[data-pour], [data-creation], [data-ensembles]"],
  "palette.js": ["etiquette palette-coffre"],
  "vault.js": ["nav-nom nom-casier"],
};

const ACCENT = /[àâäçéèêëîïôöùûüÿœæÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸŒÆ«»]/;
const WORDS =
  /\b(le|la|les|des|du|une|est|sont|pas|vous|votre|vos|avec|pour|dans|aucun|aucune|cette|coffre|casier|dossier|annuler|fermer|enregistrer|supprimer|ouvrir|verrouiller|mot de passe)\b/i;

/** An element id, a selector, a storage key or a mode name: lowercase, no space. */
const IDENTIFIER = /^[a-z0-9_.:#=\-\[\]]*$/;

/** @param {string} s */
const looksFrench = (s) => ACCENT.test(s) || (!IDENTIFIER.test(s) && WORDS.test(s));

/** Every string and template piece of a module, with its line. @param {string} file */
function literals(file) {
  const text = readFileSync(join(js, file), "utf8");
  const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  /** @type {{ value: string, line: number }[]} */
  const out = [];
  /** @param {ts.Node} node */
  const visit = (node) => {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node) || ts.isTemplateHead(node) || ts.isTemplateMiddle(node) || ts.isTemplateTail(node)) {
      // Import paths are not text.
      if (!(node.parent && (ts.isImportDeclaration(node.parent) || ts.isExportDeclaration(node.parent)))) {
        out.push({ value: node.text, line: source.getLineAndCharacterOfPosition(node.getStart()).line + 1 });
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return out;
}

test("no French literal left in the interface modules", () => {
  const found = [];
  for (const file of FILES) {
    const allowed = new Set(ALLOWED[file] ?? []);
    for (const { value, line } of literals(file)) {
      if (allowed.has(value)) continue;
      if (looksFrench(value)) found.push(`${file}:${line}: ${JSON.stringify(value)}`);
    }
  }
  assert.deepEqual(found, [], `French text outside the catalogs:\n${found.join("\n")}`);
});

test("the detector sees French", () => {
  // Guards the heuristic itself, so that an empty result above means something.
  for (const s of ["Coffre verrouillé", "Annuler", "Aucun secret", "Le mot de passe", "casier ouvert", "é"]) assert.ok(looksFrench(s), s);
  for (const s of ["vault-open", "Hirzla", "dialogue-dossier", "[data-fermer]"]) assert.ok(!looksFrench(s), s);
});
