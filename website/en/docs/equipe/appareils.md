---
title: Your devices
description: Add a workstation to your Hirzla account in Server mode, revoke a lost or stolen device, and know which passwords to change after revocation.
---

# Your devices

In Server mode, your account can have several devices: each one receives your shared lockers,
with its own vault and its own master password. The **Serveur › Vos appareils** (*Server › Your
devices*) card lists them, and lets you revoke a lost, stolen or deleted device. These functions
have been available since version 2.1.0, as has device enrolment (ADR 0081, announced in the
notes for 2.0.0, which was not released).

## Certifying device { #appareil-de-certification }

The workstation that joined the server first holds your **member key**: it is a **certifying
device**. Only it can add a device to your account and revoke a device. A device added later is
**never** a certifying device: it reads and writes in your shared lockers, but can neither
enrol nor revoke.

## The list of your devices { #la-liste-de-vos-appareils }

**Serveur › Vos appareils** shows the devices enrolled in your name, as this workstation has
known them since the last synchronisation:

- “Ce poste” (*This workstation*) first, then “Appareil” (*Device*) followed by the beginning of
  its identifier;
- the **code** the device displayed when it joined your account (20 characters in groups of
  five): this is what lets you recognise a phone or a workstation;
- the enrolment date, then the number of lockers it reads, or “révoqué” (*revoked*);
- a **Révoquer** (*Revoke*) button for each other active device.

![Your devices card: this workstation, then another active device](/assets/captures/vos-appareils-clair.webp){ .capture width="1296" height="732" loading="lazy" }

On the command line: `hirzla appareil liste`.

## Adding a device { #ajouter-un-appareil }

In version 2.2.0, the device to add is a **workstation** on which you use the **command line**.
The desktop application can certify a new device, but cannot itself be the new device: on first
launch it only offers to create a vault.

You need: the server's invitation link (the same one as for joining), your certifying device
close at hand, and at least **one shared locker** on your account.

**On the new workstation** (N):

1. Run `hirzla coffres enroler ALIAS LIEN` in a terminal (ALIAS is the local name of the new
   vault, LIEN the `hirzla-invitation:…` link, or `@fichier`).
2. The command displays a 20-character **check code**, then waits 10 minutes at most.

**On the certifying device** (E), in the application:

3. Open **Serveur › Ajouter un appareil** (*Server › Add a device*).
4. Enter the code in **Code affiché par l'appareil** (*Code displayed by the device*) and click
   **Chercher l'appareil** (*Find the device*).
5. The application displays the **Empreinte de votre clé de membre** (*Fingerprint of your
   member key*). Compare it, character by character, with the one displayed by the new
   workstation. If they are identical, click **Les empreintes sont identiques : ajouter** (*The
   fingerprints are identical: add*); otherwise **Annuler** (*Cancel*): someone is intercepting.
6. The application displays “Appareil certifié. Terminez sur l'appareil (mot de passe maître) ;
   ce poste attend…” (*Device certified. Finish on the device (master password); this
   workstation is waiting…*).

**Back on the new workstation**:

7. Type `oui` if the fingerprints are identical.
8. Choose the **master password** for this new vault (twice). It is specific to this device.
9. The command replies “Appareil enrôlé : le coffre est rattaché à votre compte et
   synchronisé.” (*Device enrolled: the vault is attached to your account and synchronised.*).
   The certifying device announces “Appareil ajouté à N casier(s) partagé(s).” (*Device added to
   N shared locker(s).*).

On the command line, the certifying device carries out steps 3 to 6 with
`hirzla appareil ajouter CODE`, and `hirzla serveur invitation` displays the link (with a QR
code in a terminal). The application's **Afficher le lien d'invitation en code QR** (*Show the
invitation link as a QR code*) button does the same.

!!! warning "Limitation"
    - The new device receives your **shared lockers**, not the certifying device's personal
      locker: each device has its own.
    - The rendezvous lasts **10 minutes**. After this delay: “L'appareil ne s'est pas présenté
      en 10 minutes : recommencez.” (*The device did not show up within 10 minutes: start
      again.*).
    - Without a shared locker on your account, adding is refused. First create a shared locker
      (see [Shared lockers and roles](casiers-partages.md)).
    - A server running version 1.x refuses enrolment: “Ce serveur ne permet pas encore
      l'enrôlement” (*This server does not yet allow enrollment*).

!!! note "In development"
    Outside the published files: the Android and iOS applications, whose “Rejoindre mon compte”
    (*Join my account*) screen plays the role of the new device. The **Ajouter un appareil**
    card already mentions a phone; in version 2.2.0, only a workstation with the command line
    can join your account. See [Phones](../installer/telephones.md).

## Revoking a device { #revoquer-un-appareil }

1. From a **certifying device**, open **Serveur › Vos appareils** and synchronise.
2. Recognise the device by its code, then click **Révoquer** on its line.
3. Read the confirmation **Révoquer cet appareil ?** (*Revoke this device?*) and click
   **Révoquer**.
4. The application announces “Appareil révoqué dans N casier(s). Leur clé a tourné.” (*Device
   revoked in N locker(s). Their key has been rotated.*) and displays the list of **secrets à
   changer** (*secrets to change*).

![Your devices after a revocation: revoked devices and list of secrets to change](/assets/captures/appareil-revoque-clair.webp){ .capture width="1296" height="1308" loading="lazy" }

What revocation does:

- it is signed by your member key and published in each locker where the device appears;
- the key of each of these lockers is **rotated**: the device can no longer read new versions;
- it is recorded in the key transparency log, even if the device does not appear in any locker;
- it is **permanent**: a revoked device does not come back. To reuse it, add it as a new
  device.

From a device that is not a certifying device: “Ce poste ne détient pas votre clé de membre.
Révoquez l'appareil depuis un appareil de certification.” (*This workstation does not hold your
member key. Revoke the device from a certifying device.*).

On the command line: `hirzla appareil revoquer APPAREIL` (confirm with `oui`, or `--oui`
outside a terminal).

### Secrets to change { #les-secrets-a-changer }

After revocation, the box lists the secrets in the lockers the device could read:
“L'appareil révoqué ne recevra plus rien. Ce qu'il lisait déjà, il a pu le copier : changez
ces mots de passe sur leurs sites ou leurs machines, puis mettez-les à jour ici.” (*The revoked
device will no longer receive anything. Whatever it could already read, it may have copied:
change these passwords on their sites or machines, then update them here.*). Change them,
starting with the most sensitive.

## Erasure on revocation { #effacement-a-la-revocation }

The next time it connects to the server, a revoked device checks its signed revocation, then
**erases its shared lockers** and its attachment to the server. Its personal locker and its
vault are kept; it returns to Self mode. The application displays on it: “Ce poste a été révoqué
depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier
personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel
appareil.” (*This workstation has been revoked from another of your devices. The shared lockers
have been erased from it; your personal locker has been kept. To get them back, add this
workstation to your account as a new device.*).

!!! warning "Limitation"
    Erasure is **cooperative**: it requires a server running version 2.1.0 or later, and a
    device that reconnects with an honest version of Hirzla. A device that stays offline, or
    whose software has been modified, keeps its copy. Whatever it read before, it may have
    copied: only changing the passwords and rotating the keys protect you.

## Lost or stolen device { #appareil-perdu-ou-vole }

1. From another certifying device, **revoke it** immediately (see above). The vault on the lost
   device remains encrypted by its master password, but revocation prevents it from reading
   anything written afterwards.
2. **Change the secrets** in the list displayed after revocation, on their sites and machines,
   then in Hirzla.
3. Inform your organisation's security administrator.

If the lost device was your **only** certifying device, you can no longer revoke or add devices
yourself. Ask the owners of your shared lockers to remove you from each of them (the key is
rotated), then discuss with the administrator what to do with your account. The
[recovery kit](../utiliser/recouvrement.md) only unlocks the vault if you still have a copy of
its file.

!!! warning "Not yet available"
    Specified (ADR 0084) but not yet coded: approval from another of your devices before each
    opening of a shared locker, which would also protect a device stolen together with its
    password. Account recovery by trustees (`roles.md`) is coded in a library but is exposed
    neither in the application nor on the command line.

## If an unknown device appears { #si-un-appareil-inconnu-apparait }

The key transparency log reports “Appareil inconnu inscrit à votre nom” (*Unknown device
enrolled in your name*) when a device you did not enrol is registered under your identity. The
alert carries a **Révoquer cet appareil** (*Revoke this device*) button. Revoke it if you do not
recognise it, and inform your security administrator. See [Server mode alerts](alertes.md).
