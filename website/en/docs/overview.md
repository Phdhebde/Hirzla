---
title: Overview
description: "What Hirzla is: an open source, offline password manager with post-quantum encryption, Self and Server modes, features by version and supported platforms."
---

# Overview

Hirzla is a free and open source **password vault** (AGPL-3.0 licence) for Windows, macOS and
Linux. It keeps your secrets in an encrypted file on your computer, with hybrid classical and
post-quantum cryptography, and works with no account and no network. Connected to a `hirzlad`
server hosted by your organisation, it synchronises and shares lockers without the server being
able to read a single secret.

Current version: **2.2.0** (3 December 2026). Full documentation in French:
[docs.hirzla.fr](https://docs.hirzla.fr/decouvrir/).

<p><img src="/assets/captures/accueil-clair.webp" alt="Hirzla home screen, vault unlocked: number of secrets, &quot;getting started&quot; cards and navigation by lockers and folders" class="capture clair" width="1600" height="1031" loading="lazy"></p>
<p><img src="/assets/captures/accueil-sombre.webp" alt="Hirzla home screen, vault unlocked: number of secrets, &quot;getting started&quot; cards and navigation by lockers and folders" class="capture sombre" width="1600" height="1031" loading="lazy"></p>

## What Hirzla stores

| Secret type | Examples |
| --- | --- |
| Password | Username, password, web addresses, attached TOTP code, tags, notes |
| TOTP code | Two-factor authentication (RFC 6238), entered as an `otpauth://` link or a base32 key |
| Note | Sealed text |
| SSH connection, RDP connection | Host, port, username, domain, jump host, host fingerprint |
| SSH key | OpenSSH private key, never returned by the core; public key can be copied |
| Passkey | Created and used by the browser extension; the private key never leaves the core |

Secrets are stored in **lockers** (the unit of encryption and sharing) and, inside them, in
**folders**. Favourites, search, version history and trash have been available since 1.0.

## What sets it apart

| Choice | What it means for you |
| --- | --- |
| Encryption on the device | Your secrets are sealed on your computer before any storage or transfer |
| Hybrid post-quantum | ECDH P-384 + ML-KEM-1024 and ECDSA P-384 + ML-DSA-87: an attacker must break the classical algorithm **and** the post-quantum one |
| Blind server | The server never receives or stores any plaintext secret or any key able to unseal one |
| Roles enforced by keys | Having a right means holding a key. The server administrator cannot grant themselves access |
| Isolated core | Keys live only in the `hirzla-core` process. The app, the command line and the extension only receive the secret they asked for |
| Offline first | No telemetry and no online update check. A server outage does not stop anyone from reading their vault |
| Free software | Code, vault format, protocol and threat model are public |

## Self mode and Server mode

The application, the vault format and the encryption are the same in both modes.

| | Self mode | Server mode |
| --- | --- | --- |
| For | One person, an isolated computer | A team, an organisation, a sensitive site |
| Where secrets are | In the local vault of the computer | In the local vault of each device; **shared lockers** also have an encrypted copy on the server |
| Personal locker | On the computer | On each device, never sent to the server |
| Server | None | `hirzlad`, hosted by your organisation (Linux x86-64) |
| Network | None | Only to the attached server, during a sync or a sharing action |
| Sharing | No | Shared lockers, six roles, multi-party approvals |
| Administration | None | Accounts, invitations, server seal, audit log |

**Self mode**: you install the app, choose a master password, and your vault becomes an
encrypted file on your computer. You back it up like any other file and prepare a recovery kit
in case the master password is forgotten.

**Server mode**: each device keeps its full vault and synchronises **shared lockers** through
the server. Changes are sent at the next sync (every 5 minutes by default) and merged with no
conflict screen. The server keeps a chained, signed audit log with no secret values, exportable
as a file (CEF, JSON) and verifiable offline with `hirzla-audit-verify`. The server does see
metadata: sizes, dates, member and locker identifiers.

The six locker roles are Owner, Manager, Editor, Reader, Blind user and Auditor.

!!! warning "Limitation"
    The **Blind user** role is only useful with the gateway of the Hornn bastion, which is not
    yet integrated. The **Auditor** role is meant to see the locker log without any values, but
    no screen displays it yet. There is no operation to leave a server and go back to Self mode;
    to keep both uses apart, register a second vault on the same device.

## Main features and when they arrived

Published versions are 1.0.0, 1.1.0, 1.1.1, 1.1.2, 1.2.0, 2.1.0 and 2.2.0. Version 2.0.0 was
never published: the features described in its release notes arrived with **2.1.0**.

| Feature | Since |
| --- | --- |
| Encrypted local vault, master password (Argon2id calibrated on the device) | 1.0 |
| Passwords, notes, SSH and RDP connections (Hirzla does not open the session), SSH keys | 1.0 |
| Favourites, trash, version history, search, ++ctrl+k++ palette | 1.0 |
| Password generator: five modes (characters, passphrase, pronounceable, PIN, pattern) | 1.0 |
| Import from CSV and KeePass KDBX 4 (KDBX 3.1 and key file since 1.1) | 1.0 |
| Recovery kit (*t* of *n* shares), master password change | 1.0 |
| Auto-lock, clipboard cleared after a delay | 1.0 |
| Auto-type into another application | 1.0 (Windows and Linux X11 only) |
| Browser extension for Firefox and Chromium: fill on demand on the exact `https` site, save a typed login | 1.0 |
| Server mode: shared lockers, six roles, owner quorum, approvals, quarantine, write freeze, key transparency log | 1.0 |
| `hirzlad` server: sync relay, quorum seal, accounts and invitation links, signed audit log | 1.0 |
| TOTP codes (two-factor authentication) | 1.1 |
| Folders in lockers | 1.1 |
| Windows Hello, Touch ID, FIDO2 security key (`hmac-secret`) | 1.1 |
| Encrypted export and import of a locker (`.hirzla-export`) | 1.1 |
| Homebrew cask | 1.1.1 |
| Passkeys in the extension (off by default) | 1.2 |
| Several vaults on one device, up to 16, one core per vault | 2.1 |
| Adding a device to your account, "Your devices", revocation, erasure of shared lockers on a revoked device | 2.1 |
| Device-bound vault (Secure Enclave) | 2.1 (macOS, command line only: `hirzla methods bind`) |
| Remove a vault from the device | 2.2 |
| Shared locker logins offered for filling in the extension | 2.2 |
| Server resource quotas, `hirzlad.lock` lock file | 2.2 |

The full table, with remarks for every feature, is on the French page
[État des fonctions](https://docs.hirzla.fr/decouvrir/fonctions/).

!!! info "Next version"
    Available on the development branch, not yet in a published release (2.2.0). Account types
    and organisation policy (command line only), choice of locker and folder when saving from the
    extension, "save and fill" for a generated password, invitation link version 2.

!!! warning "Not yet available"
    Specified but not yet coded: TPM chip unlocking (ADR 0014, 0052), auto-type on macOS and
    auto-type of TOTP codes (ADR 0072), viewing and adding attachments, copying a secret between
    vaults, "Organisation" screens in the app, groups and per-secret rights (ADR 0020), syslog over
    TLS to a SIEM (ADR 0022), three-node replication (ADR 0029), HSM or TPM seal (ADR 0028),
    updates from a configured source (ADR 0094), extension in browser stores.

## Platforms

| System | Minimum version | Architecture | Published file |
| --- | --- | --- | --- |
| Windows | Windows 10, Windows 11 | x64 only (no ARM64) | `Hirzla_2.2.0_x64_fr-FR.msi` |
| macOS | macOS 11 Big Sur | Apple Silicon only (no Intel Mac) | `Hirzla_2.2.0_aarch64.pkg` |
| Linux, deb package | glibc 2.34 or later, WebKitGTK 4.1 (in practice Ubuntu 22.04, Debian 12 and later) | x86-64 only | `Hirzla_2.2.0_amd64.deb` |
| Linux, rpm package | glibc 2.34 or later, WebKitGTK 4.1, `libayatana-appindicator3` | x86-64 only | `Hirzla-2.2.0-1.x86_64.rpm` |
| Linux, command line only | glibc 2.34 or later | x86-64 only | `hirzla-cli-2.2.0-linux-x86_64.tar.gz` |

The extension works with **Firefox 128** and **Chromium 121** browsers and later (Chrome,
Chromium, Edge, Brave). The `hirzlad` server runs on Linux x86-64.

!!! warning "Limitation"
    There is no AppImage, no Linux ARM package, no Intel Mac app, no Windows ARM64 build, and no
    command-line-only archive for Windows or macOS. The extension is not in any browser store.
    Installers are signed neither with Authenticode (Windows) nor by Apple (macOS).

!!! note "In development"
    Outside the published files: the Android (Android 14 or later, arm64) and iOS (iOS 18 or
    later) apps exist in the code, but are neither in the stores nor in the published releases.

## What Hirzla is not

- **Not an online service.** There is no Hirzla account and no Hirzla cloud. In Server mode,
  the server is yours.
- **Not a published mobile app.** See above.
- **Not a certified product.** Designed following ANSSI recommendations. Neither certified nor
  qualified to date. No independent audit has taken place.
- **Not a protection against a compromised computer.** Malware that controls your session while
  the vault is unlocked can read what you read. See
  [How Hirzla protects your secrets](security.md#limits).
