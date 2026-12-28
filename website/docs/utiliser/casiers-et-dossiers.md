---
title: Casiers et dossiers
description: "Ranger vos mots de passe dans Hirzla : le casier, unité de chiffrement et de partage, et les dossiers, arborescence pour classer les secrets."
---

# Casiers et dossiers

Hirzla range les secrets sur deux niveaux. Le **casier** est l'unité de chiffrement et de partage :
il a sa propre clé et, en mode Serveur, ses membres et leurs rôles. Le **dossier** n'est qu'un
rangement à l'intérieur d'un casier : il ne porte ni clé ni droit. Les dossiers existent depuis
la version 1.1.0.

| | Casier | Dossier |
| --- | --- | --- |
| Clé de chiffrement | Une par casier | Aucune (celle du casier) |
| Droits, membres | Oui, en mode Serveur | Non |
| Imbrication | Non | Jusqu'à 32 niveaux |
| Nom scellé | Oui | Oui, comme le reste du casier |

## Les casiers de votre coffre

La partie « Casiers » du volet de gauche liste les casiers du coffre :

- le **casier personnel**, créé avec le coffre. Les imports CSV et KeePass y vont ;
- un **casier importé** par export chiffré : chaque import d'un export de casier crée un nouveau
  casier (voir [Exporter un casier](exporter-un-casier.md)) ;
- en mode Serveur, les **casiers partagés** dont vous êtes membre.

Cliquer sur un casier affiche les secrets rangés **à sa racine** ; ceux des dossiers s'affichent
en ouvrant le dossier. **Tous les secrets** montre tout, quel que soit le rangement.

### Casiers partagés

En mode Serveur, **Nouveau casier partagé…** (sous la liste des casiers) crée un casier que vous
pouvez ouvrir à d'autres membres. L'en-tête d'un casier partagé rappelle votre rôle (« Casier
partagé · votre rôle : … ») et propose **Membres et rôles**. Voir
[Casiers partagés et rôles](../equipe/casiers-partages.md).

!!! warning "Limite"
    L'application ne crée pas de casier non partagé et ne renomme pas un casier. Un secret ne
    passe pas d'un casier à un autre : il faut le recréer dans le casier voulu.

## Créer et gérer des dossiers

![Dossier « Finances » affiché, avec les boutons Nouveau dossier, Renommer, Déplacer… et Supprimer…](../assets/captures/dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dossier « Finances » affiché, avec les boutons Nouveau dossier, Renommer, Déplacer… et Supprimer…](../assets/captures/dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Choisissez un casier ou un dossier dans le volet de gauche. Au-dessus de la liste apparaissent le
chemin (par exemple « Personnel / Finances ») et quatre boutons.

### Créer un dossier

1. Choisissez le casier (pour un dossier à la racine) ou le dossier parent.
2. Cliquez sur **Nouveau dossier**.
3. Saisissez le « Nom du dossier » (255 octets au plus), puis cliquez sur **Créer le dossier**.

Le dossier apparaît sous son parent, dans le volet de gauche ; les boutons **Déplier** et
**Replier** ouvrent ou ferment l'arborescence. Deux dossiers voisins peuvent porter le même nom.

### Renommer un dossier

Choisissez le dossier, cliquez sur **Renommer**, saisissez le nouveau nom, puis **Renommer**.

### Déplacer un dossier

1. Choisissez le dossier, puis **Déplacer…**.
2. Dans « Destination », choisissez un autre dossier du même casier, ou **Racine du casier**.
3. Cliquez sur **Déplacer**.

Le dossier part avec ses sous-dossiers et ses secrets. Il ne peut pas aller sous lui-même ni sous
l'un de ses descendants, ni dans un autre casier.

![Dialogue « Déplacer « Finances » » avec la destination Racine du casier](../assets/captures/deplacer-un-dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue « Déplacer « Finances » » avec la destination Racine du casier](../assets/captures/deplacer-un-dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Supprimer un dossier

Choisissez le dossier, puis **Supprimer…**. La confirmation « Supprimer le dossier ? » indique les
sous-dossiers supprimés avec lui et si des secrets iront à la corbeille. Après confirmation,
l'application annonce par exemple « Dossier supprimé ; 3 secrets mis à la corbeille. ».

Les secrets ne sont pas effacés : ils sont dans la **Corbeille**, d'où vous pouvez les restaurer.
Un secret restauré dont le dossier n'existe plus s'affiche dans le dossier parent le plus proche,
ou à la racine.

## Ranger un secret

- **À la création** : un secret créé pendant qu'un dossier est affiché y est rangé.
- **Ensuite** : sur la fiche, menu **⋯** › **Déplacer…**, choisissez la destination, puis
  **Déplacer**. « Le secret reste dans son casier : seul son rangement change. » Ce menu n'apparaît
  que si le casier a au moins un dossier.

## Dossiers en mode Serveur

Les dossiers d'un casier partagé se synchronisent avec lui. Créer, renommer, déplacer ou supprimer
un dossier demande le droit d'écrire dans le casier (rôle Éditeur ou plus). Si deux membres
déplacent des dossiers en même temps et forment une boucle (A sous B, B sous A), chaque poste
rattache le dernier déplacé à la racine : rien n'est perdu, et vous pouvez le replacer.

Le casier compte au plus 2 048 dossiers, supprimés compris.

## Déplacer un secret vers un autre casier { #deplacer-vers-un-autre-casier }

Depuis 2.6.0. Sur Android, ouvrez le secret, puis **Déplacer…** : les autres casiers et leurs
dossiers figurent sous ceux du casier actuel. En ligne de commande : `hirzla mv NOM --casier CASIER`.

- **Il faut pouvoir écrire** dans les deux casiers (rôle Éditeur ou plus dans un casier partagé).
- **Le partage est annoncé.** Avant d'accepter, vous voyez les membres qui pourront lire le secret.
- **L'original va à la corbeille** de son casier, avec son historique. Les membres qui l'ont déjà lu
  le connaissent toujours : en sortant un secret d'un casier partagé, changez-le ensuite sur le site.
- **Un fichier joint** n'entre pas dans un casier partagé et n'en sort pas : le secret reste en place.
- **Votre organisation** peut interdire de sortir un secret d'un casier partagé (règle d'export).
- Vers un casier partagé, le serveur doit être joignable. Si la copie n'est pas confirmée, l'original
  reste en place.

## En ligne de commande

```sh
hirzla dossier liste                          # arbre du casier personnel
hirzla dossier creer "Finances/Comptes"       # crée aussi les parents manquants
hirzla dossier renommer Finances Banque
hirzla dossier deplacer "Banque/Comptes" /    # / désigne la racine
hirzla dossier supprimer Banque               # demande « oui » ; --oui hors terminal
hirzla mv "Impots.gouv.fr" Banque             # range un secret
hirzla mv "Impots.gouv.fr" --casier Famille
```

L'option `--casier CASIER` vise un autre casier que le casier personnel. Voir
[Secrets, TOTP, connexions, générateur](../cli/secrets.md). La conception des dossiers est décrite
dans l'[ADR 0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md).
