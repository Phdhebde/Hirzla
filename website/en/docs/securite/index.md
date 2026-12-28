---
title: How Hirzla protects your secrets
description: "How the Hirzla password manager protects your secrets: isolated core, local post-quantum encryption, blind server, no telemetry."
---

# How Hirzla protects your secrets

This page summarises the protections in Hirzla 2.4.0 and points to the detailed pages. In short:
your secrets are encrypted and decrypted on your workstation, by a separate process (the core)
which alone holds the keys. In Server mode, the `hirzlad` server only relays encrypted data and
holds no key capable of opening it.

Designed following the recommendations of ANSSI (the French national cybersecurity agency).
Neither certified nor qualified to date. No third-party audit has taken place (see
[Testing, review and evaluation](evaluation.md)).

## An isolated core holds the keys { #un-noyau-isole-detient-les-cles }

The `hirzla-core` core is a process separate from the application, the extension and the
command line. Since 2.1.0, each open vault has its own core (16 vaults at most).

- Clients talk to it over a local channel: a Unix socket in a `0700` directory on Linux and
  macOS, a named pipe on Windows. No TCP port is opened.
- The core checks the client's account, then its executable: in a published version, each client
  must be listed in the **client manifest** signed with the publisher key. Each client likewise
  checks the core before sending it anything. This is not an Authenticode or Apple signature
  (see [Verifying a download](verifier.md)).
- The browser extension receives a restricted profile: it cannot list the vault, reads only the
  credentials for the exact origin of the page and never sees the master password.
- The process is hardened according to the system:

| System | Core hardening |
| --- | --- |
| Linux | Memory dumps forbidden (`PR_SET_DUMPABLE` set to 0, which also closes `ptrace` to the same user), `core` file disabled, memory locked with `mlockall` **only if** the `RLIMIT_MEMLOCK` limit allows it |
| macOS | Debugging refused (`PT_DENY_ATTACH`), `core` file disabled, memory not locked |
| Windows | Access rights to the process restricted (reading and writing its memory refused to other processes), partial protection because the owning account can change these rights; memory not locked, memory dumps not forbidden |

!!! warning "Limitation"
    On macOS, on Windows, and on Linux without `LimitMEMLOCK=infinity` (or equivalent), the
    core's memory is not locked: a secret may be written to the swap file. On Linux,
    `hirzla status` reports this. Use an encrypted swap file.

## Encryption happens on the workstation { #le-chiffrement-se-fait-sur-le-poste }

Each version of a secret is encrypted with AES-256-GCM under its own key, itself wrapped by the
key of its locker. Locker keys are passed to other devices through a **hybrid** key
establishment: elliptic curve P-384 and ML-KEM-1024 (FIPS 203), combined so that both must be
broken. Every signature is hybrid too: ECDSA P-384 and ML-DSA-87 (FIPS 204), both of which must
be valid.

The local vault is sealed with a key protected by your master password, derived with Argon2id.
Details, libraries and classical exceptions: [Post-quantum cryptography](cryptographie.md).

## The server is blind { #le-serveur-est-aveugle }

In Server mode, `hirzlad` stores and relays encrypted and signed operations. It holds no locker
key: a fully compromised server unseals no secret and cannot grant itself a role. It does,
however, see metadata (identifiers, sizes, times, the graph of operations). See
[Blind server and key transparency](serveur-aveugle.md).

## Rights are carried by keys { #les-droits-sont-portes-par-des-cles }

Reading a locker requires holding an envelope of its key, encrypted for your device. Writing
requires a device signature that the other members accept. Removing a member rotates the
locker key. A **transparency log** lets each workstation detect a public key substituted by the
server.

## Offline, without telemetry { #hors-ligne-sans-telemetrie }

- Self mode works without any network. Server mode contacts only the server you have
  configured.
- No telemetry, no CDN, no online certificate check.
- The desktop application's check for new versions (ADR 0094) is turned off by default: nothing
  leaves the computer until the user, the organisation policy or the computer's administration
  file turns it on. The release notice is signed with the publisher key and the installer's
  SHA-384 fingerprint is checked before it runs. On an air-gapped network, nothing changes:
  signed offline update package and installer.
- `hirzlad` opens no outbound connection: a test runs it under `strace` for a full life cycle
  and fails at the first `connect`.
- If you designate the server by a name, the workstation resolves it through the system's DNS:
  the query is visible on the network. On a sensitive network, use an IP address.

## What the user sees day to day { #ce-que-lutilisateur-voit-au-quotidien }

| Protection | Default behaviour |
| --- | --- |
| Automatic locking | After 300 s of inactivity (adjustable from 30 s to 24 h), on sleep, when the session is locked |
| Clipboard | Cleared after 30 s (adjustable from 5 to 600 s), only if its content has not changed in the meantime |
| Password attempts | 3 free failures, then an increasing wait of up to 300 s |
| Filling | On the exact recorded origin, decided by the core |

!!! warning "Limitation"
    On Linux, locking on sleep and on session lock goes through the desktop application: it must
    be running. The sleep notifications of Windows and macOS have not been tried on a fleet of
    real workstations.

## Going further { #pour-aller-plus-loin }

| Page | Question |
| --- | --- |
| [Post-quantum cryptography](cryptographie.md) | Which algorithms, which libraries, what is not post-quantum? |
| [Threat model and limitations](modele-de-menace.md) | Who does Hirzla protect against, and what does it not protect against? |
| [Blind server and key transparency](serveur-aveugle.md) | What does `hirzlad` see, what does the log detect? |
| [Verifying a download](verifier.md) | How do you check that a file really comes from the publisher? |
| [Testing, review and evaluation](evaluation.md) | What has been tested, reviewed, evaluated? |
| [Reporting a vulnerability](signaler.md) | How do you report a vulnerability? |

General product overview: [hirzla.fr](https://hirzla.fr/en/).
