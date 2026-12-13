---
title: Install Hirzla on macOS
description: "Install the Hirzla password manager on an Apple Silicon Mac (macOS 11 and later): .pkg package, Gatekeeper warning, Homebrew."
---

# Install Hirzla on macOS

Hirzla installs on an **Apple Silicon** Mac (M1 and later) running macOS 11 or later, with the
`Hirzla_2.2.0_aarch64.pkg` package or with Homebrew. The package is not signed with an Apple
Developer account: Gatekeeper therefore refuses to open it on the first attempt, and you have
to allow it in System Settings.

!!! warning "Limitation"
    Macs with Intel processors are not supported: no published file targets them. There is
    also no disk image (`.dmg`): only the `.pkg` package installs Hirzla correctly.

## With the `.pkg` package { #avec-le-paquet-pkg }

1. Download `Hirzla_2.2.0_aarch64.pkg` and `SHA256SUMS`, then verify the checksum
   ([Download](index.md#verifier-le-fichier-telecharge)).
2. Double-click the package. macOS says that it cannot verify the developer. Click **OK**,
   not **Move to Trash**.
3. Open **System Settings › Privacy & Security**. In the **Security** section, next to the
   message naming the Hirzla package, click **Open Anyway**, then confirm with your session
   password.
4. Open the package again and follow the installer. The administrator password is requested.
5. Launch **Hirzla** from the Applications folder or Launchpad. If macOS asks for the same
   permission on first launch, repeat step 3 for the application.

On recent versions of macOS, right-click › **Open** is no longer enough to get past the
warning: use System Settings as described above.

You can also install the package from Terminal, which avoids the warning:

```sh
sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /
```

!!! warning "Limitation"
    The package and the application are only signed “ad hoc”, with no Apple Developer account
    (ADR 0063). Hirzla verifies its own executables: the core checks the manifest signed with
    the publisher key, and each client checks the core.

## With Homebrew { #avec-homebrew }

The same `.pkg` package is offered through a cask, updated with every published version since
1.1.1:

```sh
brew tap hirzla/hirzla
brew install --cask hirzla
```

The administrator password is requested, because the cask runs the `.pkg` package. If
Homebrew refuses to use this third-party tap, approve it as it tells you to: the project's
documentation gives `brew trust hirzla/hirzla` for this.

The cask verifies the package's SHA-256 checksum, taken from `SHA256SUMS` at release time. It
verifies neither the Sigstore provenance nor the signed manifest: for a sensitive workstation,
first carry out the checks in [Verify a download](../securite/verifier.md) on the package.

## What the package installs { #ce-que-le-paquet-installe }

| Item | Location |
| --- | --- |
| Application | `/Applications/Hirzla.app` |
| Executables (`hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host`) | `/Applications/Hirzla.app/Contents/MacOS/` |
| Executables manifest | `/Library/Application Support/Hirzla/hirzla-clients.manifest` |
| Your vault, created on first launch | `~/Library/Application Support/Hirzla/coffre.hirzla` |

The manifest is installed outside the application, in a folder reserved for the
administrator (ADR 0065). This is why a copy of `Hirzla.app` dragged somewhere else does not
start: reinstall using the package.

## First launch { #premier-lancement }

The application starts the core, then displays the **Bienvenue dans Hirzla** (*Welcome to
Hirzla*) screen. Click **Créer mon coffre** (*Create my vault*) and choose your master
password.

![“Choisissez votre mot de passe maître” (Choose your master password) step of vault creation, with the criteria “Au moins 12 caractères” (At least 12 characters) and “Les deux saisies sont identiques” (Both entries match)](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Choisissez votre mot de passe maître” (Choose your master password) step of vault creation, with the criteria “Au moins 12 caractères” (At least 12 characters) and “Les deux saisies sont identiques” (Both entries match)](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

What comes next is described in [Getting started](../utiliser/index.md).

## Touch ID and Secure Enclave { #touch-id-et-secure-enclave }

Once the vault has been created, you can unlock it with Touch ID or a FIDO2 security key
(**Réglages › Sécurité › Déverrouillage** (*Settings › Security › Unlocking*)). Touch ID
relies on classical cryptography: it is disabled by default and can be enabled after a
warning. The vault bound to the Mac's Secure Enclave exists from the command line only
(`hirzla methods bind`). See [Lock and unlock](../utiliser/deverrouillage.md).

!!! warning "Limitation"
    Auto-type into another application is not available on macOS.

## Command line { #ligne-de-commande }

`hirzla` is in `/Applications/Hirzla.app/Contents/MacOS/`, outside the `PATH`. The Homebrew
cask creates a `hirzla` link in the Homebrew folder. Without Homebrew, create the link
yourself:

```sh
sudo mkdir -p /usr/local/bin
sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
```

A link works: the command looks for the core next to its real executable. See
[Command line](../cli/index.md).

## Browser extension { #extension-de-navigateur }

The package does not declare the extension's native host: this step is manual. See
[Browser extension](extension.md).

## Uninstall { #desinstaller }

See [Uninstall Hirzla](desinstaller.md). Your vault is not deleted when you uninstall.
