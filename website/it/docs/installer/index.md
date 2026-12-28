---
title: Scaricare Hirzla
description: "Scaricare il gestore di password Hirzla 2.4.0 per Windows, macOS e Linux: file pubblicati, architetture supportate, verifica."
---

# Scaricare Hirzla

Hirzla si scarica dalla pagina delle versioni del repository GitHub, senza account né
registrazione. La versione attuale è la **2.4.0**, pubblicata il 23 dicembre 2026. Scelga il
file per il Suo sistema, lo verifichi, poi segua la pagina di installazione corrispondente.

[Aprire la pagina dell'ultima versione](https://github.com/Phdhebde/Hirzla/releases/latest){ .md-button .md-button--primary }

## Scegliere il file { #choisir-le-fichier }

| Sistema | File | Architettura | Installazione |
| --- | --- | --- | --- |
| Windows 10 e 11 | `Hirzla_2.4.0_x64_fr-FR.msi` | x64 | [Windows](windows.md) |
| macOS 11 e successivi | `Hirzla_2.4.0_aarch64.pkg` | Apple Silicon (M1 e successivi) | [macOS](macos.md) |
| Debian, Ubuntu | `Hirzla_2.4.0_amd64.deb` | x86-64 | [Linux](linux.md) |
| Fedora e altre distribuzioni rpm | `Hirzla-2.4.0-1.x86_64.rpm` | x86-64 | [Linux](linux.md) |
| Linux, solo riga di comando | `hirzla-cli-2.4.0-linux-x86_64.tar.gz` | x86-64 | [Linux](linux.md#archive-de-la-ligne-de-commande) |
| Estensione Firefox e Chromium | `hirzla-extension-2.4.0.zip` | tutte | [Estensione](extension.md) |
| Server `hirzlad` | `hirzlad-2.4.0-linux-x86_64.tar.gz` | Linux x86-64 | [Amministrare](../administrer/installer.md) |

!!! warning "Limitazione"
    Non esistono né AppImage, né una versione per Mac Intel, né una versione Windows ARM64, né
    pacchetti Linux ARM. Le app Android e iOS non fanno parte dei file pubblicati (vedere
    [Hirzla su un telefono](telephones.md)).

Su macOS, Hirzla si installa anche tramite Homebrew: vedere [macOS](macos.md#avec-homebrew).

## Gli altri file della versione { #les-autres-fichiers-de-la-version }

Ogni versione pubblica anche file che servono a verificarla:

| File | Ruolo |
| --- | --- |
| `SHA256SUMS` | Checksum SHA-256 di ciascun altro file della versione |
| `hirzla-clients-windows-x86_64.manifest`, `-macos-aarch64`, `-linux-x86_64` | Manifesto degli eseguibili, firmato con la chiave dell'editore di Hirzla. Una copia viene installata con Hirzla, e il nucleo si rifiuta di avviarsi se non corrisponde |
| `*.cdx.json` (16 file) | Distinte base CycloneDX: l'elenco dei componenti di ciascun eseguibile |

I file sono accompagnati anche da un'attestazione di provenienza Sigstore, consultabile su
GitHub (vedere [Verificare un download](../securite/verifier.md)).

## Verificare il file scaricato { #verifier-le-fichier-telecharge }

Verifichi almeno il checksum prima di installare. Scarichi `SHA256SUMS` nella stessa cartella
del Suo file, poi:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    La riga del Suo file deve terminare con `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.4.0_aarch64.pkg
    grep Hirzla_2.4.0_aarch64.pkg SHA256SUMS
    ```

    I due checksum devono essere identici.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.4.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String Hirzla_2.4.0_x64_fr-FR.msi .\SHA256SUMS
    ```

    I due checksum devono essere identici (PowerShell li mostra in maiuscolo).

!!! warning "Limitazione"
    Dalla 1.1.0, `SHA256SUMS` non è più accompagnato da una firma GPG (`SHA256SUMS.asc`), e la
    chiave GPG di rilascio non è pubblicata. Il checksum dimostra che il file non è stato
    danneggiato; per andare oltre (provenienza Sigstore, manifesto firmato, compilazione
    riproducibile), segua [Verificare un download](../securite/verifier.md).

## Che cosa contiene l'installazione { #ce-que-contient-linstallation }

I programmi di installazione (MSI, `.pkg`, deb, rpm) installano quattro eseguibili e il
manifesto:

| Eseguibile | Ruolo |
| --- | --- |
| `hirzla-desktop` | L'applicazione desktop |
| `hirzla-core` | Il nucleo, unico processo che detiene le chiavi; l'applicazione lo avvia |
| `hirzla` | La riga di comando |
| `hirzla-native-host` | Il relay tra l'estensione del browser e il nucleo |
| `hirzla-clients.manifest` | L'elenco firmato di questi eseguibili, che il nucleo verifica |

L'archivio della riga di comando contiene gli stessi file, tranne `hirzla-desktop`. Tenga
questi file insieme: il nucleo accetta solo client che si trovano accanto a lui.

## E poi { #et-ensuite }

1. Installi Hirzla: [Windows](windows.md), [macOS](macos.md) o [Linux](linux.md).
2. Crei la Sua cassaforte: [Primi passi](../utiliser/index.md).
3. Aggiunga, se lo desidera, l'[estensione del browser](extension.md).
