---
title: FAQ
description: "FAQ about Hirzla, the open source password manager: price, licence, offline use, KeePass, passkeys, TOTP, self-hosted server, certification."
---

# Frequently asked questions

Short answers to the most common questions about Hirzla 2.2.0. The full FAQ is in French:
[Questions fréquentes](https://docs.hirzla.fr/aide/faq/).

### What is Hirzla?

A free and open source password vault for Windows, macOS and Linux. It encrypts your passwords,
notes, SSH keys, TOTP codes and passkeys on your computer, with hybrid classical and post-quantum
cryptography. It works on its own (Self mode), or connected to a `hirzlad` server that you host and
that cannot read any secret (Server mode). See [Overview](overview.md).

### Is Hirzla free?

Yes. No subscription, no account and no paid edition, for individuals as well as companies and
public bodies. There has been no commercial licence offer since December 2026.

### Is Hirzla open source?

Yes. All the code (app, core, command line, extension, server) is published on
[GitHub](https://github.com/Phdhebde/Hirzla) under the AGPL-3.0-or-later licence, together with the
specifications of the vault format and the sync protocol.

### Which systems does Hirzla run on?

Windows 10 and 11 on x64, macOS 11 and later on Apple Silicon (not Intel Macs), and Linux x86-64
with deb and rpm packages or a command-line archive. The extension works with Firefox 128 and later
and Chromium 121 and later. The `hirzlad` server runs on Linux x86-64. See [Install](install.md).

### Is there a mobile app?

Not in the published releases. Android and iOS apps exist in the repository, in development: they
are not on the App Store or Google Play, and can only be installed through a developer procedure.

### Does Hirzla need the Internet?

No. Hirzla installs and runs with no network; it sends no telemetry and does not check for updates
online. In Server mode, the core only connects to the server you attached.

### Do I need to create an account?

No. In Self mode there is no account and no server: your vault is a file on your computer. In
Server mode, your organisation's administrator creates your account on their own server, from your
public key.

### Can I import my passwords from KeePass or a browser?

Yes. KDBX 3.1 and 4 databases are accepted, with a password, a key file or both; groups become
folders. CSV files from KeePass, KeePassXC, Bitwarden, Firefox, Chrome and spreadsheets are also
accepted; TOTP codes in a CSV are not imported. Delete the CSV file afterwards: it contains your
passwords in plaintext.

### Does Hirzla fill passwords in the browser?

Yes, with the extension, on a click from you and only on an `https` site whose address exactly
matches the one stored with the secret. It never fills automatically, nor in a frame embedded in
the page. The extension is installed by hand, as it is not published in any store.

### Does Hirzla handle TOTP codes and passkeys?

Yes. TOTP codes since version 1.1.0 (the extension does not yet fill them in pages), and passkeys
since version 1.2.0, through the browser extension. Passkeys are off by default: you enable them in
the extension.

### Can I unlock with Windows Hello, Touch ID or a FIDO2 key?

Yes, since version 1.1.0. A FIDO2 key must support the `hmac-secret` extension. Windows Hello and
Touch ID are off by default, because they rely on classical algorithms: you allow them after a
warning. The master password always remains valid.

### What if I forget my master password?

Nobody can reset it: it is stored nowhere. Your only recourse is the recovery kit, a set of backup
shares of which a minimum number reopens the vault and requires a new password. Without a kit, the
vault is lost. Create it when you create the vault.

### Are my passwords synchronised between my devices?

Only shared lockers, in Server mode. The personal locker of each device is never synchronised. In
Self mode there is no synchronisation.

### Is everything in Hirzla post-quantum?

No. Windows Hello, Touch ID, passkeys and TOTP codes use classical algorithms imposed by third
parties, and the TLS channel to the server uses X25519 with ML-KEM-768. Your secrets are end-to-end
encrypted in hybrid with ML-KEM-1024 for sharing, and with AES-256 at rest. See
[Post-quantum cryptography](cryptography.md).

### Can the server read my passwords?

No. `hirzlad` only receives operations encrypted and signed on the devices; it holds no locker key.
It does see metadata: locker and member identifiers, sizes, connection times. See
[How Hirzla protects your secrets](security.md).

### Has Hirzla been audited?

Not by an independent third party. The project has carried out internal security reviews,
published in the repository, tests its primitives against official NIST vectors and runs fuzzing.
This is not an external audit.

### Is Hirzla certified by ANSSI?

No. Designed following ANSSI recommendations. Neither certified nor qualified to date. A CSPN
evaluation file is in preparation; the evaluation has been postponed.

### Why does Windows or macOS show a warning at installation?

The installers are signed neither with an Authenticode certificate nor by Apple, so Windows
SmartScreen and macOS Gatekeeper warn. Authenticity rests on the Hirzla publisher key, which the
core checks at every start. See [Verify a download](verify.md).

### Can Hirzla be self-hosted?

Yes, it is the only server mode: there is no Hirzla online service. `hirzlad` is a Linux x86-64
archive with no network dependency, which starts sealed and waits for a quorum of shares held by
trustees. It runs on a single node. See [Self-hosted server](server.md).

### How do I report a security flaw or contact the project?

Do not open a public issue. Use GitHub's
[private vulnerability reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new), or
write to contact@hirzla.fr with "Sécurité" in the subject. For anything else: contact@hirzla.fr.
