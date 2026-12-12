---
title: Recovery kit and master password
description: Plan for a forgotten master password with a recovery kit split into shares, reopen your password vault with the kit and change the password.
---

# Recovery kit and master password

Without the master password or a recovery kit, a Hirzla vault cannot be reopened: nobody, not even
the publisher, holds a backup key. The recovery kit splits a backup key into several shares; a
chosen number of these shares, brought together, reopens the vault and requires a new master
password. Available since version 1.0.0 (ADR 0034).

## How the kit works { #comment-fonctionne-le-kit }

- You choose **n** shares to create and **t** shares required, from 2 to 16 (by default 3 shares,
  2 of which are required). Any combination of t shares reopens the vault; t − 1 shares reveal
  nothing.
- Each share is a `.hirzla-part` file, specific to this vault and this kit. The vault does not
  keep the backup key itself.
- A vault has **at most one kit**. Creating a new one replaces the old one: the old shares no
  longer unlock the vault.
- The kit remains valid after use, and changing the master password does not change it.
- Whether a kit exists, and its numbers t and n, can be read from the vault header without
  unlocking it: this is what allows “Ouvrir avec le kit” (*Unlock with the kit*) to be shown on a
  locked vault.

!!! warning "t shares are as good as the master password"
    Together, t shares unlock the vault just like the password. Give each share to a different
    trusted person, or store them in separate places (USB stick in a safe, sealed envelope). Do not
    keep t shares in the same place, or on the workstation.

## Creating the kit { #creer-le-kit }

The vault creation walkthrough offers it at the “Prévoyez l'oubli du mot de passe maître” (*Plan
for forgetting the master password*) step, with **Créer le kit de recouvrement…** (*Create the
recovery kit…*): 3 shares, 2 of which are required.

![Plan for forgetting the master password step at first launch](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Plan for forgetting the master password step at first launch](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

To choose the numbers, or if you clicked “Plus tard, depuis les réglages” (*Later, from the
settings*):

1. Open **Réglages › Sécurité › Kit de recouvrement** (*Settings › Security › Recovery kit*).
2. Set **Parts à créer** (*Shares to create*) (n) and **Parts nécessaires** (*Shares required*)
   (t).
3. Click **Créer le kit…** (*Create the kit…*) (or **Remplacer le kit…** (*Replace the kit…*) if a
   kit exists, after confirmation) and choose a folder.
4. The application shows “Kit N créé : t parts sur n rouvrent le coffre.” (*Kit N created: t
   shares out of n reopen the vault.*) and the list of files written, readable by your account
   only.
5. Give each share to a different person, then delete the files from this folder.

![Recovery kit card in the settings, with a kit in place](/assets/captures/kit-de-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Recovery kit card in the settings, with a kit in place](/assets/captures/kit-de-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The card shows “Kit N en place : t parts sur n rouvrent le coffre.” (*Kit N in place: t shares out
of n reopen the vault.*) or, without a kit, “Aucun kit de recouvrement : sans le mot de passe
maître, le coffre ne peut pas être rouvert.” (*No recovery kit: without the master password, the
vault cannot be reopened.*). **Retirer le kit** (*Remove the kit*) deletes it: its shares no
longer unlock the vault.

## Unlocking the vault with the kit { #ouvrir-le-coffre-avec-le-kit }

1. Gather at least t shares and copy them to the workstation.
2. On the “Ouvrir le coffre” (*Unlock the vault*) screen, click **Mot de passe perdu ? Ouvrir avec
   le kit de recouvrement** (*Lost password? Unlock with the recovery kit*) (the link only appears
   if a kit exists).
3. Click **Choisir les parts…** (*Choose the shares…*) and select the `.hirzla-part` files.
4. Enter a **Nouveau mot de passe maître** (*New master password*) (at least 12 characters) and its
   **Confirmation** (*Confirmation*).
5. Click **Ouvrir le coffre** (*Unlock the vault*). The application announces “Coffre ouvert avec
   le kit de recouvrement. Votre nouveau mot de passe maître est en place.” (*Vault unlocked with
   the recovery kit. Your new master password is in place.*).

![Unlock with the recovery kit dialog: shares chosen and new password](/assets/captures/ouvrir-avec-le-kit-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Unlock with the recovery kit dialog: shares chosen and new password](/assets/captures/ouvrir-avec-le-kit-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The core checks each share before using it: a share from another vault, from an old kit or that
has been modified is refused. A failure counts as a failed unlock, with the same wait imposed
after several attempts. Afterwards, delete the shares from the workstation.

## Changing the master password { #changer-le-mot-de-passe-maitre }

1. Open **Réglages › Sécurité › Mot de passe maître** (*Settings › Security › Master password*).
2. Enter the **Mot de passe actuel** (*Current password*), the **Nouveau mot de passe** (*New
   password*) (at least 12 characters) and its **Confirmation**.
3. Click **Changer le mot de passe** (*Change password*). The application announces “Mot de passe
   maître changé.” (*Master password changed.*).

The core reseals the vault key under the new password; your secrets are not re-encrypted. The old
password no longer unlocks the vault. The recovery kit remains valid: if you are changing your
password because a share may have been compromised, also create a new kit. To choose a good
password, see the [Choosing a master password](../guides/mot-de-passe-maitre.md) guide.

## From the command line { #en-ligne-de-commande }

```sh
hirzla recovery status                         # kit in place, t and n
hirzla recovery create 2 3 ~/parts-hirzla      # t = 2, n = 3, output folder
hirzla recovery unlock part1.hirzla-part part2.hirzla-part
hirzla recovery remove
hirzla passwd                                  # change the master password
```

See [Vaults, unlocking, recovery](../cli/coffre.md).

## Server mode and device-bound vault { #mode-serveur-et-coffre-lie-au-poste }

- The kit reopens this workstation's **local vault**. A server's shared lockers follow their own
  rules (roles, quorum): the kit grants no additional rights over them.
- A device-bound vault (`hirzla methods bind`, macOS) can only be unlocked on another device with
  the kit. See [Locking and unlocking](deverrouillage.md).
