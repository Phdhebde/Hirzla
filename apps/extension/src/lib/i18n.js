// Texts of the extension (ADR 0096): the catalogs are `_locales/<language>/messages.json`,
// read by the browser (`i18n.getMessage`) in the language of its interface, English when that
// language has no catalog (`default_locale`). Error codes, protocol names and origins are
// never translated: only what the user reads.
//
// Unit tests run in Node, without the browser API: they install a translator made from a
// catalog (`setTranslator(catalogTranslator(messages))`). Without one, a key reads as itself.

/** Languages with a catalog; the first is the browser's fallback (`default_locale`). */
export const LANGUAGES = ['en', 'fr', 'es', 'it', 'de'];

const api = globalThis.browser ?? globalThis.chrome;

/** @type {((key: string, subs: string[]) => string) | null} */
let translator = null;
/** @type {string | null} */
let language = null;

/**
 * Replaces the browser's translator (unit tests). `lang` is the language of the catalog,
 * for plural rules and lists.
 * @param {((key: string, subs: string[]) => string) | null} fn
 * @param {string | null} [lang]
 */
export function setTranslator(fn, lang = null) {
  translator = fn;
  language = lang;
}

/**
 * A translator with the semantics of `i18n.getMessage` for one catalog: named placeholders
 * (`$name$`) take their `content`, where `$1`…`$9` are the substitutions; `$$` is a dollar.
 * A missing key gives ''.
 * @param {Record<string, {message: string, placeholders?: Record<string, {content: string}>}>} messages
 */
export function catalogTranslator(messages) {
  const subst = (text, subs) => text.replace(/\$(\d)/g, (_, n) => subs[Number(n) - 1] ?? '');
  return (key, subs = []) => {
    const entry = Object.prototype.hasOwnProperty.call(messages, key) ? messages[key] : null;
    if (!entry) return '';
    const holders = entry.placeholders ?? {};
    return entry.message
      .replace(/\$([A-Za-z0-9_@]+)\$/g, (whole, name) => {
        const h = Object.entries(holders).find(([k]) => k.toLowerCase() === name.toLowerCase());
        return h ? subst(h[1].content, subs) : whole;
      })
      .replace(/\$\$/g, '$');
  };
}

/**
 * The text of `key`, with `subs` for its placeholders. A missing key reads as itself, never
 * as an empty text (the unit test refuses missing keys).
 * @param {string} key
 * @param {...(string | number)} subs
 */
export function t(key, ...subs) {
  const values = subs.map(String);
  let text = '';
  if (translator) text = translator(key, values);
  else if (api?.i18n?.getMessage) text = api.i18n.getMessage(key, values);
  return text || key;
}

/** The language of the texts shown: the browser's, when it has a catalog, else English. */
export function uiLanguage() {
  if (language) return language;
  let tag = '';
  try {
    tag = api?.i18n?.getUILanguage?.() ?? '';
  } catch {
    tag = '';
  }
  const primary = String(tag).toLowerCase().split(/[-_]/)[0];
  return LANGUAGES.includes(primary) ? primary : LANGUAGES[0];
}

/**
 * The text of `base` for the count `n`: `base_one` or `base_other`, by the plural rules of
 * the language shown (in French, 0 and 1 are singular).
 * @param {string} base
 * @param {number} n
 * @param {...(string | number)} subs
 */
export function plural(base, n, ...subs) {
  const one = new Intl.PluralRules(uiLanguage()).select(n) === 'one';
  return t(one ? `${base}_one` : `${base}_other`, ...subs);
}

/** A list of names, as the language shown writes it (« a, b et c »). */
export function formatList(items) {
  return new Intl.ListFormat(uiLanguage(), { style: 'long', type: 'conjunction' }).format(items);
}

/** Marks the place of an element in a text, for `fillWith`. */
const SLOT = '';

/**
 * Sets the text of `el` to `key` whose single placeholder is the element `inner` (a
 * `<code>` around an origin, say): text before and after it are text nodes. Nothing is
 * parsed as HTML.
 * @param {Element} el
 * @param {string} key
 * @param {Element} inner
 */
export function fillWith(el, key, inner) {
  const [before, after = ''] = t(key, SLOT).split(SLOT);
  el.replaceChildren(before, inner, after);
}

/**
 * Fills the static texts of a page: `data-i18n` sets the text, `data-i18n-aria-label` and
 * `data-i18n-title` set those attributes; the page's `lang` follows the language shown.
 * Text only, never HTML.
 * @param {Document} doc
 */
export function localizePage(doc) {
  doc.documentElement.lang = uiLanguage();
  for (const el of doc.querySelectorAll('[data-i18n]')) el.textContent = t(el.dataset.i18n);
  for (const el of doc.querySelectorAll('[data-i18n-aria-label]')) {
    el.setAttribute('aria-label', t(el.dataset.i18nAriaLabel));
  }
  for (const el of doc.querySelectorAll('[data-i18n-title]')) el.title = t(el.dataset.i18nTitle);
  for (const el of doc.querySelectorAll('[data-i18n-placeholder]')) el.placeholder = t(el.dataset.i18nPlaceholder);
}
