---
title: Uninstall Hirzla
description: "Uninstall the Hirzla password manager on Windows, macOS and Linux, and know what remains: vault, preferences, native host."
---

# Uninstall Hirzla

Uninstalling Hirzla removes the executables, but **never your vault**: the encrypted file stays
on the workstation, along with your preferences. This page explains how to uninstall on each
system, then what remains and where.

## Before uninstalling { #avant-de-desinstaller }

- **Keeping your secrets?** Back up the vault file (see the table below), and keep your
  master password or your recovery kit. This file can be unlocked with a new installation of
  Hirzla.
- **Want to erase the vault from this workstation?** Delete it first from the application,
  under **Réglages › Données › Supprimer ce coffre…** (*Settings › Data › Delete this
  vault…*) (or `hirzla coffres supprimer ALIAS`). This deletion also removes the hardware
  keys of its unlock methods (Windows Hello, Touch ID), which simply deleting the file does
  not do. See [Delete a vault](../utiliser/supprimer-un-coffre.md).
- **Is your vault connected to a server?** The device remains registered with the server and
  in the shared lockers. Revoke it from another of your devices (**Serveur › Vos appareils**
  (*Server › Your devices*)) so that the lockers change keys. See
  [Your devices](../equipe/appareils.md).

!!! warning "Limitation"
    Deleting a vault does not overwrite the file: physical erasure on an SSD or a journalling
    file system is not guaranteed.

## Uninstalling { #desinstaller }

=== "Windows"

    1. Quit Hirzla (notification area › **Quitter** (*Quit*)).
    2. Open **Settings › Apps › Installed apps**, choose **Hirzla**, then **Uninstall**.

    The `C:\Program Files\Hirzla\` folder is removed.

=== "macOS"

    With Homebrew:

    ```sh
    brew uninstall --cask hirzla
    ```

    Without Homebrew, no uninstaller is provided. Remove the application, the manifest and
    the package receipts:

    ```sh
    sudo rm -rf /Applications/Hirzla.app
    sudo rm "/Library/Application Support/Hirzla/hirzla-clients.manifest"
    sudo rmdir "/Library/Application Support/Hirzla"
    sudo pkgutil --forget app.hirzla.desktop.app
    sudo pkgutil --forget app.hirzla.desktop.manifest
    ```

    If you created a `/usr/local/bin/hirzla` link, delete it too.

=== "Linux"

    ```sh
    sudo apt remove hirzla      # Debian, Ubuntu
    sudo dnf remove hirzla      # Fedora and rpm-based distributions
    ```

    For the command-line archive, delete the folder where you unpacked it.

## What remains on the workstation { #ce-qui-reste-sur-le-poste }

These files belong to your account. No installer removes them.

| Item | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Default vault | `%APPDATA%\Hirzla\coffre.hirzla` | `~/Library/Application Support/Hirzla/coffre.hirzla` | `~/.local/share/hirzla/coffre.hirzla` |
| Additional vaults (`coffre-….hirzla`) | Same folder as the default vault, unless another location was chosen | Same | Same |
| Server mode companion file (`….hirzla.serveur`) | Next to each vault connected to a server | Same | Same |
| Vault registry (`coffres` file, no secrets) | `%APPDATA%\Hirzla\coffres` | `~/Library/Application Support/Hirzla/coffres` | `~/.config/hirzla/coffres` |
| Application preferences (`preferences.json`) | `%APPDATA%\app.hirzla.desktop\` | `~/Library/Application Support/app.hirzla.desktop/` | `~/.config/app.hirzla.desktop/` |
| Native host manifest, if it was put in place | Chosen file and registry key `…\NativeMessagingHosts\hirzla.native_host` | The browser's `NativeMessagingHosts` folder | The browser's `NativeMessagingHosts` or `native-messaging-hosts` folder |

On Linux, `$XDG_DATA_HOME` and `$XDG_CONFIG_HOME` replace `~/.local/share` and `~/.config`
when these variables are set. The application's rendering engine also keeps its own data
(theme, how long a revealed secret stays displayed), in a folder named after
`app.hirzla.desktop`, with no secrets.

Recovery kit shares and locker export files (`.hirzla-export`) are wherever you saved them.

## Erasing everything { #tout-effacer }

To leave nothing behind, after uninstalling:

1. If you have not already done so, erase the vault from the application **before**
   uninstalling (see above), to remove the Windows Hello or Touch ID keys.
2. Delete the folders in the table: `%APPDATA%\Hirzla` and `%APPDATA%\app.hirzla.desktop` on
   Windows; `~/Library/Application Support/Hirzla` and
   `~/Library/Application Support/app.hirzla.desktop` on macOS; `~/.local/share/hirzla`,
   `~/.config/hirzla` and `~/.config/app.hirzla.desktop` on Linux.
3. Remove the native host manifest and, on Windows, its registry key.
4. Remove the extension from the browser's extensions page.
