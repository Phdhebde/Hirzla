---
title: Importer depuis un navigateur ou un gestionnaire (CSV)
description: "Importer vos mots de passe dans Hirzla depuis Chrome, Firefox, Bitwarden ou 1Password par CSV : colonnes reconnues, import, suppression du fichier."
---

# Importer depuis un navigateur ou un gestionnaire (CSV)

Pour passer à Hirzla depuis un navigateur (Chrome, Edge, Firefox…) ou un autre gestionnaire de
mots de passe (Bitwarden, 1Password…), exportez vos identifiants dans un fichier CSV, importez
ce fichier dans l'application de poste (Réglages › Données › **Importer un fichier CSV…**), puis
supprimez le CSV, qui contient vos mots de passe en clair. Cette page détaille chaque étape et
les colonnes que Hirzla reconnaît réellement.

Vous venez de KeePass ou KeePassXC ? Importez plutôt la base `.kdbx` directement, sans fichier
en clair : voir [Passer de KeePass à Hirzla](quitter-keepass.md).

## Avant de commencer

- Créez d'abord votre coffre Hirzla ([Premiers pas](../utiliser/index.md)).
- Prévoyez un dossier local pour le fichier exporté, hors de tout dossier synchronisé vers un
  nuage (OneDrive, iCloud Drive, Dropbox…) : le CSV y serait copié en clair.
- L'import CSV se fait dans l'**application de poste** seulement : la ligne de commande
  `hirzla` n'a pas de commande d'import CSV.

## 1. Exporter vos identifiants

Les menus ci-dessous sont ceux des logiciels concernés : ils peuvent changer d'une version à
l'autre. Choisissez toujours le format **CSV**, non chiffré.

=== "Chrome, Edge, Brave"

    Ouvrez le gestionnaire de mots de passe du navigateur (dans Chrome :
    `chrome://password-manager/settings`), puis l'action d'export des mots de passe. Le navigateur
    demande le mot de passe de votre session et enregistre un fichier `.csv`.

=== "Firefox"

    Ouvrez `about:logins`, puis le menu de la page et l'action d'export des identifiants.
    Firefox écrit un fichier `.csv`.

=== "Bitwarden"

    Dans le coffre web ou l'application de bureau, utilisez l'export du coffre et choisissez le
    format `.csv` (pas `.json`, pas le format chiffré).

=== "Autre gestionnaire ou tableur"

    Exportez au format CSV. Ouvrez ensuite le fichier dans un éditeur de texte pour vérifier que
    la **première ligne** nomme les colonnes (voir le tableau plus bas). Un tableur peut aussi
    servir à renommer une colonne avant l'import ; enregistrez alors en CSV UTF-8.

## 2. Importer dans Hirzla

1. Ouvrez votre coffre dans l'application de poste.
2. Allez dans Réglages › Données. Dans la carte **Importer**, cliquez sur
   **Importer un fichier CSV…**.
3. Choisissez le fichier exporté.
4. Lisez le compte rendu : nombre de secrets importés, lignes ignorées ou refusées, codes TOTP
   non importés, et le rappel « Pensez à supprimer le fichier CSV : il contient vos mots de passe
   en clair. ».

![Carte Importer des réglages, avec le compte rendu d'un import CSV](../assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Importer des réglages, avec le compte rendu d'un import CSV](../assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Chaque ligne devient un secret, créé par le noyau dans votre **casier personnel**. Le fichier est
lu sur votre poste et rien n'est envoyé ailleurs.

## Colonnes reconnues

Hirzla reconnaît une colonne par son **en-tête**, sur la première ligne du fichier. La casse et
les accents sont ignorés, et `_`, `-` ou une apostrophe valent une espace : `login_uri`,
`Login URI` et `login uri` sont équivalents. Une colonne dont l'en-tête n'est pas dans ce
tableau est ignorée.

| Ce que devient la colonne | En-têtes reconnus |
| --- | --- |
| Titre | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Identifiant | `username`, `user name`, `user`, `login`, `login username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Mot de passe | `password`, `login password`, `mot de passe`, `pass`, `passwd` |
| Adresse web | `url`, `uri`, `login uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notes | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Étiquette (depuis un groupe) | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favori | `favorite`, `favourite`, `favori`, `fav` |
| Type | `type` |
| Code TOTP (non importé) | `totp`, `login totp`, `otp`, `otpauth` |

Règles d'interprétation :

- **Colonnes obligatoires.** La première ligne doit nommer au moins une colonne de mot de passe
  ou de notes, **et** au moins une colonne de titre, d'adresse ou d'identifiant. Sinon le
  fichier est refusé.
- **Titre absent.** Hirzla prend le nom d'hôte de l'adresse, puis l'identifiant, puis « Sans
  titre ». C'est le cas des exports de Firefox, qui n'ont pas de colonne de titre.
- **Plusieurs adresses** dans une cellule, une par ligne, donnent plusieurs adresses web.
- **Groupe ou dossier.** La valeur devient une **étiquette**, pas un dossier Hirzla. Un premier
  niveau nommé « Root », « Racine », « KeePass », « Database » ou « Base de données » est retiré
  (`Root/Internet/Forums` donne l'étiquette `Internet/Forums`).
- **Favori.** `1`, `true`, `yes`, `oui`, `vrai` ou `x` marquent le secret comme favori.
- **Type.** `note`, `securenote` ou `secure note` créent une **Note**. Une ligne sans
  identifiant ni mot de passe mais avec des notes devient aussi une note. Une note ne garde que
  son titre et ses notes.
- **Ligne vide.** Une ligne sans mot de passe ni note est ignorée et comptée.
- **Première colonne gagnante.** Si deux colonnes ont le même rôle, seule la première est lue.

!!! warning "Limite"
    Les codes TOTP d'un fichier CSV **ne sont pas importés** : le compte rendu indique
    « N code(s) TOTP non importé(s) ». Ajoutez-les ensuite à la main, en modifiant le secret
    (champ **Double authentification (TOTP)**). Les champs personnalisés, les pièces jointes, les
    étiquettes d'origine (colonne `tags`) et l'historique ne passent pas non plus par le CSV.

### Exemples d'exports

| Source | En-têtes typiques | Ce que Hirzla lit |
| --- | --- | --- |
| Chrome et dérivés | `name`, `url`, `username`, `password`, et `note` selon la version | tout |
| Firefox | `url`, `username`, `password`, puis des colonnes techniques | adresse, identifiant, mot de passe ; titre tiré de l'adresse |
| Bitwarden | `folder`, `favorite`, `type`, `name`, `notes`, `fields`, `reprompt`, `login_uri`, `login_username`, `login_password`, `login_totp` | tout sauf `fields`, `reprompt` et le TOTP |
| KeePassXC | `Group`, `Title`, `Username`, `Password`, `URL`, `Notes`, `TOTP`, … | tout sauf le TOTP ; le groupe devient une étiquette |

Pour un autre gestionnaire, comparez la première ligne de votre fichier au tableau des colonnes
reconnues. Si un en-tête diffère (par exemple `Web Address`), renommez-le dans un éditeur de
texte avant l'import.

### Format du fichier

| Point | Exigence |
| --- | --- |
| Encodage | UTF-8 (avec ou sans indicateur d'ordre des octets) |
| Séparateur | virgule, point-virgule ou tabulation, deviné d'après la première ligne |
| Guillemets | cellules entre guillemets permises, avec `""` pour un guillemet |
| Taille | 32 Mio, 100 000 lignes, 64 colonnes, 1 Mio par cellule au plus |

Messages de refus possibles : « Fichier refusé : il n'est pas encodé en UTF-8. », « Fichier
refusé : un guillemet ouvert n'est jamais fermé. », « Colonnes non reconnues : la première
ligne doit nommer au moins une colonne « mot de passe » (password) ou « notes ». ». Les lignes
que le noyau refuse (valeur trop longue ou non permise) sont listées par numéro ; les autres
sont importées.

## 3. Supprimer le fichier CSV

Le CSV contient tous vos mots de passe **en clair**. Supprimez-le dès que vous avez vérifié
l'import :

1. Supprimez le fichier, puis videz la corbeille du système.
2. Supprimez aussi toute copie : téléchargements du navigateur, pièce jointe de messagerie, clé
   USB, dossier synchronisé.
3. Si le fichier est passé par un dossier synchronisé, supprimez-le aussi de la corbeille du
   service en ligne.

!!! warning "Limite"
    Sur un SSD ou un système de fichiers journalisé, la suppression d'un fichier ne garantit pas
    l'effacement physique de son contenu. Si le CSV a séjourné sur un disque non chiffré ou dans
    un nuage, considérez les mots de passe concernés comme exposés et changez les plus
    importants.

## 4. Après l'import

1. Vérifiez quelques secrets : identifiant, mot de passe, adresse.
2. Ajoutez les codes TOTP qui n'ont pas été importés.
3. Rangez vos secrets en [dossiers](../utiliser/casiers-et-dossiers.md) si besoin.
4. Installez l'[extension de navigateur](../installer/extension.md). Désactivez ensuite le
   gestionnaire de mots de passe intégré du navigateur, pour éviter deux propositions de
   remplissage, et supprimez les mots de passe qu'il gardait si vous n'en avez plus besoin.
5. Créez votre [kit de recouvrement](../utiliser/recouvrement.md) si ce n'est pas fait.

## Voir aussi

- [Importer des secrets](../utiliser/importer.md)
- [Choisir un mot de passe maître](mot-de-passe-maitre.md)
