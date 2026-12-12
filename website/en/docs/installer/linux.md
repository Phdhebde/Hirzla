---
title: Install Hirzla on Linux
description: "Install the Hirzla password manager on Linux x86-64: deb or rpm package, WebKitGTK 4.1, glibc 2.34, command-line archive."
---

# Install Hirzla on Linux

Hirzla installs on Linux **x86-64** from a deb package (Debian, Ubuntu) or an rpm package
(Fedora and rpm-based distributions). The executables require **glibc 2.34** or later and
**WebKitGTK 4.1**: in practice Ubuntu 22.04, Debian 12 and their successors. For a
workstation with no graphical interface, an archive contains the command line only.

!!! warning "Limitation"
    No AppImage is published, and there is no package for ARM processors. The packages are
    not GPG-signed, and are not distributed through a package repository: verify the
    downloaded file ([Download](index.md#verifier-le-fichier-telecharge)).

## Dependencies { #dependances }

The packages declare these dependencies, which the package manager installs from the
distribution's repositories (or from its internal mirror):

| deb package | rpm library | Purpose |
| --- | --- | --- |
| `libwebkit2gtk-4.1-0` | `libwebkit2gtk-4.1.so.0` | The application's rendering engine |
| `libgtk-3-0` | `libgtk-3.so.0` | Windows |
| `libayatana-appindicator3-1` | `libayatana-appindicator3.so.1` | Icon in the notification area |
| `libudev1` | `libudev.so.1` | USB FIDO2 security keys |

On RHEL and openSUSE, the availability of WebKitGTK 4.1 and `ayatana-appindicator` has not
been checked.

## Install the package { #installer-le-paquet }

=== "Debian, Ubuntu"

    ```sh
    sudo apt install ./Hirzla_2.2.0_amd64.deb
    ```

    The `./` is required: it tells `apt` that this is a local file.

=== "Fedora and rpm-based distributions"

    ```sh
    sudo dnf install ./Hirzla-2.2.0-1.x86_64.rpm
    ```

    On openSUSE: `sudo zypper install ./Hirzla-2.2.0-1.x86_64.rpm`. The package is not
    GPG-signed: `rpm -K` reports only digests, no signature.

The package is called `hirzla`. It installs:

| Item | Location |
| --- | --- |
| `hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host` executables | `/usr/bin/` |
| Executables manifest | `/usr/bin/hirzla-clients.manifest` |
| Application shortcut | `/usr/share/applications/Hirzla.desktop` |

The package runs no script during installation, does not declare the extension's native host
and installs no service.

Launch **Hirzla** from the applications menu, or run `hirzla-desktop` in a terminal. The
**Bienvenue dans Hirzla** (*Welcome to Hirzla*) screen appears: click **Créer mon coffre**
(*Create my vault*) and follow [Getting started](../utiliser/index.md).

![“Bienvenue dans Hirzla” (Welcome to Hirzla) screen on first launch, with the “Créer mon coffre” (Create my vault) button](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Bienvenue dans Hirzla” (Welcome to Hirzla) screen on first launch, with the “Créer mon coffre” (Create my vault) button](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The vault is created in `~/.local/share/hirzla/coffre.hirzla` (or
`$XDG_DATA_HOME/hirzla/coffre.hirzla` if this variable is set).

## Command-line archive { #archive-de-la-ligne-de-commande }

For a server, a workstation with no graphical interface or a distribution without a suitable
package, `hirzla-cli-2.2.0-linux-x86_64.tar.gz` contains:

| File | Purpose |
| --- | --- |
| `hirzla` | The command line |
| `hirzla-core` | The core |
| `hirzla-native-host` | The extension's native host |
| `hirzla-clients.manifest` | The signed executables manifest |
| `native-host-manifests/chromium.json`, `firefox.json` | Native host declaration templates |
| `LICENSE`, `NOTICE` | Licence and notices |

1. Unpack the archive into a folder that only you (or root) can modify, for example:

    ```sh
    sudo mkdir -p /opt/hirzla
    sudo tar -xzf hirzla-cli-2.2.0-linux-x86_64.tar.gz -C /opt/hirzla --strip-components=1
    ```

2. Keep `hirzla`, `hirzla-core`, `hirzla-native-host` and `hirzla-clients.manifest` **in the
   same folder**: the core only starts with its manifest next to it, and only accepts
   clients located next to it.
3. Create the vault: `/opt/hirzla/hirzla init`. See [Command line](../cli/index.md).

The archive does not contain the desktop application. glibc 2.34 is still required.

## Notification area { #zone-de-notification }

The Hirzla icon appears in the notification area if the desktop has one. GNOME has none
without an extension (for example “AppIndicator”): in that case, closing the window locks the
vault and quits the application, and Hirzla tells you so.

## Locking the core's memory { #verrouiller-la-memoire-du-noyau }

So that no secret can be written to the swap file, the core locks its memory when your
account's `memlock` limit allows it. Raise this limit (for example
`DefaultLimitMEMLOCK=infinity` in `/etc/systemd/user.conf`, or a `memlock` line in
`/etc/security/limits.conf`), log in again, then unlock the vault and check:

```sh
hirzla status
```

Expected: “Mémoire verrouillée : appliqué” (*Locked memory: applied*). On Windows and macOS,
the core's memory is not locked (see
[Threat model and limitations](../securite/modele-de-menace.md)).

## FIDO2 security key { #cle-de-securite-fido2 }

A FIDO2 security key that supports the `hmac-secret` extension can unlock the vault
(**Réglages › Sécurité › Déverrouillage** (*Settings › Security › Unlocking*)). Depending on
the distribution, access to a USB key may require a udev rule from the distribution or the
manufacturer. The TPM chip is not used. See [Lock and unlock](../utiliser/deverrouillage.md).

## Autofill { #saisie-automatique }

Autofill into another application works under X11. Under Wayland with no reachable X server,
the **Saisir dans une application…** (*Type into an application…*) button does not appear.

## Uninstall { #desinstaller }

`sudo apt remove hirzla` or `sudo dnf remove hirzla`. Your vault is not deleted: see
[Uninstall Hirzla](desinstaller.md).
