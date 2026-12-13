---
title: Verificar una descarga
description: "Verificar una descarga de Hirzla: sumas SHA256SUMS, atestación Sigstore, manifiesto de clientes con firma poscuántica, SBOM CycloneDX."
---

# Verificar una descarga

Esta página explica cómo comprobar que un archivo de Hirzla, descargado desde la
[página de versiones](https://github.com/Phdhebde/Hirzla/releases/latest), está intacto y procede
realmente de la cadena de entrega del editor. Hoy son posibles tres verificaciones: las sumas
`SHA256SUMS`, la atestación de procedencia Sigstore y el manifiesto de clientes firmado con la
clave híbrida del editor. A día de hoy no hay ninguna firma GPG utilizable, ni firma Authenticode
(Windows) o de Apple (macOS).

## Lo que demuestra cada verificación { #ce-que-chaque-verification-prouve }

| Verificación | Demuestra | No demuestra | Red |
| --- | --- | --- | --- |
| `SHA256SUMS` | El archivo no se ha alterado durante la descarga | Que la propia página de versiones no se haya modificado: el archivo de sumas se sirve en el mismo lugar | No |
| Atestación Sigstore | El archivo lo ha generado el flujo de entrega del repositorio `Phdhebde/Hirzla` en GitHub | Que el código fuente sea sano | Sí |
| Manifiesto de clientes | Los ejecutables instalados son los que ha firmado la clave del editor (ECDSA P-384 + ML-DSA-87) | Que el flujo de entrega no se haya comprometido: la clave firma en la cadena de integración (ADR 0073) | No, una vez compilada la herramienta |

El núcleo de Hirzla realiza por sí mismo la tercera verificación en cada arranque: se niega a
arrancar sin un manifiesto válido para su versión y rechaza cualquier cliente que no figure en él.

## 1. Verificar las sumas { #1-verifier-les-empreintes }

1. Descargue, de la misma versión, el archivo deseado y `SHA256SUMS`.
2. Calcule la suma y compárela con la línea del archivo en `SHA256SUMS`:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    La línea del archivo debe terminar en `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.2.0_aarch64.pkg
    grep Hirzla_2.2.0_aarch64.pkg SHA256SUMS
    ```

    Las dos sumas deben ser idénticas.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.2.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String "Hirzla_2.2.0_x64_fr-FR.msi" .\SHA256SUMS
    ```

    Las dos sumas deben ser idénticas (PowerShell las muestra en mayúsculas).

`SHA256SUMS` cubre todos los demás archivos de la versión.

## 2. Verificar la atestación de procedencia (Sigstore) { #2-verifier-lattestation-de-provenance-sigstore }

Cada versión lleva una atestación de procedencia de compilación, registrada por GitHub en
Sigstore. Con la herramienta [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify FICHIER --repo Phdhebde/Hirzla
```

Sustituya `FICHIER` por la ruta del archivo descargado. El comando consulta GitHub: no funciona en
red aislada. Ejecútelo en un equipo conectado antes de transferir el archivo.

## 3. Verificar el manifiesto de clientes { #3-verifier-le-manifeste-des-clients }

Cada versión publica un manifiesto por plataforma:
`hirzla-clients-linux-x86_64.manifest`, `hirzla-clients-macos-aarch64.manifest`,
`hirzla-clients-windows-x86_64.manifest`. Enumera el nombre, el tamaño y la huella SHA-384 de cada
ejecutable, y está firmado en híbrido con la clave del editor.

### La clave del editor { #la-cle-dediteur }

| | |
| --- | --- |
| Archivo | [`docs/cles/hirzla-editeur.hex`](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) |
| Algoritmos | ECDSA P-384 + ML-DSA-87 (clave pública híbrida, en hexadecimal) |
| SHA-256 del archivo | `00ed17da78027c2ab4bf713ad4c7d8cc17384b7e84522e97f6393f2b8467fbe6` |

Verifique la suma del archivo antes de usarlo (`sha256sum docs/cles/hirzla-editeur.hex`). Es el
mismo valor que el compilado en el núcleo y en los clientes.

### El procedimiento { #la-procedure }

La herramienta de verificación, `hirzla-signer`, no se publica en los archivos de las versiones:
hay que compilarla desde el código fuente, lo que requiere una cadena de herramientas de Rust
(véase [Compilar desde las fuentes](../contribuer/compiler.md)).

1. Obtenga el código de la versión que desea verificar y compile la herramienta:

    ```sh
    git clone https://github.com/Phdhebde/Hirzla.git
    cd Hirzla
    git checkout v2.2.0
    cargo build --release --locked -p hirzla-release-signer
    ```

2. Verifique el manifiesto descargado con la clave del editor:

    ```sh
    target/release/hirzla-signer verifier \
      --cles-hex "$(tr -d '\n' < docs/cles/hirzla-editeur.hex)" \
      --version 2.2.0 --plateforme linux-x86_64 \
      hirzla-clients-linux-x86_64.manifest
    ```

    Resultado esperado: `Manifeste des clients 2.2.0 pour linux-x86_64 : authentique.`

3. Opcional: añada `--executables DOSSIER` para comparar el manifiesto con los ejecutables
   instalados (por ejemplo, `--executables /usr/bin` tras instalar el paquete deb). La herramienta
   verifica entonces que cada ejecutable del manifiesto está presente con el mismo tamaño y la
   misma huella, y que ningún ejecutable esperado está presente fuera del manifiesto. Resultado
   esperado, además: `Les exécutables du dossier sont ceux du manifeste.`

Para macOS y Windows, sustituya la plataforma por `macos-aarch64` o `windows-x86_64` y el nombre
del manifiesto en consecuencia.

!!! note "Opción `--publique`"
    Las notas de la versión mencionan `--publique editeur.pub`. No se publica ningún archivo
    `editeur.pub`: use `--cles-hex` como se indica arriba.

## Firma GPG: hoy no utilizable { #signature-gpg-pas-exploitable-aujourdhui }

!!! warning "Limitación"
    Solo la versión 1.0.0 va acompañada de un archivo `SHA256SUMS.asc` (firma GPG). Las versiones
    1.1.0 a 2.2.0 no lo tienen, aunque sus notas de versión sigan mencionando `gpg --verify`.
    Sobre todo, la **clave pública GPG no está publicada en ningún sitio** a día de hoy: solo su
    huella figura en `SECURITY.md`
    (`A18F 444F 0C4F 325A 1C90  ECDA 9A51 3A8E 74D4 EDB3`). Por tanto, una verificación GPG es
    imposible para un usuario. Use la atestación Sigstore y el manifiesto de clientes.

## Compilación reproducible: alcance real { #compilation-reproductible-portee-reelle }

Los ejecutables de Linux se compilan con ajustes orientados a la reproducibilidad (fecha fijada
por `SOURCE_DATE_EPOCH`, rutas reasignadas). Lo que se verifica y lo que no:

- Un control de la cadena de integración compila dos veces el mismo commit, en la misma máquina,
  y compara los ejecutables `hirzla-core`, `hirzla` y `hirzlad`. Este control no usa la clave del
  editor ni las opciones de entrega.
- La aplicación de escritorio (`hirzla-desktop`), el host nativo de la extensión y los paquetes
  (deb, rpm, MSI, pkg) no están cubiertos. Tampoco Windows ni macOS.
- No hay documentada ninguna reproducción independiente de un binario publicado, y la
  reproducibilidad entre dos máquinas distintas no está demostrada. `rust-toolchain.toml` designa
  el canal `stable` sin número de versión: hay que averiguar la versión exacta del compilador
  usada para la entrega.

Para intentar la reproducción, los parámetros están en
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) (en
francés); compare el resultado con las huellas SHA-384 del manifiesto de clientes.

## Lista de materiales de software (SBOM) { #nomenclature-logicielle-sbom }

Cada versión publica 16 listas de materiales en formato **CycloneDX 1.5** (`*.cdx.json`): una por
ejecutable y por plataforma (núcleo, CLI, host nativo, aplicación), una para el servidor y la
herramienta de auditoría en Linux, una para los paquetes npm de la aplicación y una para los de la
extensión. Enumeran todas las dependencias y sus versiones, y sirven para comprobar la exposición a
un aviso de seguridad.

## Sin firma Authenticode ni de Apple { #pas-de-signature-authenticode-ni-apple }

!!! warning "Limitación"
    A día de hoy, los instaladores no llevan firma Authenticode (Windows) ni firma y notarización
    de Apple (macOS). Por eso, Windows SmartScreen y macOS Gatekeeper muestran una advertencia
    durante la instalación. La confianza se basa en las verificaciones anteriores. Véase
    [Instalar en Windows](../installer/windows.md) e [Instalar en macOS](../installer/macos.md).

El «programa firmado» que exige el núcleo es un ejecutable inscrito en el manifiesto de clientes,
no una firma del sistema operativo.
