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

## Dans quel ordre

Le protocole de synchronisation n'a pas changé depuis la version 1.0.0 : un poste et un serveur
de versions différentes continuent de se comprendre. Certaines fonctions demandent pourtant un
serveur à jour. **Quand les notes de version demandent de mettre à jour le serveur, faites-le
avant les postes.**

| Version | Consigne pour le serveur |
| --- | --- |
| 2.1.0 | **Mettez à jour le serveur.** Il prévient un appareil révoqué, qui efface alors son coffre à sa prochaine connexion. Un serveur antérieur continue de refuser l'appareil sans rien lui faire effacer. |
| 2.2.0 | **Mettez à jour le serveur.** Correctifs de bornes de ressources issus d'une revue interne (quota des morceaux de fichiers joints, taille des trames avant authentification, verrou du répertoire de données, file bornée des événements d'administration). |

Lisez les notes de chaque version sur la
[page des versions](https://github.com/Phdhebde/Hirzla/releases/latest) avant de mettre à jour.

## Mettre à jour `hirzla-audit-verify` en même temps

L'archive du serveur contient aussi `hirzla-audit-verify`. Installez toujours les deux
ensemble, sur le serveur et sur le poste qui vérifie le journal d'audit : une version plus
ancienne de l'outil refuse un journal qui contient un type d'événement qu'elle ne connaît pas
(`version ou type d'événement inconnu`).

- La version 2.2.0 ajoute l'événement 45 (`admin_events_dropped`) : un outil antérieur refuse
  le journal dès que cet événement y figure.
- La prochaine version ajoute les événements 26 et 27.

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

## Revenir à la version précédente

Jusqu'à la version 2.2.0, le répertoire de données reste en version 5 : remettre l'exécutable
précédent suffit. La sauvegarde faite à l'étape 5 reste le recours si le répertoire a changé de
version, mais une restauration a des conséquences pour les postes
([Sauvegarde et restauration](sauvegarde.md)).

## Prochaine version : répertoire de données en version 6

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).

!!! danger "Changement irréversible"
    La prochaine version fait passer le répertoire de données en **version 6** au premier
    enregistrement qui l'exige : l'enregistrement du casier de politique de l'organisation
    (`hirzlad admin casier-de-politique`). Un répertoire créé par `init` avec cette version est
    en version 6 dès le départ. Un `hirzlad` 2.2.0 ou antérieur **refuse** ensuite ce
    répertoire, et aucune commande ne le ramène en version 5.

    Avant d'enregistrer le casier de politique, faites une sauvegarde à froid et assurez-vous
    que vous ne reviendrez pas à une version antérieure. Les postes en version 2.2.0 ou
    antérieure refusent aussi les liens d'invitation version 2 ; `hirzlad invitation --v1`
    produit encore un lien version 1 ([Comptes et invitations](comptes.md)).
