/**
 * Texts of the home page, one file per language (French is the source).
 *
 * `to` is a route key ("telecharger", "faq#mot-de-passe-maitre-oublie") or the French id of a
 * guide ("g:migrer-vers-hirzla"): the component turns it into the address in the language.
 */
import type { RouteKey } from '../../i18n/routes';

export type Dest = RouteKey | `${RouteKey}#${string}` | `g:${string}`;

export interface Item { t: string; d: string }

export interface HomeTexts {
  title: string;
  description: string;
  h1: string;
  lead: string;
  download: string;
  security: string;
  posterAlt: string;
  sceneText: string;
  search: { label: string; placeholder: string; none: string; docs: string; or: string; write: string; count: (n: number) => string };
  /** Direct links under the search field. */
  routes: { label: string; to: Dest }[];
  /** Ready answers of the search field. `words`: what visitors type, lower case, no accents. */
  answers: { q: string; a: string; go: string; to: Dest; words: string }[];
  /** The four moments of the scroll, in order. */
  story: Item[];
  both: [string, string];
  verdict: { scroll: string; one: string; two: string };
  layers: { classical: string; pq: string; secret: string; holds: string; broken: string; sealed: string; readable: string; breakC: string; breakP: string; repairC: string; repairP: string };
  skip: string;
  app: { t: string; d: string; alt: string };
  start: { t: string; who: { name: string; steps: [Item, Item, Item]; go: string; to: Dest }[] };
  blind: { t: string; d: string; you: string; example: string; youNote: string; server: string; note: string; noteFake: string; facts: [Item, Item, Item]; go: string };
  proof: { t: string; d: string; missing: string; missingList: string[]; check: string; checks: Item[] };
  faq: { t: string; items: { q: string; a: string }[]; go: string };
  end: { t: string; d: (version: string, date: string) => string; windows: string; macos: string; linux: string };
}
