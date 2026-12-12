---
title: Post-quantum cryptography
description: "Hirzla 2.2.0 cryptography: hybrid ML-KEM-1024 and ML-DSA-87 with P-384, AES-256-GCM, Argon2id, TLS X25519MLKEM768, and what stays classical."
---

# Post-quantum cryptography

In short: every key establishment and every signature that protects Hirzla data is **hybrid**, a
classical primitive (P-384) plus a standardised post-quantum primitive (ML-KEM-1024, FIPS 203;
ML-DSA-87, FIPS 204), and an attacker must break both. A few mechanisms imposed by third parties
remain classical; they are listed below. This page describes Hirzla 2.2.0. Full page in French:
[Cryptographie post-quantique](https://docs.hirzla.fr/securite/cryptographie/). Specification:
[`docs/crypto.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md).

The team writes no algorithm: Hirzla assembles primitives from existing libraries.

## Suite V1

Every encrypted or signed object carries the suite identifier `0x0001` (suite V1). Unless stated
otherwise, primitives come from **AWS-LC**, through the Rust library `aws-lc-rs` 1.19.

| Function | Primitive | Use in Hirzla | Library | Reference |
| --- | --- | --- | --- | --- |
| Key establishment | ECDH P-384 + ML-KEM-1024, combined with HKDF-SHA-512 | Locker key envelope for each device, locker export, approval mail | `aws-lc-rs` | FIPS 203, SP 800-56A |
| Signature | ECDSA P-384 (SHA-384) + ML-DSA-87 (pure variant, empty context, randomised signing) | Operations, device certificates, role assignments, log heads, client manifest, update packages, recovery shares | `aws-lc-rs` | FIPS 204, FIPS 186-5 |
| Authenticated encryption | AES-256-GCM, 96-bit nonce drawn by the library, mandatory associated data | Each secret version, sealing of the local vault | `aws-lc-rs` | SP 800-38D |
| Key wrapping | AES-256-KW with padding | Data key under the locker key, device key under each unlock method | `aws-lc-rs` | RFC 5649 |
| Derivation | HKDF-SHA-512, mandatory salt, typed context (`hirzla/v1/…`) | All derived keys | `aws-lc-rs` | RFC 5869 |
| Hashing | SHA-384, SHA-512; SHA3-256 | Transparency log and fingerprints; audit log chain | `aws-lc-rs` | FIPS 180-4, FIPS 202 |
| Password | Argon2id v1.3 | Master password, locker export password | RustCrypto `argon2` 0.6 | RFC 9106 |
| Secret sharing | Shamir over GF(2^8), shares signed in hybrid | Recovery kit, `hirzlad` seal | `vsss-rs` 6.0.1 | (no standard) |
| Constant-time comparison | `verify_slices_are_equal` | Tags, fingerprints, secret values | `aws-lc-rs` | |

Each signature is preceded by a domain label (one per key role): a signature produced for one use
cannot be replayed for another. The caller never supplies a nonce. A decryption error does not say
why it failed.

!!! note "SLH-DSA"
    The specification plans SLH-DSA-SHA2-256s (FIPS 205) **in addition** to the hybrid signature
    for roots and versions. `aws-lc-rs` 1.19 does not expose it: it is not used today.

## The hybrid combiner

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

The output is 32 bytes. Both shared secrets, both ciphertexts and the recipient's public key enter
the derivation: recovering the key requires breaking both ECDH P-384 and ML-KEM-1024. On the
signature side, both components are **always** verified, and the signature is accepted only if
both are valid.

## Master password: Argon2id

| Parameter | Value |
| --- | --- |
| Accepted bounds | Memory from 64 MiB to 4 GiB, 3 to 64 passes, parallelism from 1 to 16, 32-byte salt; any value out of bounds is refused before computing |
| Calibration at vault creation | Target of about 1 second on the device; memory capped at 1 GiB; parallelism equal to the number of cores, bounded between 1 and 4 |
| Password preparation | Unicode NFC normalisation, erased after use |
| Attempt throttling | 3 free failures, then a delay that doubles with each failure, up to 300 s |
| Locker export | Fixed cost: 256 MiB, 3 passes, parallelism 4 |

## Key hierarchy

1. **Device key** (`DeviceKey`): 32 random bytes, specific to one vault file, wrapped separately
   by each unlock method (password, recovery kit, FIDO2 key, Windows Hello, Touch ID).
2. **Member key**: a hybrid signing pair. It only signs device certificates and revocations, and
   the member profile.
3. **Device pairs**: an exchange pair (ML-KEM-1024 + P-384) and a signing pair (ML-DSA-87 +
   P-384), certified by the member key and sealed in the vault.
4. **Locker key**: one per locker and per epoch, wrapped in hybrid for each non-revoked device of
   each reader. It changes when a member or device is removed.
5. **Data key**: one per secret version, wrapped with AES-KW under the locker key.
6. **Server side**: an AES-256 root key, split by Shamir between `t` of `n` trustees, protects a
   storage key and the server signing key.

!!! warning "Limitation"
    Without a device-bound vault, the device key is **not** held by a chip: the master password
    alone opens a copy of the file on any machine. Since 2.1.0, a vault can be bound to the device
    (Secure Enclave), but only on macOS and only from the command line (`hirzla methods bind`).
    Neither Windows nor Linux.

## The TLS channel between device and server

| Parameter | Value |
| --- | --- |
| Library | `rustls` 0.23 with the AWS-LC provider |
| Version | TLS 1.3 only (no TLS 1.2) |
| Key exchange | Single group `X25519MLKEM768` (X25519 + ML-KEM-768), no classical-only group |
| Server certificate | **Classical** signature, issued by the site's certificate authority |
| Actual authentication | Hybrid server key, pinned when joining; hybrid server and device signatures bound to the TLS session by the `EXPORTER-hirzla-v1-auth` exporter |

**Acknowledged gap**: the target suite for the channel is P-384 + ML-KEM-1024
(`SecP384r1MLKEM1024`), absent from `rustls` and `aws-lc-rs`. The channel therefore uses
ML-KEM-768 (NIST category 3), not ML-KEM-1024
([ADR 0028](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md)). The
content crossing this channel is already end-to-end encrypted with hybrid ML-KEM-1024; the channel
only protects metadata.

## What is not post-quantum

| Mechanism | Algorithm | Why | Consequence |
| --- | --- | --- | --- |
| Windows Hello unlock | RSA 2048 signature | Only mechanism offered by the system | **Off by default**, refused without explicit acceptance of the risk |
| Touch ID unlock | ECDH P-256 with the Secure Enclave | Only mechanism offered by the system | Same risk, same default |
| Passkeys | ES256 (ECDSA P-256) or Ed25519 | Imposed by WebAuthn and the site | A quantum adversary would gain access to the site, not to the vault. Off by default in the extension |
| TOTP codes | HMAC-SHA-1, SHA-256 or SHA-512 | Imposed by the site (RFC 6238) | Symmetric: no notable quantum risk to the vault |
| Server TLS certificate | Site CA signature | TLS ecosystem | Offset by hybrid signatures bound to the session |
| KeePass import | AES, ChaCha20, Salsa20, HMAC-SHA-256 | KeePass format | Only used to read a KeePass database, never to seal a Hirzla vault |

FIDO2 key unlocking (`hmac-secret`) is symmetric and does not have the Windows Hello and Touch ID
risk. The vault file, a locker export and a backup copy contain no public key: they are protected
by AES-256 and Argon2id. Their strength comes from the 256-bit key length and the password
strength, not from the hybrid scheme.

## Libraries and their evaluation status

| Library | Role | Status |
| --- | --- | --- |
| AWS-LC (`aws-lc-rs` 1.19) | All primitives except Argon2id and Shamir | Built **without** its FIPS mode. AWS-LC has a FIPS 140-3 validated module, but Hirzla does not use that variant and cannot claim that validation |
| RustCrypto `argon2` 0.6 | Argon2id | **No published audit**. Covered by the RFC 9106 vector and a cross-test with the C reference implementation |
| `vsss-rs` 6.0.1 | Shamir sharing | **No published audit**. Covered by property tests, a chi-squared test and a dudect-style constant-time test; shares authenticated by hybrid signature |
| `rustls` 0.23 | TLS 1.3 | AWS-LC provider |

All versions are pinned in `Cargo.lock` and checked by `cargo deny`. Every object carries its
two-byte suite identifier: if one primitive of suite V1 were broken, the other half of the hybrid
would keep protecting the data during the move to a new suite.
