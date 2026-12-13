---
title: TOTP codes and passkeys explained
h1: TOTP codes and passkeys, how do they work and where should you keep them?
description: TOTP codes (RFC 6238), WebAuthn passkeys, phishing resistance, and the debate over storing TOTP codes in your password manager.
answer: A TOTP code is a 6- or 8-digit code computed every 30 seconds from a secret shared with the website; a passkey is a key pair bound to the website, which signs a challenge without ever revealing anything reusable. Both strengthen an account, but only the passkey truly resists phishing.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 8
translationOf: totp-et-passkeys
productLinks:
  - href: /en/open-source-password-manager/
    label: Hirzla, a free and open source password manager
  - href: /en/security/
    label: Hirzla’s isolated core and security model
  - href: /en/post-quantum/
    label: What Hirzla’s post-quantum encryption covers
related:
  - en/after-a-password-breach
  - en/quantum-computers-and-passwords
  - en/anssi-cnil-recommendations
sources:
  - label: RFC 6238, TOTP - Time-Based One-Time Password Algorithm (May 2011)
    href: https://www.rfc-editor.org/rfc/rfc6238
  - label: W3C, Web Authentication Level 3
    href: https://www.w3.org/TR/webauthn-3/
  - label: FIDO Alliance, Passkeys
    href: https://fidoalliance.org/passkeys/
  - label: ANSSI, Recommendations on multi-factor authentication and passwords (ANSSI-PG-078, 2021, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ADR 0010, cryptographic mechanisms imposed by third parties (in French)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md
  - label: ADR 0078, TOTP codes (in French)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ADR 0079, passkeys (in French)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md
---

A password alone is no longer enough for important accounts. Websites offer two common reinforcements: the **TOTP code**, those six digits that change every 30 seconds, and the **passkey**, which replaces the password with a signature. This guide explains how each one works, what it really protects, and where to keep them.

## What is a TOTP code?

A TOTP code is a one-time password computed from the time and a secret you share with the website. The mechanism is described in [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238), published in 2011.

The principle:

1. When you turn it on, the website gives you a **secret**, as a QR code or a base32 key (a string of letters and digits). The website keeps a copy.
2. Your app computes a code from this secret and the current time, divided into 30-second periods by default (an HMAC function, then truncation to 6 to 8 digits).
3. The website performs the same calculation and compares. It usually also accepts the previous and the next period, to tolerate a slight clock drift.

The code travels only once and expires quickly: a stolen password is no longer enough to get in. This is a clear improvement over a password alone, and over a code received by text message, which ANSSI (the French national cybersecurity agency) recommends not using to receive an authentication factor (recommendation R8 of its [guide on authentication](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), in French).

## Does TOTP protect against phishing?

No, not completely. A TOTP code does not know which website you are typing it into. If a fake page imitates your bank, you enter your password and your code there, and the attacker immediately replays them on the real website, within the 30-second window. These real-time attacks exist and come with ready-made tools.

TOTP remains very useful against the most frequent attacks: passwords from a breach, reused or guessed. It does not replace vigilance when faced with a link received in a message.

## What is a passkey?

A passkey is a pair of cryptographic keys created for a specific website: the private key stays with you, the website keeps only the public key. It is based on the FIDO2 and WebAuthn standards ([W3C, Web Authentication Level 3](https://www.w3.org/TR/webauthn-3/)).

When you sign in, the website sends a random challenge, and your authenticator signs it with the private key. There is **no shared secret**: a leak of the website’s database gives away only public keys, which are useless for signing in.

Above all, the key is **bound to the website**. The browser passes on the real origin of the page, and the authenticator refuses to sign for any domain other than the one the key was created for. A fake page on a lookalike domain can obtain nothing. This is what makes passkeys resistant to phishing, which TOTP is not.

The [FIDO Alliance distinguishes two families](https://fidoalliance.org/passkeys/):

| Type | Where the private key lives | Advantage | Limit |
| --- | --- | --- | --- |
| Device-bound passkey | A hardware security key (USB, NFC) or a dedicated chip | Highest assurance: the key cannot be copied | Losing the device means losing the key; you need a backup one |
| Synced passkey | A password manager (built into the system or a third-party app) that copies it between your devices | Available everywhere, backed up | As exposed as the password manager that keeps it |

## Where should you keep your TOTP codes?

There are two defensible answers, and the right choice depends on what you fear most.

**The case for a separate device** (authenticator app on your phone, hardware key): two-factor authentication aims to require two **independent** elements. If the password and the TOTP secret are in the same vault, someone who obtains the unlocked vault obtains both. This is known as “putting all your eggs in one basket”. For the most critical accounts (your main email account, which can be used to reset everything else, or an administration account), keeping the second factor separate remains the most cautious position.

**The case for the password manager**: TOTP protects above all against a password stolen elsewhere (a website breach, reuse, simple phishing). A TOTP secret kept in an encrypted vault fulfils this role very well. It is backed up with the vault, whereas a lost phone without a backup can lock you out of your accounts. And two-factor authentication turned on everywhere, because it is simple, is often better than perfect two-factor authentication turned on for three accounts.

A common middle position: TOTP codes for most accounts in the password manager, and a separate factor (hardware key or another device) for your main email account, the password manager itself and administration accounts. In every case, keep the **backup codes** that websites provide when you turn it on somewhere other than the single device that computes the codes.

## Where should you keep your passkeys?

The same trade-off applies to passkeys. A hardware key offers the strongest guarantee, at the cost of managing a backup key. A passkey synced in a password manager is more practical and backed up, but it is never better protected than the vault that contains it. Phishing resistance, on the other hand, is the same in both cases: it comes from the binding between the key and the website.

## What does Hirzla do with TOTP codes?

Hirzla computes TOTP codes in its isolated core, without ever handing the secret to the interface. Since version 1.1.0, a secret’s details show the code, a ring that empties and the seconds remaining; **Copier le code TOTP** (*Copy TOTP code*) places it on the clipboard, which is cleared after the configured delay.

- **Adding**: you paste the `otpauth://totp/…` address or the base32 key given by the website, into a password’s details or into a secret of type **Code TOTP** (*TOTP code*). Reading a QR code by camera or screenshot is not offered.
- **Import**: TOTP codes from a KeePass or KeePassXC database are carried over (see [migrating to Hirzla](/en/guides/migrating-to-hirzla/)).
- **Limits**: HOTP (counter-based) and Steam codes are refused. The code depends on the workstation’s clock, with no network time sync by Hirzla. The browser extension does not provide TOTP codes today: the code is copied from the application or with `hirzla totp` on the command line.

The procedure is in the [documentation on TOTP codes](https://docs.hirzla.fr/en/utiliser/secrets/).

## What does Hirzla do with passkeys?

Since version 1.2.0, Hirzla creates and uses passkeys in the browser, through its extension. The extension’s **Clés d’accès** (*Passkeys*) setting is **disabled by default**. When turned on, it requests access to `https` websites, and each creation or sign-in is confirmed in a Hirzla window; **Un autre appareil** (*Another device*) hands over to the browser’s own authenticator.

- **The core checks the website**: it only signs for the page’s domain or one of its parent domains, never for a public suffix (a list compiled into the software, with no network call). A compromised extension cannot make it sign for another website.
- **The private key never leaves the core** and is never displayed. The passkey is stored in the vault, synced and shareable like other secrets.
- **User verification**: it is only reported to the website if the vault was unlocked less than 5 minutes ago.

The limits, stated plainly:

- **A passkey in a vault is less protected than a hardware key.** The application says so on the secret’s details.
- **The extension is installed by hand** (it is not on the stores), for Firefox 128 and later and Chromium browsers. See the [extension installation documentation](https://docs.hirzla.fr/en/installer/extension/).
- **No import of passkeys** from another password manager: Hirzla uses the ones it has created.
- **No published mobile app**: the Android and iOS apps are in development.
- This feature is outside the configuration covered by the CSPN evaluation in preparation.

## Why are these mechanisms not post-quantum in Hirzla?

Because it is the website that chooses the algorithm, not the password manager. A TOTP code relies on HMAC; a passkey on ECDSA P-256 or Ed25519, as the website requires. Hirzla cannot make them hybrid without breaking compatibility.

[ADR 0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) (in French) classes them as interoperability mechanisms, outside the post-quantum scope. They are never used to protect any Hirzla data: the TOTP secret and the private key are themselves sealed in the vault, protected like everything else (see [what a quantum computer changes for your passwords](/en/guides/quantum-computers-and-passwords/)). Finally, note that HMAC, being symmetric, is not threatened by Shor’s algorithm.
