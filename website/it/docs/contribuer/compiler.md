---
title: Compilare dai sorgenti
description: "Compilare Hirzla dai sorgenti: requisiti per sistema, Rust stable (MSRV 1.89), verifiche, Tauri, estensione, fuzzing, compilazione riproducibile."
---

# Compilare dai sorgenti

Questa pagina indica i requisiti e i comandi per compilare e testare Hirzla dal repository: nucleo,
riga di comando, server `hirzlad`, applicazione desktop, estensione e host nativo. Descrive lo stato
del ramo `dev` (workspace in versione 2.2.0).

## Requisiti { #prerequis }

### Comuni a tutti i sistemi { #communs-a-tous-les-systemes }

| Elemento | Versione | Perché |
| --- | --- | --- |
| Rust | toolchain `stable`, con `rustfmt` e `clippy`; versione minima dichiarata **1.89** | `rust-toolchain.toml` segue `stable`; `Cargo.toml` dichiara `rust-version = "1.89"` |
| CMake | recente (la CI usa una 3.31) | compilazione di AWS-LC tramite `aws-lc-rs` (ADR 0009) |
| Git | qualsiasi versione recente | clonare il repository |
| Node.js | **22** | controllo dei tipi dell'interfaccia, test dell'estensione (`engines.node >= 22`) |

`rustup` legge `rust-toolchain.toml` e installa la toolchain stabile con i suoi componenti alla
prima chiamata di `cargo`.

!!! warning "Limitazione"
    La toolchain Rust non è bloccata su una versione precisa: segue `stable`. Due compilazioni
    eseguite in date diverse possono usare due compilatori diversi, il che conta per la
    [compilazione riproducibile](#compilation-reproductible).

### Per sistema { #par-systeme }

=== "Linux (Debian, Ubuntu)"

    ```sh
    sudo apt-get install build-essential cmake libclang-dev libssl-dev strace libudev-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
    ```

    | Pacchetto | Uso |
    | --- | --- |
    | `libclang-dev` | implementazione di riferimento in C di Argon2 usata dai test incrociati |
    | `libssl-dev` | dipendenze di compilazione |
    | `strace` | test «nessuna connessione in uscita» di `hirzlad` (obbligatorio nella CI) |
    | `libudev-dev` | chiavi FIDO2 USB (`fido2-hid`) e compilazione riproducibile |
    | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` | applicazione desktop Tauri 2 |

=== "macOS"

    - Xcode o i suoi strumenti da riga di comando (`xcode-select --install`), che forniscono anche
      libclang;
    - CMake (per esempio `brew install cmake`).

=== "Windows"

    - Strumenti di compilazione C++ di Visual Studio (MSVC);
    - CMake;
    - NASM, l'assembler x86-64 di cui AWS-LC ha bisogno.

    I test incrociati di Argon2 rispetto alla sua implementazione di riferimento in C non vengono
    eseguiti in Windows.

## Pacchetti del workspace { #paquets-de-lespace-de-travail }

| Pacchetto (`-p`) | Prodotto |
| --- | --- |
| `hirzla-core` | `hirzla-core`, il nucleo |
| `hirzla-cli` | `hirzla`, la riga di comando |
| `hirzla-server` | `hirzlad`, il server |
| `hirzla-audit` | libreria del registro e `hirzla-audit-verify` |
| `hirzla-native-host` | `hirzla-native-host`, l'host di messaggistica nativa dell'estensione |
| `hirzla-desktop` | l'applicazione desktop (`apps/desktop/src-tauri`) |
| `hirzla-release-signer` | `hirzla-signer`, strumento dell'editore, mai distribuito alle postazioni |
| `hirzla-mobile-core`, `hirzla-mobile`, `hirzla-mobile-vaults`, `hirzla-ios` | app Android e iOS, in sviluppo |

Feature Cargo utili:

| Feature | Effetto |
| --- | --- |
| `livraison` | versione di distribuzione: il nucleo esige client firmati con la chiave dell'editore compilata (`HIRZLA_PUBLISHER_KEYS`) |
| `fido2-hid` | chiavi FIDO2 USB in Linux e macOS (attivata nel nucleo distribuito) |
| `tpm2-prototype` | prototipo TPM, disattivato ovunque (ADR 0052) |
| `test-software` | sostituisce i fattori hardware con un sostituto software, per i test |
| `net` | client di rete del protocollo di sincronizzazione |
| `fuzzing` | espone dei decodificatori ai target di fuzzing |

Una compilazione senza `livraison` è una versione di sviluppo: il nucleo non esige il manifesto
dei client firmato. Non distribuitela come una versione pubblicata.

## Le quattro verifiche { #les-quatre-verifications }

Un contributo viene accettato solo se questi quattro comandi vanno a buon fine:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

- `cargo fmt` applica `rustfmt.toml` (righe di 100 colonne al massimo).
- `clippy` rifiuta in particolare `unwrap`, `expect`, `panic` e `dbg!`; `unsafe_code` è rifiutato
  in tutto il workspace, salvo le eccezioni descritte in [Contribuire](index.md).
- `cargo deny` (da installare con `cargo install cargo-deny`) controlla le licenze ammesse, gli
  avvisi di sicurezza, le versioni ritirate e le origini delle dipendenze (`deny.toml`).

## Nucleo, riga di comando, server { #noyau-ligne-de-commande-serveur }

```sh
cargo build -p hirzla-core -p hirzla-cli -p hirzla-server -p hirzla-native-host
cargo build --release --locked -p hirzla-core -p hirzla-cli -p hirzla-server
```

Gli eseguibili si trovano in `target/debug/` o `target/release/`. La CLI, l'applicazione e l'host
nativo cercano il nucleo **accanto al proprio eseguibile**: teneteli nella stessa cartella.

## Applicazione desktop (Tauri 2) { #application-de-poste-tauri-2 }

L'interfaccia è in HTML, CSS e JavaScript, senza framework né fase di build: viene incorporata così
com'è.

```sh
cargo build -p hirzla-core
cargo run -p hirzla-desktop
```

Verifiche specifiche dell'interfaccia:

```sh
cd apps/desktop && npm ci --ignore-scripts && npm run check
(cd apps/desktop/ui/fonts && sha256sum -c SHA256SUMS)
```

`npm run check` verifica i tipi JSDoc con TypeScript. Le dipendenze npm si installano sempre con
`--ignore-scripts`.

I programmi di installazione (MSI, `.pkg`, deb, rpm) si generano con la CLI Tauri bloccata su una
versione (`cargo install tauri-cli --version 2.12.4 --locked`) seguendo
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) § 2 (in
francese). È il compito del flusso GitHub «Livraison»; non vi serve per contribuire.

## Estensione e host nativo { #extension-et-hote-natif }

L'estensione non ha una fase di build: `apps/extension/src` si carica così com'è nel browser.

```sh
cd apps/extension && npm ci --ignore-scripts && npm test
cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host
npx playwright install --with-deps chromium && npm run test:e2e
```

I test end-to-end vengono eseguiti in Chromium. Firefox non è coperto dai test automatizzati. Per
provare l'estensione a mano, caricate `apps/extension/src` come estensione non pacchettizzata e
copiate il manifesto dell'host nativo come descritto in
[Installare l'estensione](../installer/extension.md).

## SDK Go { #sdk-go }

```sh
cd sdk/go && test -z "$(gofmt -l .)" && go vet ./... && go test -race ./...
```

Go 1.24, senza alcuna dipendenza.

## Test hardware e test lunghi { #tests-materiels-et-longs }

Alcuni test sono contrassegnati con `#[ignore]`: richiedono hardware reale o una macchina non
sotto carico. Avviateli intenzionalmente:

| Test | Comando | Requisito |
| --- | --- | --- |
| TPM 2.0 (prototipo) | `cargo test -p hirzla-keystore --features tpm2-prototype --test tpm2_prototype -- --ignored --nocapture --test-threads=1` | TPM reale, oppure `swtpm` con `HIRZLA_TPM_TCTI=swtpm:port=2321` |
| DPAPI | `cargo test -p hirzla-keystore --test dpapi_prototype -- --ignored --nocapture` | Windows, due account |
| Secure Enclave | `cargo test -p hirzla-keystore --test secure_enclave_prototype -- --ignored --nocapture --test-threads=1` | Mac con Secure Enclave, binario firmato |
| Touch ID | `cargo test -p hirzla-keystore --test secure_enclave_unlock -- --ignored --nocapture --test-threads=1` | Mac, dito sul sensore |
| FIDO2 USB | `cargo test -p hirzla-keystore --features fido2-hid,test-software --lib` | libudev; le chiavi reali si provano a mano |
| Tempo costante | `cargo test --release -p hirzla-crypto -- --ignored dudect --nocapture` | macchina non sotto carico |

Le procedure manuali si trovano in
[`docs/keystore-prototypes.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md)
(in francese).

## Fuzzing { #fuzzing }

Diciassette target `cargo-fuzz` coprono i decodificatori esposti a dati esterni (formato della
cassaforte, database KeePass, CSV, messaggi del protocollo, dell'API locale e dell'host nativo,
registro di audit, frammenti di recupero, esportazioni di armadietti…). La cartella `fuzz/` è fuori dal
workspace e richiede Rust nightly:

```sh
cargo install cargo-fuzz
cd fuzz && cargo +nightly fuzz run decode_secret_body -- -max_total_time=60
```

`cargo +nightly fuzz list` fornisce l'elenco dei target. Il flusso GitHub `analyses.yml` esegue
ogni target per 60 secondi a ogni push su `main` e ogni settimana. È informativo: non blocca mai
un'integrazione.

## Compilazione riproducibile { #compilation-reproductible }

Per gli eseguibili Linux `hirzla-core`, `hirzla` e `hirzlad`, due compilazioni dello stesso commit
in due directory diverse devono produrre gli stessi byte
([ADR 0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md),
in francese).

```sh
cargo fetch --locked
.github/scripts/reproducible-build.sh /tmp/repro
```

Lo script compila due volte offline (`--release --locked --offline`) da due copie del commit, con
`SOURCE_DATE_EPOCH` impostato sulla data del commit, `--remap-path-prefix` per i percorsi della
macchina e `-ffile-prefix-map` per il codice C, poi confronta i risultati e ne mostra lo SHA-256.

!!! warning "Limitazione"
    La verifica della CI confronta due compilazioni sulla stessa macchina, senza la feature
    `livraison` né la chiave dell'editore, e non copre né `hirzla-desktop` né l'host nativo. I
    programmi di installazione in sé non sono riproducibili. A oggi non è documentata alcuna
    riproduzione indipendente di un binario pubblicato, e la toolchain `stable` non bloccata rende
    il risultato dipendente dalla data.

Le distinte base CycloneDX pubblicate con ogni versione si rigenerano con
`.github/scripts/sbom.py` (ADR 0056 e 0061).

## Vedere anche { #voir-aussi }

- [Contribuire](index.md)
- [Architettura del codice](architecture.md)
- [Verificare un download](../securite/verifier.md)
