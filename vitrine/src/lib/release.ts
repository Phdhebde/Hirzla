/**
 * Release data (written at build time by scripts/fetch-release.mjs) and the mapping of
 * release files to download targets. Files are matched by pattern, never by a hard-coded
 * name, so a new version needs no change here.
 */
import data from '../data/release.json';
import { DOWNLOAD_PREFIX, docs } from '../config';
import { LANG_INFO, type Lang } from '../i18n/langs';
import { t } from '../i18n/ui';

export interface Asset {
  name: string;
  size: number;
  url: string;
  sha256: string | null;
}

export interface Release {
  fetchedAt: string;
  tag: string;
  version: string;
  name: string;
  publishedAt: string;
  htmlUrl: string;
  hasAsc: boolean;
  assets: Asset[];
}

export const release: Release = data as Release;

// The build fails if any download link points outside the GitHub releases of the repository.
for (const a of release.assets) {
  if (!a.url.startsWith(DOWNLOAD_PREFIX)) {
    throw new Error(`Download link outside ${DOWNLOAD_PREFIX}: ${a.url}`);
  }
}
if (!release.htmlUrl.startsWith('https://github.com/Phdhebde/Hirzla/releases/')) {
  throw new Error(`Unexpected release page: ${release.htmlUrl}`);
}

export type Os = 'windows' | 'macos' | 'linux' | 'android' | 'ios' | 'any';

export interface Target {
  id: string;
  os: Os;
  title: string;
  subtitle: string;
  pattern: RegExp;
  guide: { href: string; label: string };
  notes?: string[];
  /** Mobile targets: no file is published yet. */
  upcoming?: boolean;
}

const v = '\\d+\\.\\d+\\.\\d+';

const DEV_PHONE = 'https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md';

/** Release files to download, with their texts in a language. */
export function targetsFor(lang: Lang): Target[] {
  const tx = t(lang).targets;
  const target = (id: string, os: Os, pattern: RegExp, docPath: string): Target => {
    const x = tx[id]!;
    return {
      id, os, title: x.title, subtitle: x.subtitle, pattern,
      guide: { href: docs(docPath, lang), label: x.guide },
      ...(x.notes ? { notes: x.notes } : {}),
    };
  };
  return [
    target('windows', 'windows', new RegExp(`^Hirzla_${v}_x64_fr-FR\\.msi$`), '/installer/windows/'),
    target('macos', 'macos', new RegExp(`^Hirzla_${v}_aarch64\\.pkg$`), '/installer/macos/'),
    target('deb', 'linux', new RegExp(`^Hirzla_${v}_amd64\\.deb$`), '/installer/linux/'),
    target('rpm', 'linux', new RegExp(`^Hirzla-${v}-1\\.x86_64\\.rpm$`), '/installer/linux/'),
    target('cli', 'linux', new RegExp(`^hirzla-cli-${v}-linux-x86_64\\.tar\\.gz$`), '/utiliser/ligne-de-commande/'),
    target('extension', 'any', new RegExp(`^hirzla-extension-${v}\\.zip$`), '/installer/extension/'),
    target('server', 'linux', new RegExp(`^hirzlad-${v}-linux-x86_64\\.tar\\.gz$`), '/administrer/'),
  ];
}

/** Mobile apps: in development, no file and no store listing yet. */
export function mobileTargetsFor(lang: Lang): Target[] {
  const tx = t(lang).targets;
  return (['android', 'ios'] as const).map((id) => ({
    id,
    os: id,
    title: tx[id]!.title,
    subtitle: tx[id]!.subtitle,
    pattern: /^$/,
    upcoming: true,
    guide: { href: DEV_PHONE, label: tx[id]!.guide },
  }));
}

/** French texts (kept for the existing French pages). */
export const TARGETS: Target[] = targetsFor('fr');
export const MOBILE_TARGETS: Target[] = mobileTargetsFor('fr');

export function findAsset(pattern: RegExp): Asset | undefined {
  return release.assets.find((a) => pattern.test(a.name));
}

export function findAssets(pattern: RegExp): Asset[] {
  return release.assets.filter((a) => pattern.test(a.name));
}

export const verification = {
  sums: findAsset(/^SHA256SUMS$/),
  asc: findAsset(/^SHA256SUMS\.asc$/),
  sboms: findAssets(/\.cdx\.json$/),
  manifests: findAssets(/^hirzla-clients-.+\.manifest$/),
};

export function formatSize(bytes: number, lang: Lang = 'fr'): string {
  const { locale } = LANG_INFO[lang];
  const u = t(lang).size;
  if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toLocaleString(locale, { maximumFractionDigits: 1 })} ${u.mb}`;
  if (bytes >= 1_000) return `${Math.round(bytes / 1_000).toLocaleString(locale)} ${u.kb}`;
  return `${bytes} ${u.bytes}`;
}

export function formatDate(iso: string | Date, lang: Lang = 'fr'): string {
  return new Date(iso).toLocaleDateString(LANG_INFO[lang].locale, { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'Europe/Paris' });
}
