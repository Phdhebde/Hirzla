/**
 * Release data (written at build time by scripts/fetch-release.mjs) and the mapping of
 * release files to download targets. Files are matched by pattern, never by a hard-coded
 * name, so a new version needs no change here.
 */
import data from '../data/release.json';
import { DOWNLOAD_PREFIX, docs } from '../config';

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

export const TARGETS: Target[] = [
  {
    id: 'windows',
    os: 'windows',
    title: 'Windows 10 et 11',
    subtitle: 'Installeur MSI, x64',
    pattern: new RegExp(`^Hirzla_${v}_x64_fr-FR\\.msi$`),
    guide: { href: docs('/installer/windows/'), label: 'Guide d’installation sous Windows' },
  },
  {
    id: 'macos',
    os: 'macos',
    title: 'macOS 11 et suivants',
    subtitle: 'Paquet .pkg, Mac à puce Apple',
    pattern: new RegExp(`^Hirzla_${v}_aarch64\\.pkg$`),
    guide: { href: docs('/installer/macos/'), label: 'Guide d’installation sous macOS' },
    notes: ['Les Mac à processeur Intel ne sont pas pris en charge : aucun paquet x86-64 n’est publié.'],
  },
  {
    id: 'deb',
    os: 'linux',
    title: 'Debian, Ubuntu',
    subtitle: 'Paquet .deb, x86-64',
    pattern: new RegExp(`^Hirzla_${v}_amd64\\.deb$`),
    guide: { href: docs('/installer/linux/'), label: 'Guide d’installation sous Linux' },
  },
  {
    id: 'rpm',
    os: 'linux',
    title: 'Fedora, RHEL, openSUSE',
    subtitle: 'Paquet .rpm, x86-64',
    pattern: new RegExp(`^Hirzla-${v}-1\\.x86_64\\.rpm$`),
    guide: { href: docs('/installer/linux/'), label: 'Guide d’installation sous Linux' },
  },
  {
    id: 'cli',
    os: 'linux',
    title: 'Ligne de commande Linux',
    subtitle: 'hirzla, archive .tar.gz, x86-64',
    pattern: new RegExp(`^hirzla-cli-${v}-linux-x86_64\\.tar\\.gz$`),
    guide: { href: docs('/utiliser/ligne-de-commande/'), label: 'Utiliser la ligne de commande' },
  },
  {
    id: 'extension',
    os: 'any',
    title: 'Extension de navigateur',
    subtitle: 'Firefox 128 et suivants, navigateurs Chromium',
    pattern: new RegExp(`^hirzla-extension-${v}\\.zip$`),
    guide: { href: docs('/installer/extension/'), label: 'Installer l’extension' },
    notes: [
      'Pas encore publiée sur les boutiques de Mozilla et de Chrome : installation manuelle, puis déclaration de l’hôte natif.',
    ],
  },
  {
    id: 'server',
    os: 'linux',
    title: 'Serveur hirzlad',
    subtitle: 'Linux x86-64, archive .tar.gz',
    pattern: new RegExp(`^hirzlad-${v}-linux-x86_64\\.tar\\.gz$`),
    guide: { href: docs('/administrer/'), label: 'Installer le serveur' },
  },
];

export const MOBILE_TARGETS: Target[] = [
  {
    id: 'android',
    os: 'android',
    title: 'Android',
    subtitle: 'À venir',
    pattern: /^$/,
    upcoming: true,
    guide: {
      href: 'https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md',
      label: 'Installation de développement depuis les sources',
    },
  },
  {
    id: 'ios',
    os: 'ios',
    title: 'iPhone (iOS)',
    subtitle: 'À venir',
    pattern: /^$/,
    upcoming: true,
    guide: {
      href: 'https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md',
      label: 'Installation de développement depuis les sources',
    },
  },
];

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

export function formatSize(bytes: number): string {
  if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} Mo`;
  if (bytes >= 1_000) return `${Math.round(bytes / 1_000).toLocaleString('fr-FR')} Ko`;
  return `${bytes} octets`;
}

export function formatDate(iso: string): string {
  return new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'Europe/Paris' });
}
