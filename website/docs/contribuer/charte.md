---
title: Charte et vocabulaire
description: "Charte de Hirzla pour l'interface et la documentation : couleurs en hexadécimal, typographies, logo, ton, vouvoiement et vocabulaire imposé."
---

# Charte et vocabulaire

Cette page rassemble ce qu'il faut respecter pour écrire un texte d'interface, une page de
documentation ou un écran de Hirzla : couleurs, typographies, logo, ton et vocabulaire. La
référence est le dossier [`brand/`](https://github.com/Phdhebde/Hirzla/tree/main/brand) du dépôt
(`README.md`, `tokens.css`, `tokens.json`).

## Couleurs

| Nom | Hexadécimal | Usage |
| --- | --- | --- |
| Braise | `#EF753C` | Accent unique, moins de 10 % d'une surface : logo, états, favoris. Jamais une couleur de bouton. |
| Braise foncée | `#B8501C` | Liens et texte orange sur fond clair. |
| Fonte | `#1B2023` | Fond sombre ; texte posé sur la Braise. |
| Ardoise | `#30373C` | Surfaces sombres ; texte courant sur fond clair. |
| Acier | `#5C6870` | Texte secondaire sur fond clair. |
| Brume | `#A9B4BA` | Texte secondaire sur fond sombre. |
| Trait | `#DDE3E6` | Bordures et séparateurs. |
| Givre | `#F5F7F8` | Fond clair ; texte sur fond sombre. |
| Glacier | `#8FB3C2` | Repères cryptographiques, schémas. |

Couleurs d'état :

| État | Texte | Fond | Forme |
| --- | --- | --- | --- |
| Scellé | `#1F6245` | `#E3F1EA` | carré |
| Ouvert | `#8A3A12` | `#FDEBDD` | rond |
| Alerte | `#9B2520` | `#FBE4E2` | triangle |

Règles :

- le texte posé sur la Braise est toujours en Fonte, jamais en blanc ;
- le texte orange sur fond clair est en Braise foncée, pas en Braise ;
- un état se reconnaît à sa forme autant qu'à sa couleur ;
- la sélection et le survol sont en gris neutre, jamais teintés.

## Typographies

Les trois familles sont sous licence OFL et **embarquées** : aucun chargement depuis un CDN, ni
dans l'application ni sur ce site.

| Famille | Usage |
| --- | --- |
| Space Grotesk | Toute l'interface (titres, texte, boutons), en graisse 400 ou 500. La graisse 600 est réservée au logotype HIRZLA, avec un interlettrage de +6 %. |
| JetBrains Mono | Toute valeur que l'on recopie : secrets, empreintes, chemins, commandes. |
| Inter | Texte long des documents et du site. |

Pas de titres de section en capitales espacées : casse normale.

## Logo

Le symbole « les couches » : deux anneaux hexagonaux aux ouvertures décalées autour d'un noyau
braise, pour les deux couches de chiffrement, classique et post-quantique, autour du secret.

| Fichier (`brand/logo/`) | Usage |
| --- | --- |
| `hirzla-symbole-fond-sombre.svg` | Version de référence, sur Fonte |
| `hirzla-symbole-fond-clair.svg` | Documents, interfaces claires |
| `hirzla-symbole-monochrome.svg` | Une seule encre, sur Braise |
| `hirzla-symbole-petit-fond-clair.svg`, `hirzla-symbole-petit-fond-sombre.svg` | Sous 24 px : un seul anneau, noyau agrandi (icône, favicon) |

Règles : zone de protection d'un quart de la hauteur du symbole ; ne pas faire pivoter les
anneaux ni aligner leurs ouvertures ; ni dégradé ni ombre ; la braise seulement au centre. Dans
une phrase, on écrit « Hirzla », pas « HIRZLA ».

Le nom, le logo et la charte ne sont pas concédés par la licence du logiciel : voir
[Licence](../aide/licence.md#marque).

## Interface

- Surfaces plates : l'espace sépare, un trait fin seulement entre colonnes.
- Boutons en pilule ; une seule action principale par zone.
- Rayons : 12 px pour les cartes, 20 px pour les dialogues.

## Ton

Factuel, sobre, direct, au **vouvoiement**.

| On écrit | On n'écrit pas |
| --- | --- |
| « Le coffre est verrouillé. » | « Oups, votre coffre est fermé ! » |
| « Accès refusé : votre rôle ne couvre pas ce casier. Demandez l'accès à son propriétaire. » | Un message vague, ou qui donne un détail utile à un attaquant |
| « Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour. » | « certifié ANSSI », « qualifié », « conforme » à un référentiel |
| Ce que fait réellement le produit, avec ses limites | « sécurité de niveau militaire », « inviolable », « incassable » |

Un message d'erreur dit ce qui s'est passé et quoi faire, sans jamais citer de donnée secrète.

## Vocabulaire imposé

Ces termes sont fixés par [`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) :
le français dans l'interface et la documentation, l'anglais dans le code. Utilisez exactement
ces noms.

| Français | Code | Évitez |
| --- | --- | --- |
| coffre | `Vault` | base, portefeuille |
| casier | `Locker` | collection, coffre partagé |
| dossier | `Folder` | répertoire, groupe |
| secret | `Secret` | entrée, élément |
| scellé / descellé | `sealed` / `unsealed` | chiffré / déchiffré (pour l'état d'un secret) |
| verrouillé / ouvert | `locked` / `unlocked` | déverrouillé (pour l'état du coffre) |
| bail | `Lease` | accès temporaire, jeton |
| noyau | `Core` | moteur, démon, service |
| appareil | `Device` | terminal |
| membre | `Member` | utilisateur (dans un casier) |
| empreinte | `Fingerprint` | hash, condensat |
| kit de recouvrement | `RecoveryKit` | clés de secours, codes de récupération |
| registre de transparence | `KeyLog` | annuaire des clés |
| sceau | `Seal` | coffre du serveur |
| clé d'éditeur | `PublisherKey` | certificat |

On dit « mode Self » et « mode Serveur », avec la majuscule. Le serveur s'écrit `hirzlad`, en
code. Le verbe d'action est « déverrouiller » ou « ouvrir », l'état est « ouvert ». La liste
complète, avec le sens de chaque terme, est dans le [glossaire](../aide/glossaire.md).

## Sur ce site

En plus de ce qui précède, les pages de ce site suivent quelques règles de forme :

- une page traite une tâche ou une question, et commence par une phrase qui dit ce qu'elle
  permet ;
- les libellés exacts de l'interface sont en gras (**Nouveau secret**), les chemins de menus
  s'écrivent « Réglages › Sécurité › Coffre » ;
- les commandes, chemins et empreintes sont en `code` ;
- pas de tiret cadratin comme ponctuation, pas d'emoji décoratif, aucune image ni police
  chargée depuis un autre site ;
- ce qui n'est pas dans une version publiée est signalé par un encadré « Prochaine version »,
  « Pas encore disponible » ou « En développement ».
