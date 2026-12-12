---
title: Install Hirzla on Windows
description: "Install the Hirzla password manager on Windows 10 and 11 (x64) with the MSI: SmartScreen warning, offline WebView2, first launch."
---

# Install Hirzla on Windows

Hirzla installs on Windows 10 and Windows 11, on x64 processors, with the
`Hirzla_2.2.0_x64_fr-FR.msi` file. The installer is not signed with an Authenticode
certificate: Windows SmartScreen therefore displays a warning, which you can get past after
verifying the file.

## Before you start { #avant-de-commencer }

- Download the MSI and `SHA256SUMS`, then verify the checksum
  ([Download](index.md#verifier-le-fichier-telecharge)).
- You need administrator rights on the workstation.
- Windows ARM64 is not supported.

## Install { #installer }

1. Double-click `Hirzla_2.2.0_x64_fr-FR.msi`.
2. Windows displays “Windows protected your PC”. Click **More info**, check that the file
   name is the one whose checksum you verified, then click **Run anyway**.
3. Follow the installer. Hirzla installs in `C:\Program Files\Hirzla\` and appears in the
   Start menu.
4. Launch **Hirzla** from the Start menu.

!!! warning "Limitation"
    The MSI is not Authenticode-signed: the project has not yet obtained a certificate
    (ADR 0063). Hirzla verifies its own executables: at startup, the core checks the manifest
    signed with the publisher key, and each client checks the core. A replaced executable is
    refused.

## WebView2 { #webview2 }

The application uses Microsoft's WebView2 engine. It is part of Windows 11 and of up-to-date
Windows 10. The installer neither downloads nor bundles it.

On an isolated workstation that does not have it, first deploy the standalone (offline)
**WebView2 Runtime** using your usual tools, then install Hirzla. Without WebView2, the
application does not open; the `hirzla` command line still works.

## First launch { #premier-lancement }

The application starts the core, then displays the **Bienvenue dans Hirzla** (*Welcome to
Hirzla*) screen. Click **Créer mon coffre** (*Create my vault*) and choose your master
password. The vault is created in `%APPDATA%\Hirzla\coffre.hirzla`.

![“Bienvenue dans Hirzla” (Welcome to Hirzla) screen on first launch, with the “Créer mon coffre” (Create my vault) button](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Bienvenue dans Hirzla” (Welcome to Hirzla) screen on first launch, with the “Créer mon coffre” (Create my vault) button](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

What comes next is described in [Getting started](../utiliser/index.md).

## Windows Hello and security key { #windows-hello-et-cle-de-securite }

Once the vault has been created, you can unlock it with Windows Hello or a FIDO2 security key
(**Réglages › Sécurité › Déverrouillage** (*Settings › Security › Unlocking*)). Windows Hello
relies on classical cryptography: it is disabled by default and can be enabled after a
warning. The TPM chip is not used. See [Lock and unlock](../utiliser/deverrouillage.md).

## Command line { #ligne-de-commande }

`hirzla.exe` is installed in `C:\Program Files\Hirzla\`. Nothing in the installer's
configuration adds this folder to the `PATH`: call the command by its full path, or add the
folder yourself. See [Command line](../cli/index.md).

## Browser extension { #extension-de-navigateur }

The MSI does not register the extension's native host: this step is manual, using a registry
key. See [Browser extension](extension.md).

## Uninstall { #desinstaller }

See [Uninstall Hirzla](desinstaller.md). Your vault is not deleted when you uninstall.
