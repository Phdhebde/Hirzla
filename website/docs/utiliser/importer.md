---
title: Importer depuis KeePass ou un fichier CSV
description: "Migrer vers Hirzla depuis KeePass, KeePassXC, Bitwarden, Firefox ou Chrome : import d'une base KDBX ou d'un CSV, colonnes reconnues et éléments repris."
---

# Importer depuis KeePass ou un fichier CSV

Hirzla importe une base KeePass (KDBX 3.1 ou 4) ou un fichier CSV exporté d'un autre
gestionnaire de mots de passe ou d'un navigateur. L'import se fait dans **Réglages › Données ›
Importer**. Chaque entrée est créée par le noyau dans votre **casier personnel** ; rien n'est
envoyé hors de votre poste.

![Carte Importer des réglages et dialogue d'import d'une base KeePass KDBX](../assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Importer des réglages et dialogue d'import d'une base KeePass KDBX](../assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Source | Application | Ligne de commande |
| --- | --- | --- |
| Base KeePass KDBX | Oui | Oui : `hirzla import-kdbx` |
| Fichier CSV | Oui | Non |
| Export chiffré d'un casier Hirzla | Oui | Oui : `hirzla casier importer` (voir [Exporter un casier](exporter-un-casier.md)) |

## Depuis KeePass ou KeePassXC (KDBX)

C'est la voie à préférer : la base reste chiffrée jusqu'au noyau, qui la lit et la déchiffre
lui-même. Aucun fichier en clair ne passe sur le disque.

1. Cliquez sur **Importer depuis KeePass (KDBX)…**.
2. Cliquez sur **Choisir la base…** et choisissez le fichier `.kdbx`.
3. Saisissez le **Mot de passe de la base KeePass**. Si la base est protégée par un fichier
   clé, choisissez-le avec **Fichier clé…** ; laissez le mot de passe vide si la base n'en a
   pas.
4. Cliquez sur **Importer**. Un compte rendu dit ce qui a été créé et ce qui ne l'a pas été.

![Compte rendu d'un import KeePass : secrets importés et éléments non repris](../assets/captures/import-kdbx-compte-rendu-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Compte rendu d'un import KeePass : secrets importés et éléments non repris](../assets/captures/import-kdbx-compte-rendu-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Bases acceptées

| | Pris en charge | Refusé |
| --- | --- | --- |
| Version du format | KDBX 3.0, 3.1, 4.0 et 4.1 (KeePass 2, KeePassXC) | KDBX 2 et antérieur (KeePass 1, `.kdb`) |
| Chiffrement | AES-256 ou ChaCha20 | Twofish |
| Dérivation de la clé | Argon2d, Argon2id ou AES-KDF | |
| Flux interne | Salsa20 (KDBX 3) ou ChaCha20 | ArcFour |
| Protection | Mot de passe, fichier clé, ou les deux | |
| Fichier clé | XML version 1.0 et 2.0, fichier de 32 octets, 64 caractères hexadécimaux, ou tout autre fichier (pris par son empreinte SHA-256), comme KeePass | Un fichier XML de clé illisible |
| Taille | Jusqu'à 64 Mio de fichier | Au-delà |

!!! warning "Limite"
    Une base refusée pour son format affiche encore un ancien message, « seules les bases
    KDBX 4 (Argon2d ou Argon2id, AES-256 ou ChaCha20) protégées par un mot de passe seul sont
    importées ». Ce message est inexact : les bases KDBX 3.1, l'AES-KDF et les fichiers clés
    sont acceptés. Le refus vient d'un autre point du tableau ci-dessus, le plus souvent
    Twofish ou une base KDBX 2. La prochaine version affiche un message exact.

### Ce qui est repris

| Élément KeePass | Dans Hirzla |
| --- | --- |
| Titre, identifiant, mot de passe, adresse, notes | Les mêmes champs |
| Groupes | Un dossier du casier personnel, à la même place |
| Étiquettes | Étiquettes |
| Champs personnalisés | Champs personnalisés, masqués s'ils l'étaient |
| Pièces jointes | Fichiers joints du secret (64 par entrée, 100 Mio chacune au plus) |
| Références entre entrées (`{REF:…@I:…}`) | Remplacées par la valeur visée |
| TOTP de KeePassXC (`otp`), de KeePass 2 (`TimeOtp-*`) et de KeeTrayTOTP | TOTP du secret |
| Expiration, saisie automatique KeePass, HOTP, TOTP non convertibles (Steam, hors limites) | Gardés tels quels dans des champs |
| Historique des entrées, corbeille KeePass | Non importés, comptés dans le compte rendu |

!!! warning "Limite"
    Les fichiers joints importés sont gardés dans le coffre, mais l'application 2.2.0 ne sait
    pas encore les afficher ni les enregistrer sur le disque. Ils suivent le secret dans un
    [export de casier](exporter-un-casier.md).

En ligne de commande :

```sh
hirzla import-kdbx ancienne-base.kdbx
hirzla import-kdbx ancienne-base.kdbx --fichier-cle ancienne-base.keyx
```

## Depuis un fichier CSV

L'import CSV n'existe que dans l'application.

1. Exportez vos mots de passe en CSV depuis votre gestionnaire actuel ou votre navigateur.
2. Dans **Réglages › Données › Importer**, cliquez sur **Importer un fichier CSV…** et
   choisissez le fichier.
3. Lisez le compte rendu, puis supprimez le fichier CSV.

![Compte rendu d'un import CSV, avec le rappel de supprimer le fichier](../assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Compte rendu d'un import CSV, avec le rappel de supprimer le fichier](../assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Hirzla ne choisit pas selon le logiciel d'origine : il lit les noms de colonnes de la première
ligne. Les exports CSV de KeePass, KeePassXC, Bitwarden, Firefox et Chrome sont reconnus ainsi,
comme tout tableur dont la première ligne nomme les colonnes. Le guide
[Importer par CSV](../guides/migrer-csv.md) détaille les exports de chaque logiciel.

### Colonnes reconnues

La casse et les accents sont ignorés dans les noms de colonnes ; `_`, `-` et `'` valent une
espace (`login_uri` vaut `login uri`). Une colonne au nom inconnu est ignorée. Si un nom apparaît deux fois, la première colonne
compte.

| Rôle | Noms de colonne reconnus |
| --- | --- |
| Titre | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Identifiant | `username`, `user name`, `user`, `login`, `login_username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Mot de passe | `password`, `login_password`, `mot de passe`, `pass`, `passwd` |
| Adresse web | `url`, `uri`, `login_uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notes | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Groupe | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favori | `favorite`, `favourite`, `favori`, `fav` (valeurs `1`, `true`, `yes`, `oui`, `vrai`, `x`) |
| Type | `type` (valeur `note`, `securenote` ou `secure note` : la ligne devient une note) |
| TOTP | `totp`, `login_totp`, `otp`, `otpauth` |

La première ligne doit nommer au moins une colonne **mot de passe** ou **notes**, et au moins
une colonne **titre**, **adresse web** ou **identifiant**. Sinon le fichier est refusé
(« Colonnes non reconnues… »).

### Comment chaque ligne est créée

- Une ligne sans mot de passe ni notes est ignorée (comptée comme « sans mot de passe ni
  note »).
- Une ligne qui n'a que des notes, ou dont le type est `note`, devient une **Note**. Les autres
  deviennent des **Mots de passe**.
- Sans titre, le titre est l'hôte de l'adresse, sinon l'identifiant, sinon « Sans titre ».
- Plusieurs adresses dans une même cellule, une par ligne, deviennent plusieurs adresses web.
- Le **groupe** devient une **étiquette** (sans son niveau racine, « Root », « Racine »…),
  pas un dossier. Pour garder les dossiers d'une base KeePass, préférez l'import KDBX.
- Les codes **TOTP** d'un CSV ne sont **pas** importés : le compte rendu les compte. Ajoutez-les
  ensuite sur chaque secret, ou passez par l'import KDBX.

### Format du fichier

| | |
| --- | --- |
| Encodage | UTF-8 seulement (un fichier en Latin-1 est refusé) |
| Séparateur | Virgule, point-virgule ou tabulation, détecté seul |
| Guillemets | Cellules entre guillemets, sur plusieurs lignes permises |
| Limites | 32 Mio, 100 000 lignes, 64 colonnes, 1 Mio par cellule |

!!! warning "Supprimez le fichier CSV aussitôt"
    Un export CSV contient tous vos mots de passe **en clair**. Supprimez-le dès que l'import
    est terminé, puis videz la corbeille du système. Sur un disque SSD, l'effacement physique
    n'est pas garanti : faites l'export sur un support que vous maîtrisez.

## Après l'import

- Vérifiez quelques entrées, puis créez un [kit de recouvrement](recouvrement.md) si ce n'est
  pas déjà fait.
- Importer deux fois le même fichier crée des doublons : Hirzla ne fusionne pas.
- Gardez votre ancienne base quelques jours, le temps de valider la migration, puis
  supprimez-la.
- Pour passer de KeePass à Hirzla pas à pas, voyez le guide
  [Passer de KeePass à Hirzla](../guides/quitter-keepass.md).
