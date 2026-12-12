---
title: Especificaciones
description: "Especificaciones de Hirzla en GitHub: formato de la bóveda, protocolo de sincronización, API local, criptografía poscuántica, objetivo de seguridad."
---

# Especificaciones

Esta página remite a las especificaciones de Hirzla, que se encuentran en la carpeta
[`docs/`](https://github.com/Phdhebde/Hirzla/tree/main/docs) del repositorio, e indica para qué
sirve cada una. Están en francés. El formato de la bóveda y el protocolo se redactan antes de
programarse; un cambio de formato pasa por un ADR y un número de versión.

!!! warning "Limitación"
    Algunos documentos datan del 15 de noviembre de 2026 y están desfasados respecto al código en
    algunos puntos (desbloqueo por hardware, congelación, cuarentena, aprobaciones, distribuidos
    desde entonces), o describen el objetivo completo del producto en lugar de lo existente. En
    caso de discrepancia, el código es el que da fe. El
    [estado de las funciones](../decouvrir/fonctions.md) indica lo que se ha distribuido.

## Formatos y protocolos { #formats-et-protocoles }

| Documento | Contenido |
| --- | --- |
| [Formato de la bóveda](https://github.com/Phdhebde/Hirzla/blob/main/docs/format.md) | El archivo `.hirzla`: encabezado, métodos de desbloqueo, jerarquía de claves, casilleros, secretos, carpetas, operaciones, codificación CBOR canónica, límites. `FORMAT_VERSION` vale 3 para una bóveda nueva y 4 para una bóveda vinculada al equipo. |
| [Protocolo de sincronización](https://github.com/Phdhebde/Hirzla/blob/main/docs/sync-protocol.md) | Mensajes entre el equipo y `hirzlad`, autenticación vinculada a la sesión TLS, fusión determinista, compactación, revocación, inscripción de un dispositivo. |
| [API local del núcleo](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md) | El canal entre los clientes (aplicación, CLI, host nativo) y `hirzla-core`: tramas, operaciones, códigos de error, perfiles. El número del encabezado del documento no es el de la última versión de la API: cada sección indica la versión que la introdujo. |
| [Registro de transparencia](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) | El registro de claves públicas en el que solo se añaden entradas: árbol de Merkle, cabezas firmadas, pruebas, lo que verifica cada equipo y las alertas que emite. |
| [Eventos de auditoría](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) | Catálogo de los eventos del registro, codificación, cadena de hash, puntos de control firmados, verificación sin conexión, formatos de exportación (JSON, CEF, syslog). |
| [Integración con Hornn](https://github.com/Phdhebde/Hirzla/blob/main/docs/integration-hornn.md) | Cómo el agente del bastión Hornn utiliza un secreto sin que el usuario lo vea: miembro máquina, autorización de sesión firmada. |

## Seguridad { #securite }

| Documento | Contenido |
| --- | --- |
| [Criptografía](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) | Suite híbrida V1 (P-384 con ML-KEM-1024, P-384 con ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id), combinador híbrido, separación de dominios, jerarquía de claves. |
| [Modelo de amenazas](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md) | Activos, atacantes, qué está protegido y qué no. Resumen público: [Modelo de amenazas y limitaciones](../securite/modele-de-menace.md). |
| [Objetivo de seguridad](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) | Borrador v2 del documento de entrada de una evaluación CSPN: alcance, hipótesis, amenazas, funciones de seguridad. Hirzla no está certificado ni cualificado. |
| [Roles y derechos](https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md) | Los seis roles, los tres niveles (organización, casillero, secreto), los grupos y su traducción en claves y firmas. |
| [Arquitectura](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md) | Componentes, flujos y fronteras de confianza. Resumen: [Arquitectura del código](architecture.md). |

## Evaluación { #evaluation }

La carpeta [`docs/evaluation/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/evaluation)
prepara una posible evaluación CSPN. No equivale a una certificación ni a una auditoría.

| Documento | Contenido |
| --- | --- |
| [Guía de instalación y uso seguros](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/guide-agd.md) | Configuración prevista para la evaluación en Linux x86-64: instalación, servidor, explotación. |
| [Interfaces que se deben probar](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/interfaces.md) | Todas las superficies por las que entra un dato externo, con sus límites, el código que las decodifica y el objetivo de fuzzing asociado. |
| [Dependencias de terceros](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/dependances.md) | Inventario de las dependencias fijadas y de su estado. |
| [Revisión interna](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md) | Revisiones de seguridad realizadas por el propio proyecto (noviembre y diciembre de 2026). No es una auditoría externa. |
| [Plan de pruebas manuales](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md) | Casos que se deben ejecutar en máquinas reales antes de una versión. |

Consulte también [Pruebas, revisión y evaluación](../securite/evaluation.md).

## Distribución y hardware { #livraison-et-materiel }

| Documento | Contenido |
| --- | --- |
| [Distribución](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) | Producción, firma y publicación de los instaladores; compilación reproducible; manifiesto de clientes. Algunas secciones describen planes no realizados (AppImage, repositorios de paquetes firmados). |
| [Guía del editor](https://github.com/Phdhebde/Hirzla/blob/main/docs/guide-signature.md) | Lo que hace el propio editor para firmar y publicar una versión. |
| [Prototipos de custodia por hardware](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md) | Resultados y pruebas manuales para TPM, Secure Enclave, Windows Hello, FIDO2. |
| [Instalar en un teléfono](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md) | Procedimiento para desarrolladores para Android e iOS. |
| [Clave del editor](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) | Clave pública híbrida del editor, en hexadecimal. Su huella figura en `SECURITY.md`. |

## Referencia { #reference }

| Documento | Contenido |
| --- | --- |
| [Glosario](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) | Los términos fijados en francés y su nombre en el código. Versión pública: [Glosario](../aide/glossaire.md). |
| [Decisiones de arquitectura](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) | Un archivo por decisión. Tabla: [Decisiones de arquitectura](adr.md). |
| [Notas de la versión](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Cambios y limitaciones conocidas de cada versión. |

Los documentos `docs/installation.md`, `docs/feuille-de-route.md` y `docs/PROMPTS.md` son
históricos o están desactualizados en varios puntos; este sitio los sustituye en lo relativo a la
instalación y el uso.
