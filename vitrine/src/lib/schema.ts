/** JSON-LD builders. Emitted as <script type="application/ld+json"> data blocks, which
 *  browsers never execute: they are outside script-src and Trusted Types. */
import { SITE_URL, REPO_URL, ENTITY_DESCRIPTIONS, PUBLISHER_NAME, PUBLISHER_GITHUB, CONTACT_EMAIL } from '../config';
import { release, TARGETS, findAsset } from './release';
import { LANG_INFO, LANGS, DEFAULT_LANG, type Lang } from '../i18n/langs';
import { availableLangs, href } from '../i18n/routes';
import { t } from '../i18n/ui';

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

/** The site, one node for every language (same @id); its description is in `lang`. */
export function website(lang: Lang = DEFAULT_LANG): JsonLd {
  return {
    '@type': 'WebSite',
    '@id': WEBSITE_ID,
    url: `${SITE_URL}/`,
    name: 'Hirzla',
    description: ENTITY_DESCRIPTIONS[lang],
    // Languages the site is published in (a language appears once it has a page).
    inLanguage: availableLangs().map((l) => LANG_INFO[l].schema),
    publisher: { '@id': PUBLISHER_ID },
  };
}

/** The application, described in `lang`. Its interface exists in the five languages of the
 *  site (ADR 0096): inLanguage lists them whatever the language of the page. */
export function softwareApplication(lang: Lang = DEFAULT_LANG): JsonLd {
  const win = findAsset(TARGETS[0]!.pattern);
  const sw = t(lang).software;
  return {
    '@type': 'SoftwareApplication',
    '@id': SOFTWARE_ID,
    name: 'Hirzla',
    description: ENTITY_DESCRIPTIONS[lang],
    url: `${SITE_URL}/`,
    applicationCategory: 'SecurityApplication',
    applicationSubCategory: sw.subCategory,
    operatingSystem: 'Windows 10, Windows 11, macOS 11+ (Apple silicon), Linux x86-64',
    softwareVersion: release.version,
    datePublished: release.publishedAt.slice(0, 10),
    downloadUrl: abs(href('telecharger', lang)),
    installUrl: win?.url ?? release.htmlUrl,
    releaseNotes: release.htmlUrl,
    license: 'https://www.gnu.org/licenses/agpl-3.0.html',
    isAccessibleForFree: true,
    inLanguage: LANGS.map((l) => LANG_INFO[l].schema),
    author: { '@id': PUBLISHER_ID },
    publisher: { '@id': PUBLISHER_ID },
    codeRepository: REPO_URL,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'EUR' },
    image: abs('/og.png'),
    screenshot: abs('/og.png'),
    featureList: sw.features,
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
