import { docs } from '../config';

export interface NavLink { href: string; label: string; external?: boolean; description?: string }

export const MAIN_NAV: NavLink[] = [
  { href: '/securite/', label: 'Sécurité' },
  { href: '/serveur/', label: 'Mode Serveur' },
];

export const GUIDES_NAV: NavLink[] = [
  { href: '/guides/', label: 'Guides', description: 'Choisir, stocker, partager, migrer' },
  { href: '/faq/', label: 'Questions fréquentes', description: 'Réponses directes, par thème' },
  { href: '/comparatif/', label: 'Comparatif', description: 'Hirzla face aux autres gestionnaires' },
  { href: '/glossaire/', label: 'Glossaire', description: 'ML-KEM, Argon2id, casier, bail…' },
  { href: '/generateur-de-mot-de-passe/', label: 'Générateur de mot de passe', description: 'Dans votre navigateur, rien n’est envoyé' },
];

export const END_NAV: NavLink[] = [
  { href: '/telecharger/', label: 'Télécharger' },
  { href: docs('/'), label: 'Documentation', external: true },
  { href: '/contact/', label: 'Contact' },
];

export const SOLUTIONS_NAV: NavLink[] = [
  { href: '/gestionnaire-de-mots-de-passe-open-source/', label: 'Gestionnaire open source' },
  { href: '/hors-ligne/', label: 'Hors ligne, sans cloud' },
  { href: '/entreprise/', label: 'Pour les entreprises' },
  { href: '/post-quantique/', label: 'Chiffrement post-quantique' },
  { href: '/alternative-keepass/', label: 'Alternative à KeePass' },
];
