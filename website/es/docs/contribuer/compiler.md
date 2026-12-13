---
title: Compilar desde el código fuente
description: "Compilar Hirzla desde el código fuente: requisitos por sistema, Rust estable (MSRV 1.89), comprobaciones, Tauri, extensión, fuzzing, build reproducible."
---

# Compilar desde el código fuente

Esta página indica los requisitos y los comandos para compilar y probar Hirzla desde el
repositorio: núcleo, línea de comandos, servidor `hirzlad`, aplicación de escritorio, extensión y
host nativo. Describe el estado de la rama `dev` (espacio de trabajo en la versión 2.2.0).

## Requisitos { #prerequis }

### Comunes a todos los sistemas { #communs-a-tous-les-systemes }

| Elemento | Versión | Por qué |
| --- | --- | --- |
| Rust | cadena `stable`, con `rustfmt` y `clippy`; versión mínima declarada **1.89** | `rust-toolchain.toml` sigue `stable`; `Cargo.toml` declara `rust-version = "1.89"` |
| CMake | reciente (la CI usa una 3.31) | compilación de AWS-LC mediante `aws-lc-rs` (ADR 0009) |
| Git | cualquier versión reciente | clonar el repositorio |
| Node.js | **22** | comprobación de tipos de la interfaz, pruebas de la extensión (`engines.node >= 22`) |

`rustup` lee `rust-toolchain.toml` e instala la cadena estable con sus componentes la primera vez
que se ejecuta `cargo`.

!!! warning "Limitación"
    La cadena de Rust no está fijada a una versión concreta: sigue `stable`. Dos compilaciones
    realizadas en fechas distintas pueden usar dos compiladores distintos, lo que importa para la
    [compilación reproducible](#compilation-reproductible).

### Por sistema { #par-systeme }

=== "Linux (Debian, Ubuntu)"

    ```sh
    sudo apt-get install build-essential cmake libclang-dev libssl-dev strace libudev-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
    ```

    | Paquete | Uso |
    | --- | --- |
    | `libclang-dev` | referencia en C de Argon2 utilizada por las pruebas cruzadas |
    | `libssl-dev` | dependencias de compilación |
    | `strace` | prueba «ninguna conexión saliente» de `hirzlad` (obligatoria en la CI) |
    | `libudev-dev` | llaves FIDO2 USB (`fido2-hid`) y compilación reproducible |
    | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` | aplicación de escritorio Tauri 2 |

=== "macOS"

    - Xcode o sus herramientas de línea de comandos (`xcode-select --install`), que también
      proporcionan libclang;
    - CMake (por ejemplo, `brew install cmake`).

=== "Windows"

    - Herramientas de compilación de C++ de Visual Studio (MSVC);
    - CMake;
    - NASM, el ensamblador x86-64 que necesita AWS-LC.

    Las pruebas cruzadas de Argon2 con su referencia en C no se ejecutan en Windows.

## Paquetes del espacio de trabajo { #paquets-de-lespace-de-travail }

| Paquete (`-p`) | Produce |
| --- | --- |
| `hirzla-core` | `hirzla-core`, el núcleo |
| `hirzla-cli` | `hirzla`, la línea de comandos |
| `hirzla-server` | `hirzlad`, el servidor |
| `hirzla-audit` | biblioteca del registro y `hirzla-audit-verify` |
| `hirzla-native-host` | `hirzla-native-host`, el host de mensajería nativa de la extensión |
| `hirzla-desktop` | la aplicación de escritorio (`apps/desktop/src-tauri`) |
| `hirzla-release-signer` | `hirzla-signer`, herramienta del editor, nunca se entrega a los equipos |
| `hirzla-mobile-core`, `hirzla-mobile`, `hirzla-mobile-vaults`, `hirzla-ios` | aplicaciones Android e iOS, en desarrollo |

Funcionalidades de Cargo útiles:

| Funcionalidad | Efecto |
| --- | --- |
| `livraison` | versión de distribución: el núcleo exige clientes firmados con la clave del editor compilada (`HIRZLA_PUBLISHER_KEYS`) |
| `fido2-hid` | llaves FIDO2 USB en Linux y macOS (activada en el núcleo distribuido) |
| `tpm2-prototype` | prototipo TPM, desactivado en todas partes (ADR 0052) |
| `test-software` | sustituye los factores de hardware por un sustituto de software, para las pruebas |
| `net` | cliente de red del protocolo de sincronización |
| `fuzzing` | expone decodificadores a los objetivos de fuzzing |

Una compilación sin `livraison` es una versión de desarrollo: el núcleo no exige el manifiesto de
clientes firmado. No la despliegue como si fuera una versión publicada.

## Las cuatro comprobaciones { #les-quatre-verifications }

Una contribución solo se acepta si pasan estos cuatro comandos:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

- `cargo fmt` aplica `rustfmt.toml` (líneas de 100 columnas como máximo).
- `clippy` rechaza, entre otros, `unwrap`, `expect`, `panic` y `dbg!`; `unsafe_code` se rechaza
  en todo el espacio de trabajo salvo en las excepciones descritas en [Contribuir](index.md).
- `cargo deny` (se instala con `cargo install cargo-deny`) controla las licencias admitidas, los
  avisos de seguridad, las versiones retiradas y los orígenes de las dependencias (`deny.toml`).

## Núcleo, línea de comandos, servidor { #noyau-ligne-de-commande-serveur }

```sh
cargo build -p hirzla-core -p hirzla-cli -p hirzla-server -p hirzla-native-host
cargo build --release --locked -p hirzla-core -p hirzla-cli -p hirzla-server
```

Los ejecutables están en `target/debug/` o `target/release/`. La CLI, la aplicación y el host
nativo buscan el núcleo **junto a su propio ejecutable**: manténgalos en la misma carpeta.

## Aplicación de escritorio (Tauri 2) { #application-de-poste-tauri-2 }

La interfaz está hecha en HTML, CSS y JavaScript sin framework ni etapa de compilación: se
incrusta tal cual.

```sh
cargo build -p hirzla-core
cargo run -p hirzla-desktop
```

Comprobaciones propias de la interfaz:

```sh
cd apps/desktop && npm ci --ignore-scripts && npm run check
(cd apps/desktop/ui/fonts && sha256sum -c SHA256SUMS)
```

`npm run check` comprueba los tipos JSDoc con TypeScript. Las dependencias de npm se instalan
siempre con `--ignore-scripts`.

Los instaladores (MSI, `.pkg`, deb, rpm) se generan con la CLI de Tauri en una versión fijada
(`cargo install tauri-cli --version 2.12.4 --locked`) siguiendo
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) § 2 (en
francés). Es la tarea del flujo de GitHub «Livraison»; no lo necesita para contribuir.

## Extensión y host nativo { #extension-et-hote-natif }

La extensión no tiene etapa de compilación: `apps/extension/src` se carga tal cual en el
navegador.

```sh
cd apps/extension && npm ci --ignore-scripts && npm test
cargo build -p hirzla-core -p hirzla-cli -p hirzla-native-host
npx playwright install --with-deps chromium && npm run test:e2e
```

Las pruebas de extremo a extremo se ejecutan en Chromium. Firefox no está cubierto por las
pruebas automatizadas. Para probar la extensión a mano, cargue `apps/extension/src` como
extensión sin empaquetar y coloque el manifiesto del host nativo como se describe en
[Instalar la extensión](../installer/extension.md).

## SDK de Go { #sdk-go }

```sh
cd sdk/go && test -z "$(gofmt -l .)" && go vet ./... && go test -race ./...
```

Go 1.24, sin ninguna dependencia.

## Pruebas de hardware y largas { #tests-materiels-et-longs }

Algunas pruebas están marcadas con `#[ignore]`: requieren hardware real o una máquina sin carga.
Ejecútelas de forma deliberada:

| Prueba | Comando | Requisito |
| --- | --- | --- |
| TPM 2.0 (prototipo) | `cargo test -p hirzla-keystore --features tpm2-prototype --test tpm2_prototype -- --ignored --nocapture --test-threads=1` | TPM real, o `swtpm` con `HIRZLA_TPM_TCTI=swtpm:port=2321` |
| DPAPI | `cargo test -p hirzla-keystore --test dpapi_prototype -- --ignored --nocapture` | Windows, dos cuentas |
| Secure Enclave | `cargo test -p hirzla-keystore --test secure_enclave_prototype -- --ignored --nocapture --test-threads=1` | Mac con Secure Enclave, binario firmado |
| Touch ID | `cargo test -p hirzla-keystore --test secure_enclave_unlock -- --ignored --nocapture --test-threads=1` | Mac, dedo en el sensor |
| FIDO2 USB | `cargo test -p hirzla-keystore --features fido2-hid,test-software --lib` | libudev; las llaves reales se prueban a mano |
| Tiempo constante | `cargo test --release -p hirzla-crypto -- --ignored dudect --nocapture` | máquina sin carga |

Los procedimientos manuales están en
[`docs/keystore-prototypes.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md)
(en francés).

## Fuzzing { #fuzzing }

Diecisiete objetivos de `cargo-fuzz` cubren los decodificadores expuestos a datos externos
(formato de la bóveda, base de KeePass, CSV, mensajes del protocolo, de la API local y del host
nativo, registro de auditoría, fragmentos de recuperación, exportaciones de casillero…). La carpeta
`fuzz/` está fuera del espacio de trabajo y requiere Rust nightly:

```sh
cargo install cargo-fuzz
cd fuzz && cargo +nightly fuzz run decode_secret_body -- -max_total_time=60
```

`cargo +nightly fuzz list` muestra la lista de objetivos. El flujo de GitHub `analyses.yml` ejecuta
cada objetivo durante 60 segundos en cada envío a `main` y cada semana. Es informativo: nunca
bloquea una fusión.

## Compilación reproducible { #compilation-reproductible }

Para los ejecutables de Linux `hirzla-core`, `hirzla` y `hirzlad`, dos compilaciones del mismo
commit en dos directorios distintos deben producir los mismos bytes
([ADR 0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md),
en francés).

```sh
cargo fetch --locked
.github/scripts/reproducible-build.sh /tmp/repro
```

El script compila dos veces sin conexión (`--release --locked --offline`) a partir de dos copias
del commit, con `SOURCE_DATE_EPOCH` fijado en la fecha del commit, `--remap-path-prefix` para las
rutas de la máquina y `-ffile-prefix-map` para el código C; después compara los resultados y
muestra su SHA-256.

!!! warning "Limitación"
    La comprobación de la CI compara dos compilaciones en la misma máquina, sin la funcionalidad
    `livraison` ni la clave del editor, y no cubre `hirzla-desktop` ni el host nativo. Los
    propios instaladores no son reproducibles. A día de hoy no está documentada ninguna
    reproducción independiente de un binario publicado, y la cadena `stable` sin fijar hace que
    el resultado dependa de la fecha.

Las listas de materiales CycloneDX publicadas con cada versión se regeneran con
`.github/scripts/sbom.py` (ADR 0056 y 0061).

## Véase también { #voir-aussi }

- [Contribuir](index.md)
- [Arquitectura del código](architecture.md)
- [Verificar una descarga](../securite/verifier.md)
