---
title: Passer de KeePass à Hirzla
description: "Passer de KeePass ou KeePassXC à Hirzla : import direct d'une base KDBX 3.1 ou 4, dossiers, pièces jointes, TOTP, et ce qui n'est pas repris."
---

# Passer de KeePass à Hirzla

Hirzla importe directement une base KeePass ou KeePassXC (fichier `.kdbx`, formats KDBX 3.1 et
4) : le noyau lit et déchiffre la base lui-même, crée un secret par entrée dans votre casier
personnel, recrée vos groupes en dossiers et garde les pièces jointes. Vous n'avez pas besoin
de passer par un export CSV en clair. Cette page dit comment faire et ce qui est repris.

## Ce que Hirzla apporte par rapport à KeePass

Les deux gardent vos mots de passe dans un fichier chiffré local, sans compte ni nuage. Hirzla
ajoute :

- un chiffrement hybride classique et post-quantique pour le partage (voir
  [Pourquoi le post-quantique](post-quantique.md)) ;
- un noyau isolé : l'interface, l'extension et la ligne de commande ne voient jamais les clés ;
- un serveur `hirzlad` auto-hébergé et aveugle pour partager des casiers en équipe
  ([mode Serveur](../decouvrir/modes.md)) ;
- une extension de navigateur qui ne remplit que sur l'origine exacte, en https.

## Bases acceptées

Hirzla accepte les bases KDBX 3.1 (et 3.0), 4.0 et 4.1, chiffrées en AES-256 ou ChaCha20,
protégées par un mot de passe, un fichier clé ou les deux, jusqu'à 64 Mio et 100 000 entrées.
Les bases KeePass 1 (`.kdb`, KDBX 2) et le chiffrement Twofish sont refusés. Le détail, et le
message d'erreur périmé qu'affiche une base refusée, sont dans
[Importer depuis KeePass ou un fichier CSV](../utiliser/importer.md#bases-acceptees).

## Importer

1. Dans KeePass ou KeePassXC, faites une sauvegarde de votre base et notez son mot de passe et,
   le cas échéant, l'emplacement de son fichier clé.
2. Installez Hirzla et créez votre coffre ([Premiers pas](../utiliser/index.md)).
3. Ouvrez Réglages › Données › Importer, puis cliquez sur **Importer depuis KeePass (KDBX)…**.
   À la fin de la création du coffre, la carte **Importer** de l'écran « Votre coffre est
   prêt » mène au même endroit.
4. Cliquez sur **Choisir la base…** et sélectionnez le fichier `.kdbx`.
5. Saisissez le **Mot de passe de la base KeePass**. Si la base utilise un fichier clé, cliquez
   sur **Fichier clé…** et choisissez-le ; laissez le mot de passe vide si la base n'en a pas.
6. Cliquez sur **Importer**. Le compte rendu indique le nombre de secrets créés et ce qui n'a
   pas pu être repris.

![Dialogue d'import d'une base KeePass KDBX](../assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue d'import d'une base KeePass KDBX](../assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

En ligne de commande, le coffre ouvert : `hirzla import-kdbx BASE.kdbx`, avec
`--fichier-cle FICHIER` si besoin. Le mot de passe de la base est demandé sans écho.

Le fichier de la base n'est pas modifié et n'est envoyé nulle part. Hirzla n'en garde pas de
copie : une fois l'import vérifié, conservez ou supprimez votre ancienne base selon vos besoins.

## Ce qui est repris

| Dans KeePass | Dans Hirzla |
| --- | --- |
| Une entrée | Un secret de type **Mot de passe** ; une entrée sans identifiant, mot de passe, adresse ni code à usage unique devient une **Note** |
| Titre | Titre ; à défaut, le nom d'hôte de l'adresse, puis l'identifiant, puis « Sans titre » |
| Nom d'utilisateur, mot de passe | Identifiant, mot de passe |
| URL | Adresse web, utilisée par l'extension pour le remplissage |
| Notes | Notes |
| Groupe | **Dossier** du casier personnel, avec la même arborescence |
| Étiquettes (tags) | Étiquettes |
| Champs personnalisés | Champs personnalisés, protégés s'ils l'étaient dans KeePass |
| Pièces jointes | Fichiers joints du secret (64 au plus par secret) |
| Code TOTP (KeePass 2, KeePassXC, greffon KeeTrayTOTP) | Code TOTP calculé par Hirzla, quand la configuration est convertible |
| Références entre entrées (`{REF:…@I:…}`) | Remplacées par la valeur visée |
| Date d'expiration | Champ personnalisé « Expiration » |
| Réglages de saisie automatique non standard | Champ personnalisé « Saisie automatique KeePass » |

## Ce qui n'est pas repris

- **L'historique des entrées** : seule la version actuelle est importée ; le compte rendu
  compte les versions laissées.
- **La corbeille de KeePass** : ses entrées sont ignorées et comptées.
- **Les codes TOTP non convertibles** : ils sont gardés tels quels dans des champs
  personnalisés, et comptés.
- **Les valeurs hors des bornes du coffre** (champ personnalisé trop long, plus de 64 champs,
  pièce jointe trop grande ou au-delà de 64) : comptées dans le compte rendu.
- **Les références par titre ou par nom d'utilisateur** (`@T:`, `@U:`…) : elles restent
  écrites telles quelles.
- **Les icônes, les couleurs, les modèles de saisie** de KeePass.

Tout est importé dans le **casier personnel**. Les entrées d'un même groupe se retrouvent dans
le même dossier, que vous pouvez renommer ou déplacer ensuite.

!!! warning "Limite"
    Les pièces jointes importées sont bien gardées dans le coffre, chiffrées, mais l'application
    2.2.0 ne permet pas encore de les afficher ni de les télécharger, et la ligne de commande non
    plus. Elles sont reprises si vous exportez le casier. Gardez votre base KeePass tant que vous
    pourriez avoir besoin d'un fichier joint.

## Après l'import

1. Parcourez quelques secrets et vérifiez identifiants, mots de passe et adresses.
2. Installez l'[extension de navigateur](../installer/extension.md) pour remplir vos
   identifiants sur les sites.
3. Créez votre [kit de recouvrement](../utiliser/recouvrement.md) si ce n'est pas fait.
4. Rangez ou supprimez l'ancienne base. Si vous la gardez, elle reste protégée par son propre
   mot de passe KeePass.

!!! warning "Limite"
    Supprimer l'ancienne base `.kdbx` ne garantit pas son effacement physique sur un SSD. Elle
    reste chiffrée par son mot de passe KeePass : si celui-ci était faible, changez aussi les mots
    de passe les plus importants.

## Voir aussi

- [Importer des secrets](../utiliser/importer.md)
- [Importer par CSV](migrer-csv.md), si vous venez d'un autre gestionnaire
- [Casiers et dossiers](../utiliser/casiers-et-dossiers.md)
