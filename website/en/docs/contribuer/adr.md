---
title: Architecture decision records (ADR)
description: "All architecture decision records (ADR) of Hirzla, the post-quantum password manager: number, title, actual status, link and summary."
---

# Architecture decision records (ADR)

This page lists all the architecture decision records (ADR) in the Hirzla repository, with their
actual status as of 22 December 2026 and a one-line summary. Each ADR is a file in
[`docs/adr/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) (in French): context,
decision, consequences and rejected alternatives.

An “accepted” ADR is not necessarily implemented, or shipped: the
[feature status](../decouvrir/fonctions.md) page says what is available in a published version.

## Statuses { #statuts }

| Status | Meaning |
| --- | --- |
| proposed | Written, not yet decided by the maintainer. Nothing is guaranteed. |
| accepted | Decision taken. The text sometimes states a reservation (“in principle”, “to be confirmed”). |
| superseded | Decision abandoned in favour of a more recent ADR, kept for the record. |

## Pending decisions { #decisions-en-attente }

These ADRs are not, or not entirely, decided:

| ADR | Subject | Status |
| --- | --- | --- |
| 0050 | Scope of the CSPN evaluation | proposed |
| 0060 | Locked and zeroed allocator for the core | proposed, nothing implemented |
| 0083 | Signing the Android application | proposed |
| 0091 | Deleting a vault, part B (leaving the server) | part A accepted and shipped, part B proposed |
| 0093 | `hirzlad` quotas and shutdown | proposed; points 1 to 3, 6 and 7 implemented, points 4 and 5 to be decided |
| 0097 | Unwired code, consistency proof, master password length | point 4 (12 characters, enforced by the core) accepted and implemented; points 1 to 3 proposed |
| 0098 | Android: opening “Join my account” from the invitation link read as a QR code | accepted and implemented; opening from the camera and reading a dense code **not verified** on a real phone |

Accepted with reservations: 0011 and 0088 “in principle”; 0051 to 0056 and 0061 “recommendation
implemented, to be confirmed by the maintainer”. Accepted but not implemented: 0017, 0022 (TLS
transport), 0029, 0030, 0084.

## All ADRs { #tous-les-adr }

| No. | Title | Status | Summary |
| --- | --- | --- | --- |
| [0000](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md) | Template | template | To be copied to propose a decision. |
| [0001](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0001-rust-et-tauri.md) | Rust for the whole product, Tauri for the interface | accepted | All code that touches secrets is in Rust; Tauri 2 for the application. |
| [0002](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0002-suite-hybride.md) | Hybrid cryptographic suite V1 | accepted, to be revalidated against ANSSI guides before freezing | P-384 + ML-KEM-1024, P-384 + ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id. |
| [0003](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0003-serveur-aveugle.md) | End-to-end encryption, blind server | accepted | All encryption and decryption takes place in the core; `hirzlad` has no useful key. |
| [0004](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0004-roles-portes-par-des-cles.md) | Roles are carried by keys | accepted | Reading means holding the locker key; writing and managing mean signing admitted operations. |
| [0005](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0005-synchronisation-par-operations.md) | “Local-first” synchronisation through a log of encrypted operations | accepted, protocol to be specified | Encrypted and signed operations, deterministic merge on each workstation. |
| [0006](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0006-deverrouillage-materiel.md) | Hardware-bound unlocking | accepted, to be prototyped; supplemented by 0011 | Computer chip or FIDO2 key, password and Argon2id as fallback. |
| [0007](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0007-noyau-isole.md) | The core runs in its own process | accepted | Isolated core, authenticated local channel, protected memory. |
| [0008](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0008-transparence-des-cles.md) | Key transparency | accepted, amended | Append-only log, checked before any key wrapping. |
| [0009](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0009-bibliotheques-cryptographiques.md) | Cryptographic libraries | accepted | AWS-LC through `aws-lc-rs` as the foundation. |
| [0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) | Cryptographic mechanisms imposed by third parties | accepted | TOTP, passkeys and other interoperability mechanisms remain classical, as a declared exception. |
| [0011](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0011-cles-par-appareil.md) | Per-device keys, certified by the member key | accepted in principle, details to be reviewed | Each device has its own hybrid key pairs, certified by the member key. |
| [0012](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0012-argon2id-et-partage-de-secret.md) | Libraries for Argon2id and Shamir secret sharing | accepted | RustCrypto `argon2` and a Shamir library. |
| [0013](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0013-dependances-du-coffre.md) | `hirzla-vault` dependencies: SQLite, CBOR, Unicode and URL | accepted | Embedded SQLite, canonical CBOR, Unicode normalisation, URL parsing. |
| [0014](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0014-cle-materielle.md) | Hardware protection of the device key and monotonic counter | accepted, amended by 0075 | Rules for combining hardware and password. |
| [0015](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0015-canal-local-et-appels-systeme.md) | Core local channel and hardening system calls | accepted | Private Unix socket or restricted named pipe, process hardening. |
| [0016](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0016-presse-papiers-de-la-cli.md) | Clipboard and terminal input in the CLI | accepted | Copy excluded from history, cleared after a delay if unchanged. |
| [0017](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0017-souches-et-passe-causal.md) | Stubs and causal past after compaction | accepted (the text states it is not implemented) | What a compaction keeps of the pruned past. |
| [0018](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0018-frontiere-synchronisation-autorisation.md) | Boundary between synchronisation and authorisation, genesis anchoring | accepted | Division of checks between `hirzla-sync` and `hirzla-access`. |
| [0019](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0019-construction-du-registre-de-transparence.md) | Construction of the transparency log | accepted | Merkle tree according to RFC 9162. |
| [0020](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0020-roles-a-trois-niveaux-et-groupes.md) | Three-level roles, groups and sensitive actions | accepted | Organisation, locker, secret; groups; multi-party actions. |
| [0021](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0021-journal-d-audit.md) | Audit log: chain, guardians, checkpoints and use of secrets | accepted | Chained and signed log, checkpoints verifiable offline. |
| [0022](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) | Syslog over TLS transport to the SIEM | accepted, transport not implemented | Syslog format written; TLS sending remains the site's responsibility. |
| [0023](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0023-choix-du-lot-d-integration-sync-access.md) | Choice of the integration batch for `hirzla-sync` and `hirzla-access` | accepted | Integration order, monotonic device revocation. |
| [0024](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0024-application-de-poste.md) | Desktop application: Tauri shell, framework-free interface | accepted, amended by 0071 | Rust process as core client and isolated web view. |
| [0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) | Importing KeePass databases (KDBX) | accepted | CSV import in the application, KDBX database read by the core itself. |
| [0026](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0026-extension-et-verification-de-l-origine.md) | Browser extension: user gesture, main frame and origin check | accepted, § 1 amended by 0079 | Filling on user gesture only, main frame, exact https origin. |
| [0027](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0027-json-de-l-hote-natif.md) | Native messaging host JSON, hand-written | accepted | Strict subset of JSON, with no dependency. |
| [0028](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) | `hirzlad` server: TLS, dependencies, storage, seal, administration | accepted | Server foundation; hybrid TLS with X25519MLKEM768, declared deviation. |
| [0029](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0029-replication-trois-noeuds.md) | Replication of `hirzlad` across three nodes | accepted, not implemented | Raft replication of records. |
| [0030](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0030-transport-ssh-de-la-rotation.md) | SSH transport for the rotation agent | accepted (the text states it is not implemented) | Transport interface for password rotation. |
| [0031](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0031-membre-machine-et-autorisation-hornn.md) | Machine member and Hornn session authorisation | accepted | An agent is an ordinary member, authorised session by session by Hornn. |
| [0032](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0032-client-serveur-du-noyau.md) | Server client in the core and local API v4 | accepted | The core talks to the server itself. |
| [0033](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0033-verrouillage-veille-et-session.md) | Locking on sleep and on session lock | accepted | The vault locks on sleep and on session lock. |
| [0034](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0034-kit-de-recouvrement.md) | Quorum recovery kit in Self mode | accepted | Signed Shamir shares; a threshold reopens the vault. |
| [0040](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0040-persistance-du-mode-serveur.md) | Server mode persistence: local log, pruned past, stable compaction | accepted | What the workstation keeps from Server mode. |
| [0041](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0041-ecrans-du-mode-serveur.md) | Server mode screens: log status, displayed permissions, extended API v4 | accepted | The permissions displayed are those computed by the core. |
| [0042](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0042-signature-des-clients-du-noyau.md) | Verification of the core clients' signatures | accepted | The core only serves the clients in the manifest signed by the publisher. |
| [0043](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0043-mises-a-jour-hors-ligne-signees.md) | Signed offline updates | accepted | Single package signed with the hybrid publisher key, without a network. |
| [0044](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0044-accords-et-quorum-du-mode-serveur.md) | Server mode approvals and quorum | accepted | Text requests and approvals to remove a more senior owner. |
| [0045](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0045-quarantaine-gel-et-delais.md) | Quarantine, write freeze and one-hour delays in the core | accepted | Suspicious operations set aside, writes frozen if a revocation is missing. |
| [0046](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0046-lien-d-invitation.md) | Server invitation link and text envelope | accepted | A `hirzla-invitation:` link carries address, authority and fingerprint. |
| [0047](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0047-purge-des-operations-tardives.md) | `hirzlad`: erasing the bodies of late operations after 30 days | accepted, duration made configurable by 0058 | Purge of operations that arrived too late. |
| [0048](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0048-synchronisation-de-fond-de-l-application.md) | Background synchronisation in the desktop application | accepted | Periodic synchronisation driven by the application. |
| [0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md) | Scope and evaluated configuration of the CSPN | **proposed** | Evaluate what exists and is tested, and say so. |
| [0051](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) | `hirzlad` connection limits | accepted, to be confirmed | Connection limits per port and per source. |
| [0052](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0052-prototypes-materiels-hors-des-binaires-livres.md) | TPM prototype outside shipped binaries | accepted, to be confirmed | The TPM remains a disabled prototype. |
| [0053](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0053-outil-d-administration-de-hirzlad.md) | Command-line administration tool for `hirzlad` | accepted, to be confirmed | `hirzlad admin` subcommand. |
| [0054](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0054-verrouillage-memoire-du-noyau-sous-linux.md) | Locking the core's memory on Linux without privileges | accepted, to be confirmed | Memory locked if the system limit allows it, warning otherwise. |
| [0055](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0055-verification-du-noyau-par-ses-clients.md) | Verification of the core's signature by its clients | accepted, to be confirmed | Each client verifies the core before talking to it. |
| [0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md) | Software bill of materials (SBOM) and reproducible builds | accepted, to be confirmed | CycloneDX and comparison of two independent builds. |
| [0057](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0057-stable-pousse-aux-sessions-ouvertes.md) | `hirzlad` pushes `Stable` to sessions already open | accepted | The server signals the stable state to connected workstations. |
| [0058](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) | Configurable retention period for late operations | accepted | `--late-retention-days`, from 8 to 365 days, 30 by default. |
| [0059](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0059-revocation-d-un-appareil-depuis-une-alerte.md) | Revoking a device from a security alert | accepted, parts 1 and 2; part 3 postponed | Revocation button from the log alert. |
| [0060](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0060-allocateur-verrouille.md) | Locked and zeroed allocator for the core | **proposed** | Choice of an allocator that locks and zeroes memory. |
| [0061](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0061-nomenclature-des-paquets-npm.md) | Bill of materials for the npm packages of the interface and the extension | accepted, to be confirmed | SBOM of the npm packages. |
| [0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md) | Product licence: Apache 2.0 | superseded by 0074 | Apache 2.0 from 2026-11-15 to 2026-11-17. |
| [0063](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0063-signature-des-livraisons-sans-certificat-payant.md) | Signing releases without a paid certificate | accepted | The root of trust is the hybrid publisher key, not a commercial certificate. |
| [0064](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0064-flux-de-livraison-en-deux-temps.md) | Two-stage release workflow | accepted, partly superseded by 0073 | Build, then publication of a draft release. |
| [0065](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0065-manifeste-des-clients-hors-du-paquet-macos.md) | Client manifest outside the application bundle on macOS | accepted | Manifest in `/Library/Application Support/Hirzla/`, `.pkg` package only. |
| [0066](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0066-revocation-d-un-appareil-sans-casier-porteur.md) | Revoking a device that appears in no locker held by the workstation | accepted (option B) | Workstation message that delivers the revocation. |
| [0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md) | SSH and RDP connections: vault format v2 and local API v6 | accepted | Connection-type secrets, with jump host and host fingerprint. |
| [0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md) | Password generator: modes, rules, entropy, profiles | accepted | Uniform sampling by rejection, five modes, profiles, displayed entropy. |
| [0069](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0069-nom-affiche-des-membres.md) | A member's display name | accepted | Signed profile recorded in the log; proves nothing. |
| [0070](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0070-demandes-d-accord-transportees-par-le-serveur.md) | Approval requests carried sealed by the server | accepted | Sealed approval mail, with cover packages. |
| [0071](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0071-zone-de-notification-et-fenetre-de-deverrouillage.md) | System tray and unlock window | accepted | Closing the window no longer locks; the minimised window is not implemented. |
| [0072](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0072-saisie-automatique-dans-les-applications.md) | Auto-type in desktop applications | accepted | Simulated keystrokes in the foreground window (Windows, X11). |
| [0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md) | Signing client manifests in CI | accepted, risk accepted | The publisher key signs in the GitHub workflow, on the release tag. |
| [0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md) | Dual licence: AGPL 3.0 or later, and commercial licence | superseded by 0095 | In force from 2026-11-17 to 2026-12-12. |
| [0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md) | Unlocking with Windows Hello, Touch ID and FIDO2 key | accepted, amends 0014 and 0071 | Hardware methods; Windows Hello and Touch ID disabled by default. |
| [0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md) | Folders in lockers: vault format v3 and local API v11 | accepted | Organising tree with no key or permissions. |
| [0077](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0077-export-chiffre-d-un-casier.md) | Encrypted export of a locker, without Server mode | accepted | Password-encrypted file, imported as a new locker. |
| [0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) | TOTP codes: computation in the core and local API v13 | accepted | The core computes the codes; the seed never leaves it. |
| [0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md) | Passkeys: computation in the core, local API v14 and extension | accepted | The core signs the challenges; mode disabled by default in the extension. |
| [0080](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0080-application-android.md) | Android application | accepted | Tauri 2 and separate `:core` service; in development. |
| [0081](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0081-enrolement-d-un-appareil.md) | Device enrolment through the server | accepted | Rendezvous addressed by the check code; each device keeps its personal locker. |
| [0082](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0082-modifier-les-adresses-et-les-etiquettes.md) | Editing a secret's addresses and tags: local API v15 | accepted (feature shipped in 1.2.0) | Editable web addresses and tags. |
| [0083](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0083-signature-de-l-application-android.md) | Signing and releasing the Android application | **proposed** | Dedicated Android signing key. |
| [0084](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0084-accord-d-un-appareil-avant-descellement.md) | Device approval before unsealing, wake-up by the server | accepted, nothing implemented | A second device approves each unsealing. |
| [0085](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0085-plusieurs-coffres-par-appareil.md) | Several vaults per device, one core per vault | accepted | Up to 16 vaults, each with its own core. |
| [0086](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0086-types-de-compte-et-politique-d-organisation.md) | Account types, organisation policy, approver devices | accepted (2026-12-03) | Account types and policy signed by the organisation's owners; batch A shipped in 2.3.0. |
| [0087](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0087-coffre-lie-au-poste.md) | Device-bound vault: password combined with hardware | accepted (option C) | The password alone no longer opens the vault; macOS and Android first. |
| [0088](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0088-une-version-d-api-locale-par-livraison.md) | A single local API version per release | accepted in principle, not applied | One API number per published version. |
| [0089](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0089-effacement-d-un-appareil-revoque.md) | Erasure of a revoked device | accepted | The revoked device erases its shared lockers after verification. |
| [0090](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0090-application-ios.md) | iOS application | accepted | Native SwiftUI, core on a thread, C ABI; in development. |
| [0091](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0091-suppression-d-un-coffre.md) | Deleting a vault from the device | part A accepted; **part B proposed** | Local deletion shipped in 2.2.0; leaving the server not implemented. |
| [0092](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0092-memoriser-la-cible-d-un-remplissage.md) | Remembering the target of a confirmed fill | accepted | Shared lockers offered when filling. |
| [0093](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) | Chunk quotas, pre-authentication frames, lock and shutdown of `hirzlad` | **proposed** (points 1 to 3, 6 and 7 implemented) | Server resource limits; clean shutdown and purge to be decided. |
| [0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md) | Updating from a configured source | accepted (2026-12-08) | Off by default; release notice signed with the publisher key; shipped in 2.3.0. |
| [0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md) | Licence: AGPL 3.0 or later only, end of the commercial licence | accepted (2026-12-12), supersedes 0074 | A single licence; CLA retained. |
| [0096](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0096-langues-de-l-interface.md) | Interface languages | accepted (2026-12-12) | French, English, Spanish, Italian, German; shipped in 2.3.0, mobile apps in French. |
| [0097](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0097-code-non-branche-et-longueur-du-mot-de-passe-maitre.md) | Specified but unwired code, consistency proof and master password length | **partly accepted** | Take code without callers out of the builds, enforce 12 characters minimum in the core. |
| [0098](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0098-ouvrir-rejoindre-par-le-lien-d-invitation.md) | Android: opening “Join my account” from the invitation link read as a QR code | accepted | The camera reads the computer's QR code and opens Hirzla with the link prefilled. |
| [0099](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0099-lecture-de-la-boite-aux-lettres-avant-auth.md) | Reading the mailbox before `Auth` without emptying it | accepted (2026-12-23) | An unauthenticated peer can no longer remove a device's message. |
| [0102](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0102-journal-d-audit-du-serveur-rotation-et-echecs-regroupes.md) | Server audit log: rotation and grouped failures | accepted (2026-12-23) | The log moves to a new file beyond a size; a stranger can no longer fill it. |

## Gaps in the numbering { #trous-de-numerotation }

Numbers **0035 to 0039** and **0049** were never used: there is no trace of them in the history
or in the documents. They were simply skipped.

## Proposing an ADR { #proposer-un-adr }

The procedure is described in [Contributing](index.md#quand-proposer-un-adr).
