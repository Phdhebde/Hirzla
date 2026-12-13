/**
 * Guides in every language. A guide's language is its folder: French guides are at the root
 * of src/content/guides (id "migrer-vers-hirzla"), translations in a language folder (id
 * "en/migrating-to-hirzla") with `translationOf` set to the French id.
 */
import { getCollection, type CollectionEntry } from 'astro:content';
import { DEFAULT_LANG, LANGS, isLang, type Lang } from '../i18n/langs';
import { path } from '../i18n/routes';

export type Guide = CollectionEntry<'guides'>;

/** Language of a guide, from its id. */
export function guideLang(g: Guide): Lang {
  const first = g.id.split('/')[0];
  return g.id.includes('/') && isLang(first) ? first : DEFAULT_LANG;
}

/** Slug of a guide in its address (the id without the language folder). */
export function guideSlug(g: Guide): string {
  return g.id.split('/').pop() ?? g.id;
}

/** Address of a guide: the guides index of its language, then its slug. */
export function guideUrl(g: Guide): string {
  return `${path('guides', guideLang(g))}${guideSlug(g)}/`;
}

/** Id of the French guide a guide is (or translates). */
export function sourceId(g: Guide): string {
  return guideLang(g) === DEFAULT_LANG ? g.id : (g.data.translationOf ?? g.id);
}

export async function allGuides(): Promise<Guide[]> {
  const all = await getCollection('guides');
  for (const g of all) {
    const lang = guideLang(g);
    if (g.id.includes('/') && lang === DEFAULT_LANG) throw new Error(`[guides] ${g.id}: unknown language folder`);
    if (lang !== DEFAULT_LANG && !g.data.translationOf) throw new Error(`[guides] ${g.id}: translationOf is required`);
    if (lang !== DEFAULT_LANG && !all.some((x) => x.id === g.data.translationOf && guideLang(x) === DEFAULT_LANG)) {
      throw new Error(`[guides] ${g.id}: translationOf "${g.data.translationOf}" is not a French guide`);
    }
    for (const r of g.data.related) {
      const target = all.find((x) => x.id === r);
      if (!target || guideLang(target) !== lang) throw new Error(`[guides] ${g.id}: related "${r}" is not a guide of the same language`);
    }
  }
  return all;
}

/** Guides of a language, in display order. */
export async function guidesOf(lang: Lang): Promise<Guide[]> {
  return (await allGuides()).filter((g) => guideLang(g) === lang).sort((a, b) => a.data.order - b.data.order);
}

/** Every language version of a guide (the French guide and its translations), by language. */
export function guideAlternates(g: Guide, all: Guide[]): Partial<Record<Lang, string>> {
  const src = sourceId(g);
  const out: Partial<Record<Lang, string>> = {};
  for (const lang of LANGS) {
    const v = all.find((x) => guideLang(x) === lang && sourceId(x) === src);
    if (v) out[lang] = guideUrl(v);
  }
  return out;
}
