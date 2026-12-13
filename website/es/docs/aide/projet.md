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

### Próxima versión { #prochaine-version }

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0).

- **Licencia única AGPL-3.0-or-later**, acuerdo de contribución en versión 1.1 (ya vigente para
  el repositorio).
- **Extensión**: elección del casillero y de la carpeta al guardar un inicio de sesión o una llave
  de acceso; contraseña generada que se guarda y después se rellena en la página
  (**Enregistrer et remplir**, *Guardar y rellenar*); activación más fiable de las llaves de
  acceso.
- **Política de la organización** (ADR 0086): tipos de cuenta y reglas impuestas a los equipos,
  desde la línea de comandos (`hirzla organisation`) y en el servidor (casillero de política); la
  aplicación solo muestra por ahora los mensajes de rechazo.

### En desarrollo { #en-developpement }

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones Android e iOS existen en el repositorio,
    pero ninguna versión las incluye. Solo se instalan mediante un procedimiento para
    desarrolladores, y la aplicación Android todavía no tiene clave de firma de distribución
    (ADR 0083, propuesto).

### Aún no disponible { #pas-encore-disponible }

!!! warning "Aún no disponible"
    Especificado (ADR 0084, 0086, 0091, 0094…) pero todavía no programado, o todavía no
    fusionado.

- Actualización desde una fuente configurada (ADR 0094, en revisión, fuera de la rama de
  desarrollo).
- Pantallas « Organisation » (*Organización*) en la aplicación (ADR 0086).
- Aprobación de un segundo dispositivo antes de cada desellado (ADR 0084, propuesto).
- Salida del servidor al eliminar una bóveda (ADR 0091, parte B).
- Visualización e incorporación de archivos adjuntos en la aplicación.
- Escritura automática en macOS y en Wayland; escritura de un código TOTP (ADR 0072).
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
