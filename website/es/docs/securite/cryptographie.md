---
title: Criptografía poscuántica
description: "Criptografía de Hirzla 2.4.0: ML-KEM-1024 y ML-DSA-87 híbridos con P-384, AES-256-GCM, Argon2id, TLS SecP384r1MLKEM1024, y lo que sigue siendo clásico."
---

# Criptografía poscuántica

Esta página describe la criptografía que Hirzla 2.4.0 utiliza realmente: cada primitiva, su uso,
su biblioteca y sus limitaciones. En resumen: todo establecimiento de claves y toda firma que
protegen datos de Hirzla son **híbridos**, una primitiva clásica (P-384) y una primitiva
poscuántica normalizada (ML-KEM-1024, FIPS 203; ML-DSA-87, FIPS 204), y hay que romper ambas para
atacar. Algunos mecanismos impuestos por terceros siguen siendo clásicos; se enumeran más abajo.

El equipo no escribe ningún algoritmo: Hirzla ensambla primitivas de bibliotecas existentes. La
especificación completa está en
[`docs/crypto.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (en francés).

## Suite V1 { #suite-v1 }

Todos los objetos cifrados o firmados llevan el identificador de suite `0x0001` (suite V1). Salvo
que se indique lo contrario, las primitivas proceden de **AWS-LC**, a través de la biblioteca Rust
`aws-lc-rs` 1.19.

| Función | Primitiva | Uso en Hirzla | Biblioteca | Referencia |
| --- | --- | --- | --- | --- |
| Establecimiento de claves | ECDH P-384 + ML-KEM-1024, combinados con HKDF-SHA-512 | Sobre de las claves de casillero para cada dispositivo, exportación de casillero, correo de aprobaciones | `aws-lc-rs` | FIPS 203, SP 800-56A |
| Firma | ECDSA P-384 (SHA-384) + ML-DSA-87 (variante pura, contexto vacío, firma aleatorizada) | Operaciones, certificados de dispositivo, concesiones de rol, cabezas del registro, manifiesto de clientes, paquetes de actualización, fragmentos de recuperación | `aws-lc-rs` | FIPS 204, FIPS 186-5 |
| Cifrado autenticado | AES-256-GCM, nonce de 96 bits generado por la biblioteca, datos asociados obligatorios | Cada versión de secreto, sellado de la bóveda local | `aws-lc-rs` | SP 800-38D |
| Envoltura de claves | AES-256-KW con relleno | Clave de datos bajo la clave de casillero, clave del dispositivo bajo cada método de desbloqueo | `aws-lc-rs` | RFC 5649 |
| Derivación | HKDF-SHA-512, sal obligatoria, contexto tipado (`hirzla/v1/…`) | Todas las claves derivadas | `aws-lc-rs` | RFC 5869 |
| Hash | SHA-384, SHA-512; SHA3-256 | Registro de transparencia y huellas; cadena del registro de auditoría | `aws-lc-rs` | FIPS 180-4, FIPS 202 |
| Contraseña | Argon2id v1.3 | Contraseña maestra, contraseña de exportación de casillero | RustCrypto `argon2` 0.6 | RFC 9106 |
| Reparto de secreto | Shamir sobre GF(2^8), fragmentos con firma híbrida | Kit de recuperación, sello de `hirzlad` | `vsss-rs` 6.0.1 | (sin norma) |
| Comparación en tiempo constante | `verify_slices_are_equal` | Etiquetas, huellas, valores secretos | `aws-lc-rs` | |

Cada firma va precedida de una etiqueta de dominio (una por función de clave): una firma generada
para un uso no puede reutilizarse para otro. Quien llama nunca proporciona el nonce. Un error de
descifrado no indica por qué ha fallado.

!!! note "SLH-DSA"
    La especificación prevé SLH-DSA-SHA2-256s (FIPS 205) **como complemento** de la firma híbrida
    para las raíces y las versiones. `aws-lc-rs` 1.19 no lo ofrece: hoy no se utiliza.

## El combinador híbrido { #le-combinateur-hybride }

Los dos secretos compartidos se combinan así:

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

La salida es de 32 bytes. Los dos secretos, los dos textos cifrados y la clave pública del
destinatario entran en la derivación: recuperar la clave exige romper a la vez ECDH P-384 y
ML-KEM-1024.

En cuanto a la firma, las dos componentes se verifican **siempre**, y la firma solo se acepta si
ambas son válidas. Una firma ML-DSA-87 válida acompañada de una firma ECDSA falsa se rechaza, y
viceversa.

## Contraseña maestra: Argon2id { #mot-de-passe-maitre-argon2id }

| Parámetro | Valor |
| --- | --- |
| Límites aceptados | Memoria de 64 MiB a 4 GiB, de 3 a 64 pasadas, paralelismo de 1 a 16, sal de 32 bytes; todo valor fuera de límites se rechaza antes del cálculo |
| Calibración al crear la bóveda | Duración objetivo de aproximadamente 1 segundo en el equipo; memoria limitada a 1 GiB; paralelismo igual al número de núcleos, acotado entre 1 y 4. La calibración parte del mínimo, duplica la memoria y después añade pasadas |
| Preparación de la contraseña | Normalización Unicode NFC, borrado tras el uso |
| Freno a los intentos | 3 fallos libres y después una espera que se duplica con cada fallo, hasta 300 s |
| Exportación de casillero | Coste fijo: 256 MiB, 3 pasadas, paralelismo 4 |

Los parámetros elegidos se escriben en la cabecera de la bóveda y se reutilizan en cada apertura.
No sustituyen a una contraseña robusta (véase
[Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md)).

## Jerarquía de claves { #hierarchie-des-cles }

1. **Clave del dispositivo** (`DeviceKey`): 32 bytes aleatorios, propios de un archivo de bóveda.
   Cada método de desbloqueo la envuelve por separado (contraseña, kit de recuperación, llave
   FIDO2, Windows Hello, Touch ID). Una clave derivada de ella sella todo el contenido local de
   la bóveda.
2. **Clave de miembro**: par de firma híbrido. Solo firma los certificados y las revocaciones de
   dispositivo, y el perfil del miembro.
3. **Pares del dispositivo**: un par de intercambio (ML-KEM-1024 + P-384) y un par de firma
   (ML-DSA-87 + P-384), certificados por la clave de miembro y sellados en la bóveda.
4. **Clave de casillero**: una por casillero y por época. Se envuelve en híbrido para cada
   dispositivo no revocado de cada lector. Cambia cuando se retira a un miembro o un dispositivo.
5. **Clave de datos**: una por versión de secreto, envuelta en AES-KW bajo la clave de casillero.
6. **Del lado del servidor**: una clave raíz AES-256, repartida por Shamir entre `t` depositarios
   de entre `n`, protege una clave de almacenamiento (segundo sellado de cada registro) y la
   clave de firma del servidor.

Los datos asociados de cada cifrado vinculan el casillero, el identificador del bloque, el autor,
su rango y la época: un bloque desplazado o reproducido no se descifra.

!!! warning "Limitación"
    Sin [bóveda vinculada al equipo](#coffre-lie-au-poste), la clave del dispositivo **no** la
    custodia un chip: la contraseña maestra por sí sola abre una copia del archivo en cualquier
    máquina. La protección de una bóveda copiada depende entonces de Argon2id y de la robustez de
    la contraseña. Una llave FIDO2 inscrita también abre una copia en otro lugar (es
    intencionado), con la llave física y su PIN.

### Bóveda vinculada al equipo { #coffre-lie-au-poste }

Desde la 2.1.0, una bóveda puede vincularse al equipo (método de tipo 8): la clave de desbloqueo
depende a la vez de Argon2id y de un material custodiado por la Secure Enclave. La contraseña por
sí sola ya no abre una copia del archivo en otro lugar, y el kit de recuperación pasa a ser el
único recurso si el equipo desaparece. La bóveda pasa entonces al formato 4.

!!! warning "Limitación"
    La bóveda vinculada al equipo solo está disponible en macOS (Mac con chip de Apple, única
    arquitectura Mac publicada), y solo desde la línea de comandos (`hirzla methods bind`). Ni en
    Windows ni en Linux.

## El canal TLS entre el equipo y el servidor { #le-canal-tls-entre-le-poste-et-le-serveur }

| Parámetro | Valor |
| --- | --- |
| Biblioteca | `rustls` 0.23 con el proveedor AWS-LC |
| Versión | Solo TLS 1.3 (sin TLS 1.2) |
| Intercambio de claves | `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) en primer lugar; `X25519MLKEM768` (X25519 + ML-KEM-768) todavía aceptado; ningún grupo clásico por sí solo |
| Certificado del servidor | Firma **clásica**, emitida por la autoridad de certificación del sitio |
| Autenticación real | Clave híbrida del servidor, fijada al vincularse; firmas híbridas del servidor y del dispositivo vinculadas a la sesión TLS mediante el exportador `EXPORTER-hirzla-v1-auth` |

**Desde la versión 2.4.0**, un equipo y un servidor actualizados negocian P-384 + ML-KEM-1024
(`SecP384r1MLKEM1024`), el perfil de la suite de Hirzla. El grupo `X25519MLKEM768`, el único
disponible hasta la versión 2.3.0, sigue aceptándose para los equipos y servidores que aún no están
actualizados: una conexión con uno de ellos usa ML-KEM-768 (categoría 3 del NIST). En ambos casos,
el contenido que atraviesa este canal ya está cifrado de extremo a extremo con ML-KEM-1024 híbrido.
El canal solo protege los metadatos.

## Lo que no es poscuántico { #ce-qui-nest-pas-post-quantique }

| Mecanismo | Algoritmo | Por qué | Consecuencia |
| --- | --- | --- | --- |
| Desbloqueo con Windows Hello | Firma RSA 2048 | Único mecanismo que ofrece el sistema | Un adversario que haya leído la clave pública durante una sesión abierta, y que disponga de un ordenador cuántico, podrá abrir una copia de la bóveda tomada ese día. **Desactivado por defecto**; se rechaza añadirlo sin aceptar expresamente el riesgo |
| Desbloqueo con Touch ID | ECDH P-256 con la Secure Enclave | Único mecanismo que ofrece el sistema | Mismo riesgo, mismo ajuste por defecto |
| Llaves de acceso (passkeys) | ES256 (ECDSA P-256) o Ed25519 | Impuesto por WebAuthn y el sitio | Un adversario cuántico obtendría acceso al sitio, no a la bóveda. Función desactivada por defecto en la extensión |
| Códigos TOTP | HMAC-SHA-1, SHA-256 o SHA-512 | Impuesto por el sitio (RFC 6238) | Simétrico: sin riesgo cuántico apreciable para la bóveda |
| Certificado TLS del servidor | Firma de la autoridad del sitio | Ecosistema TLS | Compensado por las firmas híbridas vinculadas a la sesión |
| Importación de KeePass | AES, ChaCha20, Salsa20, HMAC-SHA-256 | Formato de KeePass | Solo sirve para leer una base de KeePass, nunca para sellar una bóveda de Hirzla |

El desbloqueo con llave FIDO2 (`hmac-secret`) es simétrico y no tiene el riesgo de Windows Hello
y Touch ID. Véase [Bloquear y desbloquear](../utiliser/deverrouillage.md).

!!! note "Bóveda, exportación y copias de seguridad: simétricas"
    El archivo de la bóveda, una exportación de casillero y una copia de seguridad no contienen
    ninguna clave pública: están protegidos por AES-256 y Argon2id. Un algoritmo simétrico con
    clave de 256 bits se considera robusto frente a un ordenador cuántico. Su resistencia no
    procede, por tanto, del esquema híbrido, sino de la longitud de la clave y de la robustez de
    la contraseña.

## Bibliotecas y estado de su evaluación { #bibliotheques-et-etat-de-leur-evaluation }

| Biblioteca | Función | Estado |
| --- | --- | --- |
| AWS-LC (`aws-lc-rs` 1.19) | Todas las primitivas salvo Argon2id y Shamir | Compilada **sin** su modo FIPS. AWS-LC dispone de un módulo validado FIPS 140-3, pero Hirzla no usa esa variante: no puede invocarse esa validación |
| RustCrypto `argon2` 0.6 | Argon2id | **Ninguna auditoría publicada**. Cubierta por el vector de la RFC 9106 y una prueba cruzada con la implementación de referencia en C |
| `vsss-rs` 6.0.1 | Reparto de Shamir | **Ninguna auditoría publicada** (no es una biblioteca de RustCrypto). Cubierta por pruebas de propiedades, una prueba de χ² y una prueba de tiempo constante de tipo dudect; fragmentos autenticados con firma híbrida |
| `rustls` 0.23 | TLS 1.3 | Proveedor AWS-LC |

Todas las versiones están fijadas en `Cargo.lock` y controladas por `cargo deny`.

## Agilidad { #agilite }

Todo objeto cifrado o firmado lleva su identificador de suite en dos bytes. Una suite puede
prohibirse para escritura sin dejar de ser legible, el tiempo necesario para volver a cifrar los
datos en segundo plano. Si una de las primitivas de la suite V1 se rompiera, la otra mitad del
esquema híbrido seguiría protegiendo los datos durante el paso a una nueva suite.

Por qué esta elección hoy: [Por qué lo poscuántico ahora](../guides/post-quantique.md).
