---
title: Deleting a vault
description: Delete a Hirzla password vault from a workstation, from the application or the command line, and know what remains on the disk and the server.
---

# Deleting a vault

Since version 2.2.0 (ADR 0091), Hirzla itself deletes a vault from your workstation: its file, all
its secrets and the keys of its unlock methods. Without a backup or another device, what is
deleted cannot be recovered.

!!! warning "Before deleting"
    Make an [encrypted export](exporter-un-casier.md) of the lockers you want to keep, or a copy of
    the vault file, if you might need them. Deletion is irreversible.

## From the application { #depuis-lapplication }

1. Display the vault to be deleted (its tab, if you have several) and unlock it.
2. Open **Réglages › Données › Supprimer ce coffre** (*Settings › Data › Delete this vault*) and
   click **Supprimer ce coffre…** (*Delete this vault…*).
3. The **Supprimer « alias »** (*Delete “alias”*) dialog reminds you what will be lost. The button
   shows **Supprimer (5)** (*Delete (5)*) and stays greyed out for 5 seconds, then becomes
   **Supprimer** (*Delete*). Click it.
4. Second confirmation: enter the **Mot de passe maître** (*Master password*) and click **Supprimer
   avec le mot de passe** (*Delete with the password*), or use a registered method (**Supprimer
   avec Windows Hello** (*Delete with Windows Hello*), **Supprimer avec Touch ID** (*Delete with
   Touch ID*), **Supprimer avec Clé de sécurité FIDO2** (*Delete with FIDO2 security key*)).
5. The application announces “Coffre supprimé de ce poste.” (*Vault deleted from this
   workstation.*), then shows the default vault, or the creation screen if none remain.

If it fails (wrong password, gesture cancelled), the message ends with “Rien n'a été supprimé.”
(*Nothing has been deleted.*) and you can try again.

### The 60-second proof { #la-preuve-de-60-secondes }

The second confirmation is a genuine unlock: the application locks the vault, then has it
reopened with your password or your method. The core only deletes if the vault was unlocked
**less than 60 seconds** before the request; otherwise it locks it and refuses. A client left open
therefore cannot delete the vault by mistake, and the usual brake on failed unlocks applies.

## From the command line { #en-ligne-de-commande }

```sh
hirzla coffres supprimer ALIAS
```

The command shows the warning, waits 5 seconds, makes you **retype the alias**, then asks for the
master password. It requires a terminal: no option allows it to be run in a script. It replies
“Coffre « ALIAS » supprimé de cet appareil.” (*Vault “ALIAS” deleted from this device.*).

Do not confuse this with `hirzla coffres retirer ALIAS`, which only removes the vault from the list
and **keeps** its file. See [Several vaults](plusieurs-coffres.md).

## What is deleted, and what is not { #ce-qui-est-efface-et-ce-qui-ne-lest-pas }

| Deleted by Hirzla | Not deleted |
| --- | --- |
| The vault file | Copies made elsewhere: backups, exports, file synchronisation (OneDrive, Dropbox, Nextcloud…) |
| The hardware keys of its methods (Windows Hello, Touch ID, FIDO2 key, device binding) | Recovery kit shares given to third parties (they no longer unlock anything without the file) |
| The Server mode annex and the local copy of shared lockers | The device's registration on the server (see below) |
| The vault's entry in the list of vaults | |

!!! warning "Limitation"
    Hirzla deletes the file without overwriting it. On an SSD or a journaling file system,
    overwriting with zeros guarantees nothing: blocks of the old file may remain readable on the
    medium. They remain encrypted and can only be unlocked with the master password or t shares of
    the kit. For a medium that is to be destroyed, encrypt the whole disk (BitLocker, FileVault,
    LUKS) and erase it with the system's tools.

## Vault connected to a server { #coffre-relie-a-un-serveur }

In Server mode, deletion also erases the local copy of shared lockers and the attachment to the
server. But the device **remains registered** on the server and in the shared lockers. The dialog
says so: “Ce poste reste inscrit au serveur. Révoquez-le depuis un autre appareil de certification
(Serveur › Vos appareils) pour que les casiers partagés changent de clé.” (*This workstation
remains registered on the server. Revoke it from another certifying device (Server › Your devices)
so that the shared lockers change key.*)

1. On another of your certifying devices, open **Serveur › Vos appareils** (*Server › Your
   devices*).
2. Click **Révoquer** (*Revoke*) on the row of the deleted device. The shared lockers change key.

See [Your devices](../equipe/appareils.md). If the deleted workstation was your only certifying
device, you can no longer revoke it yourself: ask the owners of your shared lockers to remove you
from them, and inform the server administrator.

!!! warning "Not yet available"
    Proposed (ADR 0091, part B) but not yet coded: the device leaving the server at the time of
    deletion, without going through another device.
