import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

/** Guides: long-form, dated, reviewed articles (/guides/<slug>/). */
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
    /** Related product pages (paths) and guides (slugs). */
    productLinks: z.array(z.object({ href: z.string(), label: z.string() })).min(2).max(4),
    related: z.array(z.string()).default([]),
    /** Primary sources cited in the article. */
    sources: z.array(z.object({ label: z.string(), href: z.url() })).default([]),
  }),
});

export const collections = { guides };
