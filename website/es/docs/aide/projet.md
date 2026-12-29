---
title: El proyecto Hirzla
description: "El proyecto Hirzla, gestor de contraseñas poscuántico de código abierto: editor, contacto, enlaces, evaluación y una hoja de ruta honesta."
---

# El proyecto Hirzla

Hirzla es una bóveda de contraseñas poscuántica, libre (AGPL-3.0-or-later) y gratuita, para
Windows, macOS y Linux. La desarrolla un editor independiente en Francia y forma parte de la gama
Hornn, un bastión de administración (PAM). Esta página explica quién está detrás del proyecto,
cómo contactar con él, en qué punto está su evaluación y qué está en curso.

Presentación del producto: [hirzla.fr](https://hirzla.fr/es/).

## Quién desarrolla Hirzla { #qui-developpe-hirzla }

- **Editor y titular de los derechos**: Max, editor a título personal (consulte
  [`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE)).
- **Mantenedor del repositorio**: la cuenta de GitHub `Phdhebde`, que decide sobre las cuestiones
  de arquitectura y fusiona las contribuciones.

## Contacto { #contact }

| Asunto | Dónde |
| --- | --- |
| Pregunta general, prensa, colaboración, licencia | contact@hirzla.fr |
| Error, idea de mejora | [Incidencias de GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) |
| Vulnerabilidad de seguridad | [Aviso privado de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new), o contact@hirzla.fr con «Sécurité» en el asunto. Consulte [Informar de una vulnerabilidad](../securite/signaler.md). |
| Comportamiento contrario al código de conducta | contact@hirzla.fr, en privado |

## Enlaces { #liens }

| Enlace | Contenido |
| --- | --- |
| [hirzla.fr](https://hirzla.fr/es/) | Presentación del producto |
| [docs.hirzla.fr](https://docs.hirzla.fr/es/) | Esta documentación |
| [Repositorio de GitHub](https://github.com/Phdhebde/Hirzla) | Código fuente, especificaciones, decisiones de arquitectura |
| [Última versión](https://github.com/Phdhebde/Hirzla/releases/latest) | Instaladores y archivos de verificación |
| [Notas de la versión](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Cambios y limitaciones conocidas de cada versión |
| [Especificaciones](../contribuer/specifications.md) | Formato, protocolo, criptografía, objetivo de seguridad |

## Versiones publicadas { #versions-publiees }

| Versión | Fecha | Aspectos destacados |
| --- | --- | --- |
| 1.0.0 | 2026-11-17 | Primera versión: modos Self y Servidor, extensión, CLI, `hirzlad`, conexiones SSH y RDP |
| 1.1.0 a 1.1.2 | 2026-11-18 y 19 | Windows Hello, Touch ID, llaves FIDO2, códigos TOTP, carpetas, exportación cifrada de un casillero |
| 1.2.0 | 2026-11-24 | Llaves de acceso (passkeys), direcciones y etiquetas modificables |
| 2.1.0 | 2026-12-01 | Varias bóvedas por dispositivo, primeros pasos en cuatro etapas, sus dispositivos y borrado por revocación, bóveda vinculada al equipo (macOS) |
| 2.2.0 | 2026-12-03 | Eliminación de una bóveda, límites de recursos de `hirzlad` |
| 2.3.0 | 2026-12-13 | Interfaz en cinco idiomas, actualización desde la aplicación, casillero de política de la organización |
| 2.5.0 | 2026-12-24 | Pantalla «Organización», TLS con P-384 + ML-KEM-1024, rotación del registro de auditoría, contraseña maestra de 12 caracteres como mínimo |
| 2.6.0 | 2026-12-28 | Nueva presentación del escritorio, varios usuarios por secreto, perfiles, traslado entre casilleros, búsqueda rápida |
| 2.6.1 | 2026-12-29 | Desbloqueo más rápido de las bóvedas con casilleros compartidos, atajos de teclado de la extensión, propuesta de guardar una contraseña escrita |

La 2.4.0 no se publicó por separado: la 2.5.0 la contiene.
La versión 2.0.0 nunca se publicó: sus novedades llegaron con la 2.1.0. El detalle versión por
versión figura en [Estado de las funciones](../decouvrir/fonctions.md).

## Evaluación y certificación { #evaluation-et-certification }

Hirzla está diseñado según las recomendaciones de la ANSSI (la agencia nacional de
ciberseguridad de Francia). A día de hoy **no está certificado ni cualificado**, y **no se ha
realizado ninguna auditoría por parte de un tercero independiente**. El proyecto aspira a una
Certificación de seguridad de primer nivel (CSPN) y, después, a una cualificación: el expediente
está en preparación (objetivo de seguridad en borrador, guía de instalación segura, inventario de
interfaces, revisión interna), pero la evaluación se ha aplazado y su alcance
([ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md),
en francés) todavía no está decidido. Consulte
[Pruebas, revisión y evaluación](../securite/evaluation.md).

## Hoja de ruta { #feuille-de-route }

Esta lista indica con honestidad qué avanza y qué no está disponible. No incluye fechas: no se
promete nada.

### En desarrollo { #en-developpement }

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones Android e iOS existen en el repositorio,
    pero ninguna versión las incluye. Solo se instalan mediante un procedimiento para
    desarrolladores, y la aplicación Android todavía no tiene clave de firma de distribución
    (ADR 0083, propuesto).

### Aún no disponible { #pas-encore-disponible }

!!! warning "Aún no disponible"
    Especificado (ADR 0084, 0086, 0091…) pero todavía no programado, o todavía no
    fusionado.

- Aprobación de un segundo dispositivo antes de cada desellado (ADR 0084, aceptado, aún no programado).
- Salida del servidor al eliminar una bóveda (ADR 0091, parte B).
- Visualización e incorporación de archivos adjuntos en la aplicación.
- Escritura automática en Wayland; escritura de un código TOTP (ADR 0072).
- Desbloqueo mediante el chip TPM (prototipo fuera de las versiones publicadas, ADR 0052).
- Inicios de sesión señuelo que señalan un robo.
- En el servidor: replicación en tres nodos (ADR 0029), sello mediante HSM o TPM, envío del
  registro a un SIEM por syslog TLS (ADR 0022), parada limpia con `SIGTERM` (ADR 0093).
- Instaladores firmados: Authenticode para Windows (SignPath, no activo), firma de Apple para
  macOS (ninguna), extensión en las tiendas de los navegadores.

Las limitaciones conocidas de cada versión figuran en las
[notas de la versión](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) y en
[Modelo de amenazas y limitaciones](../securite/modele-de-menace.md).

## Contribuir { #contribuer }

El código está abierto a contribuciones: consulte [Contribuir](../contribuer/index.md) y
[Licencia](licence.md).
