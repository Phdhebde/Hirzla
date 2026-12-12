import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

/**
 * Guides: long-form, dated, reviewed articles. French guides are at the root of
 * src/content/guides (/guides/<slug>/); a translation lives in
 * src/content/guides/<lang>/<translated-slug>.md (/en/guides/<slug>/, /es/guias/<slug>/…)
 * with `translationOf: <id of the French guide>`. The language is the folder (lib/guides.ts).
 */
const guides = defineCollection({
  loader: glob({ pattern: '**/*.md', base: './src/content/guides' }),
  schema: z.object({
    /** <title>, at most 60 characters with " · Hirzla" (keep it ≤ 50). */
    title: z.string().max(50),
    /** Visible h1, may be longer and phrased as a question. */
    h1: z.string(),
    /** Meta description, at most 155 characters. */
    description: z.string().max(155),
    /** One- or two-sentence direct answer shown first (GEO). */
    answer: z.string(),
    datePublished: z.coerce.date(),
    dateModified: z.coerce.date(),
    /** Display order on /guides/. */
    order: z.number().int(),
    /** Translations only: id of the French guide (its file name without .md). */
    translationOf: z.string().optional(),
    /** Related product pages (paths of the same language) and guides (ids of the same language). */
    productLinks: z.array(z.object({ href: z.string(), label: z.string() })).min(2).max(4),
    related: z.array(z.string()).default([]),
    /** Primary sources cited in the article. */
    sources: z.array(z.object({ label: z.string(), href: z.url() })).default([]),
  }),
});

export const collections = { guides };
