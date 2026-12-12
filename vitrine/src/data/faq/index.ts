/**
 * FAQ by language. Each language has its own file, src/data/faq/<lang>.ts, exporting
 * `FAQ: FaqTheme[]` with the same ids as the French file (anchors /faq/#<id>). A language
 * without a file falls back to French.
 */
import { DEFAULT_LANG, type Lang } from '../../i18n/langs';
import type { FaqTheme } from './types';

export type { FaqItem, FaqTheme } from './types';

const FILES = import.meta.glob<{ FAQ: FaqTheme[] }>(['./*.ts', '!./index.ts', '!./types.ts'], { eager: true });

function load(lang: Lang): FaqTheme[] | undefined {
  return FILES[`./${lang}.ts`]?.FAQ;
}

/** FAQ of a language, or the French FAQ while it is not translated. */
export function faqFor(lang: Lang): FaqTheme[] {
  return load(lang) ?? load(DEFAULT_LANG) ?? [];
}

/** French FAQ (kept for the existing French page). */
export const FAQ: FaqTheme[] = faqFor(DEFAULT_LANG);
