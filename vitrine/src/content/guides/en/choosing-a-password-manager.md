---
title: "How to choose a password manager"
h1: "How do you choose a password manager?"
description: "The criteria that matter when choosing a password manager: open source code, local or cloud, sync, sharing, audits, platforms and price."
answer: "Choose a password manager according to your threat and your uses: where the secrets are stored, who holds the keys, which devices you need them on, whether you share with others, and whether the code and audits are public. No tool wins on every criterion; the right one is the one whose limits do not get in your way."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 1
translationOf: choisir-un-gestionnaire-de-mots-de-passe
productLinks:
  - href: "/en/open-source-password-manager/"
    label: "Hirzla, an open source password manager"
  - href: "/en/comparison/"
    label: "Password manager comparison"
  - href: "/en/offline-password-manager/"
    label: "A vault that works offline"
  - href: "/en/server/"
    label: "Self-hosted Server mode"
related:
  - en/where-to-store-passwords
  - en/creating-a-master-password
  - en/sharing-passwords-with-a-team
sources:
  - label: "ANSSI, Recommendations on multi-factor authentication and passwords (2021, in French)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "CNIL, Passwords: recommendations for keeping your security under control (2022, in French)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "Cybermalveillance.gouv.fr, Why and how to manage your passwords properly (in French)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
---

## Why use a password manager?

A password manager lets you have a long, random and different password for every service without having to remember them. It is the only realistic way never to reuse a password, and reuse is what turns a leak from one website into the compromise of all your accounts.

ANSSI (the French national cybersecurity agency) explicitly recommends “using a password vault” in its recommendations on authentication. Cybermalveillance.gouv.fr (the French government’s cyber-assistance platform) advises it too, rather than writing passwords down or keeping them in an unprotected file. NIST, in its publication SP 800-63B, requires websites to accept password managers and pasting.

So the question is not “do I need a password manager?” but “which one, for what use?”.

## Start with your threat model

The right password manager depends on what you want to protect yourself against. Before comparing features, answer four questions:

1. **Who might want your passwords?** An opportunistic thief, malware on your computer, an attacker targeting your company, a hosting provider that has been compromised.
2. **Where do you need to use them?** A single computer, several computers, a phone, a workstation with no internet access.
3. **Who do you share them with?** Nobody, your family, a team, contractors.
4. **What would be worse?** A leak (someone reads your secrets) or a loss (you can no longer access them).

A single person on one computer does not have the same needs as an operations team sharing administrative access. The criteria below carry different weight depending on your answers.

## Local or cloud: where are your secrets?

This is the first criterion, because it determines who holds a copy of your encrypted data. There are three main architectures:

| Architecture | Where the encrypted database is | Advantage | Watch out for |
| --- | --- | --- | --- |
| Local | A file on your computer | No third party holds a copy; works without a network | Backup and sync are up to you |
| Online service (cloud) | With the vendor, and cached on your devices | Effortless sync and access everywhere | You depend on the vendor and its infrastructure |
| Self-hosted | On a server run by your organisation | Sync and sharing without an outside third party | A server to install and operate |

In all three cases, a good password manager encrypts the secrets **on the device** before anything is sent, with a key derived from your master password: this is [end-to-end encryption](/en/glossary/#chiffrement-de-bout-en-bout). Check this in the technical documentation, not just on the home page. A service that can “reset” your master password and give you back your data holds, one way or another, what it needs to decrypt it.

## Sync and devices

Sync is often the deciding criterion in practice. Ask yourself three questions:

- **Which platforms?** Windows, macOS, Linux, Android, iOS. Check the minimum versions and, for macOS, the supported processors.
- **How does sync work?** Through the vendor’s service, through your own server, or by copying a file (synced folder, USB stick).
- **What happens offline?** A good password manager keeps a local copy that can be used without a network and merges the changes when you reconnect.

## Browser extension and autofill

A browser extension saves you from copying and pasting passwords, but it is also an attack surface. Look at how it decides to fill in a field:

- **Fill on demand or automatically?** Automatic filling when the page loads is more convenient but more exposed: a booby-trapped page or an invisible field can receive a password without you seeing it.
- **Address matching.** An extension that checks the exact origin (host and `https`) protects better against phishing than approximate matching on the domain name.
- **Distribution.** An extension published on the browser stores is simple to install and update; a manual installation takes more steps.

## Sharing

If you need to share passwords, the password manager must allow it without exposing the secrets in plain text. Check that sharing remains end-to-end encrypted, that there are roles (read-only, write, administration), that access can be removed and that a log shows who did what. The guide [sharing passwords with a team without exposing them](/en/guides/sharing-passwords-with-a-team/) explains these principles in detail.

## Transparency: open source code and audits

A password manager asks for your complete trust; transparency lets you verify it rather than assume it. Three things matter:

- **Is the code public?** Open source code lets anyone verify the encryption, the absence of telemetry and the actual behaviour of the software. It does not guarantee the absence of vulnerabilities, but it makes it possible to look for them.
- **Are there published external audits?** An audit by an independent firm, with a public report, is a strong signal. Check the date and the scope: an audit from five years ago on a different version says little today.
- **Are the algorithms standard?** Be wary of any “proprietary cryptography”. Look for published, recognised primitives: AES-256-GCM for encryption, [Argon2id](/en/glossary/#argon2id) or an equivalent to derive the key from the master password.

Also look at the delivery chain: published checksums, signed installers, provenance attestation, software bill of materials (SBOM).

## Price and longevity

Price matters less than the longevity of your data. Free, subscription or licence: above all, ask yourself what happens if the vendor disappears or changes its terms. Can you export your secrets in an open format? Does the software still work without the vendor’s service? A documented format and an import and export feature are your insurance.

## Recovery if you forget

A well-designed password manager cannot recover your master password for you. So it must offer a way out that you control: a recovery kit or key, ideally one that can be split between several trusted people. Check that it exists before you put your secrets in. See [creating a strong master password](/en/guides/creating-a-master-password/).

## Checklist

This table sums up the questions to ask of each password manager you are considering.

| Criterion | Question to ask | Why |
| --- | --- | --- |
| End-to-end encryption | Are secrets encrypted on the device before anything is sent? | Otherwise the host can read them |
| Master password derivation | Which algorithm (Argon2id, scrypt, PBKDF2) and with which parameters? | It slows down guessing on a stolen copy |
| Source code | Is it public and under a free licence? | Can be verified by others than the vendor |
| Audits | Has a recent external audit been published? | Independent scrutiny |
| Storage | Local, cloud or self-hosted? | Who holds a copy |
| Offline | Does it work without a network? | Availability, isolated workstations |
| Platforms | Are your operating systems and phones supported? | Everyday use |
| Extension | Fill on demand, on the exact origin? | Phishing, booby-trapped pages |
| Sharing | Roles, revocation, log? | Teamwork |
| Recovery | What way out if you forget the master password? | Otherwise, permanent loss |
| Import and export | Open formats (CSV, KDBX)? | Switching tools one day |
| Telemetry | Does the software send data to the vendor? | Privacy |

## Where Hirzla stands

Hirzla is a free and open source password manager (AGPL-3.0), free of charge, for Windows, macOS (Apple silicon) and Linux. It covers some of the criteria in this guide well and others not yet; here are both columns.

**What Hirzla does:**

- Encrypted local vault, with no account and no telemetry, usable [entirely offline](/en/offline-password-manager/) (Self mode).
- Sync and sharing through a server you host yourself, `hirzlad`, which cannot unseal any secret ([Server mode](/en/server/)).
- Master password derived with Argon2id (at least 64 MiB of memory, calibrated per workstation), AES-256-GCM encryption, hybrid classical and [post-quantum](/en/post-quantum/) key exchanges.
- All the code published, primitives taken from audited libraries, recovery kit split into shares, KeePass (KDBX 3.1 and 4) and CSV import.
- Firefox and Chromium extension that fills on demand, on the exact origin.

**What Hirzla does not do today:**

- The Android and iOS mobile apps are in development, not yet published.
- The extension is not on the browser stores: it is installed by hand.
- No web interface, no service hosted by the publisher.
- No independent external audit published to date. Hirzla is designed according to the recommendations of ANSSI. Neither certified nor qualified to date.
- The installers are not Authenticode- or Apple-signed: Windows and macOS show a warning during installation.

If you need a phone app today, Hirzla does not yet meet your needs. If you are looking for a local or self-hosted vault, with no dependence on an online service, it deserves to be compared with the others. The [password manager comparison](/en/comparison/) sets Hirzla against other tools, and the page [Hirzla, an open source password manager](/en/open-source-password-manager/) details what it contains.

## What next?

Once you have chosen the tool, two decisions remain: where to keep the database and its backups, and which master password to choose. The guides [where to store your passwords safely](/en/guides/where-to-store-passwords/) and [creating a strong master password](/en/guides/creating-a-master-password/) answer them. To install Hirzla, the documentation describes [installation on each operating system](https://docs.hirzla.fr/en/installer/).
