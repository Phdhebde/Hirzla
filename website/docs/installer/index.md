---
title: Télécharger Hirzla
description: "Télécharger le gestionnaire de mots de passe Hirzla 2.3.0 pour Windows, macOS et Linux : fichiers publiés, architectures prises en charge, vérification."
---

# Télécharger Hirzla

Hirzla se télécharge depuis la page des versions du dépôt GitHub, sans compte ni
inscription. La version actuelle est la **2.3.0**, publiée le 13 décembre 2026. Choisissez le
fichier de votre système, vérifiez-le, puis suivez la page d'installation correspondante.

[Ouvrir la page de la dernière version](https://github.com/Phdhebde/Hirzla/releases/latest){ .md-button .md-button--primary }

## Choisir le fichier

| Système | Fichier | Architecture | Installation |
| --- | --- | --- | --- |
| Windows 10 et 11 | `Hirzla_2.3.0_x64_fr-FR.msi` | x64 | [Windows](windows.md) |
| macOS 11 et suivants | `Hirzla_2.3.0_aarch64.pkg` | Apple Silicon (M1 et suivants) | [macOS](macos.md) |
| Debian, Ubuntu | `Hirzla_2.3.0_amd64.deb` | x86-64 | [Linux](linux.md) |
| Fedora et autres distributions rpm | `Hirzla-2.3.0-1.x86_64.rpm` | x86-64 | [Linux](linux.md) |
| Linux, ligne de commande seule | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | x86-64 | [Linux](linux.md#archive-de-la-ligne-de-commande) |
| Extension Firefox et Chromium | `hirzla-extension-2.3.0.zip` | toutes | [Extension](extension.md) |
| Serveur `hirzlad` | `hirzlad-2.3.0-linux-x86_64.tar.gz` | Linux x86-64 | [Administrer](../administrer/installer.md) |

!!! warning "Limite"
    Il n'existe ni AppImage, ni version pour Mac Intel, ni version Windows ARM64, ni paquet
    Linux ARM. Les applications Android et iOS ne font pas partie des fichiers publiés (voir
    [Hirzla sur un téléphone](telephones.md)).

Sous macOS, Hirzla s'installe aussi par Homebrew : voir [macOS](macos.md#avec-homebrew).

## Les autres fichiers de la version

Chaque version publie aussi des fichiers qui servent à la vérifier :

| Fichier | Rôle |
| --- | --- |
| `SHA256SUMS` | Empreinte SHA-256 de chaque autre fichier de la version |
| `hirzla-clients-windows-x86_64.manifest`, `-macos-aarch64`, `-linux-x86_64` | Manifeste des exécutables, signé par la clé d'éditeur de Hirzla. Une copie est installée avec Hirzla, et le noyau refuse de démarrer si elle ne correspond pas |
| `*.cdx.json` (16 fichiers) | Nomenclatures CycloneDX : la liste des composants de chaque exécutable |

Une attestation de provenance Sigstore accompagne aussi les fichiers ; elle se consulte sur
GitHub (voir [Vérifier un téléchargement](../securite/verifier.md)).

## Vérifier le fichier téléchargé

Vérifiez au moins l'empreinte avant d'installer. Téléchargez `SHA256SUMS` dans le même
dossier que votre fichier, puis :

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    La ligne de votre fichier doit se terminer par `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.3.0_aarch64.pkg
    grep Hirzla_2.3.0_aarch64.pkg SHA256SUMS
    ```

    Les deux empreintes doivent être identiques.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.3.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String Hirzla_2.3.0_x64_fr-FR.msi .\SHA256SUMS
    ```

    Les deux empreintes doivent être identiques (PowerShell les affiche en majuscules).

!!! warning "Limite"
    Depuis la 1.1.0, `SHA256SUMS` n'est plus accompagné d'une signature GPG
    (`SHA256SUMS.asc`), et la clé GPG de livraison n'est pas publiée. L'empreinte prouve que
    le fichier n'a pas été abîmé ; pour aller plus loin (provenance Sigstore, manifeste
    signé, compilation reproductible), suivez [Vérifier un téléchargement](../securite/verifier.md).

## Ce que contient l'installation

Les installeurs (MSI, `.pkg`, deb, rpm) posent quatre exécutables et le manifeste :

| Exécutable | Rôle |
| --- | --- |
| `hirzla-desktop` | L'application de poste |
| `hirzla-core` | Le noyau, seul processus qui détient les clés ; l'application le démarre |
| `hirzla` | La ligne de commande |
| `hirzla-native-host` | Le relais entre l'extension de navigateur et le noyau |
| `hirzla-clients.manifest` | La liste signée de ces exécutables, que le noyau vérifie |

L'archive de la ligne de commande contient les mêmes fichiers, sauf `hirzla-desktop`.
Gardez ces fichiers ensemble : le noyau n'accepte que des clients situés à côté de lui.

## Et ensuite

1. Installez Hirzla : [Windows](windows.md), [macOS](macos.md) ou [Linux](linux.md).
2. Créez votre coffre : [Premiers pas](../utiliser/index.md).
3. Ajoutez, si vous le souhaitez, l'[extension de navigateur](extension.md).
