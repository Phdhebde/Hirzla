---
title: Getting started with Hirzla
description: "Create your Hirzla password vault in four steps: master password, recovery kit, home screen and first entry in the password manager."
---

# Getting started

On first launch, Hirzla guides you through four steps: welcome, master password, recovery kit
and first secrets. You end up with a local vault in Self mode, encrypted on your workstation,
which works without a server and offline. This walkthrough describes version 2.2.0.

Hirzla must first be [installed](../installer/index.md). At startup, the application shows
“Connexion au noyau…” (*Connecting to the core…*) while it launches the core, the only process
that holds the keys. If the core does not respond, the “Le noyau ne répond pas” (*The core is not
responding*) screen offers **Réessayer** (*Try again*).

## Step 1: Welcome { #etape-1-bienvenue }

The “Bienvenue dans Hirzla” (*Welcome to Hirzla*) screen recalls the three principles of the
vault: encrypted on this workstation, a single key (your master password), and nothing leaves
this workstation as long as no server is configured.

Click **Créer mon coffre** (*Create my vault*).

![“Welcome to Hirzla” screen with the Create my vault button](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Welcome to Hirzla” screen with the Create my vault button](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Step 2: Choose the master password { #etape-2-choisir-le-mot-de-passe-maitre }

1. Type your master password in “Mot de passe maître” (*Master password*), then again in
   “Confirmation” (*Confirmation*).
2. The two criteria are ticked as you type: “Au moins 12 caractères” (*At least 12 characters*)
   and “Les deux saisies sont identiques” (*Both entries match*).
3. Click **Créer le coffre** (*Create the vault*). The button shows “Création du coffre…”
   (*Creating the vault…*): creation calibrates the encryption on this workstation, so allow a
   few seconds.

The **Retour** (*Back*) link returns to the previous screen.

![“Choose your master password” screen with its two criteria](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Choose your master password” screen with its two criteria](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "The master password cannot be recovered"
    It is not stored anywhere and nobody can reset it, not even the publisher. Without it, only a
    recovery kit can reopen the vault. A phrase of several words is easier to remember and harder
    to guess: see [Choosing a master password](../guides/mot-de-passe-maitre.md).

## Step 3: Create the recovery kit { #etape-3-creer-le-kit-de-recouvrement }

The vault is created and unlocked (“Coffre créé. Il est ouvert.”, *Vault created. It is
unlocked.*). The “Prévoyez l'oubli du mot de passe maître” (*Plan for forgetting the master
password*) screen immediately offers you a recovery kit.

1. Click **Créer le kit de recouvrement…** (*Create the recovery kit…*).
2. Choose the folder in which to write the shares.
3. Hirzla writes three `.hirzla-part` files and shows “Kit … créé : 2 parts sur 3 rouvrent le
   coffre.” (*Kit … created: 2 shares out of 3 reopen the vault.*), with the list of files.
4. Click **Continuer** (*Continue*).

At this step, the kit always has 3 shares, any 2 of which are enough. Give each share to a
different trusted person (USB stick, paper safe…), then delete them from the folder: a single
share reveals nothing.

The **Plus tard, depuis les réglages** (*Later, from the settings*) link skips the step. You can
create the kit, or choose its number of shares, in **Réglages › Sécurité › Kit de recouvrement**
(*Settings › Security › Recovery kit*): see
[Recovery kit and master password](recouvrement.md).

![“Plan for forgetting the master password” screen before the kit is created](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Plan for forgetting the master password” screen before the kit is created](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit created: 2 shares out of 3 reopen the vault, with the list of the three files](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit created: 2 shares out of 3 reopen the vault, with the list of the three files](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Step 4: Add your first secrets { #etape-4-ajouter-vos-premiers-secrets }

The “Votre coffre est prêt” (*Your vault is ready*) screen offers three choices:

| Choice | Effect |
| --- | --- |
| **Importer** (*Import*) | Opens **Réglages › Données › Importer** (*Settings › Data › Import*): Bitwarden, Chrome, Firefox, KeePass… See [Importing](importer.md). |
| **Créer un premier secret** (*Create a first secret*) | Opens the “Nouveau secret” (*New secret*) form. See [Managing your secrets](secrets.md). |
| **Ouvrir mon coffre** (*Open my vault*) | Shows the vault home screen. |

![“Your vault is ready” screen with Import, Create a first secret and Open my vault](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Your vault is ready” screen with Import, Create a first secret and Open my vault](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## The vault home screen { #laccueil-du-coffre }

The vault opens on **Accueil** (*Home*): “Bonjour” (*Good morning*), or “Bonsoir” (*Good
evening*) after 6 pm, followed by the number of secrets, lockers and favourites.

The **Bien démarrer** (*Get started*) block tracks your progress (“2 sur 4”, *2 of 4*) on at most
four cards:

| Card | Action | When it appears |
| --- | --- | --- |
| Kit de recouvrement (*Recovery kit*) | **Créer le kit** (*Create the kit*) | Always |
| Ouverture rapide (*Quick unlock*) | **Configurer** (*Configure*) | If Windows Hello, Touch ID or a FIDO2 key is available on this workstation |
| Vos premiers secrets (*Your first secrets*) | **Importer** | Always |
| Votre organisation (*Your organisation*) | **Rejoindre** (*Join*) | Always |

A completed card shows “Fait” (*Done*). The **Masquer** (*Hide*) link removes the block; this
choice is kept on this workstation. Next come the **Favoris** (*Favorites*) block (with a
**Tout voir** (*See all*) link) and the **Casiers** (*Lockers*) block. If the vault is empty, the
home screen shows “Votre coffre est vide” (*Your vault is empty*), with **Nouveau secret** (*New
secret*) and **Importer…**.

![Home screen of the unlocked vault: Good morning, Get started block and favourites](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Home screen of the unlocked vault: Good morning, Get started block and favourites](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The window has three parts:

- **at the top**: the “Filtrer la liste” (*Filter the list*) search (**Ctrl K** for the palette),
  the **Nouveau secret** button, the vault status and **Verrouiller** (*Lock*);
- **on the left**: “Coffre” (*Vault*) (**Accueil**, **Tous les secrets** (*All secrets*),
  **Favoris**, **Corbeille** (*Trash*)), “Casiers” with their folders, and “Outils” (*Tools*)
  (**Générateur** (*Generator*), **Serveur** (*Server*), **Réglages** (*Settings*));
- **in the centre**: the selected view, for example the list of secrets and the details of the
  selected secret.

## Your first entry { #votre-premiere-entree }

1. Click **Nouveau secret** (or ++ctrl+n++).
2. Keep the **Mot de passe** (*Password*) type, enter a **Titre** (*Title*), the **Identifiant**
   (*Username*) and the **Mot de passe** (or click **Générer** (*Generate*)).
3. In “Adresses web (une par ligne)” (*Web addresses (one per line)*), enter the site address:
   the browser extension will offer this login only on that exact site.
4. Click **Enregistrer** (*Save*).

The secret appears in **Tous les secrets**. Its details offer **Copier le mot de passe** (*Copy
password*) and **Copier l'identifiant** (*Copy username*); the clipboard is cleared after 30
seconds by default. Details in [Managing your secrets](secrets.md).

## Setting up locking { #regler-le-verrouillage }

The vault locks itself after 5 minutes of inactivity, when the workstation goes to sleep and when
your session is locked. The **Verrouiller** button (or ++ctrl+l++) locks it at any time. To change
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
