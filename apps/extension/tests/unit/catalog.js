// The extension's catalogs for unit tests in Node, where `i18n.getMessage` does not exist.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { catalogTranslator, setTranslator } from '../../src/lib/i18n.js';

export const LOCALES = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'src', '_locales');

/** The catalog of `lang`: `{key: {message, description, placeholders?}}`. */
export function catalog(lang) {
  return JSON.parse(fs.readFileSync(path.join(LOCALES, lang, 'messages.json'), 'utf8'));
}

/** Shows the texts of `lang`, as the browser would with that language. */
export function useLanguage(lang) {
  setTranslator(catalogTranslator(catalog(lang)), lang);
}
