---
title: Hirzla herunterladen
description: "Den Passwort-Manager Hirzla 2.4.0 für Windows, macOS und Linux herunterladen: veröffentlichte Dateien, unterstützte Architekturen, Überprüfung."
---

# Hirzla herunterladen

Hirzla laden Sie von der Release-Seite des GitHub-Repositorys herunter, ohne Konto und ohne
Registrierung. Die aktuelle Version ist **2.4.0**, veröffentlicht am 23. Dezember 2026. Wählen Sie
die Datei für Ihr System, überprüfen Sie sie und folgen Sie dann der passenden
Installationsseite.

[Seite der neuesten Version öffnen](https://github.com/Phdhebde/Hirzla/releases/latest){ .md-button .md-button--primary }

## Die Datei auswählen { #choisir-le-fichier }

| System | Datei | Architektur | Installation |
| --- | --- | --- | --- |
| Windows 10 und 11 | `Hirzla_2.4.0_x64_fr-FR.msi` | x64 | [Windows](windows.md) |
| macOS 11 und neuer | `Hirzla_2.4.0_aarch64.pkg` | Apple Silicon (M1 und neuer) | [macOS](macos.md) |
| Debian, Ubuntu | `Hirzla_2.4.0_amd64.deb` | x86-64 | [Linux](linux.md) |
| Fedora und andere rpm-Distributionen | `Hirzla-2.4.0-1.x86_64.rpm` | x86-64 | [Linux](linux.md) |
| Linux, nur Kommandozeile | `hirzla-cli-2.4.0-linux-x86_64.tar.gz` | x86-64 | [Linux](linux.md#archive-de-la-ligne-de-commande) |
| Erweiterung für Firefox und Chromium | `hirzla-extension-2.4.0.zip` | alle | [Erweiterung](extension.md) |
| Server `hirzlad` | `hirzlad-2.4.0-linux-x86_64.tar.gz` | Linux x86-64 | [Administrieren](../administrer/installer.md) |

!!! warning "Einschränkung"
    Es gibt weder ein AppImage noch eine Version für Intel-Macs, keine Version für Windows ARM64
    und kein Paket für Linux ARM. Die Apps für Android und iOS gehören nicht zu den
    veröffentlichten Dateien (siehe [Hirzla auf dem Smartphone](telephones.md)).

Unter macOS lässt sich Hirzla auch über Homebrew installieren: siehe
[macOS](macos.md#avec-homebrew).

## Die weiteren Dateien der Version { #les-autres-fichiers-de-la-version }

Jede Version veröffentlicht außerdem Dateien, mit denen sie sich überprüfen lässt:

| Datei | Zweck |
| --- | --- |
| `SHA256SUMS` | SHA-256-Prüfsumme jeder anderen Datei der Version |
| `hirzla-clients-windows-x86_64.manifest`, `-macos-aarch64`, `-linux-x86_64` | Manifest der ausführbaren Dateien, signiert mit dem Herausgeberschlüssel von Hirzla. Eine Kopie wird mit Hirzla installiert, und der Kern verweigert den Start, wenn sie nicht übereinstimmt |
| `*.cdx.json` (16 Dateien) | CycloneDX-Stücklisten: die Liste der Komponenten jeder ausführbaren Datei |

Den Dateien liegt außerdem eine Sigstore-Provenienzbestätigung bei; sie ist auf GitHub einsehbar
(siehe [Einen Download überprüfen](../securite/verifier.md)).

## Die heruntergeladene Datei überprüfen { #verifier-le-fichier-telecharge }

Überprüfen Sie vor der Installation mindestens die Prüfsumme. Laden Sie `SHA256SUMS` in denselben
Ordner wie Ihre Datei herunter, dann:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    Die Zeile Ihrer Datei muss mit `OK` enden.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.4.0_aarch64.pkg
    grep Hirzla_2.4.0_aarch64.pkg SHA256SUMS
    ```

    Beide Prüfsummen müssen identisch sein.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.4.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String Hirzla_2.4.0_x64_fr-FR.msi .\SHA256SUMS
    ```

    Beide Prüfsummen müssen identisch sein (PowerShell zeigt sie in Großbuchstaben an).

!!! warning "Einschränkung"
    Seit 1.1.0 liegt `SHA256SUMS` keine GPG-Signatur (`SHA256SUMS.asc`) mehr bei, und der
    GPG-Auslieferungsschlüssel ist nicht veröffentlicht. Die Prüfsumme belegt, dass die Datei
    nicht beschädigt wurde; wenn Sie weiter gehen möchten (Sigstore-Provenienz, signiertes
    Manifest, reproduzierbarer Build), folgen Sie [Einen Download überprüfen](../securite/verifier.md).

## Was die Installation enthält { #ce-que-contient-linstallation }

Die Installationsprogramme (MSI, `.pkg`, deb, rpm) legen vier ausführbare Dateien und das
Manifest ab:

| Ausführbare Datei | Zweck |
| --- | --- |
| `hirzla-desktop` | Die Desktop-Anwendung |
| `hirzla-core` | Der Kern, der einzige Prozess, der die Schlüssel hält; die Anwendung startet ihn |
| `hirzla` | Die Kommandozeile |
| `hirzla-native-host` | Das Bindeglied zwischen der Browsererweiterung und dem Kern |
| `hirzla-clients.manifest` | Die signierte Liste dieser ausführbaren Dateien, die der Kern überprüft |

Das Archiv der Kommandozeile enthält dieselben Dateien, außer `hirzla-desktop`. Halten Sie diese
Dateien zusammen: Der Kern akzeptiert nur Clients, die neben ihm liegen.

## Und dann { #et-ensuite }

1. Installieren Sie Hirzla: [Windows](windows.md), [macOS](macos.md) oder [Linux](linux.md).
2. Legen Sie Ihren Tresor an: [Erste Schritte](../utiliser/index.md).
3. Fügen Sie bei Bedarf die [Browsererweiterung](extension.md) hinzu.
