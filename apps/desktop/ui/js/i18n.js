// @ts-check
// Languages of the interface (ADR 0096). Every text shown to the user comes from the catalogs
// of ../locales: French is the reference, the others carry the same keys and placeholders
// (checked by tests/i18n.test.mjs). Nothing here touches a value of the vault: placeholders
// are filled through textContent like any other text, never parsed as HTML.

// Two groups of catalogs, so that the screens of the server mode keep their own files (keys
// under `server.`); together they form one catalog per language.
import fr from "../locales/app/fr.js";
import en from "../locales/app/en.js";
import es from "../locales/app/es.js";
import it from "../locales/app/it.js";
import de from "../locales/app/de.js";
import srvFr from "../locales/serveur/fr.js";
import srvEn from "../locales/serveur/en.js";
import srvEs from "../locales/serveur/es.js";
import srvIt from "../locales/serveur/it.js";
import srvDe from "../locales/serveur/de.js";

/** @typedef {"fr" | "en" | "es" | "it" | "de"} Locale */

/** Offered languages, in the order of the language menu. */
export const LOCALES = /** @type {Locale[]} */ (["fr", "en", "es", "it", "de"]);

/** Name of each language in itself, as the language menu shows it. */
export const NATIVE_NAMES = /** @type {Record<Locale, string>} */ ({
  fr: "Français",
  en: "English",
  es: "Español",
  it: "Italiano",
  de: "Deutsch",
});

/** The language used when none of the system's languages is offered. */
export const FALLBACK = /** @type {Locale} */ ("en");

const CATALOGS = /** @type {Record<Locale, Record<string, string>>} */ ({
  fr: { ...fr, ...srvFr },
  en: { ...en, ...srvEn },
  es: { ...es, ...srvEs },
  it: { ...it, ...srvIt },
  de: { ...de, ...srvDe },
});

/** @type {Locale} */
let current = "fr";

/**
 * The offered language named by a tag such as `en-GB` or `de_DE`, or null.
 * @param {string | null | undefined} tag
 * @returns {Locale | null}
 */
export function parseLocale(tag) {
  const primary = String(tag ?? "").trim().split(/[-_.@]/)[0].toLowerCase();
  return LOCALES.includes(/** @type {Locale} */ (primary)) ? /** @type {Locale} */ (primary) : null;
}

/**
 * The first offered language among `wanted`, or the fallback.
 * @param {readonly string[]} wanted
 * @returns {Locale}
 */
export function negotiate(wanted) {
  for (const w of wanted) {
    const l = parseLocale(w);
    if (l) return l;
  }
  return FALLBACK;
}

/** The languages of the system, as the web view reports them. @returns {Locale} */
export function systemLocale() {
  const list = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language];
  return negotiate(list.filter(Boolean));
}

/**
 * Sets the language of the window and of its document.
 * @param {Locale} l
 */
export function setLocale(l) {
  current = l;
  document.documentElement.lang = l;
}

/** @returns {Locale} */
export function locale() {
  return current;
}

/**
 * Raw text of a key: the current language, then English, then French, then the key itself.
 * @param {string} key
 */
function raw(key) {
  return CATALOGS[current][key] ?? CATALOGS.en[key] ?? CATALOGS.fr[key] ?? key;
}

/**
 * `text` with each `{name}` replaced by its value; `{{` and `}}` are literal braces.
 * @param {string} text
 * @param {Record<string, string | number>} args
 */
export function render(text, args) {
  return text.replace(/\{\{|\}\}|\{([A-Za-z0-9_]+)\}/g, (m, name) => {
    if (m === "{{") return "{";
    if (m === "}}") return "}";
    return Object.prototype.hasOwnProperty.call(args, name) ? String(args[name]) : m;
  });
}

/**
 * The text of `key` in the current language.
 * @param {string} key
 * @param {Record<string, string | number>} [args]
 * @returns {string}
 */
export function t(key, args = {}) {
  return render(raw(key), args);
}

/**
 * The text of `key.one` or `key.other`, chosen by `n` with the rules of the current language.
 * `{n}` is replaced by `n`, formatted for the language.
 * @param {string} key
 * @param {number} n
 * @param {Record<string, string | number>} [args]
 * @returns {string}
 */
export function tp(key, n, args = {}) {
  const category = new Intl.PluralRules(current).select(n) === "one" ? "one" : "other";
  return render(raw(`${key}.${category}`), { n: formatNumber(n), ...args });
}

/**
 * A number, formatted for the current language.
 * @param {number} n
 * @param {Intl.NumberFormatOptions} [options]
 */
export function formatNumber(n, options) {
  return new Intl.NumberFormat(current, options).format(n);
}

/**
 * A date and time in milliseconds since the epoch, formatted for the current language.
 * @param {number} ms
 * @param {Intl.DateTimeFormatOptions} [options]
 */
export function formatDate(ms, options = { dateStyle: "short", timeStyle: "short" }) {
  return new Intl.DateTimeFormat(current, options).format(new Date(ms));
}

/**
 * Lower case for a search, with the rules of the current language.
 * @param {string} s
 */
export function lower(s) {
  return s.toLocaleLowerCase(current);
}

/**
 * Puts the current language into the static markup under `root`:
 * - `data-i18n="key"`: the element's text;
 * - `data-i18n-attr="attr:key;attr:key"`: attributes such as `placeholder`, `title`,
 *   `aria-label`.
 * Text only, never HTML: an element whose text mixes markup is split into several elements.
 * @param {ParentNode} [root]
 */
export function translateDom(root = document) {
  for (const el of root.querySelectorAll("[data-i18n]")) {
    const key = el.getAttribute("data-i18n");
    if (key) el.textContent = t(key);
  }
  for (const el of root.querySelectorAll("[data-i18n-attr]")) {
    for (const pair of (el.getAttribute("data-i18n-attr") ?? "").split(";")) {
      const [attr, key] = pair.split(":").map((s) => s.trim());
      if (attr && key) el.setAttribute(attr, t(key));
    }
  }
}
