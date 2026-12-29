---
title: Getting started with Hirzla
description: "Create your Hirzla password vault in two steps, bring in your passwords, create the recovery kit and get to know the window."
---

# Getting started

On first launch, Hirzla creates your vault in two steps: choose the master password, then bring in
your passwords. You end up with a local vault in Self mode, encrypted on your workstation, which
works without a server and offline. This page describes the desktop application in version 2.6.1.

Hirzla must first be [installed](../installer/index.md). At startup, the application shows
“Connecting to the core…” while it launches the core, the only process that holds the keys. If the
core does not respond, a screen offers **Try again**.

## Starting out { #commencer }

The “One password to remember” screen offers two buttons:

- **Create my vault** for a new vault;
- **I already have a vault** if your secrets are already in Hirzla on another device. Choose where
  they come from: “It is connected to a Hirzla server” (see [Joining a server](../equipe/index.md))
  or “I have the export file of a locker” (see [Exporting a locker](exporter-un-casier.md)). You
  then create this workstation's vault and bring your secrets into it.

![“One password to remember” screen with the Create my vault and I already have a vault buttons](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![“One password to remember” screen with the Create my vault and I already have a vault buttons](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Step 1: Choose the master password { #etape-1-choisir-le-mot-de-passe-maitre }

1. Type your master password in “Master password”. Hirzla says how many characters are missing,
   then “Long enough” from 12 onwards.
2. Type it again in “Confirm”: “Both entries match” appears.
3. Click **Create the vault**. Creation calibrates the encryption on this workstation, which takes
   a few seconds.

![Step 1 of 2: “Choose your master password” screen](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Step 1 of 2: “Choose your master password” screen](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

!!! warning "The master password cannot be recovered"
    It is not stored anywhere and nobody can reset it, not even the publisher. Without it, only a
    recovery kit can reopen the vault. A phrase of several words is easier to remember and harder
    to guess: see [Choosing a master password](../guides/mot-de-passe-maitre.md).

## Step 2: Bring in your passwords { #etape-2-reprendre-vos-mots-de-passe }

The vault is created and unlocked. The “Bring in your passwords” screen asks where your passwords
come from: Chrome, Firefox, Bitwarden, KeePass or KeePassXC, or another CSV file. The file is read
on this workstation, nothing is sent. See [Importing](importer.md).

To do it later, click **Start with an empty vault**.

![Step 2 of 2: “Bring in your passwords” screen with the list of sources](/assets/captures/parcours-reprendre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Step 2 of 2: “Bring in your passwords” screen with the list of sources](/assets/captures/parcours-reprendre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Create the recovery kit { #creer-le-kit-de-recouvrement }

Until it is created, **Recovery kit** stays in the sidebar. If you forget your master password,
only this kit reopens your vault.

1. Open **Recovery kit** and click **Create the kit**.
2. Choose the folder to write the shares to. Hirzla writes three `.hirzla-part` files there; two
   are enough to reopen the vault.
3. Give each share to a different person you trust, then delete the files from the folder. A single
   share reveals nothing.
4. Click **Done**.

The **Choose another number of shares** link lets you create more or fewer. See [Recovery kit and
master password](recouvrement.md).

![Recovery kit page before the kit is created](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Recovery kit page before the kit is created](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }
![Kit created: 2 shares out of 3 reopen the vault, with the list of the three files](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Kit created: 2 shares out of 3 reopen the vault, with the list of the three files](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## The Hirzla window { #la-fenetre-de-hirzla }

The vault opens on **All secrets**, with the cursor in the search: type a few letters, then
++enter++ to copy the password.

![Unlocked vault: sidebar, list of all secrets and details of the chosen secret](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Unlocked vault: sidebar, list of all secrets and details of the chosen secret](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

The window has four parts:

- **on the left**, the sidebar: **All secrets**, **Favorites**, your lockers and their folders,
  then **Generator**, **Trash** and **Settings**. At the bottom, the vault's name and state, and
  **Lock**;
- **at the top**: the “Search all secrets” search and the **Add** button;
- **in the middle**: the list for the chosen place;
- **on the right**: the details of the chosen secret, with a single main button.

### Getting started list { #bien-demarrer }

**Getting started**, in the sidebar, lists what is left to do:

| Step | Action | When it appears |
| --- | --- | --- |
| Quick unlock | **Set up** | If Windows Hello, Touch ID or a FIDO2 key is possible on this workstation |
| Your first secrets | **Import** | If the vault is empty |
| Your organization | **Join** | If the vault is not connected to any server |

A completed step disappears from the list. **Hide “Getting started”** removes the entry; this
choice is kept on this workstation.

## Your first entry { #votre-premiere-entree }

1. Click **Add › Password** (or ++ctrl+n++).
2. Enter a **Title** and the **Username**. Hirzla has already generated a password; type your own
   if the account exists.
3. In “Web addresses (one per line)”, enter the site's address: the browser extension will only
   offer this login on that exact site.
4. Click **Save**.

The **Copy the password** button in the details copies it; the clipboard is cleared after 30
seconds by default. Details in [Managing your secrets](secrets.md).

## Setting up locking { #regler-le-verrouillage }

The vault locks itself after 5 minutes of inactivity, when the workstation goes to sleep and when
your session is locked. The **Lock** button (or ++ctrl+l++) locks it at any time. To change
these values, or to unlock the vault with Windows Hello, Touch ID or a FIDO2 key: see
[Locking and unlocking](deverrouillage.md).

## Where is the vault? { #ou-est-le-coffre }

The vault is an encrypted file:

| System | Location of the first vault |
| --- | --- |
| Windows | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.local/share/hirzla/coffre.hirzla` (or `$XDG_DATA_HOME/hirzla/`) |

Back it up like any other file: without the master password or the recovery kit, it is useless.
To keep several vaults on the same workstation, see [Several vaults](plusieurs-coffres.md).

## Next steps { #ensuite }

- [Install the browser extension](../installer/extension.md), then
  [fill in and save in the browser](navigateur.md)
- [Import from another password manager](importer.md)
- [Join your organisation's server](../equipe/index.md)
- [Use the command line](../cli/index.md)
