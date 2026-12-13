/**
 * Strings of the browser scripts (src/scripts/*.ts), chosen from <html lang>. Kept apart from
 * ui.ts so that the scripts ship only what they use.
 */
import { LANG_INFO, isLang, DEFAULT_LANG, type Lang } from './langs.ts';

interface ClientStrings {
  theme: { auto: string; light: string; dark: string };
  copied: string;
  copyFailed: string;
  copy: string;
  copyFailedSelect: string;
  downloadFor: (os: string) => string;
  sealed: string;
  unlocked: string;
  querying: string;
  newer: (v: string) => string;
  seeNewer: (v: string) => string;
  pageSoon: string;
  latest: (v: string) => string;
  noAnswer: string;
  generationFailed: string;
  /** Generator error for the languages other than French (its messages come from the
   *  faithful port of hirzla-core, written in French). */
  invalidSettings: string;
}

const STRINGS: Record<Lang, ClientStrings> = {
  fr: {
    theme: {
      auto: 'Thème : automatique (selon le système). Passer au thème clair',
      light: 'Thème : clair. Passer au thème sombre',
      dark: 'Thème : sombre. Revenir au thème du système',
    },
    copied: 'Copié',
    copyFailed: 'Copie impossible',
    copy: 'Copier',
    copyFailedSelect: 'Copie impossible : sélectionnez la valeur',
    downloadFor: (os) => `Télécharger pour ${os}`,
    sealed: 'Coffre scellé',
    unlocked: 'Coffre ouvert',
    querying: 'Interrogation de GitHub…',
    newer: (v) => `La version ${v} est publiée. `,
    seeNewer: (v) => `Voir la version ${v} sur GitHub`,
    pageSoon: '. Cette page sera mise à jour sous peu.',
    latest: (v) => `Vous consultez la dernière version publiée (${v}).`,
    noAnswer: 'GitHub n’a pas répondu. Consultez la page des versions sur GitHub.',
    generationFailed: 'La génération a échoué. Réessayez.',
    invalidSettings: '',
  },
  en: {
    theme: {
      auto: 'Theme: automatic (follows the system). Switch to the light theme',
      light: 'Theme: light. Switch to the dark theme',
      dark: 'Theme: dark. Go back to the system theme',
    },
    copied: 'Copied',
    copyFailed: 'Copy failed',
    copy: 'Copy',
    copyFailedSelect: 'Copy failed: select the value',
    downloadFor: (os) => `Download for ${os}`,
    sealed: 'Vault sealed',
    unlocked: 'Vault unlocked',
    querying: 'Asking GitHub…',
    newer: (v) => `Version ${v} is published. `,
    seeNewer: (v) => `See version ${v} on GitHub`,
    pageSoon: '. This page will be updated shortly.',
    latest: (v) => `You are viewing the latest published version (${v}).`,
    noAnswer: 'GitHub did not answer. See the releases page on GitHub.',
    generationFailed: 'Generation failed. Try again.',
    invalidSettings: 'These settings cannot produce a password. Change them and try again.',
  },
  es: {
    theme: {
      auto: 'Tema: automático (según el sistema). Pasar al tema claro',
      light: 'Tema: claro. Pasar al tema oscuro',
      dark: 'Tema: oscuro. Volver al tema del sistema',
    },
    copied: 'Copiado',
    copyFailed: 'No se pudo copiar',
    copy: 'Copiar',
    copyFailedSelect: 'No se pudo copiar: seleccione el valor',
    downloadFor: (os) => `Descargar para ${os}`,
    sealed: 'Bóveda sellada',
    unlocked: 'Bóveda desbloqueada',
    querying: 'Consultando GitHub…',
    newer: (v) => `La versión ${v} está publicada. `,
    seeNewer: (v) => `Ver la versión ${v} en GitHub`,
    pageSoon: '. Esta página se actualizará en breve.',
    latest: (v) => `Está viendo la última versión publicada (${v}).`,
    noAnswer: 'GitHub no ha respondido. Consulte la página de versiones en GitHub.',
    generationFailed: 'La generación ha fallado. Inténtelo de nuevo.',
    invalidSettings: 'Con estos ajustes no se puede generar una contraseña. Modifíquelos e inténtelo de nuevo.',
  },
  it: {
    theme: {
      auto: 'Tema: automatico (secondo il sistema). Passa al tema chiaro',
      light: 'Tema: chiaro. Passa al tema scuro',
      dark: 'Tema: scuro. Torna al tema del sistema',
    },
    copied: 'Copiato',
    copyFailed: 'Copia non riuscita',
    copy: 'Copia',
    copyFailedSelect: 'Copia non riuscita: selezioni il valore',
    downloadFor: (os) => `Scarica per ${os}`,
    sealed: 'Cassaforte sigillata',
    unlocked: 'Cassaforte sbloccata',
    querying: 'Interrogazione di GitHub…',
    newer: (v) => `La versione ${v} è pubblicata. `,
    seeNewer: (v) => `Vedere la versione ${v} su GitHub`,
    pageSoon: '. Questa pagina sarà aggiornata a breve.',
    latest: (v) => `Sta consultando l’ultima versione pubblicata (${v}).`,
    noAnswer: 'GitHub non ha risposto. Consulti la pagina delle versioni su GitHub.',
    generationFailed: 'La generazione non è riuscita. Riprovi.',
    invalidSettings: 'Con queste impostazioni non è possibile generare una password. Le modifichi e riprovi.',
  },
  de: {
    theme: {
      auto: 'Design: automatisch (wie das System). Zum hellen Design wechseln',
      light: 'Design: hell. Zum dunklen Design wechseln',
      dark: 'Design: dunkel. Zum Design des Systems zurückkehren',
    },
    copied: 'Kopiert',
    copyFailed: 'Kopieren nicht möglich',
    copy: 'Kopieren',
    copyFailedSelect: 'Kopieren nicht möglich: Wählen Sie den Wert aus',
    downloadFor: (os) => `Für ${os} herunterladen`,
    sealed: 'Tresor versiegelt',
    unlocked: 'Tresor entsperrt',
    querying: 'GitHub wird abgefragt…',
    newer: (v) => `Version ${v} ist veröffentlicht. `,
    seeNewer: (v) => `Version ${v} auf GitHub ansehen`,
    pageSoon: '. Diese Seite wird in Kürze aktualisiert.',
    latest: (v) => `Sie sehen die neueste veröffentlichte Version (${v}).`,
    noAnswer: 'GitHub hat nicht geantwortet. Öffnen Sie die Seite der Versionen auf GitHub.',
    generationFailed: 'Die Generierung ist fehlgeschlagen. Versuchen Sie es erneut.',
    invalidSettings: 'Mit diesen Einstellungen lässt sich kein Passwort erzeugen. Ändern Sie sie und versuchen Sie es erneut.',
  },
};

/** Language of the current document. */
export function pageLang(): Lang {
  const l = document.documentElement.lang.slice(0, 2).toLowerCase();
  return isLang(l) ? l : DEFAULT_LANG;
}

/** Strings of the current document's language. */
export function strings(): ClientStrings {
  return STRINGS[pageLang()];
}

/** Intl locale of the current document's language (dates and numbers). */
export function pageLocale(): string {
  return LANG_INFO[pageLang()].locale;
}
