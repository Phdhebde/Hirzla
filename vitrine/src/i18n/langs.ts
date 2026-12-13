/**
 * Languages of the showcase. French is the source language and lives at the root; the other
 * languages live under /<code>/. Pure data: imported by the pages, by the browser scripts
 * (client.ts) and by the post-build scripts (node --experimental-strip-types).
 */
export const LANGS = ['fr', 'en', 'es', 'it', 'de'] as const;
export type Lang = (typeof LANGS)[number];

/** Source language, served at the root and used for x-default. */
export const DEFAULT_LANG: Lang = 'fr';

export interface LangInfo {
  /** Name of the language in the language itself. */
  name: string;
  /** Value of <html lang> and of hreflang. */
  html: string;
  /** Open Graph locale. */
  og: string;
  /** schema.org inLanguage (BCP 47). */
  schema: string;
  /** Intl locale used to format dates and numbers. */
  locale: string;
}

export const LANG_INFO: Record<Lang, LangInfo> = {
  fr: { name: 'Français', html: 'fr', og: 'fr_FR', schema: 'fr-FR', locale: 'fr-FR' },
  en: { name: 'English', html: 'en', og: 'en_GB', schema: 'en-GB', locale: 'en-GB' },
  es: { name: 'Español', html: 'es', og: 'es_ES', schema: 'es-ES', locale: 'es-ES' },
  it: { name: 'Italiano', html: 'it', og: 'it_IT', schema: 'it-IT', locale: 'it-IT' },
  de: { name: 'Deutsch', html: 'de', og: 'de_DE', schema: 'de-DE', locale: 'de-DE' },
};

export function isLang(value: unknown): value is Lang {
  return typeof value === 'string' && (LANGS as readonly string[]).includes(value);
}

/** Language of a site path: its first segment when it is a language code, French otherwise. */
export function langFromPath(pathname: string): Lang {
  const first = pathname.split('/').filter(Boolean)[0];
  return isLang(first) && first !== DEFAULT_LANG ? first : DEFAULT_LANG;
}
