---
title: Construire depuis les sources
description: "Compiler Hirzla depuis les sources : prérequis par système, Rust stable (MSRV 1.89), vérifications, Tauri, extension, fuzzing, compilation reproductible."
---

# Construire depuis les sources

Cette page donne les prérequis et les commandes pour compiler et tester Hirzla depuis le dépôt :
noyau, ligne de commande, serveur `hirzlad`, application de poste, extension et hôte natif.
Elle décrit l'état de la branche `dev` (espace de travail en version 2.2.0).

## Prérequis

### Communs à tous les systèmes

| Élément | Version | Pourquoi |
| --- | --- | --- |
| Rust | chaîne `stable`, avec `rustfmt` et `clippy` ; version minimale déclarée **1.89** | `rust-toolchain.toml` suit `stable` ; `Cargo.toml` déclare `rust-version = "1.89"` |
| CMake | récent (la CI utilise une 3.31) | compilation d'AWS-LC par `aws-lc-rs` (ADR 0009) |
| Git | toute version récente | cloner le dépôt |
| Node.js | **22** | vérification des types de l'interface, tests de l'extension (`engines.node >= 22`) |

`rustup` lit `rust-toolchain.toml` et installe la chaîne stable avec ses composants au premier
appel de `cargo`.

!!! warning "Limite"
    La chaîne Rust n'est pas figée à une version précise : elle suit `stable`. Deux compilations
    faites à des dates différentes peuvent utiliser deux compilateurs différents, ce qui compte
    pour la [compilation reproductible](#compilation-reproductible).

### Par système

=== "Linux (Debian, Ubuntu)"

    ```sh
    sudo apt-get install build-essential cmake libclang-dev libssl-dev strace libudev-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
    ```

    | Paquet | Usage |
    | --- | --- |
    | `libclang-dev` | référence C d'Argon2 utilisée par les tests croisés |
    | `libssl-dev` | dépendances de compilation |
    | `strace` | test « aucune connexion sortante » de `hirzlad` (imposé en CI) |
    | `libudev-dev` | clés FIDO2 USB (`fido2-hid`) et compilation reproductible |
    | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` | application de poste Tauri 2 |

=== "macOS"

    - Xcode ou ses outils en ligne de commande (`xcode-select --install`), qui fournissent aussi
      libclang ;
    - CMake (par exemple `brew install cmake`).

=== "Windows"

    - Outils de compilation C++ de Visual Studio (MSVC) ;
    - CMake ;
    - NASM, l'assembleur x86-64 dont AWS-LC a besoin.

    Les tests croisés d'Argon2 contre sa référence C ne tournent pas sous Windows.

## Paquets de l'espace de travail

| Paquet (`-p`) | Produit |
| --- | --- |
| `hirzla-core` | `hirzla-core`, le noyau |
| `hirzla-cli` | `hirzla`, la ligne de commande |
| `hirzla-server` | `hirzlad`, le serveur |
| `hirzla-audit` | bibliothèque du journal et `hirzla-audit-verify` |
| `hirzla-native-host` | `hirzla-native-host`, l'hôte de messagerie native de l'extension |
| `hirzla-desktop` | l'application de poste (`apps/desktop/src-tauri`) |
| `hirzla-release-signer` | `hirzla-signer`, outil de l'éditeur, jamais livré aux postes |
| `hirzla-mobile-core`, `hirzla-mobile`, `hirzla-mobile-vaults`, `hirzla-ios` | applications Android et iOS, en développement |

Fonctionnalités Cargo utiles :

| Fonctionnalité | Effet |
| --- | --- |
| `livraison` | version de livraison : le noyau exige des clients signés par la clé d'éditeur compilée (`HIRZLA_PUBLISHER_KEYS`) |
| `fido2-hid` | clés FIDO2 USB sous Linux et macOS (activée dans le noyau livré) |
| `tpm2-prototype` | prototype TPM, désactivé partout (ADR 0052) |
| `test-software` | remplace les facteurs matériels par un substitut logiciel, pour les tests |
| `net` | client réseau du protocole de synchronisation |
| `fuzzing` | expose des décodeurs aux cibles de fuzzing |

Une compilation sans `livraison` est une version de développement : le noyau n'exige pas le
manifeste des clients signé. Ne la déployez pas comme une version publiée.

## Les quatre vérifications

Une contribution n'est acceptée que si ces quatre commandes passent :

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

- `cargo fmt` applique `rustfmt.toml` (lignes de 100 colonnes au plus).
- `clippy` refuse notamment `unwrap`, `expect`, `panic` et `dbg!` ; `unsafe_code` est refusé
  dans tout l'espace de travail sauf les exceptions décrites dans [Contribuer](index.md).
- `cargo deny` (à installer par `cargo install cargo-deny`) contrôle les licences admises,
  les avis de sécurité, les versions retirées et les sources des dépendances (`deny.toml`).

## Noyau, ligne de commande, serveur

```sh
cargo build -p hirzla-core -p hirzla-cli -p hirzla-server -p hirzla-native-host
cargo build --release --locked -p hirzla-core -p hirzla-cli -p hirzla-server
```

Les exécutables sont dans `target/debug/` ou `target/release/`. La CLI, l'application et l'hôte
natif cherchent le noyau **à côté de leur propre exécutable** : gardez-les dans le même dossier.

## Application de poste (Tauri 2)

L'interface est en HTML, CSS et JavaScript sans framework ni étape de construction : elle est
embarquée telle quelle.

```sh
cargo build -p hirzla-core
cargo run -p hirzla-desktop
```

Vérifications propres à l'interface :

```sh
cd apps/desktop && npm ci --ignore-scripts && npm run check
(cd apps/desktop/ui/fonts && sha256sum -c SHA256SUMS)
```

`npm run check` vérifie les types JSDoc avec TypeScript. Les dépendances npm s'installent
toujours avec `--ignore-scripts`.

Les installeurs (MSI, `.pkg`, deb, rpm) se construisent avec la CLI Tauri figée
(`cargo install tauri-cli --version 2.12.4 --locked`) en suivant
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) § 2.
C'est le travail du flux GitHub « Livraison » ; vous n'en avez pas besoin pour contribuer.

## Extension et hôte natif

L'extension n'a pas d'étape de construction : `apps/extension/src` se charge tel quel dans le
navigateur.

```sh
cd apps/extension && npm ci --ignore-scripts && npm test
cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host
npx playwright install --with-deps chromium && npm run test:e2e
```

Les tests de bout en bout tournent dans Chromium. Firefox n'est pas couvert par les tests
automatisés. Pour essayer l'extension à la main, chargez `apps/extension/src` comme extension
non empaquetée et posez le manifeste de l'hôte natif comme décrit dans
[Installer l'extension](../installer/extension.md).

## SDK Go

```sh
cd sdk/go && test -z "$(gofmt -l .)" && go vet ./... && go test -race ./...
```

Go 1.24, sans aucune dépendance.

## Tests matériels et longs

Certains tests sont marqués `#[ignore]` : ils demandent du matériel réel ou une machine calme.
Lancez-les à dessein :

| Test | Commande | Besoin |
| --- | --- | --- |
| TPM 2.0 (prototype) | `cargo test -p hirzla-keystore --features tpm2-prototype --test tpm2_prototype -- --ignored --nocapture --test-threads=1` | TPM réel, ou `swtpm` avec `HIRZLA_TPM_TCTI=swtpm:port=2321` |
| DPAPI | `cargo test -p hirzla-keystore --test dpapi_prototype -- --ignored --nocapture` | Windows, deux comptes |
| Secure Enclave | `cargo test -p hirzla-keystore --test secure_enclave_prototype -- --ignored --nocapture --test-threads=1` | Mac avec Secure Enclave, binaire signé |
| Touch ID | `cargo test -p hirzla-keystore --test secure_enclave_unlock -- --ignored --nocapture --test-threads=1` | Mac, doigt sur le capteur |
| FIDO2 USB | `cargo test -p hirzla-keystore --features fido2-hid,test-software --lib` | libudev ; les clés réelles s'essaient à la main |
| Temps constant | `cargo test --release -p hirzla-crypto -- --ignored dudect --nocapture` | machine calme |

Les procédures manuelles sont dans
[`docs/keystore-prototypes.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md).

## Fuzzing

Dix-sept cibles `cargo-fuzz` couvrent les décodeurs exposés à des données extérieures (format
du coffre, base KeePass, CSV, messages du protocole, de l'API locale et de l'hôte natif,
journal d'audit, parts de recouvrement, exports de casier…). Le dossier `fuzz/` est hors de
l'espace de travail et demande Rust nightly :

```sh
cargo install cargo-fuzz
cd fuzz && cargo +nightly fuzz run decode_secret_body -- -max_total_time=60
```

`cargo +nightly fuzz list` donne la liste des cibles. Le flux GitHub `analyses.yml` lance chaque
cible 60 secondes à chaque envoi sur `main` et chaque semaine. Il est informatif : il ne bloque
jamais une fusion.

## Compilation reproductible

Pour les exécutables Linux `hirzla-core`, `hirzla` et `hirzlad`, deux compilations du même
commit dans deux répertoires différents doivent donner les mêmes octets
([ADR 0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md)).

```sh
cargo fetch --locked
.github/scripts/reproducible-build.sh /tmp/repro
```

Le script compile deux fois hors ligne (`--release --locked --offline`) depuis deux copies du
commit, avec `SOURCE_DATE_EPOCH` fixé à la date du commit, `--remap-path-prefix` pour les
chemins de la machine et `-ffile-prefix-map` pour le code C, puis compare les résultats et
affiche leur SHA-256.

!!! warning "Limite"
    La vérification de la CI compare deux compilations sur la même machine, sans la
    fonctionnalité `livraison` ni la clé d'éditeur, et ne couvre ni `hirzla-desktop` ni l'hôte
    natif. Les installeurs eux-mêmes ne sont pas reproductibles. Aucune reproduction
    indépendante d'un binaire publié n'est documentée à ce jour, et la chaîne `stable` non figée
    rend le résultat dépendant de la date.

Les nomenclatures CycloneDX publiées avec chaque version se régénèrent par
`.github/scripts/sbom.py` (ADR 0056 et 0061).

## Voir aussi

- [Contribuer](index.md)
- [Architecture du code](architecture.md)
- [Vérifier un téléchargement](../securite/verifier.md)
