---
title: Locking and unlocking the vault
description: Unlock your Hirzla password vault with the master password, Windows Hello, Touch ID or a FIDO2 key, and set up auto-lock and sleep behaviour.
---

# Locking and unlocking

The Hirzla vault is either **locked** or **unlocked**. It can always be unlocked with the master
password; you can add Windows Hello, Touch ID or a FIDO2 security key. Unless you change the
settings, it locks itself after 5 minutes of inactivity, when the computer goes to sleep and when
your session is locked.

## Unlocking with the master password { #ouvrir-avec-le-mot-de-passe-maitre }

The “Unlock the vault” screen shows “The vault is locked.”

1. Type your password in “Master password”. The eye-shaped button shows or
   hides what you type; “Caps Lock is on.” warns you if
   the key is engaged.
2. Click **Unlock**.

After several failed attempts, the core imposes a wait: the button then shows “Unlock (N s)”. After an automatic lock, the screen says so: “The vault was locked: inactivity, sleep or session lock.”

![Unlock the vault screen, with the refusal message after an incorrect password](/assets/captures/deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Unlock the vault screen, with the refusal message after an incorrect password](/assets/captures/deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Forgotten password { #mot-de-passe-oublie }

If a recovery kit exists, the **Lost your password? Unlock with the recovery kit** link appears below the button. Gather the required
number of shares, choose a new master password, then click **Unlock the vault**. See [Recovery kit and master password](recouvrement.md).

### Changing the master password { #changer-le-mot-de-passe-maitre }

In **Settings › Security › Master password**, enter
the current password, then the new one (at least 12 characters) and its confirmation, and click
**Change the password**. The core reseals the vault key under the new
password; your secrets are not re-encrypted. The old password no longer unlocks the vault.

## One-gesture unlock: Windows Hello, Touch ID, FIDO2 key { #ouvrir-dun-geste-windows-hello-touch-id-cle-fido2 }

Available since version 1.1.0.

| Method | System | What is required | Default |
| --- | --- | --- | --- |
| FIDO2 security key | Windows, macOS, Linux | The key plugged in, its PIN if it has one, a touch | Offered |
| Windows Hello | Windows 10 and 11 | Windows Hello face, fingerprint or PIN | Disabled |
| Touch ID | Mac with Touch ID | Fingerprint | Disabled |

**The master password always remains valid.** It is asked for again to add a method, and it
unlocks the vault if the method fails (device missing, fingerprints changed, key reset). A vault
has at most eight methods, including the password.

### Why Windows Hello and Touch ID are disabled by default { #pourquoi-windows-hello-et-touch-id-sont-desactives-par-defaut }

The vault file remains as strong as your master password, whatever method you add. But Windows
Hello and Touch ID rely on classical cryptography (RSA and the P-256 curve): someone who had read
the method's public key from your open session, and who later had access to a quantum computer,
could recover that method's secret and unlock a copy of the vault taken on that day, without the
master password. FIDO2 keys, which use a symmetric secret (`hmac-secret`), do not carry this
risk.

To allow them on this workstation:

1. Open **Settings › Security**, **Unlocking** card.
2. Tick **Allow Windows Hello / Touch ID**.
3. Read the “Allow Windows Hello and Touch ID?”
   warning, tick “I understand this risk and I allow these methods on this computer.”, then click **Allow**.

This choice is kept on this workstation. Unticking the box does not remove a method already
added: it still unlocks the vault until you remove it.

![“Allow Windows Hello and Touch ID?” dialog and its confirmation box](/assets/captures/autoriser-windows-hello-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![“Allow Windows Hello and Touch ID?” dialog and its confirmation box](/assets/captures/autoriser-windows-hello-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Adding a method { #ajouter-une-methode }

1. With the vault unlocked, go to **Settings › Security › Unlocking**.
2. Click **Add FIDO2 security key…**, **Add Windows Hello…** or **Add Touch ID…**. Only the methods
   available on this workstation are offered, and Windows Hello or Touch ID only once allowed.
3. Enter your “Master password” (and the “Security key PIN” if the key asks for one), click **Add**, then follow the system prompt. For a
   FIDO2 key: plug it in, then touch it when it flashes.

The security key must support the `hmac-secret` extension; a key that does not support it is
refused. The same key unlocks the vault on every system, and also unlocks a copy of the file on
another workstation: this is intended. Register a second one as a backup key if you wish.

The list shows the status of each method: “Always valid” (master password),
“Active”, “Ready on this computer”, “Ready on this computer, with its PIN” or “Unavailable on this computer”. Without a hardware method, it sums up: “Only the master password unlocks this vault on this computer.”

![Settings, Unlocking card: master password, Allow Windows Hello / Touch ID box, adding a FIDO2 key](/assets/captures/reglages-deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Settings, Unlocking card: master password, Allow Windows Hello / Touch ID box, adding a FIDO2 key](/assets/captures/reglages-deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Unlocking with the method { #ouvrir-avec-la-methode }

The unlock screen offers the method above the password: **Unlock with Windows Hello**, **Unlock with Touch ID** or **Unlock with the security key**, then “or with the master password”. Only the first method usable on this workstation is offered.

Hirzla never starts the prompt on its own: nothing appears until you have clicked. During the
gesture, the button shows “Follow the system's prompt…” If it
fails, the message reminds you that the master password still unlocks the vault.

### Removing a method { #retirer-une-methode }

In **Settings › Security › Unlocking**, click **Remove** next to the last method
in the list. Only the last one can be removed: to remove another, first remove the ones that
follow it. A removed Windows Hello key is also deleted from Windows.

### When the method no longer unlocks the vault { #quand-la-methode-nouvre-plus-le-coffre }

The message “The hardware key no longer exists or no longer matches” appears after Windows Hello is reset, a Touch ID fingerprint is
added or removed, or the security key is reset. Unlock the vault with the master password, remove
the method, then add it again. After too many wrong PINs, the security key locks itself: unlock
the vault with the master password instead.

!!! warning "Limitation"
    Hardware unlocking has not yet been tried on all real hardware, and it remains outside the
    configuration targeted for the CSPN evaluation. TPM is not offered: it exists as a prototype,
    outside the published files.

## Device-bound vault (macOS, command line) { #coffre-lie-au-poste-macos-ligne-de-commande }

A **device-bound** vault can only be unlocked with your master password **and** a key held by
this Mac's Secure Enclave: a copy of the file taken elsewhere can no longer be unlocked with the
password alone. This mode has existed since version 2.1.0, on macOS only, and **from the command
line only**:

```sh
hirzla methods bind            # binds the vault to this Mac (master password requested)
hirzla methods bind --sans-kit # accepts losing the vault with the Mac if there is no kit
hirzla methods unbind          # unbinds the vault
```

Once the vault is bound, you unlock it in the application with the master password, as before;
no gesture is required. If the Mac is lost or replaced, only the recovery kit can reopen the
vault. See [Vaults, unlocking, recovery](../cli/coffre.md).

!!! warning "Limitation"
    The application has no screen for binding or unbinding a vault. In **Settings › Security ›
    Unlocking**, a bound vault appears as “Vault bound to this computer” (“Unknown method” in
    2.2.0 and earlier). Neither Windows nor Linux offers this mode.

## Auto-lock { #verrouillage-automatique }

The rules are in **Settings › Security**, **Vault** card:

| Setting | Options | Default |
| --- | --- | --- |
| Automatic lock after inactivity | 1, 2, 5, 10, 15 or 30 minutes, 1, 4 or 8 hours | 5 minutes |
| Also lock the vault “when the computer goes to sleep” | Ticked or not | Ticked |
| Also lock the vault “when your session is locked” | Ticked or not | Ticked |

Click **Save the settings**. These settings are stored in the vault. The
vault is also locked when you quit Hirzla, and the clipboard is then cleared if it still contains
a copied secret. Displaying a TOTP code does not delay auto-lock.

At the top of the window, the “Unlocked” status reminds you that the vault is unlocked.
The **Lock** button, or ++ctrl+l++ (++cmd+l++ on macOS), locks it immediately.

From the command line, `hirzla settings --verrouillage S` accepts values from 30 seconds to 24
hours; a value set this way appears as is in the application's list.

!!! warning "Limitation"
    On Linux, sleep and session lock are detected by the desktop application: it must be running
    (even with the window closed, in the system tray). On Windows and macOS, these
    notifications have not yet been tried on real workstations. The inactivity timeout, for its
    part, is enforced by the core.

## System tray { #zone-de-notification }

By default, closing the Hirzla window **hides it without locking** the vault: it stays unlocked
until the inactivity timeout, sleep, your session lock or **Lock**.

The icon menu contains only **Open Hirzla**, **Lock** and **Quit**; no secret title appears in it. With several vaults, it lists each vault and its status,
and **Lock** becomes **Lock all**. The tooltip shows “Hirzla: vault unlocked” or “Hirzla: vault locked”, and
the icon turns grey when no vault is unlocked.

**Quit** locks the vault and stops Hirzla. To make closing the window do the same, untick
**Keep Hirzla in the system tray** in
**Settings › General › On this computer**. On a desktop
without a system tray (GNOME without an extension, for example), closing the window always
locks the vault and stops Hirzla.

!!! info "Since version 2.6.0"

    With [quick search](raccourcis.md#depuis-une-autre-application), hiding the small window keeps
    the copied password until its delay, so that you can paste it. Closing the large window still
    clears it at once. On macOS, once this shortcut is on, Hirzla leaves the Dock when its window
    is closed: its icon stays in the menu bar.

## Unlock window { #fenetre-de-deverrouillage }

The vault is unlocked in the main Hirzla window, on the “Unlock the vault” screen. With several
vaults, a tab bar at the top of the window lets you choose which one to unlock: switching tabs
neither unlocks nor locks anything. See [Several vaults](plusieurs-coffres.md).

When the browser extension finds the vault locked, its **Open Hirzla** button brings this window
to the front if the application is running. The extension never unlocks the vault itself.

!!! warning "Not yet available"
    Specified (ADR 0071) but not yet coded: a reduced-size unlock window.

## From the command line { #en-ligne-de-commande }

```sh
hirzla unlock                      # unlocks with the master password
hirzla unlock --materiel           # with the first method usable on this workstation
hirzla unlock --materiel 2         # with the method at position 2
hirzla lock                        # locks
hirzla methods                     # the vault's methods and the methods that can be added
hirzla methods add fido2           # vault unlocked
hirzla methods add hello --accepter-risque-classique   # or touchid
hirzla methods remove 2            # the last method only
hirzla settings --verrouillage 600 --veille oui --session oui
```

The commands are detailed in [Vaults, unlocking, recovery](../cli/coffre.md). The design of
hardware unlocking is described in
[ADR 0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md)
(in French).
