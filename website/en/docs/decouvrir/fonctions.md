---
title: Feature status, version by version
description: Every feature of the Hirzla password manager, with the version that introduced it, what is coming, what is not yet built and the known limitations.
---

# Feature status, version by version

For each Hirzla feature, this page states whether it is available and since which version,
whether it is coming in the next version, or whether it does not exist yet. It is based on
the code and the published files of version **2.6.1** (29 December 2026).

## How to read the statuses { #comment-lire-les-statuts }

| Status | Meaning |
| --- | --- |
| **Available (vX.Y)** | Present in the published files since version X.Y |
| **Next version** | Implemented on the development branch (`dev`), not in 2.6.1 |
| **Not yet available** | Specified (ADR or specification), not yet implemented or not yet integrated |
| **In development** | Implemented, but not among the published files (Android and iOS apps) |

The published versions are 1.0.0, 1.1.0, 1.1.1, 1.1.2, 1.2.0, 2.1.0, 2.2.0, 2.3.0, 2.5.0, 2.6.0 and 2.6.1. Version 2.0.0
was never published: the features described in its release notes arrived with **2.1.0**,
and the table shows this as “v2.1, 2.0 notes”.

## Vault and secrets { #coffre-et-secrets }

| Feature | Status | Notes |
| --- | --- | --- |
| Encrypted local vault, master password | Available (v1.0) | Argon2id calibrated on the workstation |
| Four-step creation flow, “Getting started” home screen | Available (v2.1) | |
| Password type, Note type | Available (v1.0) | |
| SSH and RDP connections (storage) | Available (v1.0) | The release notes list them under 1.1.0, but the 1.0.0 files contain them. Hirzla does not open the session |
| SSH key (from an OpenSSH file) | Available (v1.0) | The private key is never returned; cannot be edited after creation |
| TOTP codes (two-factor authentication) | Available (v1.1) | “TOTP code” type, or TOTP attached to a password |
| Web addresses and tags editable after creation | Available (v1.2) | |
| “Passkey” entry | Available (v1.2) | Created by the extension only |
| Attachments: display, add, download | Not yet available | Imported from KeePass or a locker export, then only counted; no interface or command |
| Digest of the content of attached files | Available (v2.5) | The vault moves to format 6 when the first attached file is imported, irreversibly |
| Favourites, trash, version history and restore | Available (v1.0) | |
| Search, ++ctrl+k++ palette | Available (v1.0) | Palette grouped in v2.1 |
| ++ctrl+n++, ++ctrl+l++, ++ctrl+g++, ++ctrl+f++ shortcuts | Available (v1.0) | ++cmd++ on macOS |
| Double-click on a secret: opens its site | Available (v2.3) | First `http` or `https` address, in the system browser |
| Clickable sites in the details of a secret | Available (v2.5) | Opens the secret's first `http` or `https` address on that site |
| Several logins for one secret | Available (v2.6) | The vault moves to format 7 at the first addition, irreversibly |
| Profiles: a person's name, email, phone and address | Available (v2.6) | The vault moves to format 7 at the first profile, irreversibly |
| Move a secret to another locker | Available (v2.6) | The window says who will be able to read the secret before you confirm |
| Quick search from another application | Available (v2.6) | Off by default; not under Wayland |
| Folders in lockers | Available (v1.1) | Fixed in v1.1.2 (“Erreur inattendue” (*Unexpected error*) on click) |
| Personal locker | Available (v1.0) | The application neither creates nor renames non-shared lockers |
| Generator: five modes (characters, passphrase, pronounceable, PIN code, pattern) and five profiles | Available (v1.0) | Quick generator below the password field in v2.1 |
| CSV import (KeePass, KeePassXC, Bitwarden, Firefox, Chrome, spreadsheets) | Available (v1.0) | Always into the personal locker |
| KeePass KDBX 4 import | Available (v1.0) | KDBX 3.1 and key file since v1.1 |
| Encrypted export of a locker (`.hirzla-export`) and import | Available (v1.1) | Vault lockers only |
| Recovery kit (*t* of *n* shares) | Available (v1.0) | |
| Changing the master password | Available (v1.0) | |
| Settings in three tabs (General, Security, Data) | Available (v2.1) | |
| Interface in French, English, Spanish, Italian and German | Available (v2.3) | “Language” setting (“System” by default); extension: browser language; command lines: `HIRZLA_LANG`, then the POSIX variables; English when none of the five languages is found. iOS app and the generator word list in French |
| Several vaults on one device: tabs, shared palette | Available (v2.1, 2.0 notes) | Up to 16 vaults, one core per vault |
| Several vaults: register, rename, remove, choose the default vault | Available (v2.1, 2.0 notes) | From the command line only (`hirzla coffres`) |
| Delete a vault from the device | Available (v2.2) | Application and `hirzla coffres supprimer` |
| Copy a secret from one vault to another | Not yet available | No specification of the copy itself |

## Unlocking and workstation protection { #deverrouillage-et-protection-du-poste }

| Feature | Status | Notes |
| --- | --- | --- |
| Automatic locking, on sleep and when the session is locked | Available (v1.0) | 5 min by default; on Linux, sleep is detected by the application |
| Clipboard cleared after a delay, excluded from history and the cloud | Available (v1.0) | 30 s by default, if it has not changed |
| Windows Hello, Touch ID | Available (v1.1) | Disabled by default (classical cryptography); Touch ID fixed in v1.1.1 |
| FIDO2 security key (`hmac-secret`) | Available (v1.1) | Windows, macOS, Linux; fixed on Windows 11 in v1.1.2 |
| Device-bound vault (Secure Enclave) | Available (v2.1) | macOS, from the command line only (`hirzla methods bind`); shown as “Vault bound to this computer” in the application since 2.3.0 (“Unknown method” in 2.2.0) |
| TPM chip | Not yet available | Specified (ADR 0014, 0052), prototype not among the published files |
| System tray | Available (v1.0) | State of each vault and “Lock all” in v2.1 |
| Reduced-size unlock window | Not yet available | Specified (ADR 0071 § 3) |
| Auto-type in an application | Available (v1.0) | Windows and Linux X11 only |
| Auto-type on macOS | Available (v2.6) | With your consent, which macOS asks for |
| Auto-type of a TOTP code | Not yet available | Specified (ADR 0072 § 3) |
| Isolated, hardened core (tracing and memory dumps forbidden) | Available (v1.0) | Locked memory on Linux only, if the `memlock` limit allows it |

## Browser { #navigateur }

| Feature | Status | Notes |
| --- | --- | --- |
| Firefox and Chromium extension: on-demand filling on the exact `https` site | Available (v1.0) | Manual installation (see [Extension](../installer/extension.md)) |
| Save the credentials entered in a page | Available (v1.0) | Never replaces existing credentials |
| Extension generator | Available (v1.0) | Length and symbols only |
| Passkeys | Available (v1.2) | Disabled by default; ES256 or Ed25519 |
| “Use Hirzla” signal on sign-in pages | Available (v2.6) | Off by default; a click opens the extension window and fills in nothing |
| Extension keyboard shortcuts: fill the page, open the generator | Available (v2.6.1) | Alt+Shift+F and Alt+Shift+G, can be changed in the browser |
| Offer to save a password you typed | Available (v2.6.1) | Off by default; nothing is saved without your click |
| Credentials and passkeys from every unlocked vault | Available (v2.1, 2.0 notes) | |
| Credentials from shared lockers offered for filling | Available (v2.2) | |
| Choice of locker and folder when saving (credentials and passkey) | Available (v2.3) | |
| “Save and fill” for a generated password | Available (v2.3) | |
| Reliable passkey activation when the browser closes the window | Available (v2.3) | |
| Extension in the stores, signed Firefox package, native host installed by the installer | Not yet available | None of these exists today |

## Server mode, user side { #mode-serveur-cote-utilisateur }

| Feature | Status | Notes |
| --- | --- | --- |
| Join a server via an invitation link or via address and fingerprint | Available (v1.0) | |
| Manual and automatic synchronisation, offline first | Available (v1.0) | Every 5 min by default |
| Shared lockers, six roles, members, owner quorum | Available (v1.0) | |
| Approvals between owners, carried by the server or by copy | Available (v1.0) | |
| Quarantine, write freeze, key transparency log | Available (v1.0) | |
| Member display names, fingerprint comparison | Available (v1.0) | |
| Revoke your own device from an alert | Available (v1.0) | |
| Add a device to your account (enrolment) | Available (v2.1, 2.0 notes) | On a workstation, the joining device goes through `hirzla coffres enroler` |
| “Your devices”, revocation, list of secrets to change | Available (v2.1) | |
| Erasure of shared lockers from a revoked device | Available (v2.1) | Cooperative measure: a device that stays offline does not apply it |
| Account types and organisation policy | Available (v2.3) | Command line (`hirzla organisation`); screens in the application since v2.5 |
| “Organization” screen in the application | Available (v2.5) | Server page; creating the policy locker is still done from the command line |
| Groups and per-secret rights | Not yet available | Specified (ADR 0020), with no interface or command |
| Locker log visible to the Auditor | Not yet available | No screen |
| Device approval before unsealing | Not yet available | ADR 0084 accepted, not yet implemented |
| Erase a locker on a removed member's devices | Not yet available | Open point in ADR 0089 |
| Leave the server when deleting the vault | Not yet available | ADR 0091, part B |
| Encrypted export of a shared locker | Not yet available | Refused by the core |

## `hirzlad` server { #serveur-hirzlad }

| Feature | Status | Notes |
| --- | --- | --- |
| Blind server: synchronisation relay, key directory | Available (v1.0) | Linux x86-64 |
| Quorum seal (Shamir), unsealing, administration port | Available (v1.0) | `hirzlad admin` |
| Accounts and invitation link | Available (v1.0) | |
| Chained, signed audit log, export to file, `hirzla-audit-verify` | Available (v1.0) | |
| Connection limits, configurable retention of late operations | Available (v1.0) | |
| Resource quotas, `hirzlad.lock` lock | Available (v2.2) | |
| Version 2 invitation link, policy locker | Available (v2.3) | A 2.2.0 workstation refuses a v2 link; the data directory moves to version 6, irreversibly |
| TLS `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) | Available (v2.5) | `X25519MLKEM768` still accepted for versions 2.3.0 and earlier |
| Audit log rotation, grouped authentication failures | Available (v2.5) | Closed files are never deleted; update `hirzla-audit-verify` together with the server |
| Syslog TLS transport to a SIEM | Not yet available | Specified (ADR 0022); only the format exists |
| Three-node replication | Not yet available | Specified (ADR 0029); a single node |
| HSM or TPM seal | Not yet available | Interface only (ADR 0028) |

## Installation and updates { #installation-et-mises-a-jour }

| Feature | Status | Notes |
| --- | --- | --- |
| Windows x64 MSI, macOS Apple Silicon `.pkg`, Linux x86-64 deb and rpm | Available (v1.0) | See [Download](../installer/index.md) |
| Command-line archive and server archive (Linux x86-64) | Available (v1.0) | |
| Homebrew (cask) | Available (v1.1.1) | |
| `SHA256SUMS`, Sigstore provenance, CycloneDX bills of materials | Available (v1.0) | |
| Executables manifest signed with the publisher key | Available (v1.0) | Verified by the core and by each client |
| Offline update command (`hirzla mise-a-jour`) | Available (v1.0) | No `.hirzla-maj` package published to date |
| Update from the application | Available (v2.3) | Disabled by default; notice signed by the publisher key, SHA-384 of the installer checked; on Linux, the version is only reported. See [Updates](../installer/mise-a-jour.md) |
| AGPL-3.0-or-later licence only, with no commercial option | In force since 2.3.0; files 1.0.0 to 2.2.0 still state the dual licence | ADR 0095; see [Licence](../aide/licence.md) |

## Mobile apps { #applications-mobiles }

| Feature | Status | Notes |
| --- | --- | --- |
| Android app | In development | Not among the published files (ADR 0080) |
| iOS app | In development | Not among the published files (ADR 0090) |

!!! note "In development"
    Not among the published files: the Android and iOS apps are built from source, on a
    developer's workstation. See [Hirzla on a phone](../installer/telephones.md).

## Known limitations { #limites-connues }

!!! warning "Limitation"
    These limitations apply to 2.6.1. They are taken from the release notes and from what the
    code shows.

- **Installer signing**: no Authenticode on Windows, no Apple signature on macOS. SmartScreen
  and Gatekeeper display warnings during installation. The GPG signature of `SHA256SUMS` is
  attached to 1.0.0 only.
- **No AppImage** has ever been published. Linux: deb, rpm or the command-line archive.
- **Architectures**: no Windows ARM64, no Intel Macs, no Linux on ARM.
- **Extension**: no filling inside a frame, a shadow DOM or an `http` page; no updating of
  an existing password; no TOTP code entry. Firefox is not covered by the automated tests.
- **Removing a member**: their devices keep their copy of the lockers they were removed
  from. Change the passwords they may have read.
- **Erasure on revocation**: cooperative; a device that stays offline, or a modified client,
  does not apply it.
- **Deleting a vault**: physical erasure on an SSD is not guaranteed; a vault connected to a
  server remains registered with the server.
- **Server**: the chunks of a removed attachment are not yet erased (1 GiB quota per locker);
  `hirzlad` stops immediately on `SIGTERM`, with no shutdown event in the log; no command
  deletes an account.
- **Unique local API number per release** (ADR 0088): not yet enforced.
- **Windows Hello and Touch ID** rely on classical cryptography: this is why they are
  disabled by default.

For security limitations, see [Threat model and limitations](../securite/modele-de-menace.md).
