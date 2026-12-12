---
title: Migrer vers Hirzla depuis KeePass ou Bitwarden
h1: Comment migrer vers Hirzla depuis KeePass, Bitwarden ou votre navigateur ?
description: Importer une base KeePass KDBX 3.1 ou 4, ou un export CSV de KeePassXC, Bitwarden, Firefox ou Chrome dans Hirzla. Ce qui est repris, ce qui ne l’est pas.
answer: Hirzla importe directement une base KeePass ou KeePassXC au format KDBX 3.1 ou 4, déchiffrée dans le noyau, ainsi que les exports CSV de KeePass, KeePassXC, Bitwarden, Firefox et Chrome. La base KDBX est la voie à préférer ; un export CSV contient vos mots de passe en clair et doit être supprimé dès l’import terminé.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 6
productLinks:
  - href: /alternative-keepass/
    label: Hirzla, une alternative à KeePass
  - href: /telecharger/
    label: Télécharger Hirzla pour Windows, macOS ou Linux
  - href: /hors-ligne/
    label: Un gestionnaire qui fonctionne hors ligne
related:
  - choisir-un-gestionnaire-de-mots-de-passe
  - creer-un-mot-de-passe-maitre
  - totp-et-passkeys
sources:
  - label: Documentation Hirzla, Importer depuis KeePass ou un fichier CSV
    href: https://phdhebde.github.io/Hirzla/utiliser/importer/
  - label: ADR 0025, import des bases KeePass (KDBX)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md
  - label: ADR 0078, codes TOTP
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, 2021)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
---

Changer de gestionnaire de mots de passe se fait en une fois, à condition de savoir quel format exporter. Hirzla accepte deux formats, et deux seulement : la **base KeePass au format KDBX** (versions 3.1 et 4) et le **fichier CSV**. Ce guide vous aide à choisir la bonne voie, à savoir ce qui sera repris et à nettoyer derrière vous. La procédure pas à pas, écran par écran, se trouve dans la [documentation d’import de Hirzla](https://phdhebde.github.io/Hirzla/utiliser/importer/).

## Quels formats Hirzla sait-il importer ?

Hirzla importe une base KDBX 3.1 ou 4 et un fichier CSV dont la première ligne nomme les colonnes. Aucun autre format n’est lu aujourd’hui : ni l’export JSON chiffré de Bitwarden, ni le format 1Password, ni le format d’échange FIDO CXF.

| Vous venez de… | Format à utiliser | Remarque |
| --- | --- | --- |
| KeePass 2 | Base `.kdbx` directement | KDBX 3.1 ou 4, AES-256 ou ChaCha20 |
| KeePassXC | Base `.kdbx` directement | Réglages par défaut de KeePassXC acceptés |
| Bitwarden | Export CSV | Le format « .csv » de Bitwarden est reconnu |
| Firefox | Export CSV des identifiants | Colonnes reconnues par leur nom |
| Chrome (et navigateurs Chromium) | Export CSV des mots de passe | Colonnes reconnues par leur nom |
| Un tableur | CSV avec une ligne d’en-tête | Titre, identifiant, mot de passe, URL, notes, groupe ; en français ou en anglais |

Si votre gestionnaire actuel n’est pas dans la liste, regardez s’il sait produire un CSV : c’est presque toujours le cas. Les colonnes sont reconnues par leur nom, pas par leur position.

## Pourquoi préférer l’import KDBX quand c’est possible ?

L’import KDBX ne crée jamais de fichier en clair sur votre disque. La base KeePass reste chiffrée jusqu’au noyau de Hirzla, le seul processus qui tient des clés : c’est lui qui lit le fichier, dérive la clé à partir du mot de passe de la base (et du fichier clé s’il y en a un), vérifie l’intégrité puis déchiffre. L’application et la ligne de commande ne lui transmettent que le chemin du fichier et le mot de passe. Ce choix est expliqué dans l’[ADR 0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md).

Bases acceptées :

- KDBX 3.1 et KDBX 4 (KeePass 2, KeePassXC) ;
- protégées par un mot de passe, un fichier clé, ou les deux ;
- chiffrées en AES-256 ou ChaCha20 ;
- dérivation AES-KDF ou Argon2.

Une base chiffrée en **Twofish** est refusée. Si c’est votre cas, changez d’abord l’algorithme de chiffrement dans KeePass (paramètres de la base), enregistrez, puis importez.

L’import KDBX existe aussi en ligne de commande, avec `hirzla import-kdbx` (voir la [documentation de la ligne de commande](https://phdhebde.github.io/Hirzla/utiliser/ligne-de-commande/)).

## Qu’est-ce qui est repris depuis une base KeePass ?

Depuis une base KDBX, Hirzla reprend presque tout ce qu’une entrée contient, et compte ce qu’il ne peut pas garder. Rien n’est perdu sans être signalé dans le compte rendu affiché à la fin de l’import.

| Élément KeePass | Dans Hirzla |
| --- | --- |
| Titre, identifiant, mot de passe, adresse, notes | Repris (une entrée sans mot de passe mais avec un identifiant est gardée) |
| Étiquettes | Étiquettes |
| Groupes | Dossiers du casier, à la même place |
| Champs personnalisés | Repris, sensibles s’ils étaient protégés |
| Pièces jointes | Fichiers joints, chiffrés dans le casier |
| Références entre entrées (`{REF:…@I:…}`) | Remplacées par la valeur visée |
| TOTP (KeePassXC `otp`, KeePass 2 `TimeOtp-*`, KeeTrayTOTP) | Codes TOTP utilisables dans Hirzla |
| Expiration, saisie automatique, HOTP, TOTP Steam | Gardés tels quels dans des champs personnalisés |
| Historique des entrées, corbeille KeePass | Non importés, comptés dans le compte rendu |

Deux limites à connaître : Hirzla ne calcule ni les codes **HOTP** (à compteur) ni les codes **Steam**. Ces valeurs restent dans l’entrée, en champ sensible, mais ne produisent pas de code.

## Qu’est-ce qui est repris depuis un fichier CSV ?

Un CSV ne porte que des colonnes simples : titre, identifiant, mot de passe, adresse, notes, groupe ou dossier, et parfois favori et type. Hirzla reprend ces colonnes, avec trois différences par rapport à l’import KDBX :

- **Les dossiers ou groupes deviennent des étiquettes**, pas des dossiers. Vous pourrez ranger les secrets dans des dossiers après coup.
- **Les codes TOTP d’un CSV ne sont pas importés.** Si votre export contient une colonne TOTP (c’est le cas de Bitwarden, avec `login_totp`), le compte rendu indique combien de lignes en avaient. Il faudra ajouter ces TOTP à la main, en collant la clé ou l’adresse `otpauth://` dans la fiche du secret (voir notre guide sur les [codes TOTP et les clés d’accès](/guides/totp-et-passkeys/)).
- **Les pièces jointes, l’historique et les clés d’accès ne passent pas par un CSV**, quel que soit le gestionnaire d’origine. C’est une limite du format lui-même.

Le fichier est refusé s’il dépasse 32 Mio, 100 000 lignes ou 64 colonnes, ou s’il n’est pas encodé en UTF-8. L’import CSV se fait depuis l’application ; la ligne de commande n’importe que les bases KDBX.

## Un export CSV est un fichier en clair : comment s’en débarrasser ?

Un export CSV contient tous vos mots de passe lisibles par n’importe quel programme ou personne ayant accès au fichier. Il faut donc réduire au minimum le temps pendant lequel il existe, et ne jamais le laisser traîner.

1. **Exportez au dernier moment**, juste avant l’import, et dans un dossier local (pas un dossier synchronisé par un service en ligne, pas une clé USB que vous prêtez).
2. **Importez aussitôt**, puis vérifiez le compte rendu.
3. **Supprimez le fichier** et **videz la corbeille du système**. Pensez aussi au dossier « Téléchargements » si le navigateur y a déposé l’export.
4. Si le fichier a été placé dans un dossier synchronisé ou sauvegardé automatiquement, supprimez-le aussi des versions précédentes et de la corbeille du service concerné.

Sur un disque SSD, l’effacement « sécurisé » d’un fichier isolé n’est pas garanti : le chiffrement complet du disque (BitLocker, FileVault, LUKS) reste la meilleure protection contre la lecture de données supprimées. C’est une raison de plus de préférer l’import KDBX quand vous venez de KeePass.

## Que faire après l’import ?

Une migration n’est terminée que lorsque l’ancien outil n’est plus la référence. Quelques étapes simples évitent les mauvaises surprises :

- **Vérifiez quelques entrées** au hasard : identifiant, mot de passe, adresse, TOTP.
- **Créez un kit de recouvrement** à parts, pour ne pas dépendre d’un seul mot de passe maître (voir la [documentation du recouvrement](https://phdhebde.github.io/Hirzla/utiliser/recouvrement/)).
- **Gardez l’ancienne base quelques jours**, le temps de valider la migration, puis supprimez-la. Pour un service en ligne comme Bitwarden, décidez si vous fermez le compte ou si vous le videz.
- **Désactivez l’enregistrement des mots de passe dans le navigateur**, sinon il continuera de proposer d’anciennes valeurs. Le remplissage passe alors par l’[extension Hirzla](https://phdhebde.github.io/Hirzla/installer/extension/), qui ne remplit qu’à la demande et seulement sur l’adresse exacte enregistrée.
- **Profitez-en pour remplacer les mots de passe faibles ou réutilisés.** L’ANSSI recommande un mot de passe différent pour chaque service (recommandation R33 de son guide sur l’authentification) ; le [générateur de mots de passe](/generateur-de-mot-de-passe/) vous y aide.

## Ce qu’il faut savoir avant de changer d’outil

Hirzla fait certaines choses différemment de KeePass ou de Bitwarden, et il vaut mieux le savoir avant de migrer :

- **Applications de poste uniquement.** Hirzla fonctionne sous Windows 10 et 11, macOS 11 et plus (puce Apple seulement) et Linux x86-64. Les applications Android et iOS sont en développement, pas encore publiées.
- **Extension installée à la main.** L’extension pour Firefox et les navigateurs Chromium n’est pas sur les boutiques : elle se charge manuellement, avec la déclaration d’un hôte natif.
- **Pas de service en ligne.** En mode Self, votre coffre reste sur votre poste. Pour synchroniser plusieurs appareils ou partager en équipe, il faut un serveur `hirzlad` que vous hébergez vous-même (voir la page [Hirzla en mode Serveur](/serveur/)).
- **Installeurs non signés par Microsoft ni Apple.** SmartScreen et Gatekeeper affichent un avertissement à l’installation ; la page [Télécharger](/telecharger/) en dit plus.

Si vous hésitez encore entre plusieurs outils, notre guide pour [choisir un gestionnaire de mots de passe](/guides/choisir-un-gestionnaire-de-mots-de-passe/) détaille les critères qui comptent.
