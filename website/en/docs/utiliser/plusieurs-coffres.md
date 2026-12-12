---
title: Several vaults on one workstation
description: "Keep up to 16 Hirzla password vaults on one workstation: one tab per vault in the application, creation and management from the command line."
---

# Several vaults on one workstation

A workstation can hold up to **16** Hirzla **vaults**, each with its own file, master password,
unlock methods and core. A vault works on its own (Self mode) or connected to **one** server:
several vaults therefore let you separate a personal vault from a vault per organisation or per
client. Available since version 2.1.0 (ADR 0085; announced in the notes for 2.0.0, which was not
published).

The application displays and unlocks registered vaults. Registering them, renaming them or
removing them from the list is done from the command line.

## What the application does { #ce-que-fait-lapplication }

As soon as two vaults are registered, a **Coffres** (*Vaults*) tab bar appears at the top of the
window, one tab per vault, named after its alias. A shape shows the status of each vault:
unlocked, locked, to be created, unavailable.

![Tab bar for three vaults above the application](/assets/captures/plusieurs-coffres-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tab bar for three vaults above the application](/assets/captures/plusieurs-coffres-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Action | In the application |
| --- | --- |
| Switch from one vault to another | Click its tab. Switching tabs neither unlocks nor locks anything: the display is cleared, then the status of the chosen vault is shown. |
| Unlock or lock a vault | On its tab, as with a single vault: each vault has its own password and lock timeout. |
| Create the file of a vault registered as “to be created” | Its tab shows the creation walkthrough. |
| Search all unlocked vaults | ++ctrl+k++: the palette groups the results from the other unlocked vaults under “Coffre « alias »” (*Vault “alias”*). Choosing a result switches to that vault's tab. |
| Lock all | Notification area menu › **Tout verrouiller** (*Lock all*). The menu also lists each vault and its status. |
| Delete the displayed vault | **Réglages › Données › Supprimer ce coffre…** (*Settings › Data › Delete this vault…*) (since 2.2.0). See [Deleting a vault](supprimer-un-coffre.md). |

![Ctrl+K palette: results from the displayed vault and from another unlocked vault](/assets/captures/recherche-commune-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ctrl+K palette: results from the displayed vault and from another unlocked vault](/assets/captures/recherche-commune-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The browser extension queries each unlocked vault and marks each login “Coffre : alias” (*Vault:
alias*). A locked vault is never queried. See
[Filling in and saving in the browser](navigateur.md).

## What goes through the command line { #ce-qui-passe-par-la-ligne-de-commande }

Registering an additional vault, renaming it, changing the default vault or removing it from the
list cannot be done in the 2.2.0 application:

| Command | Effect |
| --- | --- |
| `hirzla coffres` | Lists the registered vaults, their status, their mode (Self or Server) and their path. |
| `hirzla coffres creer ALIAS [FICHIER]` | Creates a new vault and registers it. Without a file, it is placed next to the default vault. It stays locked. |
| `hirzla coffres ajouter ALIAS FICHIER` | Registers an existing vault file (copied from another workstation, restored from a backup). |
| `hirzla coffres rejoindre ALIAS LIEN` | Creates a vault directly connected to the server of the invitation link, for a new account. |
| `hirzla coffres enroler ALIAS LIEN` | Creates a vault as a new device of your account on a server. See [Your devices](../equipe/appareils.md). |
| `hirzla coffres renommer ALIAS NOUVEL_ALIAS` | Changes the alias. |
| `hirzla coffres defaut ALIAS` | Chooses the vault used by commands run without `--coffre`. |
| `hirzla coffres retirer ALIAS` | Stops its core and removes it from the list. The file is kept. |
| `hirzla coffres supprimer ALIAS` | Deletes the vault from this workstation (since 2.2.0). |

The `--defaut` option of `creer`, `ajouter`, `rejoindre` and `enroler` makes it the default vault.
Any other command targets a vault with `--coffre ALIAS` or the `HIRZLA_COFFRE` variable:

```sh
hirzla coffres creer client-mairie
hirzla --coffre client-mairie unlock
hirzla --coffre client-mairie ls
```

The application sees the new vault as soon as it is registered. See
[Vaults, unlocking, recovery](../cli/coffre.md) for details of the commands.

## Where the vaults are { #ou-sont-les-coffres }

Each vault's alias can be read without unlocking it: choose a name that reveals nothing
sensitive.

| System | List of vaults | Default vault |
| --- | --- | --- |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.config/hirzla/coffres` | `~/.local/share/hirzla/coffre.hirzla` |

## Limitations { #limites }

!!! warning "Limitation"
    - No copying or moving of secrets from one vault to another. Use a
      [locker export](exporter-un-casier.md), which creates a new locker in the destination vault.
    - A vault is connected to a single server. For two organisations, keep two vaults.
    - Registering, renaming, choosing the default vault and removing from the list: from the
      command line only.
