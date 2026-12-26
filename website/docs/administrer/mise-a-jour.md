---
title: Mettre à jour hirzlad
description: "Mettre à jour hirzlad, le serveur auto-hébergé du gestionnaire de mots de passe Hirzla : ordre serveur et postes, hirzla-audit-verify, version du répertoire de données."
---

# Mettre à jour `hirzlad`

Cette page décrit la mise à jour du serveur `hirzlad` et de l'outil `hirzla-audit-verify`, et
l'ordre à suivre entre le serveur et les postes.

`hirzlad` ne se met pas à jour seul : il ne fait aucune connexion sortante et ne figure pas
dans les paquets de mise à jour hors ligne des postes (`.hirzla-maj`). Vous remplacez le
binaire vous-même.

!!! danger "2.3.0 : sauvegardez le répertoire de données avant la mise à jour"
    `hirzlad` 2.3.0 fait passer le répertoire de données en **version 6** dès qu'un casier de
    politique d'organisation est enregistré (`hirzlad admin casier-de-politique`). Un
    répertoire créé par `init` en 2.3.0 est en version 6 dès le départ.

    Ce passage est **sans retour** : un `hirzlad` 2.2.0 ou antérieur **refuse** ensuite ce
    répertoire, et aucune commande ne le ramène en version 5. La seule façon de revenir en
    arrière est de restaurer la sauvegarde. Faites donc une sauvegarde à froid du répertoire de
    données **avant** d'installer la 2.3.0 ([Sauvegarde](sauvegarde.md)).

    Avant de poser la règle 11 (clé `source_maj`) dans une politique d'organisation, mettez à
    jour `hirzla-audit-verify` et tous les postes : un poste 2.2.0 ou antérieur refuse d'ouvrir
    un coffre dont la politique porte cette règle.

## Dans quel ordre

Le protocole de synchronisation reste en version 1 depuis la version 1.0.0 (la 2.3.0 n'y fait
que des ajouts compatibles) : un poste et un serveur de versions différentes continuent de se
comprendre. Certaines fonctions demandent pourtant un
serveur à jour. **Quand les notes de version demandent de mettre à jour le serveur, faites-le
avant les postes.**

| Version | Consigne pour le serveur |
| --- | --- |
| 2.1.0 | **Mettez à jour le serveur.** Il prévient un appareil révoqué, qui efface alors son coffre à sa prochaine connexion. Un serveur antérieur continue de refuser l'appareil sans rien lui faire effacer. |
| 2.2.0 | **Mettez à jour le serveur.** Correctifs de bornes de ressources issus d'une revue interne (quota des morceaux de fichiers joints, taille des trames avant authentification, verrou du répertoire de données, file bornée des événements d'administration). |
| 2.3.0 | **Sauvegardez le répertoire de données avant la mise à jour** (passage en version 6, sans retour, voir ci-dessus). Mettez à jour `hirzla-audit-verify` en même temps que le serveur. Mettez à jour tous les postes avant de poser la règle 11 (clé `source_maj`) dans une politique d'organisation : un poste 2.2.0 ou antérieur refuse d'ouvrir un coffre dont la politique la porte. |
| 2.4.0 | **Mettez à jour `hirzla-audit-verify` en même temps que le serveur** : un outil antérieur refuse un journal qui contient les événements 4 ou 46. Le journal d'audit change de fichier au-delà de 64 Mio : adaptez les scripts qui ne lisent que `server.log`, et archivez les fichiers fermés, que le serveur ne supprime jamais. Le quota des fichiers joints passe à 1 Gio par casier et 4 Gio pour tout le serveur. |

Lisez les notes de chaque version sur la
[page des versions](https://github.com/Phdhebde/Hirzla/releases/latest) avant de mettre à jour.

## Mettre à jour `hirzla-audit-verify` en même temps

L'archive du serveur contient aussi `hirzla-audit-verify`. Installez toujours les deux
ensemble, sur le serveur et sur le poste qui vérifie le journal d'audit : une version plus
ancienne de l'outil refuse un journal qui contient un type d'événement qu'elle ne connaît pas
(`version ou type d'événement inconnu`).

- La version 2.2.0 ajoute l'événement 45 (`admin_events_dropped`) : un outil antérieur refuse
  le journal dès que cet événement y figure.
- La version 2.3.0 ajoute les événements 26 (`account_kind_set`) et 27 (`org_policy_changed`) :
  mettez l'outil à jour avant d'enregistrer un casier de politique, de donner un type à un
  compte ou de publier une politique. Elle accepte aussi tel quel le fichier de `hirzlad admin point-de-controle` passé à
  `--known-checkpoint`.
- La version 2.4.0 ajoute les événements 4 (`authentication_failures_grouped`) et 46
  (`admin_login_failures_grouped`) : un outil antérieur refuse un journal qui les contient.

## Procédure

1. Lisez les notes de version.
2. Téléchargez et vérifiez la nouvelle archive ([Installer](installer.md)).
3. Prévenez les dépositaires : il faudra desceller le serveur après le redémarrage.
4. Arrêtez le serveur : `hirzlad admin arreter $ADM` (ou `systemctl stop hirzlad`).
5. Faites une sauvegarde à froid du répertoire de données ([Sauvegarde](sauvegarde.md)).
6. Remplacez les deux exécutables :

    ```sh
    sudo install -m 0755 hirzlad-<version>-linux-x86_64/hirzlad \
        hirzlad-<version>-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

7. Redémarrez le serveur, puis faites-le desceller ([Sceau](sceau.md)).
8. Vérifiez l'état avec `hirzlad admin etat`, puis le journal d'audit avec la nouvelle version
   de `hirzla-audit-verify`.
9. Mettez ensuite à jour les postes ([Mise à jour des postes](../installer/mise-a-jour.md)).
   Ne posez la règle 11 (clé `source_maj`) dans la politique d'organisation qu'une fois tous les
   postes en 2.3.0 ou plus récent.

## Revenir à la version précédente

Jusqu'à la version 2.2.0, le répertoire de données reste en version 5 : remettre l'exécutable
précédent suffit. Avec la 2.3.0, c'est encore vrai tant qu'aucun casier de politique n'est
enregistré. Une fois le répertoire en version 6, un `hirzlad` 2.2.0 ou antérieur le refuse :
seule la sauvegarde faite avant la mise à jour permet de revenir en arrière, et une restauration
a des conséquences pour les postes ([Sauvegarde et restauration](sauvegarde.md)).

Les postes en version 2.2.0 ou antérieure refusent aussi les liens d'invitation version 2,
produits dès qu'un casier de politique est enregistré ; `hirzlad invitation --v1` produit encore
un lien version 1 ([Comptes et invitations](comptes.md)).
