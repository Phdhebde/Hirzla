---
title: Testing, review and evaluation
description: "Security of the Hirzla password manager: NIST vectors, cross-tests, fuzzing, internal review, and the actual status of the CSPN evaluation (postponed)."
---

# Testing, review and evaluation

This page sets out what has been done to check Hirzla's security, and what has not. In short:
the primitives are tested against official vectors and against a second implementation, the
decoders are fuzzed, and the code has undergone an **internal** security review. No third-party
audit has taken place, and the CSPN evaluation has been postponed.

Designed following the recommendations of ANSSI (the French national cybersecurity agency).
Neither certified nor qualified to date.

## Official test vectors { #vecteurs-de-test-officiels }

The `crates/hirzla-crypto/tests/vectors/` folder contains 19 vector files:

| Primitive | Source of the vectors |
| --- | --- |
| ML-KEM-1024: generation, encapsulation, decapsulation, `ek` and `dk` key checks | NIST ACVP |
| ML-DSA-87: generation, verification, signing | NIST ACVP |
| AES-256-GCM (encryption, decryption) | NIST CAVP |
| AES-256-KWP (wrap, unwrap) | NIST CAVP |
| ECDH P-384; ECDSA P-384 (verification, key pairs) | NIST CAVP |
| HKDF-SHA-512 | Wycheproof (NIST does not publish vectors for HKDF alone) |
| Argon2id | RFC 9106 |
| Hybrid combiner, Hirzla-specific derivations | The project's frozen vectors (`hybrid-kem-v1.txt`, `hirzla-kdf-v1.txt`, the latter recomputed by an independent implementation) |

Other tests use the vectors of RFC 6238 and 4226 (TOTP), RFC 8032 (Ed25519, passkeys) and, for
KeePass import, RFC 8439 and 4231, SP 800-38A, FIPS 197 and eSTREAM.

!!! note "Shamir"
    There is no official vector for Shamir sharing. It is covered by property tests, a χ²
    statistical test and a dudect-style constant-time test.

## Cross-tests { #tests-croises }

As test dependencies only, AWS-LC's results are compared with those of a second implementation,
in both directions:

- RustCrypto `ml-kem`, `ml-dsa`, `p384`, `aes-gcm`, `aes-kw` and `hkdf`;
- Argon2id against the reference C implementation (`argon2-kdf`), on Linux and macOS.

## Fuzzing { #fuzzing }

17 fuzzing targets cover the decoders that read external data:

| Area | Targets |
| --- | --- |
| Vault and lockers | `decode_header`, `decode_locker_body`, `decode_secret_body`, `decode_locker_export`, `decode_recovery_share` |
| Synchronisation and server | `decode_operation`, `decode_sync_message`, `decode_server_annex`, `decode_keylog`, `decode_hornn_grant` |
| Local channel | `decode_local_request`, `parse_native_json` |
| Delivery and audit | `decode_release`, `decode_audit_log` |
| Import | `parse_csv`, `read_kdbx`, `read_kdbx_payload` |

!!! warning "Limitation"
    Each target runs for 60 seconds, in an **informative** integration job (a failure does not
    block), run on every push to `main` and once a week. There is no target for the SQLite
    container of a vault supplied by a third party.

## Policies checked by tests { #politiques-verifiees-par-des-tests }

- `unsafe` forbidden outside the hardware access module (`hirzla-keystore`) and a few listed
  mobile entry points: `unsafe_policy.rs` test.
- No type carrying a secret can be displayed with `Debug`: `debug_policy.rs` test.
- `unwrap` and `expect` forbidden outside tests (`clippy` linter rule).
- Dependencies pinned in `Cargo.lock`, with licences, sources and security advisories checked by
  `cargo deny` (one advisory ignored, RUSTSEC-2024-0370, concerning `proc-macro-error`, an
  unmaintained build dependency).

## Internal security review { #revue-de-securite-interne }

The [internal review](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md)
(in French) is carried out by the project itself. **It is not an external audit.**

### Pass of 2026-11-15 (entire code base) { #passe-du-2026-11-15-ensemble-du-code }

| Finding | Severity | Status |
| --- | --- | --- |
| C1 to C4 (metadata in a `Debug`, orphaned file and dependency) | Low, informational | Fixed |
| R1: no connection cap before authentication on `hirzlad` | Medium | Resolved |
| R2: accept loop without a pause on error | Low | Resolved |
| R3: core memory not locked on an ordinary Linux workstation | Medium | Resolved, **with residual risk** (warning, setting to be made by the administrator) |
| R4: TPM prototype linked into the core without being used | Low | Resolved |
| R5: constant-time library different from the one in the guidelines | Informational | Unchanged (same guarantee) |
| R6: risk of leakage of secret fields through `Debug` | Low | Resolved |
| R7: public fingerprints compared without constant time | Informational | Unchanged (no secret) |
| R8: DNS resolution of the server name visible on the network | Informational | Unchanged (use an IP address on a sensitive network) |
| R9: clients that did not verify the core's signature | Informational | Resolved (published versions) |
| R10: inaccurate dependency diagram in the guidelines | Informational | Unchanged |
| R11: no fuzzing target for SQLite | Low | Unchanged |

### Pass of 2026-12-02 (`hirzlad` server) { #passe-du-2026-12-02-serveur-hirzlad }

| Finding | Severity | Status |
| --- | --- | --- |
| R12: chunks of attached files without a quota | High | Resolved in 2.2.0 (4 GiB per locker) |
| R13: chunks never removed from the server | Medium | **Open** (growth bounded by the R12 quota) |
| R14: 16 MiB frames read before authentication | Medium | Resolved in 2.2.0 |
| R15: two servers possible on the same data directory | Medium | Resolved in 2.2.0 |
| R16: immediate shutdown on `SIGTERM`, without an audit event | Low | **Open** (no acknowledged write is lost) |
| R17: CBOR decoding without an item budget | High | Resolved in 2.2.0 |
| R18: unbounded event queue while sealed | Medium | Resolved in 2.2.0 |
| R19: operation decoded without a budget before access control | Medium | Resolved in 2.2.0 |
| R20: unsealed content decoded without a budget by devices | Low to medium | **Open**: a member who can write in a locker can make that locker's devices consume memory |

## CSPN evaluation { #evaluation-cspn }

!!! warning "Limitation"
    Hirzla is **neither certified nor qualified**. The intended CSPN evaluation has been
    **postponed** (decision of 2026-11-15). The category, the reference platform and the version
    to be evaluated have not been set.

- The recommended scope is described in
  [ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md)
  (in French), with the status **proposed** (not yet decided): workstation and server on Linux
  x86-64 (Debian 12 or Ubuntu 24.04), unlocking by password and recovery kit only (without
  Windows Hello, Touch ID or FIDO2), without passkeys, TLS `X25519MLKEM768` declared as a
  deviation, single-node server with quorum seal, without HSM or TLS syslog; the application and
  the extension out of scope, except the local channel, the browser profile and origin checking.
- A [security target](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
  (in French) and an evaluation file (`docs/evaluation/`: administration guide, interfaces,
  dependencies, review) have been prepared. The target is dated 2026-11-15 and lags behind the
  code.
- The [v1 manual test plan](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md)
  (in French) contains 93 cases. **None has been formally executed** (no box ticked), even
  though versions have been published since 1.0.0.

## Third-party audits { #audits-tiers }

**No third-party audit of Hirzla has taken place.** Some dependencies have their own history:
AWS-LC has a FIPS 140-3 validated module, which Hirzla does not use (built without FIPS mode);
`chacha20`, used only for KeePass import, is covered by an NCC Group audit (2020). `argon2` and
`vsss-rs` have no published audit.

Would you like to contribute to the evaluation or report a problem?
[Reporting a vulnerability](signaler.md).
