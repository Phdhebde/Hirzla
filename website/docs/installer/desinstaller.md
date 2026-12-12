---
title: Désinstaller Hirzla
description: "Désinstaller le gestionnaire de mots de passe Hirzla sous Windows, macOS et Linux, et savoir ce qui reste : coffre, préférences, hôte natif."
---

# Désinstaller Hirzla

Désinstaller Hirzla retire les exécutables, mais **jamais votre coffre** : le fichier chiffré
reste sur le poste, avec vos préférences. Cette page indique comment désinstaller sur chaque
système, puis ce qui reste et où.

## Avant de désinstaller

- **Vous gardez vos secrets ?** Sauvegardez le fichier du coffre (voir le tableau plus bas),
  et gardez votre mot de passe maître ou votre kit de recouvrement. Ce fichier se rouvre avec
  une nouvelle installation de Hirzla.
- **Vous voulez effacer le coffre de ce poste ?** Supprimez-le d'abord depuis l'application,
  **Réglages › Données › Supprimer ce coffre…** (ou `hirzla coffres supprimer ALIAS`). Cette
  suppression retire aussi les clés matérielles de ses méthodes de déverrouillage (Windows
  Hello, Touch ID), ce qu'une simple suppression de fichier ne fait pas. Voir
  [Supprimer un coffre](../utiliser/supprimer-un-coffre.md).
- **Votre coffre est relié à un serveur ?** L'appareil reste inscrit au serveur et dans les
  casiers partagés. Révoquez-le depuis un autre de vos appareils (**Serveur › Vos
  appareils**) pour que les casiers changent de clé. Voir [Vos appareils](../equipe/appareils.md).

!!! warning "Limite"
    La suppression d'un coffre ne réécrit pas le fichier : elle ne garantit pas l'effacement
    physique sur un SSD ou un système de fichiers journalisé.

## Désinstaller

=== "Windows"

    1. Quittez Hirzla (zone de notification › **Quitter**).
    2. Ouvrez **Paramètres › Applications › Applications installées**, choisissez **Hirzla**,
       puis **Désinstaller**.

    Le dossier `C:\Program Files\Hirzla\` est retiré.

=== "macOS"

    Avec Homebrew :

    ```sh
    brew uninstall --cask hirzla
    ```

    Sans Homebrew, aucun désinstalleur n'est fourni. Retirez l'application, le manifeste et
    les reçus du paquet :

    ```sh
    sudo rm -rf /Applications/Hirzla.app
    sudo rm "/Library/Application Support/Hirzla/hirzla-clients.manifest"
    sudo rmdir "/Library/Application Support/Hirzla"
    sudo pkgutil --forget app.hirzla.desktop.app
    sudo pkgutil --forget app.hirzla.desktop.manifest
    ```

    Si vous avez créé un lien `/usr/local/bin/hirzla`, supprimez-le aussi.

=== "Linux"

    ```sh
    sudo apt remove hirzla      # Debian, Ubuntu
    sudo dnf remove hirzla      # Fedora et distributions rpm
    ```

    Pour l'archive de la ligne de commande, supprimez le dossier où vous l'aviez décompressée.

## Ce qui reste sur le poste

Ces fichiers appartiennent à votre compte. Aucun installeur ne les retire.

| Élément | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Coffre par défaut | `%APPDATA%\Hirzla\coffre.hirzla` | `~/Library/Application Support/Hirzla/coffre.hirzla` | `~/.local/share/hirzla/coffre.hirzla` |
| Coffres créés en plus (`coffre-….hirzla`) | Même dossier que le coffre par défaut, sauf emplacement choisi | Idem | Idem |
| Annexe du mode Serveur (`….hirzla.serveur`) | À côté de chaque coffre relié à un serveur | Idem | Idem |
| Registre des coffres (fichier `coffres`, sans secret) | `%APPDATA%\Hirzla\coffres` | `~/Library/Application Support/Hirzla/coffres` | `~/.config/hirzla/coffres` |
| Préférences de l'application (`preferences.json`) | `%APPDATA%\app.hirzla.desktop\` | `~/Library/Application Support/app.hirzla.desktop/` | `~/.config/app.hirzla.desktop/` |
| Manifeste de l'hôte natif, s'il a été posé | Fichier choisi et clé de registre `…\NativeMessagingHosts\hirzla.native_host` | Dossier `NativeMessagingHosts` du navigateur | Dossier `NativeMessagingHosts` ou `native-messaging-hosts` du navigateur |

Sous Linux, `$XDG_DATA_HOME` et `$XDG_CONFIG_HOME` remplacent `~/.local/share` et `~/.config`
quand ces variables sont définies. Le moteur d'affichage de l'application garde aussi ses
propres données (thème, durée d'affichage d'un secret révélé), dans un dossier nommé
d'après `app.hirzla.desktop`, sans secret.

Les parts d'un kit de recouvrement et les fichiers d'export de casier (`.hirzla-export`) sont
là où vous les avez enregistrés.

## Tout effacer

Pour ne rien laisser, après la désinstallation :

1. Si vous ne l'avez pas fait, effacez le coffre depuis l'application **avant** de
   désinstaller (voir plus haut), pour retirer les clés de Windows Hello ou de Touch ID.
2. Supprimez les dossiers du tableau : `%APPDATA%\Hirzla` et `%APPDATA%\app.hirzla.desktop`
   sous Windows ; `~/Library/Application Support/Hirzla` et
   `~/Library/Application Support/app.hirzla.desktop` sous macOS ; `~/.local/share/hirzla`,
   `~/.config/hirzla` et `~/.config/app.hirzla.desktop` sous Linux.
3. Retirez le manifeste de l'hôte natif et, sous Windows, sa clé de registre.
4. Retirez l'extension depuis la page des extensions du navigateur.
