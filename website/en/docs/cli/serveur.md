---
title: Server, devices and approvals from the command line
description: "Connect a vault to a hirzlad server with hirzla: invitation, synchronisation, shared lockers and roles, approvals between owners, quarantine, devices."
---

# Server, devices, approvals and organisation

This page describes the `hirzla` commands for Server mode: attaching the vault to a `hirzlad`
server, synchronising, sharing lockers, collecting the approval of other owners, handling
quarantine and managing your devices. The server is blind: it carries encrypted operations and
sees no secret. For the concepts, see [Join a server](../equipe/index.md) and
[Shared lockers and roles](../equipe/casiers-partages.md).

These commands are addressed to the chosen vault (`--coffre`, see
[Getting started](index.md)), which must be unlocked.

## Notation { #notations }

| Notation | Meaning |
| --- | --- |
| `CASIER` | Name of a shared locker, or the beginning of its identifier (at least 4 hexadecimal digits). |
| `MEMBRE` | Identifier of a member of the server (32 hexadecimal digits), displayed by `serveur identite` or `serveur chercher`. |
| `ROLE` | `proprietaire`, `gestionnaire`, `editeur`, `lecteur`, `sans-divulgation`, `auditeur` (the accented forms `propriétaire` and `éditeur` are accepted). |
| `DEMANDE`, `ACCORD`, `LIEN` | The text itself (`hirzla-demande:…`, `hirzla-accord:…`, `hirzla-invitation:…`), or `@FICHIER` to read it from a file. |
| `ID` | Beginning of the identifier of an approval request (at least 4 hexadecimal digits). |
| `OP` | Beginning of the identifier of an operation in quarantine (at least 8 hexadecimal digits). |
| `APPAREIL` | Identifier of a device (32 hexadecimal digits), displayed by `appareil liste`. |

## Attaching the vault to a server { #rattacher-le-coffre-a-un-serveur }

### `serveur identite` { #serveur-identite }

Displays your member identifier, your display name, the fingerprint of your member key (groups
of 5 characters), the workstation and its check code.

```text
hirzla serveur identite [--sortie FICHIER]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--sortie` | file | none | Writes your member public key to FICHIER, to be given to the server administrator. |

```sh
hirzla serveur identite --sortie ma-cle.pub
```

Also pass the displayed fingerprint to the administrator through another channel (in person,
for example): they compare it before creating your account.

### `serveur rejoindre` { #serveur-rejoindre }

Attaches the vault to the server. Usual form, with the invitation link supplied by the
administrator (address, site authority and server fingerprint in a single text):

```text
hirzla serveur rejoindre LIEN
hirzla serveur rejoindre ADRESSE --ac PEM [--empreinte E]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `LIEN` | `hirzla-invitation:…` or `@FICHIER` | none | Invitation link. The fingerprint it contains is compared with the key presented by the server before anything is sent. |
| `ADRESSE` | `hirzla://hôte[:port]` | none | Server address, without an invitation link. |
| `--ac` | PEM file | required with ADRESSE | Certificate of the site authority. |
| `--empreinte` | 20 characters | none | Server fingerprint. Without it, the server is registered as unverified and nothing is sent to it before `serveur confirmer`. |

```sh
hirzla serveur rejoindre @invitation.txt
```

To create a new attached vault directly, or to add this device to your account, see
[`coffres rejoindre` and `coffres enroler`](coffre.md#coffres-rejoindre).

### `serveur confirmer` { #serveur-confirmer }

Confirms the server fingerprint, verified out of band with the administrator. Only needed after
`serveur rejoindre ADRESSE` without `--empreinte`.

```text
hirzla serveur confirmer EMPREINTE
```

EMPREINTE: 20 characters (letters A to Z and digits 2 to 7).

```sh
hirzla serveur confirmer ABCDEFGHIJKLMNOPQRST
```

If the fingerprint displayed differs from the one the administrator gave you, do not confirm
and let them know.

### `serveur invitation` { #serveur-invitation }

Since 2.1.0. Displays the invitation link of the attached server. In a terminal, also displays
its QR code, to be scanned with the device to add.

```text
hirzla serveur invitation
```

```sh
hirzla serveur invitation
```

## Synchronising { #synchroniser }

### `serveur etat` and `serveur sync` { #serveur-etat-et-serveur-sync }

```text
hirzla serveur etat
hirzla serveur sync
```

| Command | Effect |
| --- | --- |
| `serveur etat` | Server address, fingerprint (verified or not), state of the key log, and for each shared locker: identifier, name, your role, changes to send, pending, in quarantine, access withdrawn, writes frozen. In Self mode: “Aucun serveur rattaché (mode Self).” (*No server attached (Self mode).*) |
| `serveur sync` | Synchronises the shared lockers and displays, per locker, the operations received, sent and refused, and any withdrawn access. |

```sh
hirzla serveur sync
```

Only shared lockers go to the server; the personal locker is never synchronised. See
[Quarantine, freeze, suspicious log](../equipe/alertes.md) for the states reported.

## Identifying other members { #identifier-les-autres-membres }

### `serveur nom` { #serveur-nom }

Gives your member key the name displayed to other members (64 bytes at most), signed by your
key and recorded in the log. A member only appears in searches once they have recorded their
name.

```text
hirzla serveur nom NOM
```

`""` removes the name.

```sh
hirzla serveur nom "Camille Martin"
```

### `serveur chercher` { #serveur-chercher }

Searches for members by their display name. Each line gives the member's identifier, their
fingerprint, whether it has been compared, and their name.

```text
hirzla serveur chercher TEXTE
```

```sh
hirzla serveur chercher camille
```

A name proves nothing: compare the fingerprint with the person before sharing.

### `serveur verifier` { #serveur-verifier }

Records that you have compared a member's fingerprint out of band.

```text
hirzla serveur verifier MEMBRE EMPREINTE
```

```sh
hirzla serveur verifier 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e ABCDE-FGHIJ-KLMNO-PQRST
```

## Shared lockers { #casiers-partages }

### `casier creer`, `casier membres`, `casier ajouter`, `casier retirer` { #casier-creer-casier-membres-casier-ajouter-casier-retirer }

```text
hirzla casier creer NOM
hirzla casier membres CASIER
hirzla casier ajouter CASIER MEMBRE ROLE [--empreinte E]
hirzla casier retirer CASIER MEMBRE
```

| Command | Effect |
| --- | --- |
| `casier creer` | Creates a shared locker. |
| `casier membres` | Lists the locker's members, their role and their workstations. |
| `casier ajouter` | Gives a member a role, or changes their role. |
| `casier retirer` | Removes a member from the locker. |

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--empreinte` | fingerprint | none | `casier ajouter` only: expected fingerprint of the member's key. |

```sh
hirzla casier creer "Exploitation"
hirzla casier ajouter Exploitation 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e editeur
```

Roles and permissions: [Shared lockers and roles](../equipe/casiers-partages.md). A shared
locker cannot be exported: only the personal locker and local (imported) lockers can be
exported ([`casier exporter`](secrets.md#casier-exporter)).

### `quarantaine` { #quarantaine }

Lists the operations in quarantine for a locker (written while their author was being removed,
or on a divergent branch), or accepts or rejects them. Reserved for owners.

```text
hirzla quarantaine CASIER
hirzla quarantaine CASIER accepter OP…
hirzla quarantaine CASIER rejeter OP…
```

```sh
hirzla quarantaine Exploitation rejeter 9a1b2c3d
```

## Approvals between owners { #accords-entre-proprietaires }

Some actions on a shared locker require the approval of other owners (quorum): removing a more
senior owner, changing their role, changing the quorum. See
[Approvals and quorum](../equipe/accords.md).

### `accord preparer` { #accord-preparer }

Prepares the request and writes it to standard output (`hirzla-demande:…`).

```text
hirzla accord preparer CASIER retrait MEMBRE
hirzla accord preparer CASIER role MEMBRE ROLE
hirzla accord preparer CASIER quorum N
```

```sh
hirzla accord preparer Exploitation quorum 3 > demande.txt
```

### `accord envoyer`, `accord recues`, `accord repondre` { #accord-envoyer-accord-recues-accord-repondre }

Exchanges requests through the server, which carries them sealed and can neither read nor sign
them.

```text
hirzla accord envoyer ID
hirzla accord recues
hirzla accord repondre ID accepter|refuser
```

| Command | Effect |
| --- | --- |
| `accord envoyer` | Sends the request to the other owners. |
| `accord recues` | Lists the requests received, to be examined. |
| `accord repondre` | Signs (`accepter`, after typing `oui`) or refuses a received request, and sends the response back. |

The accented forms `reçues` and `répondre` are accepted.

```sh
hirzla accord recues
hirzla accord repondre 7c41 accepter
```

Before accepting, check in person that the request really comes from its author. After
`accord envoyer`, CLI 2.2.0 suggests “hirzla sync”: the exact command is `hirzla serveur sync`
(fixed in the next version).

### `accord voir`, `accord signer`, `accord ajouter` { #accord-voir-accord-signer-accord-ajouter }

Exchange by copying, without going through the server.

```text
hirzla accord voir DEMANDE
hirzla accord signer DEMANDE
hirzla accord ajouter ACCORD
```

| Command | Effect |
| --- | --- |
| `accord voir` | Shows what the request would do (locker, action, requester) and whether you can sign it, without signing it. |
| `accord signer` | Signs the request and writes the approval (`hirzla-accord:…`) to return to the requester. Asks for **no confirmation**: run `accord voir` first. |
| `accord ajouter` | Attaches a received approval to your request. |

```sh
hirzla accord voir @demande.txt
hirzla accord signer @demande.txt > accord.txt
```

### `accord liste`, `accord appliquer`, `accord annuler` { #accord-liste-accord-appliquer-accord-annuler }

```text
hirzla accord liste [CASIER]
hirzla accord appliquer ID
hirzla accord annuler ID
```

| Command | Effect |
| --- | --- |
| `accord liste` | Pending requests and approvals collected, for all lockers or a single one. |
| `accord appliquer` | Publishes the action once the quorum is reached. |
| `accord annuler` | Abandons a request. |

```sh
hirzla accord appliquer 7c41
```

## Your devices { #vos-appareils }

See [Your devices](../equipe/appareils.md).

### `appareil liste` { #appareil-liste }

Since 2.1.0. Lists your devices: identifier, state (revoked or not), code displayed when joining
the account, enrolment date and number of lockers. Useful for finding a lost or stolen phone.

```text
hirzla appareil liste
```

```sh
hirzla appareil liste
```

### `appareil ajouter` { #appareil-ajouter }

Since 2.1.0. Certifies a new device in your account, from a certifying device attached to the
server. Requires a terminal.

```text
hirzla appareil ajouter CODE
```

CODE: 20-character code displayed by the new device (`hirzla coffres enroler`). Compare the
fingerprint of your member key displayed on both devices, type `oui`, then the CLI waits up to
10 minutes for the new device to finish. Your workstation must have at least one shared locker;
the new device receives the shared lockers, not your personal locker.

```sh
hirzla appareil ajouter ABCD2EFGH3IJKL4MNOP5
```

### `appareil revoquer` { #appareil-revoquer }

Revokes another device enrolled in your name (lost, stolen or unknown), from a certifying
device. The keys of the lockers concerned are renewed. Revocation is permanent.

```text
hirzla appareil revoquer APPAREIL [--oui]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--oui` | none | absent | No confirmation request. Required outside a terminal. |

```sh
hirzla appareil revoquer 5e0d1f2a3b4c5d6e7f8091a2b3c4d5e6
```

## Organisation { #organisation }

!!! info "Next version"
    Available on the development branch, not yet in a released version (2.2.0).

The `organisation` commands manage account types (internal, contractor, machine) and the
organisation policy of a server. They are not in any released version; their form may still
change. See [Account types and organisation policy](../equipe/organisation.md).

```text
hirzla organisation politique
hirzla organisation creer-politique
hirzla organisation confirmer EMPREINTE
hirzla organisation comptes
hirzla organisation type MEMBRE interne|prestataire|machine [--echeance DATE]
hirzla organisation proposer FICHIER
```

| Command | Planned effect |
| --- | --- |
| `organisation politique` | Policy applied to the vault: account type, expiry date, policy locker, rules and settings brought down. |
| `organisation creer-politique` | Creates the policy locker (once) and writes its identifier and fingerprint, to be passed to the server administrator. |
| `organisation confirmer` | Confirms the fingerprint of the policy locker, compared out of band. |
| `organisation comptes` | Accounts and types (owners of the policy locker). |
| `organisation type` | Gives an account its type. `--echeance`: `AAAA-MM-JJ` (end of day, UTC) or `AAAA-MM-JJTHH:MMZ`, for `prestataire` or `machine` only. |
| `organisation proposer` | Reads a rules file (sections `[interne]`, `[prestataire]`, `[machine]`, lines `clé = valeur`) and prepares an approval request to be signed by other owners. |
