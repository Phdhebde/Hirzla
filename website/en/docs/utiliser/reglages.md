---
title: Settings reference
description: Every setting in the Hirzla password manager application, tab by tab (General, Security, Data) and in the Server view, with their default values.
---

# Settings reference

!!! info "Since version 2.6.0"

    The desktop application has a new layout: a sidebar shows the lockers, their folders, the trash
    and the settings, and the details have a single main button. The screenshots and some of the
    labels and shortcuts on this page still show the previous one.

This page lists each setting of the Hirzla 2.3.0 desktop application, with its default value and
where it is kept. Open **Settings** in the left-hand pane: three tabs, **General**, **Security** and **Data**, can be browsed with the mouse or
with ++arrow-left++ and ++arrow-right++. Server mode settings are in the **Server**
view.

Settings are kept in three places:

| Where | What is kept there | Scope |
| --- | --- | --- |
| In the vault | Locking, clipboard, sleep, session | The vault, whichever workstation unlocks it |
| On this workstation (`preferences.json`) | Language, system tray, typing warnings, permission for Windows Hello / Touch ID | This workstation |
| On this workstation (`mise-a-jour.json`) | Checking for new versions and its source | This workstation |
| In the application window | Theme, display duration, automatic synchronisation, hidden “Getting started” block | This workstation |

![Settings, General tab: Display and On this workstation cards](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Settings, General tab: Display and On this workstation cards](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## General tab { #onglet-general }

### Display { #affichage }

| Setting | Options | Default |
| --- | --- | --- |
| Language | System, Français, English, Español, Italiano, Deutsch | System |
| Theme | System default, Light, Dark | System |
| How long a revealed secret stays visible | 5, 10, 15 or 30 seconds | 15 seconds |

The theme and display duration take effect immediately. Changing the language reloads the
window; the vault keeps its state. “System” follows the system language; when it is none of the
five languages, the interface is in English. The language chosen also applies to the command
line, unless `HIRZLA_LANG` or the system's language variables give one.

### On this workstation { #sur-ce-poste }

| Setting | Options | Default |
| --- | --- | --- |
| Keep Hirzla in the system tray | Ticked or not | Ticked |
| Applications without an auto-type warning | List of applications for which you ticked “Do not warn me again for this application” | Empty |

When ticked, closing the window hides it without locking the vault; when unticked, closing the
window locks the vault and stops Hirzla. On a desktop without a system tray, the help text
says “This desktop has no system tray: closing the window locks the vault and quits Hirzla.” See [Locking and unlocking](deverrouillage.md).

In the list of applications, **Warn again** restores the warning for one
application, **Warn again for all** for all of them. See
[Auto-type](saisie-automatique.md).

![On this workstation card: system tray and applications without typing warning](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![On this workstation card: system tray and applications without typing warning](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Update { #mise-a-jour }

| Setting | Options | Default |
| --- | --- | --- |
| Check for new versions | Ticked or not | Unticked: Hirzla contacts no server |
| Update source | An `https://` address ending in `/` | Releases page on GitHub |

**Check now** queries the source straight away. An organisation policy or the workstation's
`mise-a-jour.conf` file can impose or forbid the source: the card says so (“Setting fixed by
your organisation.”). See
[Update](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Security tab { #onglet-securite }

### Vault { #coffre }

| Setting | Options | Default |
| --- | --- | --- |
| Automatic lock after inactivity | 1, 2, 5, 10, 15 or 30 minutes, 1, 4 or 8 hours | 5 minutes |
| Clear the clipboard after a copy | 10, 20 or 30 seconds, 1, 2 or 5 minutes | 30 seconds |
| Verrouiller aussi le coffre : à la mise en veille du poste (*Also lock the vault: when the workstation goes to sleep*) | Ticked or not | Ticked |
| Verrouiller aussi le coffre : au verrouillage de votre session (*Also lock the vault: when your session is locked*) | Ticked or not | Ticked |

Click **Save the settings** (“Vault settings saved.”). These settings are stored in the vault. The vault is also locked when you quit
Hirzla.

The card also shows the “Core version” and the “Application version”.

From the command line, `hirzla settings` accepts values outside these lists: locking from 30
seconds to 24 hours, clipboard from 5 to 600 seconds. Such a value appears as is in the
application's list.

![Vault card: locking after 5 minutes, clipboard 30 seconds, sleep and session ticked](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Vault card: locking after 5 minutes, clipboard 30 seconds, sleep and session ticked](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

In Server mode, an organisation policy can cap the lock timeout and the clipboard clearing
delay: the stricter value applies, and the vault's setting is not overwritten. See
[Account types and organisation policy](../equipe/organisation.md).

### Master password { #mot-de-passe-maitre }

“Current password”, “New password” (at least 12
characters) and “Confirm” fields, **Change the password** button. The core reseals the vault key; your secrets are not re-encrypted, and the old
password no longer unlocks the vault.

### Unlocking { #deverrouillage }

| Item | Default |
| --- | --- |
| List of methods and their status | Master password only, “Always valid” |
| Allow Windows Hello / Touch ID | Unticked (kept on this workstation) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*Add FIDO2 security key… / Windows Hello… / Touch ID…*) | Depending on what the workstation supports |
| Remove | On the last method only |

See [Locking and unlocking](deverrouillage.md).

### Recovery kit { #kit-de-recouvrement }

| Setting | Range | Default |
| --- | --- | --- |
| Shares to create | 2 to 16 | 3 |
| Shares needed | 2 to 16 | 2 |

**Create the kit…** writes the shares to a chosen folder; it becomes **Replace the kit…** when a kit exists. **Remove the kit** deletes it.
See [Recovery kit and master password](recouvrement.md).

### Process protection { #protection-des-processus }

A read-only table shows, for the **Core** and the **Application**, the
status of three system measures:

| Measure | Meaning |
| --- | --- |
| Memory kept out of the swap file | The process memory is not written to disk |
| Memory dumps forbidden | A crash does not write memory to a file |
| Tracing forbidden | Another program cannot read the process memory |

Each measure is “Applied”, “Partial”, “Not possible on this system”, “Failed” or “Not attempted (web engine)”. Memory locking is only possible on Linux, and only if the system allows it
(`LimitMEMLOCK=infinity` for the service, for example): see
[Threat model and limitations](../securite/modele-de-menace.md).

## Data tab { #onglet-donnees }

| Card | What it does | Page |
| --- | --- | --- |
| Import | **Import a CSV file…**, **Import from KeePass (KDBX)…**, **Import a locker export…**; everything goes into the personal locker, except the locker export, which creates a new locker | [Importing](importer.md) |
| Encrypted export of a locker | “Locker”, then “Passphrase drawn by Hirzla (eight words, recommended)” (default) or “Chosen password” (at least 16 characters), and **Export…** | [Exporting a locker](exporter-un-casier.md) |
| Delete this vault | **Delete this vault…** deletes the displayed vault from this workstation, after two confirmations | [Deleting a vault](supprimer-un-coffre.md) |

## Server view { #vue-serveur }

In Server mode, the connection settings are in **Server**, not in **Settings**:

| Setting | Options | Default | Kept |
| --- | --- | --- | --- |
| Automatic sync | Off, Every minute, Every 5 minutes, Every 15 minutes, Every hour | Every 5 minutes | In the window, on this workstation |
| Display name (Your identity card) | Free text, **Save the name** | None | Signed and recorded in the server's log |

The core only connects to the server during a synchronisation or a sharing action, and only to
the attached server. The **Sync** button, at the top of the window, starts
a synchronisation at any time. See [Joining a server](../equipe/index.md).

## Extension settings { #reglages-de-lextension }

The extension window has its own settings: **Passkeys** (disabled by default) and
the generator (length 20, symbols ticked). See [Passkeys](cles-d-acces.md) and
[Filling in and saving in the browser](navigateur.md).
