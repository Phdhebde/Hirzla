import type { Lang } from '../../i18n/langs';
import type { HomeTexts } from './types';
import de from './de';
import en from './en';
import es from './es';
import fr from './fr';
import it from './it';
import { typo } from '../../lib/typo';

/** No-break spaces of French, everywhere but in the page title and description. */
function french<V>(v: V): V {
  if (typeof v === 'string') return typo(v) as V;
  if (typeof v === 'function') return ((...args: unknown[]) => french((v as (...a: unknown[]) => unknown)(...args))) as V;
  if (Array.isArray(v)) return v.map(french) as V;
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, french(x)])) as V;
  return v;
}

export const HOME: Record<Lang, HomeTexts> = { fr: { ...french<HomeTexts>(fr), title: fr.title, description: fr.description }, en, es, it, de };
