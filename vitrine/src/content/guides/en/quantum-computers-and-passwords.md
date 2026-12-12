---
title: Quantum computers and password security
h1: What does a quantum computer change for your passwords?
description: Shor, Grover, harvest now decrypt later, FIPS 203 and 204, hybrid cryptography as advised by ANSSI. What changes for a password manager, and what does not.
answer: A sufficiently powerful quantum computer would break RSA and elliptic curves, which are used to exchange keys and to sign, but would only weaken symmetric encryption such as AES-256. For a password manager, the risk mainly concerns sharing, sync and signatures; a weak master password stays weak, quantum computer or not.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 7
translationOf: ordinateur-quantique-et-mots-de-passe
productLinks:
  - href: /en/post-quantum/
    label: Hirzla’s hybrid post-quantum encryption
  - href: /en/security/
    label: Hirzla’s architecture and security model
  - href: /en/server/
    label: Sharing and sync with the blind server
related:
  - en/creating-a-master-password
  - en/anssi-cnil-recommendations
  - en/totp-and-passkeys
sources:
  - label: NIST FIPS 203, Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM, August 2024)
    href: https://csrc.nist.gov/pubs/fips/203/final
  - label: NIST FIPS 204, Module-Lattice-Based Digital Signature Standard (ML-DSA, August 2024)
    href: https://csrc.nist.gov/pubs/fips/204/final
  - label: NIST FIPS 205, Stateless Hash-Based Digital Signature Standard (SLH-DSA, August 2024)
    href: https://csrc.nist.gov/pubs/fips/205/final
  - label: ANSSI, Views on the migration to post-quantum cryptography (2023 follow-up, 21 December 2023, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
  - label: NIST, Post-Quantum Cryptography project
    href: https://csrc.nist.gov/projects/post-quantum-cryptography
  - label: RFC 9106, Argon2 Memory-Hard Function for Password Hashing
    href: https://www.rfc-editor.org/rfc/rfc9106
  - label: Hirzla, cryptography file (docs/crypto.md, in French)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md
---

The quantum computer comes up often in discussions about security, somewhere between spectacular announcements and vague anxieties. For your passwords, the reality is more nuanced: some protections would fall, others would hold up very well. This guide explains which ones, what the standards published in 2024 change, and what this means in practice for a password manager.

## What would a quantum computer break?

A large-scale quantum computer would break the **public-key** cryptography used today, but not **symmetric** cryptography. The distinction is essential.

- **Shor’s algorithm** efficiently solves factorisation and the discrete logarithm. These are the problems on which RSA, Diffie-Hellman and elliptic curves (ECDH, ECDSA, Ed25519) rely. With a powerful enough machine, an attacker could recover the private key from the public key. What is affected is **key exchange** (how two devices agree on a shared secret) and **signatures** (how you prove who wrote what).
- **Grover’s algorithm** speeds up exhaustive search, but only quadratically. In theory, it halves the number of security bits of a symmetric key or a hash function: an AES-256 key would keep a margin of around 128 bits, which remains out of reach. That is why ANSSI (the French national cybersecurity agency), as a precaution, encourages a level at least equivalent to AES-256 for block encryption and to SHA2-384 for hashing, in its [2023 follow-up opinion](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (in French).

No machine capable of breaking RSA or elliptic curves is publicly known to exist today. Nobody can say with certainty when one will. So the question is not “should I panic?” but “which data must stay secret long enough for this to matter?”.

## Why worry about it now?

Because an attacker can record encrypted data today and wait until they are able to decrypt it. This threat has a name: [harvest now, decrypt later](/en/glossary/#enregistrer-maintenant-dechiffrer-plus-tard).

It requires no quantum computer at the time of collection. It is enough to copy network traffic, a backup, or the encrypted blocks passing through a sync server. If the protection of this data relies on a classical key exchange, it will become readable on the day a sufficient machine exists.

Yet many passwords live a long time: access to an email account, a bank, an infrastructure server, a company Wi-Fi key. A secret that will still be valuable in ten years must be protected against what will exist in ten years. ANSSI recommends hybrid protection in particular for products intended to protect information beyond 2030, or that will still be in use after 2030.

## Which post-quantum standards exist?

In August 2024, NIST published three post-quantum cryptography standards, designed to resist Shor’s and Grover’s algorithms.

| Standard | Algorithm | Role | Basis |
| --- | --- | --- | --- |
| [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) | ML-KEM (formerly Kyber) | Key establishment | Lattices |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) | ML-DSA (formerly Dilithium) | Signature | Lattices |
| [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) | SLH-DSA (formerly SPHINCS+) | Signature | Hash functions |

These algorithms are recent by the standards of cryptography. ANSSI points out that several post-quantum candidates have suffered classical attacks in recent years, and draws a clear conclusion: they must be **combined** with proven classical algorithms.

## What does ANSSI recommend?

ANSSI recommends **hybridisation**: combining a post-quantum algorithm with a well-studied classical algorithm, so that both have to be broken. In its follow-up opinion of 21 December 2023, it “still strongly emphasises the need for hybridisation wherever post-quantum protection is needed, in both the short and the medium term”.

The key points of this opinion:

- **Hybridisation** of every asymmetric post-quantum algorithm, except hash-based signatures (SLH-DSA, XMSS, LMS), for which it may be optional.
- **High security levels**: preferably NIST level 5 (equivalent to AES-256), failing that level 3, for ML-KEM as well as ML-DSA.
- **Generously sized symmetric cryptography**: at least AES-256 and SHA2-384.
- **Gradual transition**, with priority for products that protect information over the long term.

The full opinion is published by ANSSI: [ANSSI views on the migration to post-quantum cryptography (2023 follow-up)](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (in French).

## What does this change for a password manager?

For a password manager, the quantum risk concerns everything that uses a public key, that is, everything that leaves your workstation. The local vault, on the other hand, relies mainly on symmetric cryptography.

| Password manager function | Mechanism involved | Quantum exposure |
| --- | --- | --- |
| Encryption of the vault on disk | Symmetric (AES) and master password derivation | Low with AES-256 and a strong master password |
| Sharing a password with a colleague | Key exchange (encrypting for someone) | High with a classical exchange alone |
| Sync between devices | Key exchange, then transport channel | High if the content is protected only by classical TLS |
| Proof of who made a change, access rights | Signature | High with a classical signature alone |
| Software updates | Publisher’s signature | High with a classical signature alone |

In practice, the questions to ask of a password manager are: do sharing and sync rely on a post-quantum, or at least hybrid, key exchange? Are the signatures that protect rights and updates hybrid? Is symmetric encryption 256-bit?

## What does a quantum computer not change?

A quantum computer does not make a weak password strong, nor does it make a strong password fragile. Most everyday risks have nothing quantum about them.

- **A weak master password stays weak.** If someone obtains a copy of your vault, they will try to guess the master password. In theory, Grover only brings a quadratic speed-up, which is hard to exploit against a function such as Argon2id ([RFC 9106](https://www.rfc-editor.org/rfc/rfc9106)) that requires a lot of memory for each attempt. But a password taken from a dictionary already falls to an ordinary computer. Our guide to [creating a master password](/en/guides/creating-a-master-password/) explains how to choose one that holds up.
- **Phishing, spyware and reuse** remain the most common causes of stolen accounts.
- **The security of the websites themselves** does not depend on your password manager. If a website stores its passwords badly and suffers a breach, the only defence is to have a unique password for that website (see [what to do after a password breach](/en/guides/after-a-password-breach/)).
- **TOTP codes and passkeys** use classical algorithms chosen by the website, not by your password manager. Their evolution depends on websites and on the WebAuthn standards.

## How does Hirzla apply these principles?

For each public-key operation, Hirzla combines a classical algorithm with a standardised post-quantum algorithm: both have to be broken. Symmetric encryption is 256-bit throughout. The parameters are published in the [cryptography file](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (in French).

| Function | Mechanism | Reference |
| --- | --- | --- |
| Key establishment | ECDH P-384 + ML-KEM-1024, combined with HKDF-SHA-512 | FIPS 203 |
| Signature | ECDSA P-384 + ML-DSA-87, both must verify | FIPS 204 |
| Authenticated encryption | AES-256-GCM, one key per secret version | SP 800-38D |
| Key wrapping | AES-256-KW with padding | RFC 5649 |
| Hashing | SHA-384, SHA-512; SHA3-256 for the audit log | FIPS 180-4, FIPS 202 |
| Derivation | HKDF-SHA-512 | RFC 5869 |
| Master password | Argon2id, 64 MiB minimum, calibrated per workstation | RFC 9106 |

ML-KEM-1024 and ML-DSA-87 correspond to NIST level 5, the one ANSSI recommends by preference. Post-quantum cryptography applies to locker sharing, to the signature of every change, to role grants, to the executables manifest and to update packages. Transport to the server uses TLS 1.3 with a hybrid group, but the content is end-to-end encrypted before it leaves in any case.

What Hirzla does not do, or not yet:

- **SLH-DSA (FIPS 205) is not used today**: the chosen cryptographic library does not expose it.
- **TOTP codes, passkeys and the SSH agent remain classical**: these mechanisms are imposed by the website or the server, and are outside Hirzla’s post-quantum scope. They protect none of Hirzla’s data (see the guide [TOTP codes and passkeys](/en/guides/totp-and-passkeys/)).
- **Windows Hello and Touch ID rely on classical cryptography.** That is why these unlocking methods are disabled by default, and can only be turned on after a warning. A FIDO2 security key does not carry this risk, and the master password always remains valid.
- **No certification.** Hirzla is designed according to the recommendations of ANSSI. Neither certified nor qualified to date.

The application’s password generator shows the entropy against a classical search and against a quantum search, which makes a password’s margin concrete. To go further, the page [Hirzla and post-quantum cryptography](/en/post-quantum/) and the [documentation on post-quantum encryption](https://docs.hirzla.fr/en/decouvrir/post-quantique/) explain these choices in detail.
