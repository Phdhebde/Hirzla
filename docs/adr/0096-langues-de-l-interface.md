# ADR 0096 — Langues de l'interface

- Statut : accepté
- Date : 2026-12-12

## Contexte

Toute l'interface de Hirzla est écrite en français : application de bureau, extension
navigateur, ligne de commande `hirzla`, outil `hirzlad admin`, hôte natif, messages du noyau au
démarrage. C'est un frein à la diffusion : plusieurs annuaires de logiciels (AlternativeTo
notamment) n'acceptent qu'une application disponible en anglais, et une partie des
organisations visées ne travaille pas en français.

Le mainteneur demande l'anglais en priorité, puis l'espagnol, l'italien et l'allemand.

La traduction ne doit rien changer à la sécurité : aucun format, aucun protocole, aucune valeur
signée et aucun mot du journal du noyau ne dépend de la langue.

## Décision

**Cinq langues : français, anglais, espagnol, italien, allemand.** Le français reste la langue
de référence : un texte est d'abord écrit en français, puis traduit. Quand aucune des langues du
système n'est proposée, l'interface est en anglais.

### 1. Catalogues

Chaque programme embarque son propre catalogue : un objet plat par langue, d'une clé de message
vers un texte.

| Programme | Catalogues | Mécanisme |
| --- | --- | --- |
| Interface de l'application de bureau | `apps/desktop/ui/locales/{app,serveur}/<langue>.js` | `ui/js/i18n.js` |
| Messages Rust de l'application de bureau (erreurs, menu de la zone de notification) | `apps/desktop/src-tauri/locales/<langue>.json` | `hirzla-i18n` |
| Extension navigateur | `apps/extension/src/_locales/<langue>/messages.json` | `chrome.i18n` (format WebExtension) |
| `hirzla` | `apps/cli/locales/<langue>.json` | `hirzla-i18n` |
| `hirzlad` (outil d'administration, messages de démarrage) | `apps/server/locales/<langue>.json` | `hirzla-i18n` |
| Hôte natif, noyau, vérificateur du journal | `locales/<langue>.json` de chaque crate | `hirzla-i18n` |
| Refus du noyau, pour tous les clients (HIR-59) | `crates/hirzla-core/locales/<langue>.json` | `hirzla_core::messages` |
| Messages Rust des applications Android et iOS | `apps/mobile/vaults/locales/<langue>.json` | `hirzla-i18n` |

**Un refus, un texte** (HIR-59) : ce que le noyau, le serveur ou le registre des coffres refuse se
dit de la même façon dans la ligne de commande, l'application de bureau, Android et iOS. Le
texte de référence est une phrase complète qui ne nomme ni un type de client ni un type
d'appareil. La ligne de commande y ajoute la commande ou l'option utile ; un écran peut garder un
texte à lui quand le même code y a un autre sens (inscrire l'appareil d'un autre, politique
d'organisation, dossiers, connexions).

Un texte nomme ses valeurs par `{nom}`. Un message qui dépend d'un nombre a une clé par
catégorie de pluriel, `cle.one` et `cle.other`, choisie selon les règles CLDR de la langue (en
français, 0 et 1 sont au singulier). Les dates et les nombres passent par `Intl` dans
l'interface.

La crate `hirzla-i18n` porte la mécanique côté Rust : lecture des catalogues embarqués
(`include_str!`), choix du pluriel, remplacement des valeurs, choix de la langue. Elle ne lit
que les variables d'environnement qui nomment la langue et, pour les lignes de commande, le
fichier de préférences de l'application de bureau ; elle ne dépend que de `serde_json`, déjà au
`Cargo.lock`.

### 2. Choix de la langue

- **Application de bureau** : réglage « Langue » (`Système` par défaut, puis les cinq langues
  par leur nom propre). `Système` suit les langues du système que rapporte la vue web. Le choix
  est gardé dans `preferences.json` (ADR 0071, champ `language`) et transmis aux messages Rust
  de l'application.
- **Extension** : la langue du navigateur (`chrome.i18n`), comme toute extension.
- **Lignes de commande** (`hirzla`, `hirzlad`, hôte natif, vérificateur) : `HIRZLA_LANG`, puis
  `LC_ALL`, `LC_MESSAGES`, `LANG` et `LANGUAGE` selon POSIX ; à défaut, la langue choisie dans
  l'application de bureau quand son fichier de préférences est lisible ; sinon l'anglais.

Lire la langue de Windows exigerait un appel système, donc du `unsafe` hors de
`hirzla-keystore` (règle 6) : les lignes de commande s'en passent, d'où le recours au réglage de
l'application de bureau.

### 3. Ce qui ne se traduit pas

Restent invariants, quelle que soit la langue :

- les codes d'erreur de l'API locale, les codes de sortie, les noms des opérations ;
- les mots fixes du journal du noyau et du journal d'audit, les valeurs signées, les étiquettes
  de domaine, les noms de champs des formats (`docs/format.md`, `docs/sync-protocol.md`) ;
- les **sous-commandes et options** de `hirzla` et de `hirzlad` (`--corbeille`, `--champ`…) :
  des scripts en dépendent. Seuls l'aide et les messages changent de langue ;
- la sortie destinée aux machines (`--json`, export du journal, syslog) ;
- les données écrites dans le coffre (titres, notes créées à l'import) : elles appartiennent à
  l'utilisateur ;
- la liste de mots du générateur (liste française de BIP-39, ADR 0068) : la changer modifie
  l'entropie annoncée et relève d'un ADR à part.

### 4. Contrôles

- `hirzla-i18n::Catalog::check` et `apps/desktop/tests/i18n.test.mjs` refusent : une clé
  absente d'une langue, une clé absente du français, des valeurs différentes du texte français,
  une accolade mal formée, un pluriel sans ses deux formes. Chaque programme le lance dans ses
  tests : une traduction manquante fait échouer la CI.
- Le test de l'interface refuse aussi une clé utilisée mais absente, et une clé jamais utilisée.
- Les messages traduits gardent les règles du français : aucun secret, aucun chemin, aucune cause
  cryptographique, rien d'utile à un attaquant (CLAUDE.md, « Erreurs »).

### 5. Vocabulaire et ton

Le lexique `docs/lexique-traduction.md` fixe, pour chaque terme du glossaire, sa traduction dans
les quatre autres langues. Le ton suit `brand/README.md` : factuel ; vouvoiement en français,
« Sie » en allemand, « usted » en espagnol, « Lei » en italien ; anglais américain.

## Conséquences

- Hirzla peut être inscrit dans les annuaires qui exigent l'anglais.
- Chaque texte nouveau doit être écrit dans les cinq langues avant la fusion : la CI l'impose.
  Les traductions espagnole, italienne et allemande de ce premier lot sont à faire relire par
  des locuteurs natifs.
- L'application Android a ses catalogues depuis (`apps/mobile/ui/locales`), et ses messages Rust
  suivent la langue de l'interface. L'interface Swift de l'application iOS n'existe qu'en
  français : ses messages Rust restent donc en français jusqu'à son catalogue de chaînes Xcode.

## Alternatives écartées

- **Fluent (`fluent-bundle`)** : grammaire plus riche, mais nouvelles dépendances pour un besoin
  que des clés plates et deux formes de pluriel couvrent dans ces cinq langues.
- **gettext** : dépendance C et chaînes sources en clair dans le code, qui mélangent le texte et
  sa clé.
- **Traduire les options de la ligne de commande** : casse les scripts existants.
- **Tout traduire dans l'interface web, y compris les erreurs Rust** : les messages construits
  côté Rust (zone de notification, erreurs détaillées) ne passent pas tous par l'interface.
