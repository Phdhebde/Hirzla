---
title: Offline update from the command line
description: "Apply a signed Hirzla update without a network using hirzla mise-a-jour: hybrid post-quantum signature, verified content, no rollback."
---

# Offline update

`hirzla mise-a-jour` verifies and installs an update package signed by the publisher, carried on
removable media or by your fleet management tools. Neither the network nor the core is used:
this is the intended route for workstations on an air-gapped network.

!!! warning "Limitation"
    No offline update package (`.hirzla-maj`) has been published to date: releases contain only
    the installers. To update, install the new version with its installer (`.msi`, `.pkg`,
    `.deb`, `.rpm`): see [Update](../installer/mise-a-jour.md). The commands below are for
    packages the publisher might supply separately.

## What is verified { #ce-qui-est-verifie }

Before any installation, the CLI checks:

1. **The signature**: the package must carry the publisher's hybrid signature (ECDSA P-384 and
   ML-DSA-87, both must hold), verified with the publisher key compiled into `hirzla`, before
   the manifest is even read.
2. **The content**: each file is hashed (SHA-384) and compared with the signed manifest;
   content that is modified, truncated or followed by extra bytes is refused. Only the files
   `hirzla`, `hirzla-core`, `hirzla-desktop`, `hirzla-native-host` and
   `hirzla-clients.manifest` are allowed.
3. **The included client manifest**: signed by the same key, for the same version and the same
   system, it must name exactly the executables in the package.
4. **The system**: the package must target the system and architecture of `hirzla`
   (`linux-x86_64`, `windows-x86_64`, `macos-aarch64`).
5. **The version**: it must be strictly higher than the installed version.

### No rollback { #pas-de-retour-en-arriere }

`appliquer` refuses a version equal to or earlier than the installed version (“retour en
arrière refusé”, *rollback refused*), with no option to force it. The installed version is the
higher of the version of `hirzla` and that of the `.hirzla-version` file in the installation
folder. An old but authentic package therefore cannot reinstall a version that contained a
vulnerability fixed since.

The files are written next to their target, verified, then put in place together by renaming.
A failure before this step changes nothing.

## `mise-a-jour verifier` { #mise-a-jour-verifier }

Verifies a package and displays its content, without installing anything.

```text
hirzla mise-a-jour verifier FICHIER [--cle-editeur FICHIER]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--cle-editeur` | file | compiled key | Publisher public key to use. Reserved for development: refused by released versions. |

The CLI displays “Paquet authentique : signature hybride de l'éditeur vérifiée, contenu
intact.” (*Authentic package: publisher's hybrid signature verified, content intact.*), the
version, the system, each file with its size and SHA-384, then whether it can be applied on this
workstation.

```sh
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
```

## `mise-a-jour appliquer` { #mise-a-jour-appliquer }

Verifies the package, then installs it.

```text
hirzla mise-a-jour appliquer FICHIER [--repertoire DOSSIER] [--cle-editeur FICHIER]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--repertoire` | folder | actual folder of `hirzla` (symbolic links resolved) | Installation folder to update. |
| `--cle-editeur` | file | compiled key | As for `verifier`: development only. |

Procedure:

1. Stop the core and the application: `hirzla stop`, then quit Hirzla.
2. Verify the package with `hirzla mise-a-jour verifier`.
3. Apply it with write permission on the installation folder.
4. Restart the application, then unlock the vault.

```sh
hirzla stop
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
sudo hirzla mise-a-jour appliquer hirzla-2.3.0-linux-x86_64.hirzla-maj
```

Response: “Mise à jour X installée dans D. Redémarrez le noyau et l'application.” (*Update X
installed in D. Restart the core and the application.*)

!!! warning "Limitation"
    - On macOS, installing into `Hirzla.app` is refused (the application's seal covers its
      executables): install the `.pkg` of the new version.
    - For `.deb` and `.rpm` packages, prefer the package manager: overwriting files tracked by
      `dpkg` or `rpm` puts it out of sync.
    - On Windows, `C:\Program Files\Hirzla\` requires administrator rights.

The `.hirzla-maj` name is only a convention: the CLI judges the package by its content and its
signature, not by its extension.
