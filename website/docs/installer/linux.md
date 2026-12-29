---
title: Installer Hirzla sous Linux
description: "Installer le gestionnaire de mots de passe Hirzla sous Linux x86-64 : paquet deb ou rpm, WebKitGTK 4.1, glibc 2.34, archive de la ligne de commande."
---

# Installer Hirzla sous Linux

Hirzla s'installe sous Linux **x86-64** par un paquet deb (Debian, Ubuntu) ou rpm (Fedora et
distributions rpm). Les exécutables demandent la **glibc 2.34** ou plus récente et
**WebKitGTK 4.1** : en pratique Ubuntu 22.04, Debian 12 et leurs successeurs. Pour un poste
sans interface graphique, une archive contient la seule ligne de commande.

!!! warning "Limite"
    Aucune AppImage n'est publiée, et il n'existe pas de paquet pour les processeurs ARM.
    Les paquets ne sont pas signés en GPG, et ne sont pas distribués par un dépôt de paquets :
    vérifiez le fichier téléchargé ([Télécharger](index.md#verifier-le-fichier-telecharge)).

## Dépendances

Les paquets déclarent ces dépendances, que le gestionnaire de paquets installe depuis les
dépôts de la distribution (ou de son miroir interne) :

| Paquet deb | Bibliothèque rpm | Rôle |
| --- | --- | --- |
| `libwebkit2gtk-4.1-0` | `libwebkit2gtk-4.1.so.0` | Moteur d'affichage de l'application |
| `libgtk-3-0` | `libgtk-3.so.0` | Fenêtres |
| `libayatana-appindicator3-1` | `libayatana-appindicator3.so.1` | Icône dans la zone de notification |
| `libudev1` | `libudev.so.1` | Clés de sécurité FIDO2 en USB |

Sur RHEL et openSUSE, la disponibilité de WebKitGTK 4.1 et d'`ayatana-appindicator` n'a pas
été vérifiée.

## Installer le paquet

=== "Debian, Ubuntu"

    ```sh
    sudo apt install ./Hirzla_2.6.1_amd64.deb
    ```

    Le `./` est nécessaire : il indique à `apt` un fichier local.

=== "Fedora et distributions rpm"

    ```sh
    sudo dnf install ./Hirzla-2.6.1-1.x86_64.rpm
    ```

    Sous openSUSE : `sudo zypper install ./Hirzla-2.6.1-1.x86_64.rpm`. Le paquet n'est pas
    signé en GPG : `rpm -K` ne signale que des empreintes, pas de signature.

Le paquet s'appelle `hirzla`. Il pose :

| Élément | Emplacement |
| --- | --- |
| Exécutables `hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host` | `/usr/bin/` |
| Manifeste des exécutables | `/usr/bin/hirzla-clients.manifest` |
| Raccourci de l'application | `/usr/share/applications/Hirzla.desktop` |

Le paquet n'exécute aucun script à l'installation, ne déclare pas l'hôte natif de l'extension
et n'installe aucun service.

Lancez **Hirzla** depuis le menu des applications, ou `hirzla-desktop` dans un terminal.
L'écran **Bienvenue dans Hirzla** s'affiche : cliquez sur **Créer mon coffre** et suivez
[Premiers pas](../utiliser/index.md).

![Écran « Un seul mot de passe à retenir » avec les boutons Créer mon coffre et J'ai déjà un coffre](../assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Écran « Un seul mot de passe à retenir » avec les boutons Créer mon coffre et J'ai déjà un coffre](../assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Le coffre est créé dans `~/.local/share/hirzla/coffre.hirzla` (ou
`$XDG_DATA_HOME/hirzla/coffre.hirzla` si cette variable est définie).

## Archive de la ligne de commande

Pour un serveur, un poste sans interface graphique ou une distribution sans paquet adapté,
`hirzla-cli-2.6.1-linux-x86_64.tar.gz` contient :

| Fichier | Rôle |
| --- | --- |
| `hirzla` | La ligne de commande |
| `hirzla-core` | Le noyau |
| `hirzla-native-host` | L'hôte natif de l'extension |
| `hirzla-clients.manifest` | Le manifeste signé des exécutables |
| `native-host-manifests/chromium.json`, `firefox.json` | Modèles de déclaration de l'hôte natif |
| `LICENSE`, `NOTICE` | Licence et mentions |

1. Décompressez l'archive dans un dossier que vous seul (ou root) pouvez modifier, par
   exemple :

    ```sh
    sudo mkdir -p /opt/hirzla
    sudo tar -xzf hirzla-cli-2.6.1-linux-x86_64.tar.gz -C /opt/hirzla --strip-components=1
    ```

2. Gardez `hirzla`, `hirzla-core`, `hirzla-native-host` et `hirzla-clients.manifest` **dans
   le même dossier** : le noyau ne démarre qu'avec son manifeste à côté de lui, et n'accepte
   que des clients situés à côté de lui.
3. Créez le coffre : `/opt/hirzla/hirzla init`. Voir [Ligne de commande](../cli/index.md).

L'archive ne contient pas l'application de poste. La glibc 2.34 reste nécessaire.

## Zone de notification

L'icône Hirzla s'affiche dans la zone de notification si le bureau en a une. GNOME n'en a pas
sans extension (par exemple « AppIndicator ») : dans ce cas, fermer la fenêtre verrouille le
coffre et arrête l'application, ce que Hirzla vous signale.

## Verrouiller la mémoire du noyau

Pour qu'aucun secret ne puisse être écrit dans le fichier d'échange, le noyau verrouille sa
mémoire quand la limite `memlock` de votre compte le permet. Relevez cette limite (par
exemple `DefaultLimitMEMLOCK=infinity` dans `/etc/systemd/user.conf`, ou une ligne `memlock`
dans `/etc/security/limits.conf`), rouvrez votre session, puis ouvrez le coffre et vérifiez :

```sh
hirzla status
```

Attendu : « Mémoire verrouillée : appliqué ». Sous Windows et macOS, la mémoire du noyau
n'est pas verrouillée (voir [Modèle de menace et limites](../securite/modele-de-menace.md)).

## Clé de sécurité FIDO2

Une clé de sécurité FIDO2 qui gère l'extension `hmac-secret` peut ouvrir le coffre
(**Réglages › Sécurité › Déverrouillage**). Selon la distribution, l'accès à une clé USB peut demander une règle
udev de la distribution ou du fabricant. La puce TPM n'est pas utilisée. Voir
[Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

## Saisie automatique

La saisie automatique dans une autre application fonctionne sous X11. Sous Wayland sans
serveur X joignable, le bouton **Saisir dans une application…** n'apparaît pas.

## Désinstaller

`sudo apt remove hirzla` ou `sudo dnf remove hirzla`. Votre coffre n'est pas supprimé : voir
[Désinstaller Hirzla](desinstaller.md).
