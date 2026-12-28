---
title: Systèmes pris en charge
description: "Systèmes et navigateurs pris en charge par le gestionnaire de mots de passe Hirzla 2.3.0 : Windows x64, macOS Apple Silicon, Linux x86-64, Firefox et Chromium."
---

# Systèmes pris en charge

Hirzla 2.3.0 s'installe sous **Windows 10 et 11 (x64)**, **macOS 11 et suivants sur Apple
Silicon** et **Linux x86-64** (glibc 2.34 ou plus récente). L'extension fonctionne avec
**Firefox 128** et les navigateurs **Chromium 121** et plus récents. Le serveur `hirzlad`
tourne sous Linux x86-64.

## Postes

| Système | Version minimale | Architecture | Fichier publié |
| --- | --- | --- | --- |
| Windows | Windows 10, Windows 11 | x64 seulement (pas d'ARM64) | `Hirzla_2.3.0_x64_fr-FR.msi` |
| macOS | macOS 11 Big Sur | Apple Silicon seulement (pas de Mac Intel) | `Hirzla_2.3.0_aarch64.pkg` |
| Linux, paquet deb | glibc 2.34 ou plus, WebKitGTK 4.1 (en pratique Ubuntu 22.04, Debian 12 et suivantes) | x86-64 seulement | `Hirzla_2.3.0_amd64.deb` |
| Linux, paquet rpm | glibc 2.34 ou plus, WebKitGTK 4.1, `libayatana-appindicator3` | x86-64 seulement | `Hirzla-2.3.0-1.x86_64.rpm` |
| Linux, ligne de commande seule | glibc 2.34 ou plus | x86-64 seulement | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` |

!!! warning "Limite"
    Il n'existe ni AppImage, ni paquet pour Linux ARM, ni application pour Mac Intel, ni
    archive de la ligne de commande seule pour Windows ou macOS. Sur RHEL et openSUSE, la
    disponibilité de WebKitGTK 4.1 et d'`ayatana-appindicator` n'a pas été vérifiée.

## Navigateurs

| Navigateur | Version minimale | Remarque |
| --- | --- | --- |
| Firefox | 128 | Chargé comme module temporaire : à recharger après chaque redémarrage |
| Chrome, Chromium, Edge, Brave | 121 | Chargée en mode développeur |

Les navigateurs installés en Snap ou en Flatpak sont isolés : Chromium ne peut pas y lancer
l'hôte natif, et Firefox en Snap n'y parvient que selon les versions. Préférez un navigateur
installé par le paquet du système. Voir [Extension de navigateur](../installer/extension.md).

## Fonctions qui dépendent du système

| Fonction | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Windows Hello | Oui (à autoriser) | | |
| Touch ID | | Oui (à autoriser) | |
| Clé de sécurité FIDO2 | Oui | Oui | Oui (paquet `libudev`) |
| Coffre lié au poste | | Oui, en ligne de commande | |
| Puce TPM | Non | | Non |
| Saisie automatique dans une application | Oui | Prochaine version | Sous X11 seulement, pas sous Wayland pur |
| Zone de notification | Oui | Oui | Selon le bureau (GNOME demande une extension) |
| Mémoire du noyau verrouillée (hors fichier d'échange) | Non | Non | Oui, si la limite `memlock` du compte le permet |
| Verrouillage à la mise en veille | Oui | Oui | Seulement quand l'application tourne |

Voir [Verrouiller et déverrouiller](../utiliser/deverrouillage.md) et
[Modèle de menace et limites](../securite/modele-de-menace.md).

## Serveur

| Élément | Prise en charge |
| --- | --- |
| `hirzlad` et `hirzla-audit-verify` | Linux x86-64, archive `hirzlad-2.3.0-linux-x86_64.tar.gz` |
| Autres systèmes | Aucun fichier publié |

Voir [Vue d'ensemble et prérequis](../administrer/index.md).

## Téléphones

!!! note "En développement"
    Hors des fichiers publiés : les applications Android (Android 14 ou plus, arm64) et iOS
    (iOS 18 ou plus) existent dans le code, mais ne sont ni sur les boutiques ni dans les
    versions publiées. Voir [Hirzla sur un téléphone](../installer/telephones.md).

## Réseau

Aucun système n'a besoin d'Internet. En mode Self, Hirzla n'ouvre aucune connexion. En mode
Serveur, il ne se connecte qu'au serveur que vous avez rattaché (port 7443 par défaut côté
poste). L'installeur Windows ne télécharge rien, pas même WebView2. La recherche des nouvelles versions de l'application de bureau, désactivée
par défaut, ne contacte sa source (GitHub ou un miroir interne) que si vous l'activez.
