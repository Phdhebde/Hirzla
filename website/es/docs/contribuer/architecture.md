---
title: Arquitectura del código
description: "Arquitectura del gestor de contraseñas Hirzla: crates de Rust, aplicaciones, dependencias, núcleo aislado, servidor ciego y fronteras de confianza."
---

# Arquitectura del código

Esta página presenta la organización del repositorio de Hirzla: las bibliotecas de Rust
(crates), las aplicaciones que las ensamblan, el sentido de las dependencias entre ellas, los
procesos que se ejecutan en un equipo y en el servidor, y las fronteras de confianza que los
separan.

En una frase: las claves y los secretos en claro solo existen en un proceso, el núcleo
`hirzla-core`, en el equipo; la interfaz, la extensión y la línea de comandos se comunican con él
sin ver sus claves, y el servidor `hirzlad` solo recibe bloques cifrados.

## Bibliotecas (`crates/`) { #bibliotheques-crates }

| Crate | Función |
| --- | --- |
| `hirzla-crypto` | Suites híbridas, sobres, derivación, compartición de secretos de Shamir, TOTP. Pura, sin entrada ni salida, y sin dependencias de otro módulo del repositorio. |
| `hirzla-vault` | Formato de la bóveda `.hirzla` (SQLite), casilleros, secretos, carpetas, historial, lectura de las bases de KeePass. |
| `hirzla-access` | Roles, concesiones firmadas, registro de transparencia de claves. Reutiliza el CBOR canónico y las estructuras de `hirzla-vault` (ADR 0020). |
| `hirzla-sync` | Operaciones cifradas, fusión determinista, protocolo de sincronización; cliente de red TLS 1.3 híbrido tras la funcionalidad `net`. |
| `hirzla-keystore` | Acceso al hardware: Windows Hello, Secure Enclave y Touch ID, FIDO2, refuerzo de los procesos, prototipos TPM. Único crate donde se permite `unsafe`. |
| `hirzla-audit` | Registro de auditoría encadenado y firmado, puntos de control, exportación, herramienta `hirzla-audit-verify`. |
| `hirzla-core` | El núcleo: lo ensambla todo, se ejecuta en un proceso aislado, es el único poseedor de las claves y sirve la API local. |

## Aplicaciones (`apps/`) y otras carpetas { #applications-apps-et-autres-dossiers }

| Carpeta | Produce | Función |
| --- | --- | --- |
| `apps/cli` | `hirzla` | Línea de comandos, cliente del núcleo. |
| `apps/server` | `hirzlad` | Servidor ciego: retransmisión de las operaciones, directorio, registro, políticas, registro de auditoría, administración (`hirzlad admin`). |
| `apps/desktop` | aplicación de escritorio | Tauri 2. Un proceso Rust cliente del núcleo y una vista web aislada en HTML, CSS y JavaScript sin framework. |
| `apps/extension` | extensión | Firefox y navegadores Chromium, Manifest V3, sin script de contenido por defecto. |
| `apps/native-host` | `hirzla-native-host` | Host de mensajería nativa: traduce los mensajes de la extensión para el núcleo, con un perfil restringido «navegador». |
| `apps/release-signer` | `hirzla-signer` | Herramienta del editor: clave del editor, manifiestos de clientes, paquetes de actualización. Nunca se entrega a los equipos (ADR 0043). |
| `apps/mobile` | aplicación Android | En desarrollo (ADR 0080): `core` (núcleo para el servicio `:core`), `src-tauri` (interfaz), `vaults` (bóvedas del teléfono, compartido con iOS). |
| `apps/ios` | aplicación iOS | En desarrollo (ADR 0090): `core` (núcleo en un hilo de la aplicación y ABI C `hirzla.h`), interfaz SwiftUI. |
| `sdk/go` | cliente Go | Cliente para el agente gateway del bastión Hornn (miembro máquina), sin criptografía ni dependencias. |
| `fuzz/` | objetivos de `cargo-fuzz` | Fuera del espacio de trabajo. |
| `docs/` | especificaciones y ADR | Consulte [Especificaciones](specifications.md) y [Decisiones de arquitectura](adr.md). |
| `website/`, `brand/` | este sitio, la identidad visual | Consulte [Guía de estilo y vocabulario](charte.md). |

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones Android (`apps/mobile`) e iOS (`apps/ios`)
    no forman parte de ninguna versión publicada.

## Sentido de las dependencias { #sens-des-dependances }

Una flecha `A ← B` se lee «B depende de A».

```text
crypto ← vault ← access ← sync ← core ← apps/*
crypto ← audit ← apps/server
crypto ← keystore ← core
```

Reglas:

- `hirzla-crypto` no depende de ningún otro módulo del repositorio;
- `hirzla-access` reutiliza el CBOR canónico de `hirzla-vault` (ADR 0020);
- `hirzlad` (`apps/server`) depende de `access`, `audit`, `crypto`, `sync` y `vault`, pero **no**
  del núcleo: no tiene ningún medio para desellar un secreto;
- los clientes (`apps/cli`, `apps/desktop`, `apps/native-host`) pasan por `hirzla-core` y su API
  local.

## Procesos de un equipo { #processus-dun-poste }

| Proceso | Ve datos en claro | Se comunica con |
| --- | --- | --- |
| `hirzla-core`, uno por bóveda desbloqueada (16 como máximo, ADR 0085) | Sí, en memoria | Sus clientes locales; el servidor vinculado, durante una sincronización |
| Aplicación de escritorio: proceso Rust | El secreto solicitado, el tiempo necesario para copiarlo o mostrarlo | El núcleo |
| Aplicación de escritorio: vista web | Solo el secreto mostrado | Su proceso Rust, mediante comandos declarados |
| `hirzla` (CLI) | El secreto solicitado | El núcleo |
| `hirzla-native-host` | El secreto rellenado, para el origen verificado | El núcleo (perfil navegador) y la extensión |
| Extensión | El secreto rellenado en la página | El host nativo |

El núcleo se ejecuta en su propio proceso (ADR 0007). Se protege según el sistema: en Linux, sin
volcado de memoria ni rastreo por parte del mismo usuario, y con memoria bloqueada si el límite
lo permite; en macOS, rechazo del depurador; en Windows, una lista de control de acceso
restrictiva sobre el proceso. El detalle y las limitaciones están en
[Modelo de amenazas](../securite/modele-de-menace.md).

!!! note "En desarrollo"
    En iOS, el núcleo se ejecuta en un hilo de la aplicación y no en un proceso separado
    (ADR 0090). En Android, se ejecuta en un servicio `:core` separado (ADR 0080).

## Fronteras de confianza { #frontieres-de-confiance }

| Frontera | Protección |
| --- | --- |
| Cliente ↔ núcleo | Canal local: socket Unix en un directorio `0700` en Linux y macOS, tubería con nombre en Windows, nunca TCP. El núcleo verifica el usuario del par y, después, su ejecutable con el manifiesto de clientes firmado con la clave del editor (ADR 0015, 0042). Cada cliente verifica también el núcleo antes de enviarle nada (ADR 0055). |
| Extensión ↔ núcleo | Además: el host nativo recibe un perfil restringido. Sin listado de la bóveda, ninguna lectura fuera del origen exacto de la página, sin contraseña maestra (ADR 0026). |
| Equipo ↔ servidor | TLS 1.3 con intercambio de claves híbrido y, después, autenticación mediante las claves híbridas del servidor y del dispositivo, vinculada a la sesión. Todo contenido ya está cifrado de extremo a extremo antes de entrar en el canal (ADR 0003, 0032). |
| Administración del servidor | Puerto distinto, certificado de cliente obligatorio, herramienta `hirzlad admin` (ADR 0028, 0053). |
| Servidor ↔ sello | La clave raíz del servidor se reparte entre depositarios mediante Shamir; el servidor arranca sellado y espera un quórum de fragmentos. |
| Editor ↔ equipo | Manifiesto de clientes, paquetes de actualización y avisos de versión firmados con la clave híbrida del editor; ninguna comprobación de revocación en línea. La búsqueda de nuevas versiones de la aplicación está desactivada por defecto (ADR 0042, 0043, 0063, 0094). |

## Para saber más { #pour-aller-plus-loin }

- [`docs/architecture.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md)
  (en francés), el documento de arquitectura de referencia;
- [`docs/api-locale.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md) (en
  francés), el protocolo entre los clientes y el núcleo;
- [Servidor ciego y transparencia de claves](../securite/serveur-aveugle.md).

!!! warning "Limitación"
    `docs/architecture.md` también describe el objetivo completo del producto. Algunos elementos
    todavía no están programados: inicios de sesión señuelo, replicación de `hirzlad` en tres
    nodos, sello del servidor mediante HSM o TPM, transporte syslog TLS hacia un SIEM. Consulte
    [Estado de las funciones](../decouvrir/fonctions.md) antes de confiar en ellos.
