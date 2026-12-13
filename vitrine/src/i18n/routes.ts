/**
 * Page addresses in every language. One key per page; the French path is the source and
 * never changes. Produces the language switcher, the hreflang links and the sitemaps.
 *
 * A translated page lives in src/pages/<path>.astro (or <path>/index.astro) and passes
 * `route="<key>"` to the Base layout. Only the pages that exist are announced: see
 * alternatesOf().
 */
import { LANGS, DEFAULT_LANG, type Lang } from './langs.ts';

export const ROUTES = {
  home: { fr: '/', en: '/en/', es: '/es/', it: '/it/', de: '/de/' },
  telecharger: { fr: '/telecharger/', en: '/en/download/', es: '/es/descargar/', it: '/it/scarica/', de: '/de/herunterladen/' },
  securite: { fr: '/securite/', en: '/en/security/', es: '/es/seguridad/', it: '/it/sicurezza/', de: '/de/sicherheit/' },
  signaler: { fr: '/securite/signaler/', en: '/en/security/report/', es: '/es/seguridad/informar/', it: '/it/sicurezza/segnalare/', de: '/de/sicherheit/melden/' },
  serveur: { fr: '/serveur/', en: '/en/server/', es: '/es/servidor/', it: '/it/server/', de: '/de/server/' },
  entreprise: { fr: '/entreprise/', en: '/en/business/', es: '/es/empresas/', it: '/it/aziende/', de: '/de/unternehmen/' },
  horsLigne: { fr: '/hors-ligne/', en: '/en/offline-password-manager/', es: '/es/gestor-de-contrasenas-sin-conexion/', it: '/it/gestore-di-password-offline/', de: '/de/offline-passwort-manager/' },
  postQuantique: { fr: '/post-quantique/', en: '/en/post-quantum/', es: '/es/poscuantico/', it: '/it/post-quantistico/', de: '/de/post-quanten/' },
  alternativeKeepass: { fr: '/alternative-keepass/', en: '/en/keepass-alternative/', es: '/es/alternativa-a-keepass/', it: '/it/alternativa-a-keepass/', de: '/de/keepass-alternative/' },
  openSource: { fr: '/gestionnaire-de-mots-de-passe-open-source/', en: '/en/open-source-password-manager/', es: '/es/gestor-de-contrasenas-de-codigo-abierto/', it: '/it/gestore-di-password-open-source/', de: '/de/open-source-passwort-manager/' },
  comparatif: { fr: '/comparatif/', en: '/en/comparison/', es: '/es/comparativa/', it: '/it/confronto/', de: '/de/vergleich/' },
  faq: { fr: '/faq/', en: '/en/faq/', es: '/es/preguntas-frecuentes/', it: '/it/domande-frequenti/', de: '/de/faq/' },
  glossaire: { fr: '/glossaire/', en: '/en/glossary/', es: '/es/glosario/', it: '/it/glossario/', de: '/de/glossar/' },
  generateur: { fr: '/generateur-de-mot-de-passe/', en: '/en/password-generator/', es: '/es/generador-de-contrasenas/', it: '/it/generatore-di-password/', de: '/de/passwort-generator/' },
  guides: { fr: '/guides/', en: '/en/guides/', es: '/es/guias/', it: '/it/guide/', de: '/de/ratgeber/' },
  contact: { fr: '/contact/', en: '/en/contact/', es: '/es/contacto/', it: '/it/contatti/', de: '/de/kontakt/' },
  licence: { fr: '/licence/', en: '/en/licence/', es: '/es/licencia/', it: '/it/licenza/', de: '/de/lizenz/' },
  mentionsLegales: { fr: '/mentions-legales/', en: '/en/legal-notice/', es: '/es/aviso-legal/', it: '/it/note-legali/', de: '/de/impressum/' },
  confidentialite: { fr: '/confidentialite/', en: '/en/privacy/', es: '/es/privacidad/', it: '/it/privacy/', de: '/de/datenschutz/' },
  accessibilite: { fr: '/accessibilite/', en: '/en/accessibility/', es: '/es/accesibilidad/', it: '/it/accessibilita/', de: '/de/barrierefreiheit/' },
  /** Single page in English (text required by SignPath), never translated. */
  codeSigning: { fr: '/code-signing-policy/', en: '/code-signing-policy/', es: '/code-signing-policy/', it: '/code-signing-policy/', de: '/code-signing-policy/' },
} as const satisfies Record<string, Record<Lang, string>>;

export type RouteKey = keyof typeof ROUTES;
export const ROUTE_KEYS = Object.keys(ROUTES) as RouteKey[];

/** Language in which the code signing policy exists (it is the same page for every language). */
export const CODE_SIGNING_LANG: Lang = 'en';

/** Path of a page in a language, whether it exists or not. */
export function path(key: RouteKey, lang: Lang): string {
  return ROUTES[key][lang];
}

/** Key and language of a path from the table (guide articles excepted). */
export function routeKeyOf(pathname: string): { key: RouteKey; lang: Lang } | undefined {
  const p = pathname.endsWith('/') ? pathname : `${pathname}/`;
  for (const key of ROUTE_KEYS) {
    if (key === 'codeSigning') {
      if (p === ROUTES.codeSigning.fr) return { key, lang: CODE_SIGNING_LANG };
      continue;
    }
    for (const lang of LANGS) if (ROUTES[key][lang] === p) return { key, lang };
  }
  return undefined;
}

/** Source files a path is built from (src/pages/<path>.astro or <path>/index.astro). */
export function pageFileCandidates(pathname: string): string[] {
  const r = pathname.replace(/^\/|\/$/g, '');
  return r ? [`/src/pages/${r}.astro`, `/src/pages/${r}/index.astro`] : ['/src/pages/index.astro'];
}

// Existence is detected at build time from the files themselves (Vite resolves these globs
// statically; the modules are never loaded). Only called from the Astro build.
let pageFiles: Set<string> | undefined;
let guideFiles: string[] | undefined;
function pages(): Set<string> {
  pageFiles ??= new Set(Object.keys(import.meta.glob('/src/pages/**/*.astro')));
  return pageFiles;
}
function guides(): string[] {
  guideFiles ??= Object.keys(import.meta.glob('/src/content/guides/**/*.md', { query: '?raw', import: 'default' }));
  return guideFiles;
}

/** Whether the page of `key` exists in `lang`. */
export function exists(key: RouteKey, lang: Lang): boolean {
  if (key === 'codeSigning') return lang === CODE_SIGNING_LANG;
  // Guide indexes are generated only for a language that has at least one guide.
  if (key === 'guides') {
    return lang === DEFAULT_LANG
      ? guides().some((f) => /^\/src\/content\/guides\/[^/]+\.md$/.test(f))
      : guides().some((f) => f.startsWith(`/src/content/guides/${lang}/`));
  }
  const files = pages();
  return pageFileCandidates(ROUTES[key][lang]).some((f) => files.has(f));
}

/** Existing versions of a page, by language. */
export function alternatesOf(key: RouteKey): Partial<Record<Lang, string>> {
  const out: Partial<Record<Lang, string>> = {};
  for (const lang of LANGS) if (exists(key, lang)) out[lang] = ROUTES[key][lang];
  return out;
}

/** Link to a page in a language, or to its French version while it is not translated. */
export function href(key: RouteKey, lang: Lang): string {
  return exists(key, lang) ? ROUTES[key][lang] : ROUTES[key][DEFAULT_LANG];
}

/** Languages that have at least one page (their home page or another one). */
export function availableLangs(): Lang[] {
  return LANGS.filter((lang) => lang === DEFAULT_LANG || ROUTE_KEYS.some((k) => k !== 'codeSigning' && exists(k, lang)));
}
