import { docs } from '../config';
import type { Lang } from '../i18n/langs';
import { href } from '../i18n/routes';
import { t } from '../i18n/ui';

export interface NavLink { href: string; label: string; external?: boolean; description?: string }

export interface Nav {
  main: NavLink[];
  guides: NavLink[];
  end: NavLink[];
  solutions: NavLink[];
}

/** Navigation of a language. A page not translated yet links to its French version. */
export function navFor(lang: Lang): Nav {
  const n = t(lang).nav;
  return {
    main: [
      { href: href('securite', lang), label: n.securite },
      { href: href('serveur', lang), label: n.serveur },
    ],
    guides: [
      { href: href('guides', lang), label: n.guides, description: n.guidesDesc },
      { href: href('faq', lang), label: n.faq, description: n.faqDesc },
      { href: href('comparatif', lang), label: n.comparatif, description: n.comparatifDesc },
      { href: href('glossaire', lang), label: n.glossaire, description: n.glossaireDesc },
      { href: href('generateur', lang), label: n.generateur, description: n.generateurDesc },
    ],
    end: [
      { href: href('telecharger', lang), label: n.telecharger },
      { href: docs('/', lang), label: n.documentation, external: true },
      { href: href('contact', lang), label: n.contact },
    ],
    solutions: [
      { href: href('openSource', lang), label: n.openSource },
      { href: href('horsLigne', lang), label: n.horsLigne },
      { href: href('entreprise', lang), label: n.entreprise },
      { href: href('postQuantique', lang), label: n.postQuantique },
      { href: href('alternativeKeepass', lang), label: n.alternativeKeepass },
    ],
  };
}
