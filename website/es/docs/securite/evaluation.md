---
title: Pruebas, revisión y evaluación
description: "Seguridad del gestor de contraseñas Hirzla: vectores del NIST, pruebas cruzadas, fuzzing, revisión interna y estado de la evaluación CSPN (aplazada)."
---

# Pruebas, revisión y evaluación

Esta página indica lo que se ha hecho para verificar la seguridad de Hirzla y lo que no. En
resumen: las primitivas se prueban con vectores oficiales y frente a una segunda implementación,
los decodificadores se someten a fuzzing y el código ha sido objeto de una revisión de seguridad
**interna**. No se ha realizado ninguna auditoría externa, y la evaluación CSPN está aplazada.

Diseñado según las recomendaciones de la ANSSI (la agencia nacional de ciberseguridad de
Francia). Hasta la fecha no ha obtenido ninguna certificación ni cualificación.

## Vectores de prueba oficiales { #vecteurs-de-test-officiels }

La carpeta `crates/hirzla-crypto/tests/vectors/` contiene 19 archivos de vectores:

| Primitiva | Origen de los vectores |
| --- | --- |
| ML-KEM-1024: generación, encapsulación, desencapsulación, control de las claves `ek` y `dk` | NIST ACVP |
| ML-DSA-87: generación, verificación, firma | NIST ACVP |
| AES-256-GCM (cifrado, descifrado) | NIST CAVP |
| AES-256-KWP (envoltura, desenvoltura) | NIST CAVP |
| ECDH P-384; ECDSA P-384 (verificación, pares de claves) | NIST CAVP |
| HKDF-SHA-512 | Wycheproof (el NIST no publica vectores para HKDF por sí solo) |
| Argon2id | RFC 9106 |
| Combinador híbrido, derivaciones propias de Hirzla | Vectores fijados del proyecto (`hybrid-kem-v1.txt`, `hirzla-kdf-v1.txt`, este último recalculado por una implementación independiente) |

Otras pruebas usan los vectores de las RFC 6238 y 4226 (TOTP), de la RFC 8032 (Ed25519, llaves de
acceso) y, para la importación de KeePass, de las RFC 8439 y 4231, de SP 800-38A, de FIPS 197 y
de eSTREAM.

!!! note "Shamir"
    No existe ningún vector oficial para el reparto de Shamir. Está cubierto por pruebas de
    propiedades, una prueba estadística de χ² y una prueba de tiempo constante de tipo dudect.

## Pruebas cruzadas { #tests-croises }

Solo como dependencias de prueba, los resultados de AWS-LC se comparan con los de una segunda
implementación, en ambos sentidos:

- RustCrypto `ml-kem`, `ml-dsa`, `p384`, `aes-gcm`, `aes-kw` y `hkdf`;
- Argon2id frente a la implementación de referencia en C (`argon2-kdf`), en Linux y macOS.

## Fuzzing { #fuzzing }

17 objetivos de fuzzing cubren los decodificadores que leen datos externos:

| Ámbito | Objetivos |
| --- | --- |
| Bóveda y casilleros | `decode_header`, `decode_locker_body`, `decode_secret_body`, `decode_locker_export`, `decode_recovery_share` |
| Sincronización y servidor | `decode_operation`, `decode_sync_message`, `decode_server_annex`, `decode_keylog`, `decode_hornn_grant` |
| Canal local | `decode_local_request`, `parse_native_json` |
| Entrega y auditoría | `decode_release`, `decode_audit_log` |
| Importación | `parse_csv`, `read_kdbx`, `read_kdbx_payload` |

!!! warning "Limitación"
    Cada objetivo se ejecuta durante 60 segundos, en una tarea de integración **informativa** (un
    fallo no bloquea), lanzada en cada envío a `main` y una vez por semana. No hay ningún objetivo
    para el contenedor SQLite de una bóveda proporcionada por un tercero.

## Políticas verificadas por pruebas { #politiques-verifiees-par-des-tests }

- `unsafe` prohibido fuera del módulo de acceso al hardware (`hirzla-keystore`) y de algunos
  puntos de entrada móviles enumerados: prueba `unsafe_policy.rs`.
- Ningún tipo que contenga un secreto puede mostrarse en `Debug`: prueba `debug_policy.rs`.
- `unwrap` y `expect` prohibidos fuera de las pruebas (regla del analizador `clippy`).
- Dependencias fijadas en `Cargo.lock`; licencias, orígenes y avisos de seguridad controlados por
  `cargo deny` (un aviso ignorado, RUSTSEC-2024-0370, que afecta a `proc-macro-error`, una
  dependencia de compilación sin mantenimiento).

## Revisión de seguridad interna { #revue-de-securite-interne }

La [revisión interna](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md)
(en francés) la realiza el propio proyecto. **No es una auditoría externa.**

### Pasada del 2026-11-15 (todo el código) { #passe-du-2026-11-15-ensemble-du-code }

| Hallazgo | Gravedad | Estado |
| --- | --- | --- |
| C1 a C4 (metadatos en un `Debug`, archivo y dependencia huérfanos) | Baja, información | Corregidos |
| R1: sin tope de conexiones antes de la autenticación en `hirzlad` | Media | Resuelto |
| R2: bucle de aceptación sin pausa en caso de error | Baja | Resuelto |
| R3: memoria del núcleo no bloqueada en un equipo Linux corriente | Media | Resuelto, **con riesgo residual** (advertencia, ajuste que debe hacer el administrador) |
| R4: prototipo TPM enlazado al núcleo sin usarse | Baja | Resuelto |
| R5: biblioteca de tiempo constante distinta de la indicada en las consignas | Información | Sin cambios (misma garantía) |
| R6: riesgo de fuga por `Debug` de los campos secretos | Baja | Resuelto |
| R7: huellas públicas comparadas sin tiempo constante | Información | Sin cambios (ningún secreto) |
| R8: resolución DNS del nombre del servidor visible en la red | Información | Sin cambios (use una dirección IP en una red sensible) |
| R9: clientes que no verificaban la firma del núcleo | Información | Resuelto (versiones publicadas) |
| R10: esquema de dependencias inexacto en las consignas | Información | Sin cambios |
| R11: sin objetivo de fuzzing para SQLite | Baja | Sin cambios |

### Pasada del 2026-12-02 (servidor `hirzlad`) { #passe-du-2026-12-02-serveur-hirzlad }

| Hallazgo | Gravedad | Estado |
| --- | --- | --- |
| R12: fragmentos de archivos adjuntos sin cuota | Alta | Resuelto en la 2.2.0 (4 GiB por casillero) |
| R13: fragmentos nunca retirados del servidor | Media | **Abierto** (crecimiento acotado por la cuota de R12) |
| R14: tramas de 16 MiB leídas antes de la autenticación | Media | Resuelto en la 2.2.0 |
| R15: dos servidores posibles sobre el mismo directorio de datos | Media | Resuelto en la 2.2.0 |
| R16: parada inmediata con `SIGTERM`, sin evento de auditoría | Baja | **Abierto** (no se pierde ninguna escritura confirmada) |
| R17: decodificación CBOR sin presupuesto de elementos | Alta | Resuelto en la 2.2.0 |
| R18: cola de eventos sin límite mientras está sellado | Media | Resuelto en la 2.2.0 |
| R19: operación decodificada sin presupuesto antes del control de acceso | Media | Resuelto en la 2.2.0 |
| R20: contenido desellado decodificado sin presupuesto por los dispositivos | Baja a media | **Abierto**: un miembro que puede escribir en un casillero puede hacer que los dispositivos de ese casillero consuman memoria |

## Evaluación CSPN { #evaluation-cspn }

!!! warning "Limitación"
    Hirzla **no ha obtenido ninguna certificación ni cualificación**. La evaluación CSPN prevista
    está **aplazada** (decisión del 2026-11-15). La categoría, la plataforma de referencia y la
    versión que se evaluará no están fijadas.

- El perímetro recomendado se describe en el
  [ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md)
  (en francés), en estado **propuesto** (aún no decidido): equipo y servidor en Linux x86-64
  (Debian 12 o Ubuntu 24.04), desbloqueo solo con contraseña y kit de recuperación (sin Windows
  Hello, Touch ID ni FIDO2), sin llaves de acceso, TLS `X25519MLKEM768` declarado como
  desviación, servidor de nodo único con sello por quórum, sin HSM ni syslog TLS; la aplicación y
  la extensión quedan fuera del perímetro, salvo el canal local, el perfil de navegador y la
  verificación del origen.
- Se han preparado una [meta de seguridad](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
  (en francés) y un expediente de evaluación (`docs/evaluation/`: guía de administración,
  interfaces, dependencias, revisión). La meta de seguridad data del 2026-11-15 y va por detrás
  del código.
- El [plan de pruebas manuales v1](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md)
  (en francés) cuenta con 93 casos. **Ninguno se ha ejecutado formalmente** (ninguna casilla
  marcada), aunque se publican versiones desde la 1.0.0.

## Auditorías externas { #audits-tiers }

**No se ha realizado ninguna auditoría de Hirzla por parte de un tercero.** Algunas dependencias
tienen su propio historial: AWS-LC dispone de un módulo validado FIPS 140-3, que Hirzla no usa
(compilación sin el modo FIPS); `chacha20`, usado solo para la importación de KeePass, está
cubierto por una auditoría de NCC Group (2020). `argon2` y `vsss-rs` no tienen ninguna auditoría
publicada.

Si desea contribuir a la evaluación o comunicar un problema:
[Comunicar una vulnerabilidad](signaler.md).
