---
title: Settings reference
description: "All the settings of the Hirzla application, section by section (General, Shortcuts, Security, Sharing…), with their default values."
---

# Settings reference

This page lists each setting of the Hirzla 2.6.1 desktop application, with its default value and
where it is kept. Open **Settings** at the bottom of the sidebar (++ctrl+comma++), then choose a
section in the left-hand column, with the mouse or with ++arrow-up++ and ++arrow-down++.

A choice applies as soon as you make it, with no button to click. Only the update source, the
master password and the recovery kit need confirming.

Settings are kept in three places:

| Where | What is kept there | Scope |
| --- | --- | --- |
| In the vault | Locking, clipboard, sleep, session | The vault, whichever workstation unlocks it |
| On this workstation (`preferences.json`) | Language, system tray, quick search, typing warnings, permission for Windows Hello / Touch ID | This workstation |
| On this workstation (`mise-a-jour.json`) | Checking for new versions and its source | This workstation |
| In the application window | Theme, animations, display duration, keyboard shortcuts, automatic synchronisation, hidden “Getting started” | This workstation |

![Settings, General section: display, window and typing](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Settings, General section: display, window and typing](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## General { #general }

### Display { #affichage }

| Setting | Options | Default |
| --- | --- | --- |
| Language | System, Français, English, Español, Italiano, Deutsch | System |
| Theme | System default, Light, Dark | System default |
| Animations | Subtle, Everywhere, None | Subtle |
| How long a revealed secret stays visible | 5, 10, 15 or 30 seconds | 15 seconds |

Changing the language reloads the window; the vault keeps its state. “System” follows the system
language; when it is none of the five languages, the interface is in English. The language chosen
also applies to the command line, unless `HIRZLA_LANG` or the system's language variables give one.

“Subtle” animates what you do with the mouse; the keyboard responds without delay. If the system
asks for reduced motion, its setting wins.

### Window and typing { #fenetre-et-saisie }

| Setting | Options | Default |
| --- | --- | --- |
| Keep Hirzla in the system tray | Ticked or not | Ticked |
| Quick search with a system shortcut | Ticked or not | Unticked |
| Applications without an auto-type warning | List of applications for which you asked not to be warned any more | Empty |

With the system tray box ticked, closing the window hides it without locking the vault; unticked,
closing the window locks the vault and stops Hirzla. On a desktop without a system tray, the help
text says that closing the window stops Hirzla. See [Locking and unlocking](deverrouillage.md).

Quick search opens a small search window from any application. **Change** chooses its keys. See
[From another application](raccourcis.md#depuis-une-autre-application).

In the list of applications, **Warn again** restores the warning for one application, **Warn again
for all** for all of them. See [Auto-type](saisie-automatique.md).

![General section: system tray, quick search and applications without a typing warning](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![General section: system tray, quick search and applications without a typing warning](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Keyboard shortcuts { #raccourcis-clavier }

This section lists every command with its keys and lets you change them. **Restore defaults**
brings back the original shortcuts. See [Keyboard shortcuts](raccourcis.md).

## Update { #mise-a-jour }

| Setting | Options | Default |
| --- | --- | --- |
| Check for new versions | Ticked or not | Unticked: Hirzla contacts no server |
| Update source | An `https://` address ending in `/` | Releases page on GitHub |

**Check now** queries the source straight away. An organisation policy or the workstation's
`mise-a-jour.conf` file can impose or forbid the source: the card says so (“Setting fixed by
your organisation.”). See
[Update](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

The section also shows the “Core version” and the “Application version”.

## Security { #securite }

### Locking { #verrouillage }

| Setting | Options | Default |
| --- | --- | --- |
| Lock after | 1, 2, 5, 10, 15 or 30 minutes, 1, 4 or 8 hours | 5 minutes |
| Clear the copy after | 10, 15, 20 or 30 seconds, 1, 2 or 5 minutes | 30 seconds |
| Also lock the vault: when the computer goes to sleep | Ticked or not | Ticked |
| Also lock the vault: when your session is locked | Ticked or not | Ticked |

These settings are stored in the vault. The vault is also locked when you quit Hirzla.

From the command line, `hirzla settings` accepts values outside these lists: locking from 30
seconds to 24 hours, clipboard from 5 to 600 seconds. Such a value appears as is in the
application's list.

![Security section: locking after 5 minutes, copy cleared after 30 seconds, sleep and session ticked](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Security section: locking after 5 minutes, copy cleared after 30 seconds, sleep and session ticked](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

In Server mode, an organisation policy can cap these two delays: the stricter value applies,
“Enforced by your organization” is shown, and the vault's setting is not overwritten. See [Account
types and organisation policy](../equipe/organisation.md).

### Master password { #mot-de-passe-maitre }

“Current password”, “New password” (at least 12
characters) and “Confirm” fields, **Change the password** button. The core reseals the vault key;
your secrets are not re-encrypted, and the old
password no longer unlocks the vault.

### Unlocking { #deverrouillage }

| Item | Default |
| --- | --- |
| List of methods and their status | Master password only, “Always valid” |
| Allow Windows Hello / Touch ID | Unticked (kept on this workstation) |
| Add FIDO2 security key… / Add Windows Hello… / Add Touch ID… | Depending on what the workstation supports |
| Remove | On the last method only |

See [Locking and unlocking](deverrouillage.md).

### Recovery kit { #kit-de-recouvrement }

| Setting | Range | Default |
| --- | --- | --- |
| Shares to create | 2 to 16 | 3 |
| Shares needed | 2 to 16 | 2 |

**Create the kit…** writes the shares to a chosen folder; it becomes **Replace the kit…** when a
kit exists. **Remove the kit** deletes it.
See [Recovery kit and master password](recouvrement.md).

### Process protection { #protection-des-processus }

A read-only table shows, for the **Core** and the **Application**, the
status of three system measures:

| Measure | Meaning |
| --- | --- |
| Memory kept out of the swap file | The process memory is not written to disk |
| Memory dumps forbidden | A crash does not write memory to a file |
| Tracing forbidden | Another program cannot read the process memory |

Each measure is “Applied”, “Partial”, “Not possible on this system”, “Failed” or “Not attempted
(web engine)”. Memory locking is only possible on Linux, and only if the system allows it
(`LimitMEMLOCK=infinity` for the service, for example): see
[Threat model and limitations](../securite/modele-de-menace.md).

## Import and export { #importer-et-exporter }

| Part | What it does | Page |
| --- | --- | --- |
| Import | **Import secrets…** opens the import page. Everything goes into the personal locker, except the export of a locker, which creates a new locker. | [Importing](importer.md) |
| Encrypted export of a locker | “Locker”, then “Passphrase drawn by Hirzla (eight words, recommended)” (default) or “Chosen password” (at least 16 characters), and **Export…** | [Exporting a locker](exporter-un-casier.md) |

## Deletion { #suppression }

**Delete this vault…** deletes the displayed vault from this workstation, after two confirmations.
See [Deleting a vault](supprimer-un-coffre.md).

## Sharing { #partage }

- **Server**: the connection to the Hirzla server and synchronisation. See [Joining a
  server](../equipe/index.md).
- **Your devices** and **Approvals**: shown when the vault is connected to a server.
- **Organization**: your organisation's policy. See [Account types and organisation
  policy](../equipe/organisation.md).

### Server { #serveur }

In Server mode, this part holds the connection settings:

| Setting | Options | Default | Kept |
| --- | --- | --- | --- |
| Automatic sync | Off, Every minute, Every 5 minutes, Every 15 minutes, Every hour | Every 5 minutes | In the window, on this workstation |
| Display name (Your identity card) | Free text, **Save the name** | None | Signed and recorded in the server's log |

The core only connects to the server during a synchronisation or a sharing action, and only to the
attached server. The synchronisation button, at the bottom of the sidebar next to the vault's name,
starts a synchronisation at any time. See [Joining a server](../equipe/index.md).

## Extension settings { #reglages-de-lextension }

The extension window has its own settings: **Passkeys** (disabled by default) and
the generator (length 20, symbols ticked). See [Passkeys](cles-d-acces.md) and
[Filling in and saving in the browser](navigateur.md).
