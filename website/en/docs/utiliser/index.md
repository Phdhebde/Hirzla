---
title: Getting started with Hirzla
description: "Create your Hirzla password vault in four steps: master password, recovery kit, home screen and first entry in the password manager."
---

# Getting started

!!! info "Since version 2.6.0"

    The desktop application has a new layout: a sidebar shows the lockers, their folders, the trash
    and the settings, and the details have a single main button. The screenshots and some of the
    labels and shortcuts on this page still show the previous one.

On first launch, Hirzla guides you through four steps: welcome, master password, recovery kit
and first secrets. You end up with a local vault in Self mode, encrypted on your workstation,
which works without a server and offline. This walkthrough describes version 2.3.0.

Hirzla must first be [installed](../installer/index.md). At startup, the application shows
“Connecting to the core…” while it launches the core, the only process
that holds the keys. If the core does not respond, the “The core is not responding” screen offers **Try again**.

## Step 1: Welcome { #etape-1-bienvenue }

The “Welcome to Hirzla” screen recalls the three principles of the
vault: encrypted on this workstation, a single key (your master password), and nothing leaves
this workstation as long as no server is configured.

Click **Create my vault**.

![“Welcome to Hirzla” screen with the Create my vault button](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Welcome to Hirzla” screen with the Create my vault button](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Step 2: Choose the master password { #etape-2-choisir-le-mot-de-passe-maitre }

1. Type your master password in “Master password”, then again in
   “Confirm”.
2. The two criteria are ticked as you type: “At least 12 characters”
   and “Both entries match”.
3. Click **Create the vault**. The button shows “Creating the vault…”
   (*Creating the vault…*): creation calibrates the encryption on this workstation, so allow a
   few seconds.

The **Back** link returns to the previous screen.

![“Choose your master password” screen with its two criteria](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Choose your master password” screen with its two criteria](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "The master password cannot be recovered"
    It is not stored anywhere and nobody can reset it, not even the publisher. Without it, only a
    recovery kit can reopen the vault. A phrase of several words is easier to remember and harder
    to guess: see [Choosing a master password](../guides/mot-de-passe-maitre.md).

## Step 3: Create the recovery kit { #etape-3-creer-le-kit-de-recouvrement }

The vault is created and unlocked (“Vault created. It is unlocked.”). The “Plan for a forgotten master password” screen immediately offers you a recovery kit.

1. Click **Create the recovery kit…**.
2. Choose the folder in which to write the shares.
3. Hirzla writes three `.hirzla-part` files and shows “Kit … created: 2 shares out of 3 unlock the vault again.”, with the list of files.
4. Click **Continue**.

At this step, the kit always has 3 shares, any 2 of which are enough. Give each share to a
different trusted person (USB stick, paper safe…), then delete them from the folder: a single
share reveals nothing.

The **Later, from the settings** link skips the step. You can
create the kit, or choose its number of shares, in **Settings › Security › Recovery kit**: see
[Recovery kit and master password](recouvrement.md).

![“Plan for forgetting the master password” screen before the kit is created](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Plan for forgetting the master password” screen before the kit is created](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit created: 2 shares out of 3 reopen the vault, with the list of the three files](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit created: 2 shares out of 3 reopen the vault, with the list of the three files](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Step 4: Add your first secrets { #etape-4-ajouter-vos-premiers-secrets }

The “Your vault is ready” screen offers three choices:

| Choice | Effect |
| --- | --- |
| **Import** | Opens **Settings › Data › Import**: Bitwarden, Chrome, Firefox, KeePass… See [Importing](importer.md). |
| **Create a first secret** | Opens the “New secret” form. See [Managing your secrets](secrets.md). |
| **Open my vault** | Shows the vault home screen. |

![“Your vault is ready” screen with Import, Create a first secret and Open my vault](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Your vault is ready” screen with Import, Create a first secret and Open my vault](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## The vault home screen { #laccueil-du-coffre }

The vault opens on **Home**: “Hello”, or “Good evening” after 6 pm, followed by the number of secrets, lockers and favourites.

The **Getting started** block tracks your progress (“2 sur 4”, *2 of 4*) on at most
four cards:

| Card | Action | When it appears |
| --- | --- | --- |
| Recovery kit | **Create the kit** | Always |
| Quick unlock | **Set up** | If Windows Hello, Touch ID or a FIDO2 key is available on this workstation |
| Your first secrets | **Import** | Always |
| Your organization | **Join** | Always |

A completed card shows “Done”. The **Hide** link removes the block; this
choice is kept on this workstation. Next come the **Favorites** block (with a
**See all** link) and the **Lockers** block. If the vault is empty, the
home screen shows “Your vault is empty”, with **New secret** and **Importer…**.

![Home screen of the unlocked vault: Good morning, Get started block and favourites](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Home screen of the unlocked vault: Good morning, Get started block and favourites](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The window has three parts:

- **at the top**: the “Filter the list” search (**Ctrl K** for the palette),
  the **New secret** button, the vault status and **Lock**;
- **on the left**: “Vault” (**Home**, **All secrets**,
  **Favorites**, **Trash**), “Lockers” with their folders, and “Tools”
  (**Generator**, **Server**, **Settings**);
- **in the centre**: the selected view, for example the list of secrets and the details of the
  selected secret.

## Your first entry { #votre-premiere-entree }

1. Click **New secret** (or ++ctrl+n++).
2. Keep the **Password** type, enter a **Title**, the **Identifiant**
   (*Username*) and the **Password** (or click **Generate**).
3. In “Web addresses (one per line)”, enter the site address:
   the browser extension will offer this login only on that exact site.
4. Click **Save**.

The secret appears in **All secrets**. Its details offer **Copy the password** and **Copy the username**; the clipboard is cleared after 30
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
