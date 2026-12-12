---
title: Specifications
description: "Hirzla's specifications on GitHub: vault format, synchronisation protocol, local API, post-quantum cryptography, security target."
---

# Specifications

This page links to Hirzla's specifications, kept in the repository's
[`docs/`](https://github.com/Phdhebde/Hirzla/tree/main/docs) folder, and explains what each one
is for. They are in French only. The vault format and the protocol are written before they are
implemented; a format change goes through an ADR and a version number.

!!! warning "Limitation"
    Some documents date from 15 November 2026 and lag behind the code on a few points (hardware
    unlocking, freeze, quarantine, approvals, shipped since), or describe the product's complete
    target rather than what exists. In case of disagreement, the code prevails.
    The [feature status](../decouvrir/fonctions.md) page says what has shipped.

## Formats and protocols { #formats-et-protocoles }

| Document | Content |
| --- | --- |
| [Vault format](https://github.com/Phdhebde/Hirzla/blob/main/docs/format.md) | The `.hirzla` file: header, unlocking methods, key hierarchy, lockers, secrets, folders, operations, canonical CBOR encoding, limits. `FORMAT_VERSION` is 3 for a new vault, 4 for a device-bound vault. |
| [Synchronisation protocol](https://github.com/Phdhebde/Hirzla/blob/main/docs/sync-protocol.md) | Messages between the workstation and `hirzlad`, authentication bound to the TLS session, deterministic merge, compaction, revocation, device enrolment. |
| [Core local API](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md) | The channel between the clients (application, CLI, native host) and `hirzla-core`: frames, operations, error codes, profiles. The number in the document's header is not that of the latest API version: each section states the version that introduced it. |
| [Transparency log](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) | The append-only log of public keys: Merkle tree, signed heads, proofs, what each workstation checks and the alerts it raises. |
| [Audit events](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) | Catalogue of log events, encoding, hash chain, signed checkpoints, offline verification, export formats (JSON, CEF, syslog). |
| [Hornn integration](https://github.com/Phdhebde/Hirzla/blob/main/docs/integration-hornn.md) | How the Hornn bastion's agent uses a secret without the user seeing it: machine member, signed session authorisation. |

## Security { #securite }

| Document | Content |
| --- | --- |
| [Cryptography](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) | Hybrid suite V1 (P-384 with ML-KEM-1024, P-384 with ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id), hybrid combiner, domain separation, key hierarchy. |
| [Threat model](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md) | Assets, attackers, what is protected and what is not. Public summary: [Threat model and limitations](../securite/modele-de-menace.md). |
| [Security target](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) | Draft v2 of the input document for a CSPN evaluation: scope, assumptions, threats, security functions. Hirzla is neither certified nor qualified. |
| [Roles and permissions](https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md) | The six roles, the three levels (organisation, locker, secret), groups, and how they translate into keys and signatures. |
| [Architecture](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md) | Components, flows and trust boundaries. Summary: [Code architecture](architecture.md). |

## Evaluation { #evaluation }

The [`docs/evaluation/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/evaluation) folder
prepares a possible CSPN evaluation. It is neither a certification nor an audit.

| Document | Content |
| --- | --- |
| [Secure installation and user guide](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/guide-agd.md) | Configuration targeted for the evaluation on x86-64 Linux: installation, server, operation. |
| [Interfaces to test](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/interfaces.md) | Every surface through which external data enters, with their limits, the code that decodes them and the associated fuzzing target. |
| [Third-party dependencies](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/dependances.md) | Inventory of pinned dependencies and their status. |
| [Internal review](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md) | Security reviews carried out by the project itself (November and December 2026). This is not an external audit. |
| [Manual test plan](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md) | Cases to run on real machines before a release. |

See also [Testing, review and evaluation](../securite/evaluation.md).

## Release and hardware { #livraison-et-materiel }

| Document | Content |
| --- | --- |
| [Release](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) | Production, signing and publication of the installers; reproducible builds; client manifest. Some sections describe plans that have not been carried out (AppImage, signed package repositories). |
| [Publisher's guide](https://github.com/Phdhebde/Hirzla/blob/main/docs/guide-signature.md) | What the publisher does personally to sign and publish a release. |
| [Hardware protection prototypes](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md) | Results and manual tests for TPM, Secure Enclave, Windows Hello, FIDO2. |
| [Install on a phone](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md) | Developer procedure for Android and iOS. |
| [Publisher key](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) | The publisher's hybrid public key, in hexadecimal. Its fingerprint is in `SECURITY.md`. |

## Reference { #reference }

| Document | Content |
| --- | --- |
| [Glossary](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) | The terms fixed in French and their names in the code. Public version: [Glossary](../aide/glossaire.md). |
| [Architecture decision records](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) | One file per decision. Table: [Architecture decision records](adr.md). |
| [Release notes](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Changes and known limitations of each version. |

The documents `docs/installation.md`, `docs/feuille-de-route.md` and `docs/PROMPTS.md` are
historical or out of date on several points; this site replaces them for installation and use.
