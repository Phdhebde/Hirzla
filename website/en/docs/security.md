---
title: How Hirzla protects your secrets
description: "How the Hirzla password manager protects your secrets: isolated core, local post-quantum encryption, blind self-hosted server, key transparency, known limits."
---

# How Hirzla protects your secrets

In short: your secrets are encrypted and decrypted on your computer, by a separate process (the
core) that alone holds the keys. In Server mode, the `hirzlad` server only relays encrypted data
and holds no key able to open it. This page summarises the protections of Hirzla 2.2.0 and their
limits. Full pages in French: [Sécurité](https://docs.hirzla.fr/securite/) and
[Modèle de menace et limites](https://docs.hirzla.fr/securite/modele-de-menace/).

Designed following ANSSI recommendations. Neither certified nor qualified to date. No independent
audit has taken place.

## An isolated core holds the keys

The `hirzla-core` process is separate from the app, the extension and the command line. Since
2.1.0, each unlocked vault has its own core (16 vaults at most).

- Clients talk to it over a local channel: a Unix socket in a `0700` directory on Linux and macOS,
  a named pipe on Windows. No TCP port is opened.
- The core checks the client's account, then its executable: in a published version, each client
  must be listed in the **client manifest** signed by the publisher key. Each client likewise
  checks the core before sending it anything. This is not an Authenticode or Apple signature.
- The browser extension gets a restricted profile: it cannot list the vault, only reads logins
  for the exact origin of the page, and never sees the master password.

| System | Core hardening |
| --- | --- |
| Linux | Memory dumps forbidden (`PR_SET_DUMPABLE` set to 0, which also blocks `ptrace` by the same user), `core` file disabled, memory locked with `mlockall` **only if** the `RLIMIT_MEMLOCK` limit allows it |
| macOS | Debugging refused (`PT_DENY_ATTACH`), `core` file disabled, memory not locked |
| Windows | Process access rights restricted (other processes cannot read or write its memory), partial protection because the owning account can change these rights; memory not locked, memory dumps not forbidden |

## Encryption happens on the device

Each version of a secret is encrypted with AES-256-GCM under its own key, itself wrapped by the
key of its locker. Locker keys are passed to other devices by a **hybrid** key establishment:
elliptic curve P-384 and ML-KEM-1024 (FIPS 203), combined so that both must be broken. Every
signature is hybrid too: ECDSA P-384 and ML-DSA-87 (FIPS 204), both must be valid. The local vault
is sealed by a key protected by your master password, derived with Argon2id. Details:
[Post-quantum cryptography](cryptography.md).

## The server is blind

In Server mode, `hirzlad` stores and relays encrypted, signed operations. It holds no locker key:
a fully compromised server unseals no secret and cannot grant itself a role. A test in the
repository simulates a total compromise of the server and checks this. The server does see
metadata.

| The server sees | The server does not see |
| --- | --- |
| The (random) identifiers of members, devices and lockers | The content of secrets, their history |
| Operation sizes, padded | Titles, usernames, addresses, notes |
| Connection times, date of last authentication (to the day) | Locker names |
| The operation graph, compaction acknowledgements | Locker keys and data keys |
| The display name each member chose (optional) | The master password, the recovery kit |
| **Public** keys of members and devices | Private keys |

## Rights are keys

Reading a locker requires holding an envelope of its key, encrypted for your device. Writing
requires a device signature that the other members accept. Role assignments are signed by a
locker owner: the server cannot forge one. Removing a member rotates the locker key. Removing an
owner who is more senior requires the approval of other owners (quorum, 2 by default).

## The key transparency log

The server distributes public keys; if it substituted one, it would receive the next share. The
transparency log makes this detectable.

- `hirzlad` keeps an **append-only** log of member keys, device certificates, device revocations,
  removals from lockers and display names, as a Merkle tree (RFC 9162) in SHA-384. After each
  addition, the server signs a **head** with its hybrid key, pinned by the devices.
- Each device in Server mode replicates all entries, recomputes the root and keeps the last head.
  It checks that a recipient is registered with the right key before wrapping a locker key for
  them.
- A shrinking or inconsistent log (for example after the server is restored from a backup) is
  marked **suspect** on the device: no new sharing or role assignment, while reading and writing
  continue. A suspect log never becomes healthy again on its own.

!!! warning "Limitation"
    Before the first head is received, verification relies on trust on first use: compare the
    server fingerprint out of band when joining, and a member's fingerprint before the first
    sensitive share. In 2.2.0, the core checks the `Checkpoint` heads it receives but emits none,
    so a divergent view shown durably to two devices that do not talk to each other is not
    detected this way. No external witness co-signs the heads.

## Offline, no telemetry

- Self mode works with no network at all. Server mode only contacts the server you configured.
- No telemetry, no online update check, no CDN, no online certificate check.
- `hirzlad` opens no outgoing connection: a test runs it under `strace` for a full life cycle and
  fails at the first `connect`.
- If you name the server by a host name, the device resolves it through the system DNS. On a
  sensitive network, use an IP address.

| Protection | Default behaviour |
| --- | --- |
| Auto-lock | After 300 s of inactivity (adjustable from 30 s to 24 h), on sleep, on session lock |
| Clipboard | Cleared after 30 s (adjustable from 5 to 600 s), only if its content has not changed |
| Password attempts | 3 free failures, then a growing delay up to 300 s |
| Filling | On the exact stored origin, decided by the core |

## Limits

Hirzla does **not** protect against the following:

- **A computer compromised while the vault is unlocked.** An attacker with administrator rights,
  or malware active in your session, reads what you read. Software running under your account can
  also launch and drive a genuine signed client.
- **A weak master password.** Except for a device-bound vault (macOS only), a copied vault is
  protected only by Argon2id and the strength of your password. A registered FIDO2 key also opens
  a copy of the vault on another machine, with the physical key and its PIN.
- **Windows Hello and Touch ID** rely on RSA and P-256, with no post-quantum variant. They are off
  by default and require explicit acceptance of the risk.
- **Physical erasure.** On an SSD or a journaling file system, physical erasure of a file is not
  guaranteed. Removing a vault does not overwrite the file.
- **Memory.** Core memory is not locked on macOS, on Windows, or on Linux without
  `LimitMEMLOCK=infinity`: a secret can be written to the swap file. Use encrypted swap.
- **What has already been read.** A removed member or device keeps what it already read or
  copied. After a revocation, change sensitive passwords: the app lists the secrets concerned.
- **A revoked device that stays offline.** Erasure on revocation (2.1.0) is cooperative: a device
  that stays offline, or a modified client, does not apply it. Removing a member from a locker does
  not yet erase that locker from their devices.
- **Rollback of a local vault.** Replacing the vault file with an older copy is not detected
  offline. In Server mode, synchronisation reveals it.
- **The delivery chain.** The publisher key signs client manifests in GitHub's CI, where it is
  kept as a secret (accepted risk, ADR 0073). Whoever can write to the installation directory can
  reinstall a complete older version.

!!! warning "Not yet available"
    Specified but not yet coded: decoy credentials (honeytokens), device approval before
    unsealing (ADR 0084, proposed) and the locked memory allocator (ADR 0060, proposed).

!!! note "In development"
    Outside the published files: the Android and iOS apps. They are not covered by this page. On
    iOS, the core runs inside the app process (no process isolation).

To report a vulnerability, use GitHub's
[private vulnerability reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new). Do
not open a public issue.
