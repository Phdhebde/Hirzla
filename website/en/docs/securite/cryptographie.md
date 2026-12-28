---
title: Post-quantum cryptography
description: "Hirzla 2.4.0 cryptography: hybrid ML-KEM-1024 and ML-DSA-87 with P-384, AES-256-GCM, Argon2id, TLS SecP384r1MLKEM1024, and what remains classical."
---

# Post-quantum cryptography

This page describes the cryptography actually used by Hirzla 2.4.0: each primitive, its use, its
library and its limitations. In short: every key establishment and every signature that protect
Hirzla data are **hybrid**, combining a classical primitive (P-384) and a standardised
post-quantum primitive (ML-KEM-1024, FIPS 203; ML-DSA-87, FIPS 204), and an attacker must break
both. A few mechanisms imposed by third parties remain classical; they are listed below.

The team writes no algorithm: Hirzla assembles primitives from existing libraries. The full
specification is in
[`docs/crypto.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (in French).

## Suite V1 { #suite-v1 }

All encrypted or signed objects carry the suite identifier `0x0001` (suite V1). Unless stated
otherwise, the primitives come from **AWS-LC**, through the Rust library `aws-lc-rs` 1.19.

| Function | Primitive | Use in Hirzla | Library | Reference |
| --- | --- | --- | --- | --- |
| Key establishment | ECDH P-384 + ML-KEM-1024, combined with HKDF-SHA-512 | Envelope of locker keys for each device, locker export, approval mail | `aws-lc-rs` | FIPS 203, SP 800-56A |
| Signature | ECDSA P-384 (SHA-384) + ML-DSA-87 (pure variant, empty context, randomised signing) | Operations, device certificates, role grants, log heads, client manifest, update packages, recovery shares | `aws-lc-rs` | FIPS 204, FIPS 186-5 |
| Authenticated encryption | AES-256-GCM, 96-bit nonce drawn by the library, mandatory associated data | Each secret version, sealing of the local vault | `aws-lc-rs` | SP 800-38D |
| Key wrapping | AES-256-KW with padding | Data key under the locker key, device key under each unlock method | `aws-lc-rs` | RFC 5649 |
| Derivation | HKDF-SHA-512, mandatory salt, typed context (`hirzla/v1/…`) | All derived keys | `aws-lc-rs` | RFC 5869 |
| Hashing | SHA-384, SHA-512; SHA3-256 | Transparency log and fingerprints; audit log chain | `aws-lc-rs` | FIPS 180-4, FIPS 202 |
| Password | Argon2id v1.3 | Master password, locker export password | RustCrypto `argon2` 0.6 | RFC 9106 |
| Secret sharing | Shamir over GF(2^8), shares signed with a hybrid signature | Recovery kit, `hirzlad` seal | `vsss-rs` 6.0.1 | (no standard) |
| Constant-time comparison | `verify_slices_are_equal` | Tags, fingerprints, secret values | `aws-lc-rs` | |

Each signature is preceded by a domain label (one per key role): a signature produced for one
purpose cannot be replayed for another. The caller never supplies a nonce. A decryption error
does not say why it failed.

!!! note "SLH-DSA"
    The specification provides for SLH-DSA-SHA2-256s (FIPS 205) **in addition to** the hybrid
    signature for roots and releases. `aws-lc-rs` 1.19 does not expose it: it is not used today.

## The hybrid combiner { #le-combinateur-hybride }

The two shared secrets are combined as follows:

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

The output is 32 bytes. Both secrets, both ciphertexts and the recipient's public key go into
the derivation: recovering the key requires breaking both ECDH P-384 and ML-KEM-1024.

On the signature side, both components are **always** verified, and the signature is accepted
only if both are valid. A valid ML-DSA-87 signature accompanied by an invalid ECDSA signature is
refused, and vice versa.

## Master password: Argon2id { #mot-de-passe-maitre-argon2id }

| Parameter | Value |
| --- | --- |
| Accepted bounds | Memory from 64 MiB to 4 GiB, 3 to 64 passes, parallelism from 1 to 16, 32-byte salt; any out-of-range value is refused before computation |
| Calibration when the vault is created | Target duration of about 1 second on the workstation; memory capped at 1 GiB; parallelism equal to the number of cores, bounded between 1 and 4. Calibration starts from the minimum, doubles the memory, then adds passes |
| Password preparation | Unicode NFC normalisation, erased after use |
| Brake on attempts | 3 free failures, then a wait that doubles with each failure, up to 300 s |
| Locker export | Fixed cost: 256 MiB, 3 passes, parallelism 4 |

The chosen parameters are written in the vault header and reused at every opening. They do not
replace a strong password (see [Choosing a master password](../guides/mot-de-passe-maitre.md)).

## Key hierarchy { #hierarchie-des-cles }

1. **Device key** (`DeviceKey`): 32 random bytes, specific to one vault file. It is wrapped
   separately by each unlock method (password, recovery kit, FIDO2 key, Windows Hello,
   Touch ID). A key derived from it seals all the local contents of the vault.
2. **Member key**: hybrid signing pair. It signs only device certificates and revocations, and
   the member's profile.
3. **Device pairs**: an exchange pair (ML-KEM-1024 + P-384) and a signing pair
   (ML-DSA-87 + P-384), certified by the member key and sealed in the vault.
4. **Locker key**: one per locker and per epoch. It is wrapped in hybrid fashion for each
   non-revoked device of each reader. It changes when a member or a device is removed.
5. **Data key**: one per secret version, wrapped with AES-KW under the locker key.
6. **Server side**: an AES-256 root key, split using Shamir among `t` out of `n` trustees,
   protects a storage key (second sealing of each record) and the server's signing key.

The associated data of each encryption binds the locker, the block identifier, the author, their
rank and the epoch: a block that is moved or replayed does not decrypt.

!!! warning "Limitation"
    Without a [vault bound to the workstation](#coffre-lie-au-poste), the device key is **not**
    held by a chip: the master password alone opens a copy of the file, on any machine. The
    protection of a copied vault then rests on Argon2id and on the strength of the password. An
    enrolled FIDO2 key also opens a copy elsewhere (this is intended), with the physical key and
    its PIN.

### Vault bound to the workstation { #coffre-lie-au-poste }

Since 2.1.0, a vault can be bound to the workstation (method type 8): the unlock key depends on
both Argon2id and material held by the Secure Enclave. The password alone no longer opens a copy
of the file elsewhere, and the recovery kit becomes the only fallback if the workstation is
lost. The vault then moves to format 4.

!!! warning "Limitation"
    A vault bound to the workstation is only available on macOS (Mac with Apple silicon, the
    only Mac architecture published), and only from the command line (`hirzla methods bind`).
    Neither Windows nor Linux.

## The TLS channel between the workstation and the server { #le-canal-tls-entre-le-poste-et-le-serveur }

| Parameter | Value |
| --- | --- |
| Library | `rustls` 0.23 with the AWS-LC provider |
| Version | TLS 1.3 only (no TLS 1.2) |
| Key exchange | `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) first; `X25519MLKEM768` (X25519 + ML-KEM-768) still accepted; no classical-only group |
| Server certificate | **Classical** signature, issued by the site's certification authority |
| Actual authentication | Server's hybrid key, pinned when connecting to the server; hybrid signatures of the server and the device bound to the TLS session by the `EXPORTER-hirzla-v1-auth` exporter |

**Since version 2.4.0**, an up-to-date workstation and server negotiate P-384 + ML-KEM-1024
(`SecP384r1MLKEM1024`), the profile of Hirzla's suite. The `X25519MLKEM768` group, the only one
available up to version 2.3.0, is still accepted for workstations and servers that are not yet up
to date: a connection with one of them uses ML-KEM-768 (NIST category 3). In both cases, the
content crossing this channel is already end-to-end encrypted with hybrid ML-KEM-1024. The channel
protects only the metadata.

## What is not post-quantum { #ce-qui-nest-pas-post-quantique }

| Mechanism | Algorithm | Why | Consequence |
| --- | --- | --- | --- |
| Unlocking with Windows Hello | RSA 2048 signature | Only mechanism offered by the system | An adversary who read the public key during an unlocked session, and who will have a quantum computer, will be able to open a copy of the vault taken that day. **Disabled by default**, adding it is refused without explicit acceptance of the risk |
| Unlocking with Touch ID | ECDH P-256 with the Secure Enclave | Only mechanism offered by the system | Same risk, same default setting |
| Passkeys | ES256 (ECDSA P-256) or Ed25519 | Imposed by WebAuthn and the site | A quantum adversary would gain access to the site, not to the vault. Feature disabled by default in the extension |
| TOTP codes | HMAC-SHA-1, SHA-256 or SHA-512 | Imposed by the site (RFC 6238) | Symmetric: no significant quantum risk to the vault |
| Server TLS certificate | Signature of the site's authority | TLS ecosystem | Offset by the hybrid signatures bound to the session |
| KeePass import | AES, ChaCha20, Salsa20, HMAC-SHA-256 | KeePass format | Used only to read a KeePass database, never to seal a Hirzla vault |

Unlocking with a FIDO2 key (`hmac-secret`) is symmetric and does not carry the risk of Windows
Hello and Touch ID. See [Locking and unlocking](../utiliser/deverrouillage.md).

!!! note "Vault, export and backups: symmetric"
    The vault file, a locker export and a backup copy contain no public key: they are protected
    by AES-256 and Argon2id. A symmetric algorithm with a 256-bit key is considered robust
    against a quantum computer. Their resistance therefore does not come from the hybrid
    construction, but from the key length and the strength of the password.

## Libraries and their evaluation status { #bibliotheques-et-etat-de-leur-evaluation }

| Library | Role | Status |
| --- | --- | --- |
| AWS-LC (`aws-lc-rs` 1.19) | All primitives except Argon2id and Shamir | Built **without** its FIPS mode. AWS-LC has a FIPS 140-3 validated module, but Hirzla does not use that variant: this validation cannot be claimed |
| RustCrypto `argon2` 0.6 | Argon2id | **No published audit**. Covered by the RFC 9106 test vector and a cross-test against the reference C implementation |
| `vsss-rs` 6.0.1 | Shamir sharing | **No published audit** (it is not a RustCrypto library). Covered by property tests, a χ² test and a dudect-style constant-time test; shares authenticated by a hybrid signature |
| `rustls` 0.23 | TLS 1.3 | AWS-LC provider |

All versions are pinned in `Cargo.lock` and checked by `cargo deny`.

## Agility { #agilite }

Every encrypted or signed object carries its two-byte suite identifier. A suite can be forbidden
for writing while remaining readable, for the time it takes to re-encrypt the data in the
background. If one of the primitives of suite V1 were broken, the other half of the hybrid would
continue to protect the data during the move to a new suite.

Why this choice today: [Why post-quantum now](../guides/post-quantique.md).
