---
title: Aus den Quellen bauen
description: "Hirzla aus den Quellen kompilieren: Voraussetzungen je System, Rust stable (MSRV 1.89), Prüfungen, Tauri, Erweiterung, Fuzzing, reproduzierbarer Build."
---

# Aus den Quellen bauen

Diese Seite nennt die Voraussetzungen und Befehle, um Hirzla aus dem Repository zu kompilieren
und zu testen: Kern, Befehlszeile, Server `hirzlad`, Arbeitsplatzanwendung, Erweiterung und
nativer Host. Sie beschreibt den Stand des Zweigs `dev` (Workspace in Version 2.2.0).

## Voraussetzungen { #prerequis }

### Für alle Systeme { #communs-a-tous-les-systemes }

| Komponente | Version | Warum |
| --- | --- | --- |
| Rust | Toolchain `stable`, mit `rustfmt` und `clippy`; deklarierte Mindestversion **1.89** | `rust-toolchain.toml` folgt `stable`; `Cargo.toml` deklariert `rust-version = "1.89"` |
| CMake | aktuell (die CI verwendet 3.31) | Kompilierung von AWS-LC durch `aws-lc-rs` (ADR 0009) |
| Git | jede aktuelle Version | das Repository klonen |
| Node.js | **22** | Typprüfung der Oberfläche, Tests der Erweiterung (`engines.node >= 22`) |

`rustup` liest `rust-toolchain.toml` und installiert beim ersten Aufruf von `cargo` die
stabile Toolchain mit ihren Komponenten.

!!! warning "Einschränkung"
    Die Rust-Toolchain ist nicht auf eine bestimmte Version festgelegt: Sie folgt `stable`. Zwei
    Kompilierungen zu unterschiedlichen Zeitpunkten können zwei verschiedene Compiler verwenden,
    was für den [reproduzierbaren Build](#compilation-reproductible) von Bedeutung ist.

### Je System { #par-systeme }

=== "Linux (Debian, Ubuntu)"

    ```sh
    sudo apt-get install build-essential cmake libclang-dev libssl-dev strace libudev-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
    ```

    | Paket | Verwendung |
    | --- | --- |
    | `libclang-dev` | C-Referenz von Argon2, die von den Kreuztests verwendet wird |
    | `libssl-dev` | Build-Abhängigkeiten |
    | `strace` | Test „keine ausgehende Verbindung“ von `hirzlad` (in der CI vorgeschrieben) |
    | `libudev-dev` | USB-FIDO2-Schlüssel (`fido2-hid`) und reproduzierbarer Build |
    | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` | Arbeitsplatzanwendung Tauri 2 |

=== "macOS"

    - Xcode oder seine Befehlszeilenwerkzeuge (`xcode-select --install`), die auch libclang
      mitbringen;
    - CMake (zum Beispiel `brew install cmake`).

=== "Windows"

    - C++-Buildtools von Visual Studio (MSVC);
    - CMake;
    - NASM, der x86-64-Assembler, den AWS-LC benötigt.

    Die Kreuztests von Argon2 gegen seine C-Referenz laufen nicht unter Windows.

## Pakete des Workspace { #paquets-de-lespace-de-travail }

| Paket (`-p`) | Produkt |
| --- | --- |
| `hirzla-core` | `hirzla-core`, der Kern |
| `hirzla-cli` | `hirzla`, die Befehlszeile |
| `hirzla-server` | `hirzlad`, der Server |
| `hirzla-audit` | Bibliothek des Protokolls und `hirzla-audit-verify` |
| `hirzla-native-host` | `hirzla-native-host`, der Native-Messaging-Host der Erweiterung |
| `hirzla-desktop` | die Arbeitsplatzanwendung (`apps/desktop/src-tauri`) |
| `hirzla-release-signer` | `hirzla-signer`, Werkzeug des Herausgebers, wird nie an Arbeitsplätze ausgeliefert |
| `hirzla-mobile-core`, `hirzla-mobile`, `hirzla-mobile-vaults`, `hirzla-ios` | Android- und iOS-Apps, in Entwicklung |

Nützliche Cargo-Features:

| Feature | Wirkung |
| --- | --- |
| `livraison` | Auslieferungsversion: Der Kern verlangt Clients, die mit dem einkompilierten Herausgeberschlüssel signiert sind (`HIRZLA_PUBLISHER_KEYS`) |
| `fido2-hid` | USB-FIDO2-Schlüssel unter Linux und macOS (im ausgelieferten Kern aktiviert) |
| `tpm2-prototype` | TPM-Prototyp, überall deaktiviert (ADR 0052) |
| `test-software` | ersetzt die Hardwarefaktoren für Tests durch einen Software-Ersatz |
| `net` | Netzwerkclient des Synchronisierungsprotokolls |
| `fuzzing` | stellt den Fuzzing-Zielen Decoder zur Verfügung |

Ein Build ohne `livraison` ist eine Entwicklungsversion: Der Kern verlangt kein signiertes
Client-Manifest. Setzen Sie ihn nicht als veröffentlichte Version ein.

## Die vier Prüfungen { #les-quatre-verifications }

Ein Beitrag wird nur angenommen, wenn diese vier Befehle erfolgreich durchlaufen:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

- `cargo fmt` wendet `rustfmt.toml` an (Zeilen mit höchstens 100 Spalten).
- `clippy` lehnt insbesondere `unwrap`, `expect`, `panic` und `dbg!` ab; `unsafe_code` wird im
  gesamten Workspace abgelehnt, außer bei den unter [Beitragen](index.md) beschriebenen
  Ausnahmen.
- `cargo deny` (zu installieren mit `cargo install cargo-deny`) prüft zugelassene Lizenzen,
  Sicherheitshinweise, zurückgezogene Versionen und die Quellen der Abhängigkeiten
  (`deny.toml`).

## Kern, Befehlszeile, Server { #noyau-ligne-de-commande-serveur }

```sh
cargo build -p hirzla-core -p hirzla-cli -p hirzla-server -p hirzla-native-host
cargo build --release --locked -p hirzla-core -p hirzla-cli -p hirzla-server
```

Die ausführbaren Dateien liegen in `target/debug/` oder `target/release/`. CLI, Anwendung und
nativer Host suchen den Kern **neben ihrer eigenen ausführbaren Datei**: Behalten Sie sie im
selben Ordner.

## Arbeitsplatzanwendung (Tauri 2) { #application-de-poste-tauri-2 }

Die Oberfläche ist in HTML, CSS und JavaScript geschrieben, ohne Framework und ohne Build-Schritt:
Sie wird unverändert eingebettet.

```sh
cargo build -p hirzla-core
cargo run -p hirzla-desktop
```

Prüfungen speziell für die Oberfläche:

```sh
cd apps/desktop && npm ci --ignore-scripts && npm run check
(cd apps/desktop/ui/fonts && sha256sum -c SHA256SUMS)
```

`npm run check` prüft die JSDoc-Typen mit TypeScript. Die npm-Abhängigkeiten werden immer mit
`--ignore-scripts` installiert.

Die Installationsprogramme (MSI, `.pkg`, deb, rpm) werden mit der festgelegten Tauri-CLI
(`cargo install tauri-cli --version 2.12.4 --locked`) gemäß
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) § 2
(auf Französisch) gebaut. Das erledigt der GitHub-Workflow „Livraison“; zum Beitragen brauchen
Sie das nicht.

## Erweiterung und nativer Host { #extension-et-hote-natif }

Die Erweiterung hat keinen Build-Schritt: `apps/extension/src` wird unverändert in den Browser
geladen.

```sh
cd apps/extension && npm ci --ignore-scripts && npm test
cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host
npx playwright install --with-deps chromium && npm run test:e2e
```

Die End-to-End-Tests laufen in Chromium. Firefox wird von den automatisierten Tests nicht
abgedeckt. Um die Erweiterung von Hand auszuprobieren, laden Sie `apps/extension/src` als
entpackte Erweiterung und legen Sie das Manifest des nativen Hosts ab, wie unter
[Die Erweiterung installieren](../installer/extension.md) beschrieben.

## Go-SDK { #sdk-go }

```sh
cd sdk/go && test -z "$(gofmt -l .)" && go vet ./... && go test -race ./...
```

Go 1.24, ohne jede Abhängigkeit.

## Hardware- und Langzeittests { #tests-materiels-et-longs }

Manche Tests sind mit `#[ignore]` markiert: Sie benötigen echte Hardware oder eine ruhige
Maschine. Starten Sie sie gezielt:

| Test | Befehl | Bedarf |
| --- | --- | --- |
| TPM 2.0 (Prototyp) | `cargo test -p hirzla-keystore --features tpm2-prototype --test tpm2_prototype -- --ignored --nocapture --test-threads=1` | Echtes TPM oder `swtpm` mit `HIRZLA_TPM_TCTI=swtpm:port=2321` |
| DPAPI | `cargo test -p hirzla-keystore --test dpapi_prototype -- --ignored --nocapture` | Windows, zwei Konten |
| Secure Enclave | `cargo test -p hirzla-keystore --test secure_enclave_prototype -- --ignored --nocapture --test-threads=1` | Mac mit Secure Enclave, signierte Binärdatei |
| Touch ID | `cargo test -p hirzla-keystore --test secure_enclave_unlock -- --ignored --nocapture --test-threads=1` | Mac, Finger auf dem Sensor |
| USB-FIDO2 | `cargo test -p hirzla-keystore --features fido2-hid,test-software --lib` | libudev; echte Schlüssel werden von Hand getestet |
| Konstante Laufzeit | `cargo test --release -p hirzla-crypto -- --ignored dudect --nocapture` | ruhige Maschine |

Die manuellen Verfahren stehen in
[`docs/keystore-prototypes.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md)
(auf Französisch).

## Fuzzing { #fuzzing }

Siebzehn `cargo-fuzz`-Ziele decken die Decoder ab, die externen Daten ausgesetzt sind
(Tresorformat, KeePass-Datenbank, CSV, Nachrichten des Protokolls, der lokalen API und des
nativen Hosts, Audit-Protokoll, Wiederherstellungsanteile, Schließfachexporte…). Der Ordner
`fuzz/` liegt außerhalb des Workspace und benötigt Rust nightly:

```sh
cargo install cargo-fuzz
cd fuzz && cargo +nightly fuzz run decode_secret_body -- -max_total_time=60
```

`cargo +nightly fuzz list` listet die Ziele auf. Der GitHub-Workflow `analyses.yml` führt jedes
Ziel bei jedem Push auf `main` und wöchentlich 60 Sekunden lang aus. Er dient nur zur
Information: Er blockiert nie eine Zusammenführung.

## Reproduzierbarer Build { #compilation-reproductible }

Für die Linux-Binärdateien `hirzla-core`, `hirzla` und `hirzlad` müssen zwei Kompilierungen
desselben Commits in zwei verschiedenen Verzeichnissen dieselben Bytes ergeben
([ADR 0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md), auf Französisch).

```sh
cargo fetch --locked
.github/scripts/reproducible-build.sh /tmp/repro
```

Das Skript kompiliert zweimal offline (`--release --locked --offline`) aus zwei Kopien des
Commits, mit `SOURCE_DATE_EPOCH` auf das Datum des Commits gesetzt, `--remap-path-prefix` für
die Pfade der Maschine und `-ffile-prefix-map` für den C-Code, vergleicht dann die Ergebnisse
und zeigt ihre SHA-256 an.

!!! warning "Einschränkung"
    Die Prüfung in der CI vergleicht zwei Kompilierungen auf derselben Maschine, ohne das
    Feature `livraison` und ohne den Herausgeberschlüssel, und deckt weder `hirzla-desktop` noch
    den nativen Host ab. Die Installationsprogramme selbst sind nicht reproduzierbar. Eine
    unabhängige Reproduktion einer veröffentlichten Binärdatei ist bis heute nicht dokumentiert,
    und die nicht festgelegte Toolchain `stable` macht das Ergebnis vom Datum abhängig.

Die mit jeder Version veröffentlichten CycloneDX-Stücklisten werden mit
`.github/scripts/sbom.py` neu erzeugt (ADR 0056 und 0061).

## Siehe auch { #voir-aussi }

- [Beitragen](index.md)
- [Architektur des Codes](architecture.md)
- [Download prüfen](../securite/verifier.md)
