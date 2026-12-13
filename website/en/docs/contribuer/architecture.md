---
title: Code architecture
description: "Architecture of the Hirzla password manager: Rust crates, applications, dependencies, isolated core, blind server and trust boundaries."
---

# Code architecture

This page describes how the Hirzla repository is organised: the Rust libraries (crates), the
applications that assemble them, the direction of the dependencies between them, the processes
that run on a workstation and on the server, and the trust boundaries that separate them.

In one sentence: keys and plaintext secrets exist only in one process, the `hirzla-core` core,
on the workstation; the interface, the extension and the command line talk to it without seeing
its keys, and the `hirzlad` server only receives encrypted blocks.

## Libraries (`crates/`) { #bibliotheques-crates }

| Crate | Role |
| --- | --- |
| `hirzla-crypto` | Hybrid suites, envelopes, derivation, Shamir secret sharing, TOTP. Pure, with no input or output, and no dependency on any other module in the repository. |
| `hirzla-vault` | `.hirzla` vault format (SQLite), lockers, secrets, folders, history, reading KeePass databases. |
| `hirzla-access` | Roles, signed grants, key transparency log. Reuses the canonical CBOR and the structures of `hirzla-vault` (ADR 0020). |
| `hirzla-sync` | Encrypted operations, deterministic merge, synchronisation protocol; hybrid TLS 1.3 network client behind the `net` feature. |
| `hirzla-keystore` | Hardware access: Windows Hello, Secure Enclave and Touch ID, FIDO2, process hardening, TPM prototypes. The only crate where `unsafe` is allowed. |
| `hirzla-audit` | Chained and signed audit log, checkpoints, export, `hirzla-audit-verify` tool. |
| `hirzla-core` | The core: assembles everything, runs as an isolated process, sole holder of the keys, serves the local API. |

## Applications (`apps/`) and other folders { #applications-apps-et-autres-dossiers }

| Folder | Product | Role |
| --- | --- | --- |
| `apps/cli` | `hirzla` | Command line, core client. |
| `apps/server` | `hirzlad` | Blind server: relays operations, directory, log, policies, audit log, administration (`hirzlad admin`). |
| `apps/desktop` | desktop application | Tauri 2. A Rust process acting as core client, and an isolated web view in HTML, CSS and JavaScript with no framework. |
| `apps/extension` | extension | Firefox and Chromium-based browsers, Manifest V3, no content script by default. |
| `apps/native-host` | `hirzla-native-host` | Native messaging host: translates the extension's messages for the core, under a restricted “browser” profile. |
| `apps/release-signer` | `hirzla-signer` | Publisher's tool: publisher key, client manifests, update packages. Never shipped to workstations (ADR 0043). |
| `apps/mobile` | Android application | In development (ADR 0080): `core` (core for the `:core` service), `src-tauri` (interface), `vaults` (the phone's vaults, shared with iOS). |
| `apps/ios` | iOS application | In development (ADR 0090): `core` (core on an application thread and C ABI `hirzla.h`), SwiftUI interface. |
| `sdk/go` | Go client | Client for the Hornn bastion's gateway agent (machine member), with no cryptography or dependencies. |
| `fuzz/` | `cargo-fuzz` targets | Outside the workspace. |
| `docs/` | specifications and ADRs | See [Specifications](specifications.md) and [Architecture decision records](adr.md). |
| `website/`, `brand/` | this site, the brand guidelines | See [Brand guidelines and vocabulary](charte.md). |

!!! note "In development"
    Outside the published files: the Android (`apps/mobile`) and iOS (`apps/ios`) applications
    are not part of any published version.

## Direction of dependencies { #sens-des-dependances }

An arrow `A ← B` reads “B depends on A”.

```text
crypto ← vault ← access ← sync ← core ← apps/*
crypto ← audit ← apps/server
crypto ← keystore ← core
```

Rules:

- `hirzla-crypto` depends on no other module in the repository;
- `hirzla-access` reuses the canonical CBOR of `hirzla-vault` (ADR 0020);
- `hirzlad` (`apps/server`) depends on `access`, `audit`, `crypto`, `sync` and `vault`, but
  **not** on the core: it has no way of unsealing a secret;
- the clients (`apps/cli`, `apps/desktop`, `apps/native-host`) go through `hirzla-core` and
  its local API.

## Processes on a workstation { #processus-dun-poste }

| Process | Sees plaintext | Talks to |
| --- | --- | --- |
| `hirzla-core`, one per open vault (16 at most, ADR 0085) | Yes, in memory | Its local clients; the joined server, during a synchronisation |
| Desktop application: Rust process | The requested secret, for as long as it takes to copy or display it | The core |
| Desktop application: web view | Only the displayed secret | Its Rust process, through declared commands |
| `hirzla` (CLI) | The requested secret | The core |
| `hirzla-native-host` | The filled secret, for the verified origin | The core (browser profile) and the extension |
| Extension | The secret filled into the page | The native host |

The core runs in its own process (ADR 0007). It protects itself according to the system: on
Linux, no core dumps or tracing by the same user, and locked memory if the limit allows it; on
macOS, the debugger is refused; on Windows, a restrictive access control list on the process.
Details and limitations are in [Threat model](../securite/modele-de-menace.md).

!!! note "In development"
    On iOS, the core runs on an application thread rather than in a separate process
    (ADR 0090). On Android, it runs in a separate `:core` service (ADR 0080).

## Trust boundaries { #frontieres-de-confiance }

| Boundary | Protection |
| --- | --- |
| Client ↔ core | Local channel: Unix socket in a `0700` directory on Linux and macOS, named pipe on Windows, never TCP. The core checks the peer's user, then its executable against the client manifest signed with the publisher key (ADR 0015, 0042). Each client also verifies the core before sending anything (ADR 0055). |
| Extension ↔ core | In addition: the native host is given a restricted profile. No vault listing, no reading outside the page's exact origin, no master password (ADR 0026). |
| Workstation ↔ server | TLS 1.3 with hybrid key exchange, then authentication with the hybrid keys of the server and the device, bound to the session. All content is already end-to-end encrypted before it enters the channel (ADR 0003, 0032). |
| Server administration | Separate port, client certificate required, `hirzlad admin` tool (ADR 0028, 0053). |
| Server ↔ seal | The server's root key is split among trustees using Shamir; the server starts sealed and waits for a quorum of shares. |
| Publisher ↔ workstation | Client manifest, update packages and release notices signed with the hybrid publisher key; no online revocation check. The application's check for new versions is turned off by default (ADR 0042, 0043, 0063, 0094). |

## Further reading { #pour-aller-plus-loin }

- [`docs/architecture.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md)
  (in French), the reference architecture document;
- [`docs/api-locale.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md)
  (in French), the protocol between the clients and the core;
- [Blind server and key transparency](../securite/serveur-aveugle.md).

!!! warning "Limitation"
    `docs/architecture.md` also describes the product's complete target. Some of its elements are
    not yet implemented: decoy credentials, replication of `hirzlad` across three nodes, sealing
    the server with an HSM or TPM, TLS syslog transport to a SIEM. Check
    [Feature status](../decouvrir/fonctions.md) before relying on them.
