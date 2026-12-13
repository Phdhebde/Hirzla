---
title: Blind server and key transparency
description: "What the Hirzla hirzlad server sees and does not see: end-to-end encryption, roles carried by keys, key transparency log."
---

# Blind server and key transparency

This page explains what the `hirzlad` server sees, what it does not see, and how workstations
detect a server that cheats. In short: `hirzlad` relays operations encrypted and signed on the
workstations; it holds no locker key, can neither read a secret nor grant itself a right, and a
transparency log lets workstations spot a substituted key.

## What `hirzlad` sees, and what it does not { #ce-que-voit-hirzlad-et-ce-quil-ne-voit-pas }

| The server sees | The server does not see |
| --- | --- |
| The (random) identifiers of members, devices and lockers | The content of secrets, their history |
| The sizes of operations, padded | Titles, usernames, addresses, notes |
| Connection times, the date of last authentication (to the day) | Locker names |
| The graph of operations (what depends on what), compaction acknowledgements | Locker keys and data keys |
| The display name each member has chosen (optional) | The master password, the recovery kit |
| The **public** keys of members and devices | Private keys |

Each record is also sealed a second time with a server storage key, itself protected by the
seal (Shamir sharing among trustees, see [Seal and unsealing](../administrer/sceau.md)). A record
that is moved, reordered or copied from another server does not open. This second sealing is not
what protects the secrets: they are already encrypted on the workstation. The server's audit
log, for its part, is in clear by design (verifiable without a key) and contains no secret.

A test in the repository simulates a **total compromise** of the server (access to everything
it stores and to its keys) and checks that it unseals no secret and forges no grant. Another
test checks, under `strace`, that `hirzlad` opens no outbound connection.

## Roles carried by keys { #des-roles-portes-par-des-cles }

A right is not a row in a server database: it is a key or a signature.

- **Reading** a locker requires holding an envelope of its key, encrypted in hybrid fashion
  (ML-KEM-1024 + P-384) for one of your devices.
- **Writing** requires a device signature that the other workstations admit, in view of the
  grants already received.
- **Grants** are signed by an owner of the locker. The server cannot manufacture them.
- Six roles exist: `Owner`, `Manager`, `Editor`, `Reader`, `BlindUser` (user without
  disclosure, for the Hornn bastion) and `Auditor`, granted locker by locker. The organisation
  and secret levels and groups are specified (ADR 0020) and understood by the rights engine, but
  no client grants them yet.

The core checks rights before issuing an operation; the server filters as well, but its decision
is not what provides the protection. See [Shared lockers and roles](../equipe/casiers-partages.md).

!!! warning "Limitation"
    The organisation policy (account types, rules) is signed, but enforced by the workstation's
    core: a modified client can ignore it.

## The key transparency log { #le-registre-de-transparence-des-cles }

In an end-to-end encrypted system, the server distributes the public keys. If it substituted
one, it would receive the next share. The log makes this substitution detectable.

### How it works { #comment-il-fonctionne }

- `hirzlad` keeps an **append-only** log: each member's key, each device's certificate, each
  device revocation, each removal of a member from a locker, each member's profile (display
  name).
- The entries form a Merkle tree (RFC 9162) using SHA-384. After each addition, the server signs
  a **head** (size and root) with its hybrid key, which the workstations pin.
- Each Server mode workstation **replicates all the entries**, recomputes the root itself and
  keeps the latest head. It checks that a recipient is recorded, with the right key, before
  wrapping a locker key for them.

### What it detects { #ce-quil-detecte }

| Situation | What the workstation does |
| --- | --- |
| A spoofed member key, or a device, revocation or display name recorded in your name without your knowledge | Alert; the application offers to revoke the unknown device |
| A different recomputed root, a size that decreases, a modified entry, a log rule violated, an incompatible head from a peer | Log flagged as **suspect**: no new shares or grants, until the administrator decides. Reading and writing continue |
| A server rollback (restore from a backup) after a restart | Suspect log |
| A key received that differs from the one recorded | Envelope refused, alert |
| A revocation announced but withheld for more than an hour | The locker becomes read-only (frozen) |
| Your own device not recorded within the hour | Alert “inscription retenue” (*enrolment withheld*) |

A suspect log never becomes healthy again on its own. See
[Quarantine, freezing, suspect log](../equipe/alertes.md).

### What it does not detect { #ce-quil-ne-detecte-pas }

- **Before the first head is received**, verification relies on trust on first contact: compare
  the server fingerprint out of band when connecting to the server, and a member's fingerprint
  before the first sensitive share.
- A new workstation does not detect a server restored from a backup.
- The log does not tell you that the holder of a key is the person you think it is: only the
  fingerprint compared out of band proves that.
- The log provides detection, not prevention: a stolen, unlocked certifying device can enrol a
  rogue device; you are warned about it.

!!! warning "Limitation"
    **Exchange of heads between workstations: partial.** The specification provides for each
    workstation to periodically publish its log head in a `Checkpoint` operation, so that a fork
    (two different logs shown to two workstations) becomes provable. In 2.2.0, the core
    **verifies** the `Checkpoint` heads it receives, but **emits none**. A divergent view shown
    persistently to two workstations that do not talk to each other is therefore not detected by
    this means. No external witness co-signs the heads.

Full specification:
[`docs/transparence.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md)
(in French).

## Quorum, quarantine and freezing { #quorum-quarantaine-et-gel }

| Mechanism | In short |
| --- | --- |
| **Quorum** | An owner can on their own remove only a more recent owner. Removing a more senior owner requires the approval of other owners (2 by default, from 2 to 16). Approval requests go through the server, sealed; the person targeted receives a decoy package of the same size, so that the server cannot tell who is targeted |
| **Quarantine** | A write concurrent with a removal (written “at the same time”) is set aside. An owner can accept it; otherwise it is automatically rejected after 7 days |
| **Freezing** | If a revocation announced by the log does not arrive within the hour, the workstation suspends its writes in the locker and stops wrapping keys for the member concerned |

Details: [Approvals and quorum](../equipe/accords.md) and
[Quarantine, freezing, suspect log](../equipe/alertes.md).

## Revocation { #revocation }

- **Revoking a device**: the member key signs the revocation, the key of each locker concerned
  is rotated, and the **Vos appareils** (*Your devices*) list shows the secrets the device could
  read and which must be changed. At its next connection, the revoked device verifies the
  revocation and erases its shared lockers and its connection to the server. This erasure is
  cooperative: a device that stays offline or has been modified does not apply it. The server
  cannot trigger it without a revocation signed with the member key.
- **Removing a member from a locker**: the locker key is rotated and the secrets are resealed as
  writes occur. What they have already read remains in their possession.

See [Your devices: adding, revoking, lost device](../equipe/appareils.md).
