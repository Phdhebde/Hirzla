---
title: Lockers and folders
description: "Organise your passwords in Hirzla: the locker, the unit of encryption and sharing, and folders, a tree for sorting secrets in the password manager."
---

# Lockers and folders

Hirzla organises secrets on two levels. The **locker** is the unit of encryption and sharing: it
has its own key and, in Server mode, its members and their roles. The **folder** is only a way of
sorting inside a locker: it carries neither a key nor rights. Folders have existed since version
1.1.0.

| | Locker | Folder |
| --- | --- | --- |
| Encryption key | One per locker | None (the locker's key) |
| Rights, members | Yes, in Server mode | No |
| Nesting | No | Up to 32 levels |
| Sealed name | Yes | Yes, like the rest of the locker |

## The lockers in your vault { #les-casiers-de-votre-coffre }

The “Lockers” section of the left-hand pane lists the vault's lockers:

- the **personal locker**, created with the vault. CSV and KeePass imports go into it;
- a locker **imported** from an encrypted export: each import of a locker export creates a new
  locker (see [Exporting a locker](exporter-un-casier.md));
- in Server mode, the **shared lockers** you are a member of.

Clicking a locker shows the secrets stored **at its root**; those in folders are shown by opening
the folder. **All secrets** shows everything, however it is sorted.

### Shared lockers { #casiers-partages }

In Server mode, **New shared locker…** (below the list of lockers)
creates a locker that you can open to other members. The header of a shared locker shows your
role (“Shared locker · your role: …”) and offers **Members and roles**. See [Shared lockers and roles](../equipe/casiers-partages.md).

!!! warning "Limitation"
    The application does not create non-shared lockers and does not rename lockers. A secret
    cannot move from one locker to another: it has to be recreated in the desired locker.

## Creating and managing folders { #creer-et-gerer-des-dossiers }

![“Finances” folder displayed, with the New folder, Rename, Move… and Delete… buttons](/assets/captures/dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Finances” folder displayed, with the New folder, Rename, Move… and Delete… buttons](/assets/captures/dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Choose a locker or a folder in the left-hand pane. Above the list appear the path (for example
“Personnel / Finances”) and four buttons.

### Creating a folder { #creer-un-dossier }

1. Choose the locker (for a folder at the root) or the parent folder.
2. Click **New folder**.
3. Enter the “Folder name” (255 bytes at most), then click **Create the folder**.

The folder appears below its parent, in the left-hand pane; the **Expand** and
**Collapse** buttons open or close the tree. Two sibling folders can have the same
name.

### Renaming a folder { #renommer-un-dossier }

Choose the folder, click **Rename**, enter the new name, then **Rename**.

### Moving a folder { #deplacer-un-dossier }

1. Choose the folder, then **Move…**.
2. In “Destination”, choose another folder in the same locker, or **Root of the locker**.
3. Click **Move**.

The folder moves with its subfolders and secrets. It cannot go under itself or under one of its
descendants, nor into another locker.

![“Move ‘Finances’” dialog with Locker root as the destination](/assets/captures/deplacer-un-dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Move ‘Finances’” dialog with Locker root as the destination](/assets/captures/deplacer-un-dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Deleting a folder { #supprimer-un-dossier }

Choose the folder, then **Delete…**. The “Delete the folder?” confirmation shows the subfolders deleted with it and whether any secrets will go to the
trash. After confirmation, the application announces, for example, “Folder deleted; 3 secrets moved to the trash.”

The secrets are not erased: they are in the **Trash**, from which you can restore
them. A restored secret whose folder no longer exists is shown in the nearest parent folder, or
at the root.

## Filing a secret { #ranger-un-secret }

- **On creation**: a secret created while a folder is displayed is stored in it.
- **Afterwards**: on the details, **⋯** menu › **Move…**, choose the destination, then
  **Move**. “The secret stays in its locker: only where it is filed changes.” This menu only appears if the locker has at
  least one folder.

## Folders in Server mode { #dossiers-en-mode-serveur }

The folders of a shared locker are synchronised with it. Creating, renaming, moving or deleting a
folder requires the right to write to the locker (Editor role or higher). If two members move
folders at the same time and create a loop (A under B, B under A), each workstation reattaches the
last one moved to the root: nothing is lost, and you can put it back.

A locker holds at most 2,048 folders, deleted ones included.

## Moving a secret to another locker { #deplacer-vers-un-autre-casier }

Since 2.6.0. On Android, open the secret, then **Move…**: the other lockers and their folders are
listed under those of the current locker. On the command line: `hirzla mv NOM --casier CASIER`.

- **You must be able to write** in both lockers (Editor role or higher in a shared locker).
- **The sharing is announced.** Before you accept, you see the members who will be able to read the
  secret.
- **The original goes to the trash** of its locker, with its history. Members who already read it
  still know it: after taking a secret out of a shared locker, change it on the site.
- **An attached file** can neither enter nor leave a shared locker: the secret stays in place.
- **Your organisation** can forbid taking a secret out of a shared locker (export rule).
- To a shared locker, the server must be reachable. If the copy is not confirmed, the original stays
  in place.

## From the command line { #en-ligne-de-commande }

```sh
hirzla dossier liste                          # tree of the personal locker
hirzla dossier creer "Finances/Comptes"       # also creates missing parents
hirzla dossier renommer Finances Banque
hirzla dossier deplacer "Banque/Comptes" /    # / means the root
hirzla dossier supprimer Banque               # asks for "oui"; --oui outside a terminal
hirzla mv "Impots.gouv.fr" Banque             # files a secret
hirzla mv "Impots.gouv.fr" --casier Famille
```

The `--casier CASIER` option targets a locker other than the personal locker. See
[Secrets, TOTP, connections, generator](../cli/secrets.md). The design of folders is described in
[ADR 0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md)
(in French).
