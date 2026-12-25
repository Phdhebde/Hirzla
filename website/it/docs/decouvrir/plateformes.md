---
title: Sistemi supportati
description: "Sistemi e browser supportati dal gestore di password Hirzla 2.3.0: Windows x64, macOS Apple Silicon, Linux x86-64, Firefox e Chromium."
---

# Sistemi supportati

Hirzla 2.3.0 si installa su **Windows 10 e 11 (x64)**, **macOS 11 e successivi su Apple
Silicon** e **Linux x86-64** (glibc 2.34 o più recente). L'estensione funziona con
**Firefox 128** e con i browser **Chromium 121** e più recenti. Il server `hirzlad` gira su
Linux x86-64.

## Postazioni { #postes }

| Sistema | Versione minima | Architettura | File pubblicato |
| --- | --- | --- | --- |
| Windows | Windows 10, Windows 11 | Solo x64 (niente ARM64) | `Hirzla_2.3.0_x64_fr-FR.msi` |
| macOS | macOS 11 Big Sur | Solo Apple Silicon (niente Mac Intel) | `Hirzla_2.3.0_aarch64.pkg` |
| Linux, pacchetto deb | glibc 2.34 o superiore, WebKitGTK 4.1 (in pratica Ubuntu 22.04, Debian 12 e successive) | Solo x86-64 | `Hirzla_2.3.0_amd64.deb` |
| Linux, pacchetto rpm | glibc 2.34 o superiore, WebKitGTK 4.1, `libayatana-appindicator3` | Solo x86-64 | `Hirzla-2.3.0-1.x86_64.rpm` |
| Linux, solo riga di comando | glibc 2.34 o superiore | Solo x86-64 | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` |

!!! warning "Limitazione"
    Non esistono né AppImage, né pacchetti per Linux ARM, né un'applicazione per Mac Intel, né
    un archivio della sola riga di comando per Windows o macOS. Su RHEL e openSUSE, la
    disponibilità di WebKitGTK 4.1 e di `ayatana-appindicator` non è stata verificata.

## Browser { #navigateurs }

| Browser | Versione minima | Nota |
| --- | --- | --- |
| Firefox | 128 | Caricata come componente aggiuntivo temporaneo: da ricaricare dopo ogni riavvio |
| Chrome, Chromium, Edge, Brave | 121 | Caricata in modalità sviluppatore |

I browser installati tramite Snap o Flatpak sono isolati: Chromium non riesce ad avviarvi
l'host nativo, e Firefox in Snap ci riesce solo in alcune versioni. Preferisca un browser
installato con il pacchetto del sistema. Vedere [Estensione del browser](../installer/extension.md).

## Funzioni che dipendono dal sistema { #fonctions-qui-dependent-du-systeme }

| Funzione | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Windows Hello | Sì (da autorizzare) | | |
| Touch ID | | Sì (da autorizzare) | |
| Chiave di sicurezza FIDO2 | Sì | Sì | Sì (pacchetto `libudev`) |
| Cassaforte legata alla postazione | | Sì, da riga di comando | |
| Chip TPM | No | | No |
| Digitazione automatica in un'applicazione | Sì | Prossima versione | Solo su X11, non su Wayland puro |
| Area di notifica | Sì | Sì | Dipende dal desktop (GNOME richiede un'estensione) |
| Memoria del nucleo bloccata (esclusa dal file di paging) | No | No | Sì, se il limite `memlock` dell'account lo consente |
| Blocco alla sospensione | Sì | Sì | Solo quando l'applicazione è in esecuzione |

Vedere [Bloccare e sbloccare](../utiliser/deverrouillage.md) e
[Modello di minaccia e limiti](../securite/modele-de-menace.md).

## Server { #serveur }

| Elemento | Supporto |
| --- | --- |
| `hirzlad` e `hirzla-audit-verify` | Linux x86-64, archivio `hirzlad-2.3.0-linux-x86_64.tar.gz` |
| Altri sistemi | Nessun file pubblicato |

Vedere [Panoramica e prerequisiti](../administrer/index.md).

## Telefoni { #telephones }

!!! note "In sviluppo"
    Esclusi dai file pubblicati: le app Android (Android 14 o superiore, arm64) e iOS
    (iOS 18 o superiore) esistono nel codice, ma non sono né negli store né nelle versioni
    pubblicate. Vedere [Hirzla su un telefono](../installer/telephones.md).

## Rete { #reseau }

Nessun sistema ha bisogno di Internet. In modalità Self, Hirzla non apre alcuna connessione. In
modalità Server, si connette solo al server che Lei ha collegato (porta 7443 per impostazione
predefinita lato postazione). Il programma di installazione per Windows non scarica nulla,
nemmeno WebView2. La ricerca delle nuove versioni dell'applicazione desktop, disattivata per
impostazione predefinita, contatta la sua fonte (GitHub o un mirror interno) solo se Lei la
attiva.
