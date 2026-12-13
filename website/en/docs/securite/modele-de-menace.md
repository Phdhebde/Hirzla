---
title: Threat model and limitations
description: "Threat model of the Hirzla password manager: assets, attackers, what is protected and what is not (compromised workstation, SSD, revocation)."
---

# Threat model and limitations

This page sets out who and what Hirzla 2.2.0 protects your secrets against, and above all what
it does not protect against. The starting point is pessimistic: the disk, the network, the
server and a lone administrator are assumed to be hostile, and today's traffic is assumed to be
recorded so that it can be decrypted later by a quantum computer.

The reference document is
[`docs/modele-de-menace.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md)
(in French), supplemented by the
[security target](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
(in French). Both documents are dated 2026-11-15 and lag behind the code on a few points
(hardware unlocking, freezing, approvals and quarantine have been delivered since). This page
reflects version 2.2.0.

## What is protected (the assets) { #ce-qui-est-protege-les-actifs }

- Secrets, their metadata (titles, addresses, locker names) and their history.
- Keys: device key, member key, device keys, locker keys, server keys, publisher key.
- The shares of the recovery kit and of the server seal.
- The audit log and the transparency log.
- Role grants and the list of each member's devices.
- The Server mode state on the workstation (pinned server key, operations not yet sent).
- The delivery chain: binaries, client manifest, update packages.

## The attackers considered { #les-attaquants-consideres }

| Attacker | Capability | Main countermeasure |
| --- | --- | --- |
| Network eavesdropper, with future quantum capability | Record traffic, decrypt it later | Hybrid end-to-end encryption (ML-KEM-1024 + P-384), hybrid TLS 1.3 |
| Compromised server, or one restored from a backup | Read and modify everything the server stores; make a revocation be forgotten | Blind server, signed operations, transparency log replicated by the workstations |
| Malicious server administrator | Grant themselves a role, substitute a public key | Grants signed by an owner, pinned server key, alert to the member |
| Thief of a powered-off workstation | Copy the vault cold | Sealed vault, Argon2id; revocation of that device alone |
| Malware without administrator rights | Talk to the core, replace a client | Authenticated local channel, signed client manifest, hardened core |
| Phishing site | Obtain a fill | Filling on the exact origin, decided by the core |
| Removed member or device | Keep reading or writing | Locker key rotation, quarantine of writes concurrent with the removal |
| Malicious locker owner | Remove the other owners | Quorum required to remove a more senior owner |
| Supply chain attacker | Deliver a booby-trapped binary or update | Pinned dependencies, `cargo deny`, manifest and packages signed with a hybrid signature, Sigstore provenance |
| Author of a booby-trapped file (KeePass, CSV, export, vault, share) | Crash or exhaust the core | Strict and bounded decoders, 17 fuzzing targets |
| Share thief | Open a vault or unseal the server | Shamir threshold `t`, signed and verified shares, rate-limited attempts |

## What Hirzla guarantees { #ce-que-hirzla-garantit }

- **Confidentiality against the server and the network**, including against a quantum adversary
  for the content of secrets.
- **Integrity and authenticity** of operations and role grants: an operation not signed by an
  admitted device is refused.
- **Detection of a key substituted** by the server, once the transparency log has been received.
- **Vault copied cold**: the master password (Argon2id) or another enrolled unlock method is
  required.
- **Unsigned client refused** by the core in a published version.
- **Signed offline updates**, with no rollback to an earlier version by this route.
- **Malformed input bounded** before any costly computation.

## What Hirzla does not protect against { #ce-que-hirzla-ne-protege-pas }

### A workstation compromised while the vault is unlocked { #le-poste-compromis-pendant-que-le-coffre-est-ouvert }

An attacker who is an administrator of the workstation, or malware active in your session while
the vault is unlocked, reads what you read. Software running under your account can also launch
and drive a genuine signed client. Core isolation and automatic locking narrow the window, but
do not close it.

### A weak master password { #un-mot-de-passe-maitre-faible }

Except for a vault bound to the workstation (macOS only), a copied vault is protected only by
Argon2id and by the strength of your password. An enrolled FIDO2 key also opens a copy of the
vault on another machine, with the physical key and its PIN.

### Windows Hello and Touch ID { #windows-hello-et-touch-id }

These two methods rely on RSA and P-256, with no post-quantum variant. They are disabled by
default and require explicit acceptance of the risk. See
[Post-quantum cryptography](cryptographie.md#ce-qui-nest-pas-post-quantique).

### Physical erasure { #leffacement-physique }

On an SSD or a journaling file system, physical erasure of a file is not guaranteed. Deleting a
vault from the device removes access through the application, but does not overwrite the file.
Purging erases the data keys (cryptographic erasure), with no guarantee regarding the copies
that the medium keeps.

### Memory { #la-memoire }

The core's memory is not locked on macOS, on Windows, and on Linux without
`LimitMEMLOCK=infinity`. During a KeePass import, the internal buffers of two parsing libraries
(`flate2`, `quick-xml`) are not erased. The application's web view keeps the secret you display
for as long as it is on screen.

### What has already been read { #ce-qui-a-deja-ete-lu }

A removed member or device keeps what it has already read or copied. A version written at the
very moment of its removal may remain readable to it. After a revocation, change sensitive
passwords: the application lists the secrets concerned.

### A revoked device that stays offline { #lappareil-revoque-hors-ligne }

Erasing a revoked device (2.1.0) is **cooperative**: the device erases its shared lockers at its
next connection, after verifying the revocation signed with the member key. A device that stays
offline, or a modified client, does not apply it. Removing a member from a locker does not yet
erase that locker from their devices.

### Trust on first contact { #la-confiance-au-premier-contact }

Before the workstation has received the first head of the transparency log, a malicious server
can substitute a key: only an out-of-band fingerprint comparison (in person, by telephone)
detects it. Compare the server fingerprint when connecting to the server, and a member's
fingerprint before entrusting them with a sensitive locker. A new workstation also does not
detect a server restored from a backup.

### Rolling back a local vault { #le-retour-en-arriere-dun-coffre-local }

Replacing the vault file with an older copy is not detected offline: no hardware counter is
used. In Server mode, synchronisation reveals it.

### Metadata seen by the server { #les-metadonnees-vues-par-le-serveur }

Locker and member identifiers, (padded) sizes, connection times, the graph of operations,
compaction acknowledgements, date of last authentication to the nearest day. See
[Blind server](serveur-aveugle.md).

### Locker owners { #les-proprietaires-de-casier }

A malicious senior owner who acts first wins. With two owners and the default quorum of 2, the
more recent owner cannot remove the more senior one.

### A stolen, unlocked certifying device { #un-appareil-de-certification-vole-et-deverrouille }

It can certify rogue devices in the member's name. This is **detected** (alert
“unknown device registered in your name”, *unknown device enrolled in your name*), not prevented.
Revoke the rogue device.

### The delivery chain { #la-chaine-de-livraison }

- The publisher key signs the client manifests in GitHub's integration pipeline, where it is
  stored as a secret (accepted risk,
  [ADR 0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md),
  in French).
- No online check: a revoked certificate or key remains accepted until the next update.
- The desktop application's check for new versions
  ([ADR 0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md),
  in French) is turned off by default. When the user, the organisation policy or the computer's
  administration file turns it on, it only trusts a release notice signed with the publisher key
  and checks the installer's SHA-384 fingerprint before running it. A source that is cut off or
  hijacked can withhold new notices but cannot forge one: it is reported as “silent” after 30
  days without an answer or when the notice expires.
- Anyone who can write to the installation directory can reinstall an older complete version.
  The installers (MSI, deb, rpm, pkg) do not prevent a rollback.

### Decoys and other announced features not coded { #leurres-et-autres-fonctions-annoncees-non-codees }

!!! warning "Not yet available"
    Specified but not yet coded: **decoy credentials** (thief traps), announced in
    `docs/architecture.md`, do not exist; only an audit event type is reserved, and it is never
    emitted. Likewise, approval of a device before unsealing (ADR 0084, proposed) and the locked
    allocator (ADR 0060, proposed) have no code.

### Everything else { #le-reste }

- **Denial of service**: bounded by quotas and timeouts, with no guarantee of resistance.
- **Physical side channels** (emanations, power consumption): out of scope; the code compares
  secrets in constant time.
- **Dependencies without a published audit**: `argon2` and `vsss-rs`. SQLite, written in C,
  reads the vault file, which may come from a third party.
- **Mobile applications**: not among the published files. On iOS, the core runs in the
  application's process (no process isolation).

!!! note "In development"
    Not among the published files: Android and iOS applications. They are not covered by this
    page.

## Assumptions of use { #hypotheses-dusage }

These protections hold if:

- the workstation's system is not compromised at administrator level while the vault is
  unlocked;
- the executables directory is writable only by the administrator;
- you choose a strong master password;
- the trustees of the kit or the seal keep their shares separately and offline;
- fingerprints are compared out of band before the first sensitive share.

See also [Quarantine, freezing, suspect log](../equipe/alertes.md) and
[Your devices](../equipe/appareils.md).
