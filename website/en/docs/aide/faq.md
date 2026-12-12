---
title: Frequently asked questions
description: "FAQ about Hirzla, the open source password manager: price, licence, offline use, KeePass, passkeys, TOTP, self-hosted server, certification."
---

# Frequently asked questions

Short answers to the most common questions about Hirzla, version 2.2.0. Each answer links to the
page that covers the subject in detail.

## General

### What is Hirzla?

Hirzla is a free and open source password vault for Windows, macOS and Linux. It encrypts your
passwords, notes, SSH keys, TOTP codes and passkeys on your computer, using hybrid classical and
post-quantum cryptography. It works on its own on a single computer (Self mode), or connected to a
`hirzlad` server that you host and that cannot read any secret (Server mode).
See [Overview](../decouvrir/index.md).

### Is Hirzla free?

Yes. Hirzla is free of charge, with no subscription, no account and no paid edition, for
individuals as well as for businesses and public bodies. No commercial licence has been offered
since December 2026.

### Is Hirzla open source?

Yes. All the code (application, core, command line, extension, server) is published on
[GitHub](https://github.com/Phdhebde/Hirzla) under the AGPL-3.0-or-later licence, together with
the specifications of the vault format and the synchronisation protocol. See
[Licence](licence.md).

### Which systems does Hirzla run on?

Windows 10 and 11 on x64, macOS 11 and later on Apple silicon (not on Intel Macs), and x86-64
Linux with deb and rpm packages, or an archive for the command line. The extension works with
Firefox 128 and later and Chromium-based browsers 121 and later (Chrome, Edge, Brave). The
`hirzlad` server runs on x86-64 Linux. See
[Supported systems](../decouvrir/plateformes.md).

### Is there a mobile app?

Not in the published releases. Android and iOS applications exist in the repository, under
development: they are neither on the App Store nor on Google Play, and can only be installed
through a developer procedure. See [Hirzla on a phone](../installer/telephones.md).

### Does Hirzla need the Internet?

No. Hirzla installs and runs without a network; it sends no telemetry and does not check for
updates online. In Server mode, the core connects only to the server you have joined. See
[Deploy on an air-gapped network](../guides/reseau-isole.md).

### Do I need to create an account?

No. In Self mode, there is no account and no server: your vault is a file on your computer.
In Server mode, your organisation's administrator creates your account on its own server,
from your public key.

## Using Hirzla

### How do I import my passwords from KeePass?

In the application, open Réglages › Données › **Importer depuis KeePass (KDBX)…** (*Settings ›
Data › Import from KeePass (KDBX)…*) and choose your database. KDBX 3.1 and 4 databases are
accepted, with a password, a key file or both; groups become folders and attachments are kept.
See [Switch from KeePass to Hirzla](../guides/quitter-keepass.md).

### How do I import from Chrome, Firefox, Bitwarden or 1Password?

Export your credentials in CSV format, then use Réglages › Données ›
**Importer un fichier CSV…** (*Import a CSV file…*). Hirzla recognises the columns by their
header (title, username, password, address, notes, group). TOTP codes in a CSV are not imported.
Delete the CSV file afterwards: it contains your passwords in plain text. See
[Import from CSV](../guides/migrer-csv.md).

### Does Hirzla fill in passwords in the browser?

Yes, with the extension, when you click, and only on an https site whose address exactly matches
the one saved with the secret. It never fills automatically, nor inside a frame embedded in the
page. The extension is installed by hand, as it is not published on any store. See
[Fill and save in the browser](../utiliser/navigateur.md).

### Does Hirzla handle two-factor authentication codes (TOTP)?

Yes, since version 1.1.0. The core computes TOTP codes, on their own or attached to a password,
from an `otpauth://` link or a key. The extension does not yet fill codes into pages. See
[TOTP codes](../utiliser/totp.md).

### Does Hirzla handle passkeys?

Yes, since version 1.2.0, through the browser extension. The feature is disabled by default: you
enable it in the extension. A passkey kept in the vault is less protected than a hardware
security key, which Hirzla points out when it is created. See
[Passkeys](../utiliser/cles-d-acces.md).

### Can I open my vault with Windows Hello, Touch ID or a FIDO2 key?

Yes, since version 1.1.0, in Réglages › Sécurité › Déverrouillage (*Settings › Security ›
Unlocking*). A FIDO2 key must support the `hmac-secret` extension. Windows Hello and Touch ID are
disabled by default, because they rely on classical algorithms: you allow them after a warning.
The master password always remains valid. See [Lock and unlock](../utiliser/deverrouillage.md).

### What happens if I forget my master password?

Nobody can reset it: it is not stored anywhere. Your only recourse is the recovery kit, a set of
backup shares of which a minimum number reopens the vault and requires a new password. Without
a kit, the vault is lost. Create it as soon as you create the vault. See
[Recovery kit](../utiliser/recouvrement.md).

### How do I choose a good master password?

Use a passphrase of at least six randomly chosen words, for example with the generator's
**Phrase de passe** (*Passphrase*) mode in Hirzla, and do not reuse it anywhere. The application
requires at least 12 characters. See [Choose a master password](../guides/mot-de-passe-maitre.md).

### Are my passwords synchronised between my devices?

Only shared lockers, in Server mode. Each device's personal locker is never synchronised: to
have secrets on another computer, put them in a shared locker, or transfer an encrypted export of
the locker. In Self mode, there is no synchronisation. See
[Self mode and Server mode](../decouvrir/modes.md).

### Can I have several vaults?

Yes, since version 2.1.0: up to 16 vaults per device, each with its own password, server and
rules. The application shows them as tabs; creating, renaming or removing a vault is still done
from the command line. See [Several vaults](../utiliser/plusieurs-coffres.md).

### How do I back up my vault?

The vault is an encrypted file (`coffre.hirzla`): copy it regularly to safe storage, preferably
after quitting Hirzla. A copy can only be opened with your master password, an enrolled FIDO2
key or the recovery kit; a copy of a device-bound vault can only be opened on that computer, or
with the kit. To hand secrets over to someone, use a locker's encrypted export. See
[Recovery kit and master password](../utiliser/recouvrement.md).

## Security

### What does “post-quantum” mean for a password manager?

It means that the encryption must also withstand a future quantum computer, which would break
RSA and elliptic curves. An attacker can record encrypted data today in order to decrypt it
later. Hirzla combines a classical algorithm with an algorithm standardised by NIST: ML-KEM-1024
and ML-DSA-87, with P-384. See
[Why post-quantum](../guides/post-quantique.md).

### Is everything in Hirzla post-quantum?

No. Windows Hello, Touch ID, passkeys and TOTP codes use classical algorithms imposed by third
parties, and the TLS channel to the server uses X25519 with ML-KEM-768. Your secrets themselves
are end-to-end encrypted in hybrid mode with ML-KEM-1024 for sharing, and with AES-256 at rest.
See [Post-quantum cryptography](../securite/cryptographie.md).

### Can the server read my passwords?

No. `hirzlad` only receives operations that are encrypted and signed on the workstations; it
holds no locker key. It does, however, see metadata: locker and member identifiers, sizes,
connection times. See
[Blind server and key transparency](../securite/serveur-aveugle.md).

### What does Hirzla protect, and what does it not protect?

It protects your secrets against theft of the vault file, a compromised server, the network and
a phishing site. It does not protect a computer that is already compromised: malware active
while the vault is open reads what you read. On an SSD, deletion does not guarantee physical
erasure. See [Threat model and limitations](../securite/modele-de-menace.md).

### Has Hirzla been audited?

Not by an independent third party. The project has carried out internal security reviews,
published in the repository, tests its primitives against NIST's official vectors and uses
fuzzing. This is not an external audit. See [Testing, review and evaluation](../securite/evaluation.md).

### How do I check that a downloaded file is genuine?

Compare its checksum with the release's `SHA256SUMS` file (`sha256sum -c`), and check its
provenance with `gh attestation verify`. The client manifest, signed with the hybrid publisher
key, is verified with the `hirzla-signer` tool. See
[Verify a download](../securite/verifier.md).

### Why do Windows or macOS show a warning during installation?

The installers are not signed with an Authenticode certificate or by Apple, so Windows SmartScreen
and macOS Gatekeeper show a warning. Authenticity relies on Hirzla's publisher key, which the
core verifies every time it starts. See [Troubleshooting](depannage.md).

### How do I report a security vulnerability?

Do not open a public issue. Use
[GitHub's private reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new), or
write to contact@hirzla.fr with “Sécurité” in the subject line. An acknowledgement is sent within
3 working days. See [Report a vulnerability](../securite/signaler.md).

## Teams and administrators

### How do I share passwords with a team?

With Server mode: you install `hirzlad` on your infrastructure, each member joins their vault to
it, then an owner creates shared lockers and assigns roles (owner, manager, editor, reader,
non-disclosure user, auditor). See
[Shared lockers and roles](../equipe/casiers-partages.md).

### Can Hirzla be self-hosted?

Yes, it is the only server mode: there is no Hirzla online service. `hirzlad` is an x86-64 Linux
archive, with no network dependency, which starts sealed and waits for a quorum of shares
handed to trustees. See [Administration overview](../administrer/index.md).

### What happens if a colleague leaves or loses their computer?

Remove the member from their lockers: the locker key is rotated and new versions are unreadable
to them. A lost device is revoked from another device of the same member; the revoked device
erases its shared lockers when it reconnects. What a person has already read remains readable to
them: change the secrets concerned. See [Your devices](../equipe/appareils.md).

### Can the audit log go into our SIEM?

The `hirzlad` log is chained, signed and verifiable offline with `hirzla-audit-verify`, which
exports it as JSON, CEF or syslog on its standard output. `hirzlad` does not itself send the log
to a SIEM: forwarding is up to your own tools. See
[Audit log and SIEM](../administrer/audit.md).

### Is the server redundant?

No, not yet: `hirzlad` runs on a single node. Replication across three nodes has been decided
but not implemented. A server outage stops nobody: each workstation keeps its lockers and remains
usable, then synchronises when the server comes back. See
[Backup and restore](../administrer/sauvegarde.md).

## Licence and project

### Can I use Hirzla in my company?

Yes, free of charge and without formalities as long as you do not modify the software. If you
modify `hirzlad` and users interact with it over the network, the AGPL requires you to offer them
the source code of your version. See [Licence](licence.md).

### Is Hirzla certified by ANSSI?

No. Hirzla is designed according to the recommendations of ANSSI (the French national
cybersecurity agency), but it is neither certified nor qualified to date. A CSPN evaluation file
is being prepared; the evaluation has been postponed. See
[The project](projet.md#evaluation-et-certification).

### How does it differ from KeePass or Bitwarden?

Like KeePass, Hirzla keeps a local encrypted vault, with no account. Like Bitwarden, it allows
end-to-end encrypted sharing within a team; Hirzla is available only as a self-hosted product,
with no online service. It
stands apart through hybrid post-quantum encryption, the isolated core that alone holds the keys
and the key transparency log. On the other hand, it does not yet have a published mobile app.

### How can I contribute or contact the project?

The code is open to contributions on GitHub, subject to conditions (DCO and contributor
agreement). For any other question: contact@hirzla.fr. See [Contributing](../contribuer/index.md) and
[The project](projet.md).
