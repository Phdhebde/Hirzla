---
title: Verify a download
description: "Verify a Hirzla password manager download: SHA256SUMS checksums, Sigstore attestation, post-quantum signed client manifest, GPG status, reproducible builds."
---

# Verify a download

This page explains how to check that a Hirzla file downloaded from the
[releases page](https://github.com/Phdhebde/Hirzla/releases/latest) is intact and comes from the
publisher's delivery chain. Three checks are possible today: the `SHA256SUMS` checksums, the
Sigstore provenance attestation, and the client manifest signed by the hybrid publisher key. There
is no usable GPG signature to date, and no Authenticode (Windows) or Apple (macOS) signature. Full
page in French: [Vérifier un téléchargement](https://docs.hirzla.fr/securite/verifier/).

## What each check proves

| Check | Proves | Does not prove | Network |
| --- | --- | --- | --- |
| `SHA256SUMS` | The file was not altered during download | That the releases page itself was not modified: the checksum file is served from the same place | No |
| Sigstore attestation | The file was produced by the delivery workflow of the `Phdhebde/Hirzla` repository on GitHub | That the source code is sound | Yes |
| Client manifest | The installed executables are those signed by the publisher key (ECDSA P-384 + ML-DSA-87) | That the delivery workflow was not compromised: the key signs in CI (ADR 0073) | No, once the tool is built |

The Hirzla core performs the third check itself at every start: it refuses to start without a
valid manifest for its version, and refuses any client that is not listed in it.

## 1. Checksums

Download the file and `SHA256SUMS` from the same release, then:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

The line for the file must end with `OK`. On macOS use `shasum -a 256 FILE`, on Windows
`Get-FileHash .\FILE -Algorithm SHA256`, and compare with the line in `SHA256SUMS`. `SHA256SUMS`
covers every other file of the release.

## 2. Sigstore provenance attestation

Each release carries a build provenance attestation, recorded by GitHub in Sigstore. With the
[GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify FICHIER --repo Phdhebde/Hirzla
```

Replace `FICHIER` with the path of the downloaded file. The command queries GitHub: it does not
work on an isolated network. Run it on a connected computer before transferring the file.

## 3. Publisher-signed client manifest

Each release publishes one manifest per platform: `hirzla-clients-linux-x86_64.manifest`,
`hirzla-clients-macos-aarch64.manifest`, `hirzla-clients-windows-x86_64.manifest`. It lists the
name, size and SHA-384 checksum of each executable, and is signed in hybrid by the publisher key.

| | |
| --- | --- |
| File | [`docs/cles/hirzla-editeur.hex`](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) |
| Algorithms | ECDSA P-384 + ML-DSA-87 (hybrid public key, in hexadecimal) |
| SHA-256 of the file | `00ed17da78027c2ab4bf713ad4c7d8cc17384b7e84522e97f6393f2b8467fbe6` |

The verification tool, `hirzla-signer`, is not published in the release files: build it from
source (this requires a Rust toolchain).

1. Get the code of the version to check and build the tool:

    ```sh
    git clone https://github.com/Phdhebde/Hirzla.git
    cd Hirzla
    git checkout v2.2.0
    cargo build --release --locked -p hirzla-release-signer
    ```

2. Verify the downloaded manifest with the publisher key:

    ```sh
    target/release/hirzla-signer verifier \
      --cles-hex "$(tr -d '\n' < docs/cles/hirzla-editeur.hex)" \
      --version 2.2.0 --plateforme linux-x86_64 \
      hirzla-clients-linux-x86_64.manifest
    ```

    Expected output: `Manifeste des clients 2.2.0 pour linux-x86_64 : authentique.`

3. Optional: add `--executables DOSSIER` to compare the manifest with installed executables (for
   example `--executables /usr/bin` after installing the deb package).

For macOS and Windows, use the platform `macos-aarch64` or `windows-x86_64` and the matching
manifest name. The release notes mention `--publique editeur.pub`, but no `editeur.pub` file is
published: use `--cles-hex` as above.

## GPG: not usable today

!!! warning "Limitation"
    Only version 1.0.0 comes with a `SHA256SUMS.asc` file (GPG signature). Versions 1.1.0 to 2.2.0
    have none, even though their release notes still mention `gpg --verify`. Above all, the
    **GPG public key is not published anywhere** to date: only its fingerprint appears in
    `SECURITY.md`. A GPG check is therefore impossible for a user. Use the Sigstore attestation
    and the client manifest.

## Reproducible builds: actual scope

Linux executables are built with settings aimed at reproducibility (date fixed by
`SOURCE_DATE_EPOCH`, remapped paths).

- A CI check builds the same commit twice, on the same machine, and compares the `hirzla-core`,
  `hirzla` and `hirzlad` executables. This check uses neither the publisher key nor the release
  options.
- The desktop app (`hirzla-desktop`), the extension's native host and the packages (deb, rpm, MSI,
  pkg) are not covered. Neither are Windows and macOS.
- No independent reproduction of a published binary is documented, and reproducibility across two
  different machines is not demonstrated. `rust-toolchain.toml` names the `stable` channel without
  a version number.

## Software bill of materials (SBOM)

Each release publishes 16 bills of materials in **CycloneDX 1.5** format (`*.cdx.json`): one per
executable and per platform, one for the server and the audit tool on Linux, one for the app's npm
packages and one for the extension's.

## No Authenticode or Apple signature

!!! warning "Limitation"
    To date, the installers carry neither an Authenticode signature (Windows) nor an Apple
    signature and notarisation (macOS). Windows SmartScreen and macOS Gatekeeper therefore show a
    warning at installation. Trust rests on the checks above. The "signed program" the core
    requires is an executable listed in the client manifest, not an operating system signature.
