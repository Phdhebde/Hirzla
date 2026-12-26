---
title: Unterstützte Systeme
description: "Vom Passwort-Manager Hirzla 2.3.0 unterstützte Systeme und Browser: Windows x64, macOS Apple Silicon, Linux x86-64, Firefox und Chromium."
---

# Unterstützte Systeme

Hirzla 2.3.0 lässt sich unter **Windows 10 und 11 (x64)**, **macOS 11 und neuer auf Apple
Silicon** und **Linux x86-64** (glibc 2.34 oder neuer) installieren. Die Erweiterung funktioniert
mit **Firefox 128** und **Chromium-Browsern ab Version 121**. Der Server `hirzlad` läuft unter
Linux x86-64.

## Rechner { #postes }

| System | Mindestversion | Architektur | Veröffentlichte Datei |
| --- | --- | --- | --- |
| Windows | Windows 10, Windows 11 | nur x64 (kein ARM64) | `Hirzla_2.3.0_x64_fr-FR.msi` |
| macOS | macOS 11 Big Sur | nur Apple Silicon (kein Intel-Mac) | `Hirzla_2.3.0_aarch64.pkg` |
| Linux, deb-Paket | glibc 2.34 oder neuer, WebKitGTK 4.1 (in der Praxis Ubuntu 22.04, Debian 12 und neuer) | nur x86-64 | `Hirzla_2.3.0_amd64.deb` |
| Linux, rpm-Paket | glibc 2.34 oder neuer, WebKitGTK 4.1, `libayatana-appindicator3` | nur x86-64 | `Hirzla-2.3.0-1.x86_64.rpm` |
| Linux, nur Kommandozeile | glibc 2.34 oder neuer | nur x86-64 | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` |

!!! warning "Einschränkung"
    Es gibt weder ein AppImage noch ein Paket für Linux ARM, keine Anwendung für Intel-Macs und
    kein reines Kommandozeilenarchiv für Windows oder macOS. Unter RHEL und openSUSE wurde die
    Verfügbarkeit von WebKitGTK 4.1 und `ayatana-appindicator` nicht überprüft.

## Browser { #navigateurs }

| Browser | Mindestversion | Anmerkung |
| --- | --- | --- |
| Firefox | 128 | Als temporäres Add-on geladen: nach jedem Neustart neu laden |
| Chrome, Chromium, Edge, Brave | 121 | Im Entwicklermodus geladen |

Als Snap oder Flatpak installierte Browser sind isoliert: Chromium kann dort den nativen Host
nicht starten, und Firefox als Snap gelingt es nur je nach Version. Bevorzugen Sie einen Browser,
der über das Paketsystem der Distribution installiert ist. Siehe
[Browsererweiterung](../installer/extension.md).

## Systemabhängige Funktionen { #fonctions-qui-dependent-du-systeme }

| Funktion | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Windows Hello | Ja (zu erlauben) | | |
| Touch ID | | Ja (zu erlauben) | |
| FIDO2-Sicherheitsschlüssel | Ja | Ja | Ja (Paket `libudev`) |
| An den Rechner gebundener Tresor | | Ja, über die Kommandozeile | |
| TPM-Chip | Nein | | Nein |
| Auto-Type in einer Anwendung | Ja | Nächste Version | Nur unter X11, nicht unter reinem Wayland |
| Infobereich | Ja | Ja | Je nach Desktop (GNOME benötigt eine Erweiterung) |
| Gesperrter Speicher des Kerns (nicht in der Auslagerungsdatei) | Nein | Nein | Ja, sofern das `memlock`-Limit des Kontos es erlaubt |
| Sperren beim Ruhezustand | Ja | Ja | Nur wenn die Anwendung läuft |

Siehe [Sperren und entsperren](../utiliser/deverrouillage.md) und
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).

## Server { #serveur }

| Element | Unterstützung |
| --- | --- |
| `hirzlad` und `hirzla-audit-verify` | Linux x86-64, Archiv `hirzlad-2.3.0-linux-x86_64.tar.gz` |
| Andere Systeme | Keine veröffentlichte Datei |

Siehe [Überblick und Voraussetzungen](../administrer/index.md).

## Smartphones { #telephones }

!!! note "In Entwicklung"
    Nicht Teil der veröffentlichten Dateien: Die Apps für Android (Android 14 oder neuer, arm64)
    und iOS (iOS 18 oder neuer) existieren im Code, sind aber weder in den Stores noch in den
    veröffentlichten Versionen. Siehe [Hirzla auf dem Smartphone](../installer/telephones.md).

## Netzwerk { #reseau }

Kein System benötigt Internet. Im Self-Modus öffnet Hirzla keine Verbindung. Im Server-Modus
verbindet es sich nur mit dem Server, den Sie verbunden haben (standardmäßig Port 7443 auf
Seiten des Rechners). Das Windows-Installationsprogramm lädt nichts herunter, nicht einmal
WebView2. Die Suche nach neuen Versionen der Desktop-Anwendung, standardmäßig deaktiviert,
kontaktiert ihre Quelle (GitHub oder ein interner Spiegel) nur, wenn Sie sie aktivieren.
