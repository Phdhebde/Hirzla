/**
 * Single place for the site switches. Change a value here, rebuild, redeploy.
 * Also read by scripts/postbuild.mjs (node --experimental-strip-types): no import but types.
 */
import type { Lang } from './i18n/langs.ts';

/** Public address of this site. */
export const SITE_URL = 'https://hirzla.fr';

/**
 * User and administrator documentation (Zensical site of `website/`).
 * Switch to 'https://docs.hirzla.fr' once the DNS points to GitHub Pages.
 */
export const DOCS_URL = 'https://docs.hirzla.fr';

/** Source repository. */
export const REPO = 'Phdhebde/Hirzla';
export const REPO_URL = `https://github.com/${REPO}`;
export const RELEASES_URL = `${REPO_URL}/releases`;
export const DOWNLOAD_PREFIX = `${REPO_URL}/releases/download/`;
export const ADVISORY_URL = `${REPO_URL}/security/advisories/new`;
export const CHANGELOG_URL = `${REPO_URL}/blob/main/CHANGELOG.md`;

/** Contact address. */
export const CONTACT_EMAIL = 'contact@hirzla.fr';

/**
 * true once SignPath Foundation has accepted the project and signs the Windows files.
 * The application was declined on 2026-12-13: until a new one is
 * accepted, the site only says that the Windows files are not signed yet.
 */
export const SIGNPATH_ACTIVE = false;

/**
 * true once the published MSI carries an Authenticode signature. Until then the download
 * page explains the SmartScreen warning.
 */
export const WINDOWS_SIGNED = false;

/** Short description of Hirzla, identical everywhere (site, README, GitHub, directories). */
export const ENTITY_DESCRIPTION =
  'Hirzla est un coffre-fort de mots de passe post-quantique, libre et gratuit, pour Windows, macOS et Linux. Seul sur un poste, ou relié à un serveur qui ne peut rien lire.';

/** The same description in every language (WebSite and SoftwareApplication, footer, llms.txt). */
export const ENTITY_DESCRIPTIONS: Record<Lang, string> = {
  fr: ENTITY_DESCRIPTION,
  en: 'Hirzla is a free and open source post-quantum password vault for Windows, macOS and Linux. On its own on one computer, or connected to a server that cannot read anything.',
  es: 'Hirzla es una bóveda de contraseñas poscuántica, libre y gratuita, para Windows, macOS y Linux. Sola en un equipo, o conectada a un servidor que no puede leer nada.',
  it: 'Hirzla è una cassaforte per password post-quantistica, libera e gratuita, per Windows, macOS e Linux. Da sola su una postazione, o collegata a un server che non può leggere nulla.',
  de: 'Hirzla ist ein freier, kostenloser und postquantensicherer Passwort-Tresor für Windows, macOS und Linux. Allein auf einem Rechner oder verbunden mit einem Server, der nichts lesen kann.',
};

/** Publisher, as named in LICENSING.md and NOTICE. Complete in legal pages before going live. */
export const PUBLISHER_NAME = 'Maxence HAEGMAN';
export const PUBLISHER_GITHUB = 'https://github.com/Phdhebde';

/**
 * Builds a documentation link from a path such as '/installer/windows/'. The translated
 * documentation keeps the French paths under /<lang>/: docs('/installer/', 'de') is
 * https://docs.hirzla.fr/de/installer/.
 */
export function docs(path = '/', lang: Lang = 'fr'): string {
  const p = path.startsWith('/') ? path : `/${path}`;
  return lang === 'fr' ? `${DOCS_URL}${p}` : `${DOCS_URL}/${lang}${p}`;
}

/** Link to a file of the repository on the main branch. */
export function repoFile(path: string): string {
  return `${REPO_URL}/blob/main/${path.replace(/^\//, '')}`;
}
