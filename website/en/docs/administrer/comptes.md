---
title: Accounts and invitations
description: "Create member accounts on hirzlad, the self-hosted Hirzla password manager server, check their fingerprint and produce their invitation link."
---

# Accounts and invitations

This page creates a member's account on `hirzlad` and produces the invitation link that
connects their workstation to the server.

An **account** is a person's public member key, recorded in the server's transparency log.
The administrator never sees a password or a private key: they receive a file of public keys,
check its fingerprint over another channel, then record it.

## Overview { #vue-densemble }

| Step | Who | How |
| --- | --- | --- |
| 1. Export their identity | The member | **Serveur › Votre identité › Enregistrer votre clé publique…** (*Server › Your identity › Save your public key…*), or `hirzla serveur identite --sortie membre.pub` |
| 2. Send the file and their key fingerprint | The member | The file by any means; the fingerprint (20 characters) over **another channel** (telephone, in person) |
| 3. Create the account | The administrator | `hirzlad admin creer-compte` |
| 4. Produce the invitation link | The administrator | `hirzlad invitation` (once for everyone) |
| 5. Send the link and the server fingerprint | The administrator | The link by internal messaging, the server fingerprint over another channel |
| 6. Join | The member | **Serveur › Rejoindre un serveur** (*Server › Join a server*), or `hirzla serveur rejoindre LIEN` ([Joining a server](../equipe/index.md)) |

Steps 3 and 6 can happen in either order: a workstation that joins before its account is
created is connected, but the server only recognises it once the account exists.

## Creating an account { #creer-un-compte }

The server must be unsealed ([Seal](sceau.md)). With the common options `$ADM`:

```sh
hirzlad admin creer-compte $ADM --membre membre.pub --empreinte "ABCDE FGHIJ KLMNO PQRS2"
```

```text
Compte créé.
Membre : 3f9c…
Empreinte de la clé de membre : ABCDE FGHIJ KLMNO PQRS2
Compte : 59eb…
Rang dans le journal des clés : 4
```

- `--membre`: the file produced by `hirzla serveur identite --sortie` (64 KiB at most).
- `--empreinte`: the fingerprint of the member's key, read over another channel. It is written
  as 20 characters (letters A to Z, digits 2 to 7); spaces, hyphens and lower case are accepted.
  The option is optional for the command, but **always give it**: `hirzlad` compares the
  file's fingerprint before any connection, and refuses without creating anything if they differ.

| Message | Cause |
| --- | --- |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | The file does not match the fingerprint given: the file was replaced or there is a typing error. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | The member already has an account, or the key is invalid. |
| `fichier de clé de membre non valide (attendu : « hirzla serveur identite --sortie »).` | This is not a Hirzla identity file. |

The record is public within the server: workstations check each key in the transparency log
before sharing a locker with it.

## Producing the invitation link { #produire-le-lien-dinvitation }

The invitation link gathers what a workstation needs to join the server: the address, the
certificate of the site's authority and the server fingerprint. It is **the same for all**
members and contains **no secret**.

```sh
/opt/hirzlad/hirzlad invitation --data /var/lib/hirzlad \
    --address hirzla://coffre.exemple.fr --ca ac-site.pem > invitation.txt
```

- The link (`hirzla-invitation:…`) is written to standard output.
- `--address`: `hirzla://HÔTE` or `hirzla://HÔTE:PORT`, without `/`, `@`, `?` or `#`. The host can
  be a DNS name (the workstation resolves it) or an IP address; it must appear in the
  certificate of the device port. Without a port, the workstation uses 7443.
- `--ca`: the PEM certificate of the authority that issued the device port certificate
  (64 KiB at most).
- The command reads the clear header of the data directory. It unseals nothing, does not take
  the lock and works while the server is running. Run it under an account that can read
  `hirzlad.seal` (for example `sudo -u hirzlad`).

## Sending the server fingerprint { #transmettre-lempreinte-du-serveur }

The link already contains the server fingerprint, and the workstation compares it with the key
presented before authenticating. Give it over another channel all the same, so that a member
can check a link received by messaging, or join without a link (address, CA certificate and
fingerprint entered separately).

The fingerprint to send is the **`fingerprint`** line displayed by `hirzlad init`:
20 base32 characters, for example `QLIZV4AESMWUVWVR3JJ3`. It is the only form workstations
accept.

!!! warning "Do not send `server_key_fingerprint`"
    `server_key_fingerprint` (96 hexadecimal characters) and “Empreinte de la clé du serveur”
    (*server key fingerprint*) in `hirzlad admin etat` are the full SHA-384 of the same key.
    Workstations do not accept it.

No command displays the `fingerprint` line again. If you have lost it, it can be derived from
the long form, taken from `hirzlad admin etat`: it is the first 20 characters of the base32 of
the same SHA-384.

```sh
printf %s "EMPREINTE_HEXADECIMALE_DE_96_CARACTERES" | tr a-f A-F \
    | basenc --base16 -d | base32 -w0 | cut -c1-20
```

## When a member leaves the organisation { #quand-un-membre-quitte-lorganisation }

`hirzlad admin` has **no command to list, disable or delete an account**. A departure is
handled from the workstations:

1. The owners of each shared locker remove the member; the locker key is rotated
   ([Shared lockers and roles](../equipe/casiers-partages.md)).
2. If they cooperate, the member revokes their devices from their certifying device
   ([Your devices](../equipe/appareils.md)): a revocation is signed with their member key,
   and nobody else can do it. The server then refuses any session from a revoked device.
3. Change the passwords of the secrets the member could read.

!!! warning "Limitation"
    Removal from a locker does not yet erase the copy that the member's devices keep of it
    (ADR 0089, open point). A revoked device erases its vault at its next connection
    (version 2.1.0, server 2.1 or later), but a device that never reconnects keeps what it
    had already read.

## Account types and policy locker { #types-de-compte-et-casier-de-politique }

!!! info "Next version"
    Available on the development branch, not yet in a published release (2.2.0).

The next version introduces account types (internal, contractor, machine) and an organisation
policy, published by an owner in a **policy locker** (ADR 0086). The administrator neither
chooses nor changes the type of an account; their role is limited to:

1. Registering the policy locker **once**, with the identifier (32 hexadecimal characters)
   and the fingerprint that the owner gives them out of band:

    ```sh
    hirzlad admin casier-de-politique $ADM --casier ID --empreinte EMPREINTE
    ```

    A second registration is refused: changing the policy locker amounts to changing
    organisation.

2. Then producing **version 2** invitation links, which carry this locker. `hirzlad
   invitation` does this automatically once it is registered. A workstation running version
   2.2.0 or earlier refuses a version 2 link: the `--v1` option still produces a version 1 link.

In this version, the server also refuses the session of an account whose expiry date has
passed. Registering the policy locker moves the data directory to version 6, with no way back
([Updating `hirzlad`](mise-a-jour.md)). See also
[Account types and organisation policy](../equipe/organisation.md).
