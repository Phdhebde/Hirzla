---
title: Mettre à jour Hirzla
description: "Mettre à jour le gestionnaire de mots de passe Hirzla sans Internet : nouvel installeur, brew upgrade, serveur puis postes, paquet hors ligne signé."
---

# Mettre à jour Hirzla

Hirzla ne cherche jamais de mise à jour en ligne et ne vous prévient pas d'une nouvelle
version. Pour mettre à jour un poste, installez le fichier de la nouvelle version par-dessus
l'ancien, ou lancez `brew upgrade` sous macOS. Votre coffre est gardé.

Les nouvelles versions sont annoncées sur la
[page des versions](https://github.com/Phdhebde/Hirzla/releases) du dépôt. Lisez leurs notes :
elles disent si le serveur doit être mis à jour d'abord.

## Mettre à jour un poste

1. Téléchargez le fichier de la nouvelle version et vérifiez-le
   ([Télécharger](index.md#verifier-le-fichier-telecharge)).
2. Verrouillez le coffre et quittez Hirzla (menu de la zone de notification › **Quitter**).
3. Installez la nouvelle version :

    | Système | Commande ou geste |
    | --- | --- |
    | Windows | Double-cliquez sur le nouveau MSI (même avertissement SmartScreen qu'à l'installation) |
    | macOS, paquet | Ouvrez le nouveau `.pkg` (même procédure Gatekeeper qu'à l'installation) |
    | macOS, Homebrew | `brew upgrade --cask hirzla` |
    | Debian, Ubuntu | `sudo apt install ./Hirzla_<version>_amd64.deb` |
    | Fedora et distributions rpm | `sudo dnf install ./Hirzla-<version>-1.x86_64.rpm` |
    | Archive de la ligne de commande | Remplacez les quatre fichiers ensemble, dans le même dossier |

4. Relancez Hirzla.

Sous macOS, le paquet arrête lui-même le noyau, l'application et l'hôte natif de l'ancienne
version avant de les remplacer (depuis la 1.1.2).

### Tous les exécutables d'un poste vont ensemble

L'application, la ligne de commande, l'hôte natif et le noyau d'un même poste doivent être de
la **même version** : ils sont livrés dans le même installeur, et le noyau n'accepte que les
exécutables de son manifeste. Mettez aussi à jour l'extension de navigateur avec le zip de la
même version ([Extension](extension.md#mettre-a-jour-lextension)).

Si, juste après une mise à jour, l'application ou `hirzla` affiche « Accès refusé : cette
application n'est pas autorisée à parler au noyau », c'est que le noyau de l'ancienne version
tourne encore. Fermez votre session ou redémarrez le poste.

!!! warning "Limite"
    Les installeurs (MSI, `.pkg`, deb, rpm) n'empêchent pas d'installer une version plus
    ancienne. Le noyau vérifie seulement que les exécutables sont ceux de sa propre version.

## Mode Serveur : dans quel ordre ?

1. **Le serveur d'abord**, quand les notes de version le demandent. C'était le cas pour la
   2.1.0 (sans serveur à jour, un appareil révoqué n'efface rien) et pour la 2.2.0 (limites de
   ressources du serveur). Mettez à jour `hirzla-audit-verify` en même temps que `hirzlad`.
   Voir [Mettre à jour le serveur](../administrer/mise-a-jour.md).
2. **Les postes ensuite**, chacun à son rythme.

Le protocole de synchronisation n'a pas changé de la 1.0.0 à la 2.2.0 : un poste et un
serveur de versions différentes continuent de se synchroniser. Dans un casier partagé qui
utilise des dossiers, tous les postes doivent avoir au moins la 1.1.0.

## Mise à jour hors ligne par paquet signé

La ligne de commande sait appliquer un paquet de mise à jour hors ligne (`.hirzla-maj`),
signé par la clé d'éditeur de Hirzla et transporté par exemple sur une clé USB (ADR 0043).

!!! warning "Limite"
    Aucun paquet `.hirzla-maj` n'a été publié à ce jour : aucune version publiée n'en
    contient. Utilisez les installeurs ci-dessus.

Pour mémoire, quand un tel paquet vous est remis :

1. Arrêtez l'application et le noyau : `hirzla stop`.
2. Vérifiez le paquet :

    ```sh
    hirzla mise-a-jour verifier FICHIER.hirzla-maj
    ```

3. Appliquez-le, avec les droits d'écriture sur le dossier d'installation (`sudo` sous Linux,
   terminal administrateur sous Windows) :

    ```sh
    sudo hirzla mise-a-jour appliquer FICHIER.hirzla-maj
    ```

Un paquet altéré, signé par une autre clé, d'un autre système, ou d'une version égale ou
antérieure à celle installée est refusé, et rien n'est modifié. Il n'existe pas d'option pour
forcer un retour en arrière. Sous macOS, le paquet est refusé dans `Hirzla.app` : passez par
le `.pkg`. Avec deb ou rpm, préférez le nouveau paquet, pour que le gestionnaire de paquets
reste à jour. Détails : [Mise à jour hors ligne](../cli/mise-a-jour.md).

## Mise à jour depuis une source configurée

!!! warning "Pas encore disponible"
    Spécifié (ADR 0094) mais pas encore codé dans la branche de développement. Il est prévu
    qu'une organisation puisse désigner une source de mise à jour, désactivée par défaut ;
    rien de cela n'existe dans la version 2.2.0.
