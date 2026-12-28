---
title: Introducing Hirzla
description: "Hirzla, an open source password manager and post-quantum password vault: what it does, who it is for, what sets it apart and what it is not."
---

# Introducing Hirzla

Hirzla is a free and open source **password vault** (AGPL-3.0 licence) for Windows, macOS
and Linux. It keeps your secrets in an encrypted file on your workstation, using hybrid
classical and post-quantum cryptography, and works with no account and no network. Connected
to a `hirzlad` server hosted by your organisation, it synchronises and shares lockers without
the server being able to read a single secret.

Current version: **2.4.0** (23 December 2026). Product overview and contact:
[hirzla.fr](https://hirzla.fr/en/).

![Hirzla home screen, vault unlocked: number of secrets, “Getting started” cards and navigation by lockers and folders](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Hirzla home screen, vault unlocked: number of secrets, “Getting started” cards and navigation by lockers and folders](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## What Hirzla stores { #ce-que-hirzla-range }

| Secret type | Examples |
| --- | --- |
| Password | Username, password, web addresses, attached TOTP code, tags, notes |
| TOTP code | Two-factor authentication (RFC 6238), entered via `otpauth://` or a base32 key |
| Note | Sealed text |
| SSH connection, RDP connection | Host, port, username, domain, jump host, host fingerprint |
| SSH key | OpenSSH private key, never returned by the core; public key can be copied |
| Passkey | Created and used by the browser extension; the private key never leaves the core |

Secrets are kept in **lockers** (the unit of encryption and sharing) and, inside them, in
**folders**. Favourites, search, version history and the trash have been available since 1.0.

## What Hirzla does for you { #ce-que-hirzla-fait-pour-vous }

- It **generates** passwords, passphrases, PIN codes and values that follow a pattern,
  showing the entropy of each value.
- It **fills in** your credentials in Firefox and Chromium-based browsers, on request, and
  only on the exact `https` site that was saved.
- It **types** a username or password into another application (Windows, Linux X11).
- It **imports** from KeePass (KDBX 3.1 and 4) and from a CSV file (KeePass, KeePassXC,
  Bitwarden, Firefox, Chrome, spreadsheets).
- It **unlocks** with the master password, Windows Hello, Touch ID or a FIDO2 security key,
  and can be reopened with a **recovery kit** if the master password is lost.
- It **shares** lockers within a team, with six roles, multi-person approvals and an audit
  log, in Server mode.

The details, version by version, are in [Feature status](fonctions.md).

## What sets it apart { #ce-qui-le-distingue }

| Choice | What it means for you |
| --- | --- |
| Encryption on the workstation | Your secrets are sealed on your computer before they are stored or sent anywhere |
| Hybrid post-quantum | ECDH P-384 + ML-KEM-1024 and ECDSA P-384 + ML-DSA-87: an attacker has to break the classical algorithm **and** the post-quantum algorithm |
| Blind server | The server never receives or stores any secret in plain text, nor any key capable of unsealing one |
| Roles carried by keys | Having a right means holding a key. The server administrator cannot grant themselves access |
| Isolated core | The keys live only in the `hirzla-core` process. The application, the command line and the extension receive only the secret requested |
| Offline first | No telemetry, and no check for new versions unless you agree (turned off by default). A server outage does not stop anyone from reading their vault |
| Free and open source software | The code, vault format, protocol and threat model are public |

For details: [How Hirzla protects your secrets](../securite/index.md) and
[Post-quantum cryptography](../securite/cryptographie.md).

## What Hirzla is not { #ce-que-hirzla-nest-pas }

- **Not an online service.** There is no Hirzla account and no Hirzla cloud. In Server mode,
  the server is yours.
- **Not a published mobile app.** The Android and iOS apps are in development and are not
  among the published files (see [Hirzla on a phone](../installer/telephones.md)).
- **Not a certified product.** Hirzla is designed according to the recommendations of ANSSI
  (the French national cybersecurity agency). It has not been certified or qualified to date,
  and no third-party audit has taken place.
- **Not protection against a compromised workstation.** Malware that controls your session
  while the vault is unlocked can read whatever you read. See
  [Threat model and limitations](../securite/modele-de-menace.md).

## Further reading { #aller-plus-loin }

- [Self mode and Server mode](modes.md)
- [Supported systems](plateformes.md)
- [Download Hirzla](../installer/index.md)
