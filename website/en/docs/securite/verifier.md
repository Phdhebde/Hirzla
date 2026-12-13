---
title: Verifying a download
description: "Verify a Hirzla download: SHA256SUMS checksums, Sigstore attestation, client manifest with a post-quantum signature, CycloneDX SBOM."
---

# Verifying a download

This page explains how to check that a Hirzla file, downloaded from the
[releases page](https://github.com/Phdhebde/Hirzla/releases/latest), is intact and really comes
from the publisher's delivery chain. Three checks are possible today: the `SHA256SUMS`
checksums, the Sigstore provenance attestation, and the client manifest signed with the hybrid
publisher key. At present there is no usable GPG signature, and no Authenticode (Windows) or
Apple (macOS) signature.

## What each check proves { #ce-que-chaque-verification-prouve }

| Check | Proves | Does not prove | Network |
| --- | --- | --- | --- |
| `SHA256SUMS` | The file was not altered during the download | That the releases page itself has not been modified: the checksum file is served from the same place | No |
| Sigstore attestation | The file was produced by the delivery workflow of the `Phdhebde/Hirzla` repository on GitHub | That the source code is sound | Yes |
| Client manifest | The installed executables are the ones the publisher key (ECDSA P-384 + ML-DSA-87) signed | That the delivery workflow has not been compromised: the key signs in the integration pipeline (ADR 0073) | No, once the tool is built |

Hirzla's core performs the third check itself at every startup: it refuses to start without a
valid manifest for its version, and refuses any client not listed in it.

## 1. Checking the checksums { #1-verifier-les-empreintes }

1. Download, from the same release, the file you want and `SHA256SUMS`.
2. Compute the checksum and compare it with the file's line in `SHA256SUMS`:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    The file's line must end with `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.2.0_aarch64.pkg
    grep Hirzla_2.2.0_aarch64.pkg SHA256SUMS
    ```

    The two checksums must be identical.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.2.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String "Hirzla_2.2.0_x64_fr-FR.msi" .\SHA256SUMS
    ```

    The two checksums must be identical (PowerShell displays them in upper case).

`SHA256SUMS` covers all the other files of the release.

## 2. Checking the provenance attestation (Sigstore) { #2-verifier-lattestation-de-provenance-sigstore }

Each release carries a build provenance attestation, recorded by GitHub in Sigstore. With the
[GitHub CLI](https://cli.github.com/) tool:

```sh
gh attestation verify FICHIER --repo Phdhebde/Hirzla
```

Replace `FICHIER` with the path of the downloaded file. The command queries GitHub: it does not
work on an air-gapped network. Run it on a connected workstation before transferring the file.

## 3. Checking the client manifest { #3-verifier-le-manifeste-des-clients }

Each release publishes one manifest per platform:
`hirzla-clients-linux-x86_64.manifest`, `hirzla-clients-macos-aarch64.manifest`,
`hirzla-clients-windows-x86_64.manifest`. It lists the name, size and SHA-384 fingerprint of
each executable, and it carries a hybrid signature made with the publisher key.

### The publisher key { #la-cle-dediteur }

| | |
| --- | --- |
| File | [`docs/cles/hirzla-editeur.hex`](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) |
| Algorithms | ECDSA P-384 + ML-DSA-87 (hybrid public key, in hexadecimal) |
| SHA-256 of the file | `00ed17da78027c2ab4bf713ad4c7d8cc17384b7e84522e97f6393f2b8467fbe6` |

Check the file's checksum before using it (`sha256sum docs/cles/hirzla-editeur.hex`). It is the
same value as the one compiled into the core and the clients.

### The procedure { #la-procedure }

The verification tool, `hirzla-signer`, is not published among the release files: you have to
build it from the source code, which requires a Rust toolchain
(see [Building from source](../contribuer/compiler.md)).

1. Fetch the code of the version to check and build the tool:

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

    Expected result: `Manifeste des clients 2.2.0 pour linux-x86_64 : authentique.`

3. Optional: add `--executables DOSSIER` to compare the manifest with the installed executables
   (for example `--executables /usr/bin` after installing the deb package). The tool then checks
   that each executable in the manifest is present with the same size and the same fingerprint,
   and that no expected executable is present outside the manifest. Additional expected result:
   `Les exécutables du dossier sont ceux du manifeste.`

For macOS and Windows, replace the platform with `macos-aarch64` or `windows-x86_64` and the
manifest name accordingly.

!!! note "The `--publique` option"
    The release notes mention `--publique editeur.pub`. No `editeur.pub` file is published: use
    `--cles-hex` as above.

## GPG signature: not usable today { #signature-gpg-pas-exploitable-aujourdhui }

!!! warning "Limitation"
    Only version 1.0.0 comes with a `SHA256SUMS.asc` file (GPG signature). Versions 1.1.0 to
    2.2.0 have none, even though their release notes still mention `gpg --verify`. Above all,
    the **GPG public key has not been published anywhere** to date: only its fingerprint appears
    in `SECURITY.md` (`A18F 444F 0C4F 325A 1C90  ECDA 9A51 3A8E 74D4 EDB3`). A GPG check is
    therefore impossible for a user. Use the Sigstore attestation and the client manifest.

## Reproducible builds: actual scope { #compilation-reproductible-portee-reelle }

The Linux executables are built with settings aimed at reproducibility (date fixed by
`SOURCE_DATE_EPOCH`, remapped paths). What is checked, and what is not:

- A check in the integration pipeline builds the same commit twice, on the same machine, and
  compares the `hirzla-core`, `hirzla` and `hirzlad` executables. This check uses neither the
  publisher key nor the release options.
- The desktop application (`hirzla-desktop`), the extension's native host and the packages
  (deb, rpm, MSI, pkg) are not covered. Neither are Windows and macOS.
- No independent reproduction of a published binary is documented, and reproducibility between
  two different machines has not been demonstrated. `rust-toolchain.toml` designates the
  `stable` channel without a version number: you have to find the exact compiler version used
  for the release.

To attempt reproduction, the parameters are in
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) (in
French); compare the result with the SHA-384 fingerprints in the client manifest.

## Software bill of materials (SBOM) { #nomenclature-logicielle-sbom }

Each release publishes 16 bills of materials in **CycloneDX 1.5** format (`*.cdx.json`): one per
executable and per platform (core, CLI, native host, application), one for the server and the
audit tool on Linux, one for the application's npm packages and one for the extension's. They
list all the dependencies and their versions, and are used to check exposure to a security
advisory.

## No Authenticode or Apple signature { #pas-de-signature-authenticode-ni-apple }

!!! warning "Limitation"
    At present, the installers carry neither an Authenticode signature (Windows) nor an Apple
    signature and notarisation (macOS). Windows SmartScreen and macOS Gatekeeper therefore
    display a warning during installation. Trust rests on the checks above. See
    [Installing on Windows](../installer/windows.md) and [Installing on macOS](../installer/macos.md).

The “signed program” that the core requires is an executable listed in the client manifest, not
an operating system signature.
