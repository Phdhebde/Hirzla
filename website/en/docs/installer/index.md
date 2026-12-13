---
title: Download Hirzla
description: "Download the Hirzla 2.3.0 password manager for Windows, macOS and Linux: published files, supported architectures, verification."
---

# Download Hirzla

Hirzla is downloaded from the releases page of the GitHub repository, with no account or
sign-up. The current version is **2.3.0**, released on 13 December 2026. Choose the file for
your system, verify it, then follow the corresponding installation page.

[Open the latest release page](https://github.com/Phdhebde/Hirzla/releases/latest){ .md-button .md-button--primary }

## Choose the file { #choisir-le-fichier }

| System | File | Architecture | Installation |
| --- | --- | --- | --- |
| Windows 10 and 11 | `Hirzla_2.3.0_x64_fr-FR.msi` | x64 | [Windows](windows.md) |
| macOS 11 and later | `Hirzla_2.3.0_aarch64.pkg` | Apple Silicon (M1 and later) | [macOS](macos.md) |
| Debian, Ubuntu | `Hirzla_2.3.0_amd64.deb` | x86-64 | [Linux](linux.md) |
| Fedora and other rpm-based distributions | `Hirzla-2.3.0-1.x86_64.rpm` | x86-64 | [Linux](linux.md) |
| Linux, command line only | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | x86-64 | [Linux](linux.md#archive-de-la-ligne-de-commande) |
| Firefox and Chromium extension | `hirzla-extension-2.3.0.zip` | all | [Extension](extension.md) |
| `hirzlad` server | `hirzlad-2.3.0-linux-x86_64.tar.gz` | Linux x86-64 | [Administer](../administrer/installer.md) |

!!! warning "Limitation"
    There is no AppImage, no version for Intel Macs, no Windows ARM64 version and no Linux
    ARM package. The Android and iOS apps are not part of the published files (see
    [Hirzla on a phone](telephones.md)).

On macOS, Hirzla can also be installed with Homebrew: see [macOS](macos.md#avec-homebrew).

## The other files in the release { #les-autres-fichiers-de-la-version }

Each release also publishes files used to verify it:

| File | Purpose |
| --- | --- |
| `SHA256SUMS` | SHA-256 checksum of every other file in the release |
| `hirzla-clients-windows-x86_64.manifest`, `-macos-aarch64`, `-linux-x86_64` | Executables manifest, signed with the Hirzla publisher key. A copy is installed with Hirzla, and the core refuses to start if it does not match |
| `*.cdx.json` (16 files) | CycloneDX bills of materials: the list of components in each executable |

A Sigstore provenance attestation also accompanies the files; it can be viewed on GitHub
(see [Verify a download](../securite/verifier.md)).

## Verify the downloaded file { #verifier-le-fichier-telecharge }

At the very least, verify the checksum before installing. Download `SHA256SUMS` into the same
folder as your file, then:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    The line for your file must end with `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.3.0_aarch64.pkg
    grep Hirzla_2.3.0_aarch64.pkg SHA256SUMS
    ```

    The two checksums must be identical.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.3.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String Hirzla_2.3.0_x64_fr-FR.msi .\SHA256SUMS
    ```

    The two checksums must be identical (PowerShell displays them in upper case).

!!! warning "Limitation"
    Since 1.1.0, `SHA256SUMS` is no longer accompanied by a GPG signature
    (`SHA256SUMS.asc`), and the release GPG key has not been published. The checksum proves
    that the file has not been damaged; to go further (Sigstore provenance, signed manifest,
    reproducible build), follow [Verify a download](../securite/verifier.md).

## What the installation contains { #ce-que-contient-linstallation }

The installers (MSI, `.pkg`, deb, rpm) install four executables and the manifest:

| Executable | Purpose |
| --- | --- |
| `hirzla-desktop` | The desktop application |
| `hirzla-core` | The core, the only process that holds the keys; the application starts it |
| `hirzla` | The command line |
| `hirzla-native-host` | The relay between the browser extension and the core |
| `hirzla-clients.manifest` | The signed list of these executables, which the core verifies |

The command-line archive contains the same files, except `hirzla-desktop`. Keep these files
together: the core only accepts clients located next to it.

## Next steps { #et-ensuite }

1. Install Hirzla: [Windows](windows.md), [macOS](macos.md) or [Linux](linux.md).
2. Create your vault: [Getting started](../utiliser/index.md).
3. If you wish, add the [browser extension](extension.md).
