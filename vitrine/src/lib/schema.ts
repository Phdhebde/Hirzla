/** JSON-LD builders. Emitted as <script type="application/ld+json"> data blocks, which
 *  browsers never execute: they are outside script-src and Trusted Types. */
import { SITE_URL, REPO_URL, ENTITY_DESCRIPTION, PUBLISHER_NAME, PUBLISHER_GITHUB, CONTACT_EMAIL } from '../config';
import { release, TARGETS, findAsset } from './release';

export type JsonLd = Record<string, unknown>;

export const PUBLISHER_ID = `${SITE_URL}/#editeur`;
export const SOFTWARE_ID = `${SITE_URL}/#logiciel`;
export const WEBSITE_ID = `${SITE_URL}/#site`;

export function abs(path: string): string {
  return new URL(path, SITE_URL).href;
}

export const publisher: JsonLd = {
  '@type': 'Person',
  '@id': PUBLISHER_ID,
  name: PUBLISHER_NAME,
  url: PUBLISHER_GITHUB,
  email: `mailto:${CONTACT_EMAIL}`,
  sameAs: [PUBLISHER_GITHUB],
};

export const website: JsonLd = {
  '@type': 'WebSite',
  '@id': WEBSITE_ID,
  url: `${SITE_URL}/`,
  name: 'Hirzla',
  description: ENTITY_DESCRIPTION,
  inLanguage: 'fr-FR',
  publisher: { '@id': PUBLISHER_ID },
};

export function softwareApplication(): JsonLd {
  const win = findAsset(TARGETS[0]!.pattern);
  return {
    '@type': 'SoftwareApplication',
    '@id': SOFTWARE_ID,
    name: 'Hirzla',
    description: ENTITY_DESCRIPTION,
    url: `${SITE_URL}/`,
    applicationCategory: 'SecurityApplication',
    applicationSubCategory: 'Gestionnaire de mots de passe',
    operatingSystem: 'Windows 10, Windows 11, macOS 11+ (Apple silicon), Linux x86-64',
    softwareVersion: release.version,
    datePublished: release.publishedAt.slice(0, 10),
    downloadUrl: `${SITE_URL}/telecharger/`,
    installUrl: win?.url ?? release.htmlUrl,
    releaseNotes: release.htmlUrl,
    license: 'https://www.gnu.org/licenses/agpl-3.0.html',
    isAccessibleForFree: true,
    inLanguage: 'fr',
    author: { '@id': PUBLISHER_ID },
    publisher: { '@id': PUBLISHER_ID },
    codeRepository: REPO_URL,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'EUR' },
    image: abs('/og.png'),
    screenshot: abs('/og.png'),
    featureList: [
      'Chiffrement hybride post-quantique : ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87',
      'Fonctionne hors ligne, sans compte ni télémétrie',
      'Mots de passe, notes, codes TOTP, clés d’accès (passkeys), connexions SSH et RDP',
      'Déverrouillage par mot de passe maître (Argon2id), Windows Hello, Touch ID ou clé FIDO2',
      'Import KeePass (KDBX 3.1 et 4) et CSV',
      'Extension Firefox et Chromium, remplissage sur l’origine exacte',
      'Serveur auto-hébergé aveugle hirzlad : casiers partagés, rôles, quorum, registre de transparence, journal d’audit',
    ],
  };
}

export interface Crumb { name: string; href: string }

export function breadcrumbList(crumbs: Crumb[]): JsonLd {
  return {
    '@type': 'BreadcrumbList',
    itemListElement: crumbs.map((c, i) => ({
      '@type': 'ListItem',
      position: i + 1,
      name: c.name,
      item: abs(c.href),
    })),
  };
}

export function graph(nodes: JsonLd[]): string {
  // Escape "<" so that no "</script>" can close the data block.
  return JSON.stringify({ '@context': 'https://schema.org', '@graph': nodes }).replace(/</g, '\\u003c');
}
