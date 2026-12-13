---
title: Build from source
description: "Building Hirzla from source: prerequisites per system, stable Rust (MSRV 1.89), checks, Tauri, extension, fuzzing, reproducible builds."
---

# Build from source

This page gives the prerequisites and commands for building and testing Hirzla from the
repository: core, command line, `hirzlad` server, desktop application, extension and native host.
It describes the state of the `dev` branch (workspace at version 2.2.0).

## Prerequisites { #prerequis }

### Common to all systems { #communs-a-tous-les-systemes }

| Item | Version | Why |
| --- | --- | --- |
| Rust | `stable` toolchain, with `rustfmt` and `clippy`; declared minimum version **1.89** | `rust-toolchain.toml` follows `stable`; `Cargo.toml` declares `rust-version = "1.89"` |
| CMake | recent (CI uses 3.31) | building AWS-LC through `aws-lc-rs` (ADR 0009) |
| Git | any recent version | cloning the repository |
| Node.js | **22** | type checking of the interface, extension tests (`engines.node >= 22`) |

`rustup` reads `rust-toolchain.toml` and installs the stable toolchain with its components the
first time `cargo` is called.

!!! warning "Limitation"
    The Rust toolchain is not pinned to a specific version: it follows `stable`. Two builds made
    on different dates may use two different compilers, which matters for
    [reproducible builds](#compilation-reproductible).

### Per system { #par-systeme }

=== "Linux (Debian, Ubuntu)"

    ```sh
    sudo apt-get install build-essential cmake libclang-dev libssl-dev strace libudev-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
    ```

    | Package | Use |
    | --- | --- |
    | `libclang-dev` | Argon2 C reference used by the cross-tests |
    | `libssl-dev` | build dependencies |
    | `strace` | `hirzlad` “no outgoing connection” test (enforced in CI) |
    | `libudev-dev` | USB FIDO2 keys (`fido2-hid`) and reproducible builds |
    | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` | Tauri 2 desktop application |

=== "macOS"

    - Xcode or its command-line tools (`xcode-select --install`), which also provide
      libclang;
    - CMake (for example `brew install cmake`).

=== "Windows"

    - Visual Studio C++ build tools (MSVC);
    - CMake;
    - NASM, the x86-64 assembler that AWS-LC needs.

    The Argon2 cross-tests against its C reference do not run on Windows.

## Workspace packages { #paquets-de-lespace-de-travail }

| Package (`-p`) | Product |
| --- | --- |
| `hirzla-core` | `hirzla-core`, the core |
| `hirzla-cli` | `hirzla`, the command line |
| `hirzla-server` | `hirzlad`, the server |
| `hirzla-audit` | audit log library and `hirzla-audit-verify` |
| `hirzla-native-host` | `hirzla-native-host`, the extension's native messaging host |
| `hirzla-desktop` | the desktop application (`apps/desktop/src-tauri`) |
| `hirzla-release-signer` | `hirzla-signer`, the publisher's tool, never shipped to workstations |
| `hirzla-mobile-core`, `hirzla-mobile`, `hirzla-mobile-vaults`, `hirzla-ios` | Android and iOS applications, in development |

Useful Cargo features:

| Feature | Effect |
| --- | --- |
| `livraison` | release build: the core requires clients signed with the compiled-in publisher key (`HIRZLA_PUBLISHER_KEYS`) |
| `fido2-hid` | USB FIDO2 keys on Linux and macOS (enabled in the shipped core) |
| `tpm2-prototype` | TPM prototype, disabled everywhere (ADR 0052) |
| `test-software` | replaces hardware factors with a software substitute, for tests |
| `net` | network client for the synchronisation protocol |
| `fuzzing` | exposes decoders to the fuzzing targets |

A build without `livraison` is a development build: the core does not require the signed client
manifest. Do not deploy it as a published version.

## The four checks { #les-quatre-verifications }

A contribution is only accepted if these four commands pass:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

- `cargo fmt` applies `rustfmt.toml` (lines of 100 columns at most).
- `clippy` refuses, among other things, `unwrap`, `expect`, `panic` and `dbg!`; `unsafe_code` is
  refused across the whole workspace except for the exceptions described in
  [Contributing](index.md).
- `cargo deny` (install it with `cargo install cargo-deny`) checks the allowed licences,
  security advisories, yanked versions and dependency sources (`deny.toml`).

## Core, command line, server { #noyau-ligne-de-commande-serveur }

```sh
cargo build -p hirzla-core -p hirzla-cli -p hirzla-server -p hirzla-native-host
cargo build --release --locked -p hirzla-core -p hirzla-cli -p hirzla-server
```

The executables are in `target/debug/` or `target/release/`. The CLI, the application and the
native host look for the core **next to their own executable**: keep them in the same folder.

## Desktop application (Tauri 2) { #application-de-poste-tauri-2 }

The interface is in HTML, CSS and JavaScript with no framework and no build step: it is embedded
as is.

```sh
cargo build -p hirzla-core
cargo run -p hirzla-desktop
```

Interface-specific checks:

```sh
cd apps/desktop && npm ci --ignore-scripts && npm run check
(cd apps/desktop/ui/fonts && sha256sum -c SHA256SUMS)
```

`npm run check` checks the JSDoc types with TypeScript. npm dependencies are always installed
with `--ignore-scripts`.

The installers (MSI, `.pkg`, deb, rpm) are built with the pinned Tauri CLI
(`cargo install tauri-cli --version 2.12.4 --locked`) following
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) § 2
(in French). This is the job of the “Livraison” GitHub workflow; you do not need it to
contribute.

## Extension and native host { #extension-et-hote-natif }

The extension has no build step: `apps/extension/src` is loaded as is into the browser.

```sh
cd apps/extension && npm ci --ignore-scripts && npm test
cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host
npx playwright install --with-deps chromium && npm run test:e2e
```

The end-to-end tests run in Chromium. Firefox is not covered by the automated tests. To try the
extension by hand, load `apps/extension/src` as an unpacked extension and install the native host
manifest as described in [Install the extension](../installer/extension.md).

## Go SDK { #sdk-go }

```sh
cd sdk/go && test -z "$(gofmt -l .)" && go vet ./... && go test -race ./...
```

Go 1.24, with no dependencies at all.

## Hardware and long-running tests { #tests-materiels-et-longs }

Some tests are marked `#[ignore]`: they need real hardware or a quiet machine. Run them
deliberately:

| Test | Command | Requirement |
| --- | --- | --- |
| TPM 2.0 (prototype) | `cargo test -p hirzla-keystore --features tpm2-prototype --test tpm2_prototype -- --ignored --nocapture --test-threads=1` | Real TPM, or `swtpm` with `HIRZLA_TPM_TCTI=swtpm:port=2321` |
| DPAPI | `cargo test -p hirzla-keystore --test dpapi_prototype -- --ignored --nocapture` | Windows, two accounts |
| Secure Enclave | `cargo test -p hirzla-keystore --test secure_enclave_prototype -- --ignored --nocapture --test-threads=1` | Mac with Secure Enclave, signed binary |
| Touch ID | `cargo test -p hirzla-keystore --test secure_enclave_unlock -- --ignored --nocapture --test-threads=1` | Mac, finger on the sensor |
| USB FIDO2 | `cargo test -p hirzla-keystore --features fido2-hid,test-software --lib` | libudev; real keys are tested by hand |
| Constant time | `cargo test --release -p hirzla-crypto -- --ignored dudect --nocapture` | quiet machine |

The manual procedures are in
[`docs/keystore-prototypes.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md)
(in French).

## Fuzzing { #fuzzing }

Seventeen `cargo-fuzz` targets cover the decoders exposed to external data (vault format,
KeePass database, CSV, protocol, local API and native host messages, audit log, recovery shares,
locker exports…). The `fuzz/` folder is outside the workspace and requires nightly Rust:

```sh
cargo install cargo-fuzz
cd fuzz && cargo +nightly fuzz run decode_secret_body -- -max_total_time=60
```

`cargo +nightly fuzz list` gives the list of targets. The `analyses.yml` GitHub workflow runs
each target for 60 seconds on every push to `main` and every week. It is informational: it never
blocks a merge.

## Reproducible builds { #compilation-reproductible }

For the Linux executables `hirzla-core`, `hirzla` and `hirzlad`, two builds of the same commit in
two different directories must produce the same bytes
([ADR 0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md),
in French).

```sh
cargo fetch --locked
.github/scripts/reproducible-build.sh /tmp/repro
```

The script builds twice offline (`--release --locked --offline`) from two copies of the commit,
with `SOURCE_DATE_EPOCH` set to the commit date, `--remap-path-prefix` for the machine's paths
and `-ffile-prefix-map` for the C code, then compares the results and displays their SHA-256.

!!! warning "Limitation"
    The CI check compares two builds on the same machine, without the `livraison` feature or the
    publisher key, and covers neither `hirzla-desktop` nor the native host. The installers
    themselves are not reproducible. No independent reproduction of a published binary has been
    documented to date, and the unpinned `stable` toolchain makes the result date-dependent.

The CycloneDX bills of materials published with each version are regenerated by
`.github/scripts/sbom.py` (ADR 0056 and 0061).

## See also { #voir-aussi }

- [Contributing](index.md)
- [Code architecture](architecture.md)
- [Verify a download](../securite/verifier.md)
