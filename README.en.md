<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo/hirzla-symbole-fond-sombre.svg">
    <img src="brand/logo/hirzla-symbole-fond-clair.svg" alt="" width="88" height="88">
  </picture>
</p>

<h1 align="center">Hirzla</h1>

<p align="center">
  <strong>A free and open-source post-quantum password manager for Windows, macOS and Linux.</strong><br>
  Standalone on one computer, or connected to a server that cannot read anything.
</p>

<p align="center">
  <a href="https://docs.hirzla.fr/en/">Docs (English summary)</a> ·
  <a href="https://docs.hirzla.fr/">Full docs (French)</a> ·
  <a href="https://github.com/Phdhebde/Hirzla/releases/latest">Download</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="CHANGELOG.md">Release notes (French)</a>
</p>

<p align="center">
  <a href="https://github.com/Phdhebde/Hirzla/releases/latest"><img src="https://img.shields.io/github/v/release/Phdhebde/Hirzla?label=release&color=EF753C" alt="Latest release"></a>
  <a href="https://github.com/Phdhebde/Hirzla/actions/workflows/ci.yml"><img src="https://github.com/Phdhebde/Hirzla/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSING.md"><img src="https://img.shields.io/badge/license-AGPL--3.0-1B2023" alt="License AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-30373C" alt="Windows, macOS, Linux">
  <img src="https://img.shields.io/badge/Rust-30373C?logo=rust&logoColor=white" alt="Written in Rust">
</p>

<p align="center"><a href="README.md">Français</a> · <strong>English</strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/docs/assets/captures/liste-et-fiche-sombre.webp">
  <img src="website/docs/assets/captures/liste-et-fiche-clair.webp" alt="Hirzla main window: the list of secrets and a sealed password">
</picture>

Hirzla keeps your passwords, logins and notes in an encrypted vault on your computer. There
is no account, no subscription and no telemetry: the software works without a network. A team
can add a self-hosted server to share lockers, and that server cannot read a single secret.

The user interface and the documentation are in French. This page is a summary for
English-speaking readers.

## Highlights

- **Two modes.** *Self*: a local vault, no server. *Server*: synchronisation, shared
  lockers, role-based access, audit log.
- **End-to-end encryption.** Everything is encrypted on the device. The server
  (`hirzlad`) stores and relays opaque blobs and holds no key able to decrypt them.
- **Hybrid post-quantum cryptography.** Every key exchange and every signature combines a
  classical and a standardised post-quantum algorithm: ECDH P-384 + ML-KEM-1024, ECDSA
  P-384 + ML-DSA-87. Both must hold.
- **Roles enforced by keys.** Having a right means holding a key. The server cannot grant
  itself one. Sensitive changes can require approval by several members (quorum).
- **Offline first.** Each device works without a network and merges deterministically,
  without conflicts. No unconfigured outbound call; signed offline updates.
- **Isolated core.** Keys live in a single process (`hirzla-core`). The app, the browser
  extension and the CLI only receive the secret they asked for.
- **Verifiable.** `SHA256SUMS` checksums, Sigstore build provenance, publisher-signed client
  manifest, SBOMs, reproducible Linux executables.
- **Written in Rust**, Tauri 2 interface, no home-made cryptography: primitives come from
  audited libraries (AWS-LC).

## Features

| | |
| --- | --- |
| Desktop app | Windows, macOS, Linux: lockers and folders, search, favourites, history, trash, password generator |
| Secrets | Passwords, notes, TOTP codes, passkeys, SSH and RDP connections |
| Unlocking | Master password, Windows Hello, Touch ID, FIDO2 security key |
| Multiple vaults | Up to 16 vaults per device, one isolated core process per vault |
| Command line | `hirzla`, same features as the app |
| Browser extension | Firefox and Chromium browsers, fill on demand on the exact site |
| Import and export | KeePass (KDBX 4) and CSV; encrypted export of a locker |
| Recovery | Shared-secret recovery kit: a chosen number of shares reopens the vault |
| Server | `hirzlad`: sync, shared lockers, roles, multi-party approvals, key transparency log, audit log |

Android and iOS apps are in development and not part of the published files.

## Install

Download the installer for your system from the
[latest release](https://github.com/Phdhebde/Hirzla/releases/latest), then check it against
`SHA256SUMS` and the build provenance ([how to](https://docs.hirzla.fr/en/verify/)).

| System | File |
| --- | --- |
| Windows 10 and 11 | `Hirzla_<version>_x64_fr-FR.msi` |
| macOS 11 and later | `.pkg` package, or Homebrew (`brew tap hirzla/hirzla`, `brew install --cask hirzla`) |
| Debian, Ubuntu | `Hirzla_<version>_amd64.deb` |
| Fedora, RHEL, openSUSE | `Hirzla-<version>-1.x86_64.rpm` |

An [English install guide](https://docs.hirzla.fr/en/install/) summarises the step-by-step
guides (in French) on the [docs site](https://docs.hirzla.fr/installer/).

## Build from source

```sh
cargo build --workspace
cargo test --workspace
```

Stable Rust (version pinned in `rust-toolchain.toml`), CMake (for AWS-LC) and NASM on
Windows. Installers are built with the Tauri CLI: see [docs/livraison.md](docs/livraison.md).

## Specifications

The design documents are in French, in [`docs/`](docs/): architecture, threat model,
cryptography, vault format, sync protocol, roles, security target, and one ADR per design
decision in [`docs/adr/`](docs/adr/).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) (French). Issues and pull requests in English are
welcome. A change to the vault format, the sync protocol or the cryptographic suite starts
with an ADR. Contributions require signing the contributor agreement ([CLA.md](CLA.md)).

## Security

To report a vulnerability, use GitHub's
[private vulnerability reporting](https://github.com/Phdhebde/Hirzla/security/advisories/new).
Do not open a public issue. Details in [SECURITY.md](SECURITY.md).

## Contact

For anything else (press, partnerships, licensing questions): contact@hirzla.fr.

Hirzla is designed following ANSSI (French national cybersecurity agency) recommendations. It
is not certified or qualified at this time.

## License

Hirzla is free software under the **GNU AGPL 3.0 or later** (`AGPL-3.0-or-later`), the same
license for everyone: see [LICENSE](LICENSE). Details: [LICENSING.md](LICENSING.md).
