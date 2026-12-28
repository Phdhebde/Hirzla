---
title: Mettre à jour Hirzla
description: "Mettre à jour le gestionnaire de mots de passe Hirzla sans Internet : nouvel installeur, brew upgrade, serveur puis postes, paquet hors ligne signé."
---

# Mettre à jour Hirzla

Par défaut, Hirzla ne cherche aucune mise à jour en ligne et ne vous prévient pas d'une
nouvelle version. Pour mettre à jour un poste, installez le fichier de la nouvelle version
par-dessus l'ancien, ou lancez `brew upgrade` sous macOS. Sous Windows et macOS, vous pouvez
aussi activer la [mise à jour depuis l'application](#mise-a-jour-depuis-une-source-configuree).
Votre coffre est gardé.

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

Si, juste après une mise à jour, l'application ou `hirzla` affiche « Accès refusé : ce programme n'est pas autorisé à parler au noyau », c'est que le noyau de l'ancienne version
tourne encore. Fermez votre session ou redémarrez le poste.

!!! warning "Limite"
    Les installeurs (MSI, `.pkg`, deb, rpm) n'empêchent pas d'installer une version plus
    ancienne. Le noyau vérifie seulement que les exécutables sont ceux de sa propre version.

!!! danger "2.6.0 : mettez à jour tous vos appareils"
    Le format du coffre passe en **version 7** au premier identifiant supplémentaire ajouté à un
    secret, ou au premier profil créé. Ce passage est **sans retour** : une version 2.5.0 ou
    antérieure n'ouvre plus ce coffre. Dans un casier synchronisé, elle ne reçoit plus les
    changements de ces secrets, mot de passe compris. Sans l'un ni l'autre, rien ne change.

    Faites une sauvegarde, puis mettez à jour les postes, le téléphone et l'extension avant de
    vous en servir.

!!! danger "2.5.0 : mettez à jour tous les postes d'un casier partagé"
    Le format du coffre passe en **version 6** au premier fichier joint importé, et en version 5
    à la première application enregistrée pour un secret (application Android, hors des fichiers
    publiés). Ce passage est **sans retour** : une version 2.3.0 ou antérieure n'ouvre plus ce
    coffre. Un coffre sans l'un ni l'autre garde sa version.

    Dans un casier partagé, un poste plus ancien ne voit pas les modifications d'un secret qui
    porte un tel fichier joint ou une telle application. Mettez à jour tous les postes avant d'y
    importer des fichiers joints.

## Mode Serveur : dans quel ordre ?

1. **Le serveur d'abord**, quand les notes de version le demandent. C'était le cas pour la
   2.1.0 (sans serveur à jour, un appareil révoqué n'efface rien) et pour la 2.2.0 (limites de
   ressources du serveur). Pour la 2.3.0, sauvegardez le répertoire de données du serveur avant
   de le mettre à jour : il peut passer en version 6, sans retour. Mettez à jour
   `hirzla-audit-verify` en même temps que `hirzlad`.
   Voir [Mettre à jour le serveur](../administrer/mise-a-jour.md).
2. **Les postes ensuite**, chacun à son rythme. Avant de poser la règle 11 (clé `source_maj`)
   dans une politique d'organisation, mettez à jour tous les postes : un poste 2.2.0 ou
   antérieur refuse d'ouvrir un coffre dont la politique porte cette règle.

Le protocole de synchronisation reste en version 1 de la 1.0.0 à la 2.3.0 (la 2.3.0 n'y fait
que des ajouts compatibles) : un poste et un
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

Dans **Réglages › Général › Mise à jour**, cochez **Rechercher les nouvelles versions**.
L'adresse proposée est celle des versions publiées sur GitHub. Vous pouvez la remplacer par un
miroir de votre organisation : une adresse `https://` qui finit par `/`.

- Tant que la case est décochée, Hirzla ne contacte aucun serveur.
- Cochée, Hirzla lit l'**avis de version** de la source au démarrage, puis une fois par jour.
  Il n'envoie ni identifiant de poste ni identifiant de coffre.
- L'avis est signé par la clé d'éditeur de Hirzla, en signature hybride classique et
  post-quantique. Un avis non signé, modifié, expiré ou plus ancien qu'un avis déjà reçu est
  ignoré.
- Quand une version plus récente existe, **Réglages** le signale. **Installer Hirzla … et
  redémarrer** télécharge l'installeur, compare sa taille et son empreinte à l'avis signé,
  verrouille vos coffres, puis lance l'installeur du système : `msiexec` sous Windows (avec
  l'invite d'administration habituelle), Installer sous macOS.
- Sous Linux, l'application signale la version : installez-la par votre gestionnaire de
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
