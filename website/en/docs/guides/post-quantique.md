---
title: Why post-quantum now
description: "Why choose a post-quantum password manager today: “harvest now, decrypt later”, ML-KEM-1024, ML-DSA-87 and hybrid encryption explained."
---

# Why post-quantum now

A sufficiently powerful quantum computer would break the public-key algorithms used
everywhere today (RSA, elliptic curves). An attacker can **harvest** encrypted data **now**
and **decrypt** it **later**, once they have the means. So for every public-key operation that
protects your secrets, Hirzla combines a classical algorithm with a post-quantum algorithm
standardised by NIST: ML-KEM-1024 for key exchange, ML-DSA-87 for signatures. Both have to be
broken.

## “Harvest now, decrypt later” { #enregistrer-aujourdhui-dechiffrer-demain }

No one can say when a quantum computer capable of breaking RSA or elliptic curves will exist,
or whether it ever will. But the question is not only “when”:

- encrypted data intercepted or stolen today can be **kept** for years;
- an administrator password, an infrastructure key or a company secret often remains useful
  for a long time;
- changing algorithms in a deployed product takes time: file format, protocol, a fleet of
  machines to update.

A password manager that shares secrets within a team circulates keys encrypted with public-key
cryptography. That is precisely what a patient attacker has an interest in keeping.

## What Hirzla does { #ce-que-fait-hirzla }

### Hybrid encryption { #chiffrement-hybride }

| Function | Classical | Post-quantum | Combination |
| --- | --- | --- | --- |
| Key exchange (sharing a locker, export, approvals) | ECDH P-384 | **ML-KEM-1024** (FIPS 203) | Both secrets, both ciphertexts and the recipient's key go into an HKDF-SHA-512 derivation: recovering the key requires breaking both. |
| Signature (operations, roles, devices, log, updates) | ECDSA P-384 | **ML-DSA-87** (FIPS 204) | Both signatures are always verified and must both be valid. |

ML-KEM-1024 and ML-DSA-87 are the highest security level variants of NIST's FIPS 203 and
FIPS 204 standards. The primitives come from the AWS-LC library, via `aws-lc-rs`, and are
tested against the official NIST vectors.

### Why hybrid and not just post-quantum { #pourquoi-hybride-et-pas-seulement-post-quantique }

Post-quantum algorithms are recent. A weakness may still be found in them, either in the
algorithm or in an implementation. By keeping a proven classical algorithm alongside, Hirzla
remains at least as strong as a classical product if the post-quantum algorithm were to fall,
and protected against the quantum computer if it is the classical one that falls. This is the
approach that ANSSI (the French national cybersecurity agency) recommends for the transition
period.

### Symmetric encryption { #le-chiffrement-symetrique }

Your secrets themselves are encrypted with **AES-256-GCM**, and the local vault is protected
by your master password run through **Argon2id**. These symmetric mechanisms are not threatened
in the same way: Grover's algorithm halves the margin of a symmetric key, in bits, and a
256-bit key keeps a comfortable margin. The vault and a locker export therefore resist a
quantum adversary because they use 256-bit symmetric encryption, not because of the hybrid
scheme.

## What is not post-quantum { #ce-qui-nest-pas-post-quantique }

Hirzla says so rather than hiding it:

| Item | Algorithm | Why |
| --- | --- | --- |
| Windows Hello | RSA | Imposed by the system. Disabled by default; must be explicitly enabled after a warning. |
| Touch ID | ECDH P-256 with the Secure Enclave | Imposed by Apple hardware. Disabled by default, same warning. |
| Passkeys | ES256 or Ed25519 | Imposed by websites and the WebAuthn standard. Disabled by default in the extension. |
| TOTP codes | HMAC-SHA-1, SHA-256 or SHA-512 | Imposed by websites (declared exception, ADR 0010). |
| TLS channel to `hirzlad` | P-384 + ML-KEM-1024 | Hybrid. Since version 2.4.0; with an older workstation or server, the connection uses X25519 + ML-KEM-768. In any case, the content is already end-to-end encrypted with hybrid ML-KEM-1024. |
| Server TLS certificate | classical signature | Compensated for: the server's identity relies on its hybrid key, pinned and bound to the session. |

!!! warning "Limitation"
    If you enable Windows Hello or Touch ID, a quantum adversary who had obtained the
    corresponding public key and a copy of the vault file could unlock it. A FIDO2 key
    (`hmac-secret`, symmetric) does not carry this risk. The master password always remains
    valid.

The SLH-DSA algorithm, planned as a complement for certain root signatures, is not used: it is
not available in the chosen library.

## What about Self mode, with no server? { #et-en-mode-self-sans-serveur }

In Self mode, nothing travels over the network: the “harvest now” risk mainly concerns a copy
of the vault file or of a locker export, which are protected by 256-bit symmetric encryption
and by your password. The quality of your [master password](mot-de-passe-maitre.md) then
matters more than the hybrid scheme.

## What this does not mean { #ce-que-cela-ne-veut-pas-dire }

- Hirzla has not been certified or qualified, and no third-party audit has taken place. It is
  designed according to ANSSI recommendations.
- Post-quantum cryptography protects the encryption, not a compromised workstation: malware
  present while the vault is unlocked reads whatever you read.

Details of the algorithms, the key hierarchy and the tests are in
[Post-quantum cryptography](../securite/cryptographie.md).
