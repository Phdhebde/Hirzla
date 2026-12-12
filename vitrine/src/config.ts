/**
 * Single place for the site switches. Change a value here, rebuild, redeploy.
 */

/** Public address of this site. */
export const SITE_URL = 'https://hirzla.fr';

/**
 * User and administrator documentation (Zensical site of `website/`).
 * Switch to 'https://docs.hirzla.fr' once the DNS points to GitHub Pages.
 */
export const DOCS_URL = 'https://phdhebde.github.io/Hirzla';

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
 * Until then the code signing policy says the application is pending.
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

/** Publisher, as named in LICENSING.md and NOTICE. Complete in legal pages before going live. */
export const PUBLISHER_NAME = 'Maxence HAEGMAN';
export const PUBLISHER_GITHUB = 'https://github.com/Phdhebde';

/** Builds a documentation link from a path such as '/installer/windows/'. */
export function docs(path = '/'): string {
  return `${DOCS_URL}${path.startsWith('/') ? path : `/${path}`}`;
}

/** Link to a file of the repository on the main branch. */
export function repoFile(path: string): string {
  return `${REPO_URL}/blob/main/${path.replace(/^\//, '')}`;
}
