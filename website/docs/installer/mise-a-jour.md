---
title: Mettre à jour Hirzla
description: Mettre à jour Hirzla depuis l'application (source de mise à jour, désactivée par défaut), par un nouvel installeur, un dépôt de paquets interne, ou un paquet hors ligne signé (.hirzla-maj).
---

# Mettre à jour Hirzla

Par défaut, Hirzla ne cherche aucune mise à jour en ligne : vous choisissez quand et comment
mettre à jour. Les versions et leurs notes sont sur la page
[Releases](https://github.com/Phdhebde/Hirzla/releases).

[Vérifiez](index.md#2-verifier-avant-dinstaller) chaque fichier téléchargé à la main, comme
pour une première installation. Votre coffre n'est pas touché par une mise à jour.

## Quatre voies

| Voie | Pour | Comment |
| --- | --- | --- |
| Depuis l'application | Windows, macOS | Réglages › Mise à jour, une fois la recherche activée |
| Nouvel installeur | Windows, macOS | Installez le nouvel installeur par-dessus l'ancien |
| Paquet deb ou rpm | Linux | Par le dépôt de paquets de votre organisation, ou en installant le nouveau paquet |
| Paquet hors ligne signé | Postes isolés | Fichier `.hirzla-maj` transporté sur un support amovible |

## Depuis l'application

Dans **Réglages › Général › Mise à jour**, cochez « Rechercher les nouvelles versions ».
L'adresse proposée est celle des versions publiées sur GitHub ; vous pouvez la remplacer
par un miroir de votre organisation (adresse `https://` qui finit par `/`).

- Tant que la case est décochée, Hirzla ne contacte aucun serveur.
- Cochée, Hirzla lit l'**avis de version** de la source au démarrage, puis une fois par
  jour. Il n'envoie ni identifiant de poste ni identifiant de coffre.
- L'avis est signé par la clé d'éditeur de Hirzla, en signature hybride classique et
  post-quantique. Un avis non signé, modifié, expiré ou plus ancien qu'un avis déjà reçu
  est ignoré.
- Quand une version plus récente existe, « Réglages » le signale. **Installer et
  redémarrer** télécharge l'installeur, compare sa taille et son empreinte à l'avis signé,
  verrouille vos coffres, puis lance l'installeur du système : `msiexec` sous Windows (avec
  l'invite d'administration habituelle), Installer sous macOS.
- Sous Linux, l'application signale la version ; installez-la par votre gestionnaire de
  paquets.

Une source qui ne répond plus pendant 30 jours, ou dont l'avis a expiré, est signalée comme
« muette » : vérifiez-la, elle peut avoir été coupée ou détournée.

### Pour un administrateur

La source peut être imposée ou interdite, au-dessus du réglage de l'utilisateur :

- **par la politique de l'organisation**, en mode Serveur : clé `source_maj` du fichier de
  `hirzla organisation proposer` (`aucune` ou une adresse). Mettez d'abord à jour tous les
  postes : une version plus ancienne ne sait pas lire cette règle et refuse d'ouvrir le
  coffre ;
- **par le fichier `mise-a-jour.conf`** du poste, une seule ligne `source = <adresse>` ou
  `source = aucune` :

  | Système | Emplacement |
  | --- | --- |
  | Windows | dossier d'installation de Hirzla (Program Files) |
  | macOS | `/Library/Application Support/Hirzla/` (fichier de root) |
  | Linux | `/etc/hirzla/` (fichier de root) |

  Un fichier mal formé vaut `aucune`.

## Paquet de mise à jour hors ligne

Arrêtez l'application et le noyau, vérifiez le paquet, puis appliquez-le :

```sh
hirzla stop
hirzla mise-a-jour verifier hirzla-<version>-linux-x86_64.hirzla-maj
sudo hirzla mise-a-jour appliquer hirzla-<version>-linux-x86_64.hirzla-maj
```

Le paquet est signé par la clé d'éditeur. Un paquet altéré, d'un autre éditeur, ou d'une
version égale ou antérieure à celle installée est refusé, et rien n'est modifié.

Sous macOS, passez par le nouveau `.pkg`.
