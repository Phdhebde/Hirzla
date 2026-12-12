/**
 * Glossary by language. Each language has its own file, src/data/glossaire/<lang>.ts,
 * exporting `GLOSSARY: GlossaryEntry[]` with the same ids as the French file (anchors
 * #<id>, `see` references). Entries are sorted here with the collation of the language. A
 * language without a file falls back to French.
 */
import { DEFAULT_LANG, LANG_INFO, type Lang } from '../../i18n/langs';
import type { GlossaryEntry } from './types';

export type { GlossaryEntry } from './types';

const FILES = import.meta.glob<{ GLOSSARY: GlossaryEntry[] }>(['./*.ts', '!./index.ts', '!./types.ts'], { eager: true });

/** Glossary of a language sorted alphabetically (accents ignored), or the French one. */
export function glossaryFor(lang: Lang): GlossaryEntry[] {
  const own = FILES[`./${lang}.ts`]?.GLOSSARY;
  const used: Lang = own ? lang : DEFAULT_LANG;
  const entries = own ?? FILES[`./${DEFAULT_LANG}.ts`]?.GLOSSARY ?? [];
  const locale = LANG_INFO[used].locale;
  return [...entries].sort((a, b) => a.term.localeCompare(b.term, locale, { sensitivity: 'base' }));
}

/** French glossary (kept for the existing French page). */
export const GLOSSAIRE: GlossaryEntry[] = glossaryFor(DEFAULT_LANG);
