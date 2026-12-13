---
title: Licencia AGPL-3.0-or-later
description: "Licencia de Hirzla: solo AGPL-3.0-or-later, qué permite, desplegar hirzlad en la empresa sin trámites, historial Apache-2.0 y acuerdo (CLA)."
---

# Licencia AGPL-3.0-or-later

!!! note "Traducción informativa"
    Esta traducción se ofrece solo a título informativo. La versión francesa de esta página es la
    que da fe: [Licence AGPL-3.0-or-later](https://docs.hirzla.fr/aide/licence/).

Hirzla es software libre distribuido bajo la **GNU Affero General Public License, versión 3 o
posterior** (`AGPL-3.0-or-later`). Es su única licencia desde el 12 de diciembre de 2026
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md),
en francés), la misma para todos, de forma gratuita. Puede utilizarlo, estudiarlo, modificarlo y
redistribuirlo, a título personal o profesional.

!!! note "No es asesoramiento jurídico"
    Esta página resume la licencia para ayudarle. No sustituye al texto de la
    [licencia](https://github.com/Phdhebde/Hirzla/blob/main/LICENSE) ni a
    [`LICENSING.md`](https://github.com/Phdhebde/Hirzla/blob/main/LICENSING.md). En caso de duda,
    consulte con su servicio jurídico.

## Qué permite y qué exige la AGPL { #ce-que-lagpl-permet-et-demande }

| Usted | Lo que exige la licencia |
| --- | --- |
| Utiliza Hirzla, a título individual o en la empresa, sin modificarlo | Nada. |
| Estudia el código o lo compila | Nada. |
| **Distribuye** Hirzla, modificado o no (instalador, imagen, appliance) | Proporcionar el código fuente correspondiente bajo la misma licencia, con los avisos de `LICENSE` y `NOTICE`. |
| **Modifica** Hirzla y permite que otros usuarios lo utilicen **a través de una red** | Ofrecerles el código fuente de su versión modificada (artículo 13 de la AGPL). Es lo que distingue la AGPL de la GPL. |

## Desplegar `hirzlad` en su organización { #deployer-hirzlad-dans-votre-organisation }

Es el caso más frecuente: usted instala el servidor `hirzlad` y los equipos Hirzla para sus
equipos de trabajo, en su propia infraestructura.

- **Versión no modificada** (archivos publicados, o compilados desde el repositorio sin cambios):
  ningún trámite. El artículo 13 solo se aplica a las versiones modificadas, y el código fuente
  sigue disponible en el repositorio público.
- **Configuración** (opciones de `hirzlad`, roles, política de la organización): no es una
  modificación del programa.
- **Versión modificada utilizada solo por sus empleados**: sus usuarios interactúan con
  `hirzlad` a través de la red; ofrézcales el código fuente de su versión (basta con un
  repositorio interno).
- **Versión modificada ofrecida a terceros** (clientes, filiales independientes, público):
  publique el código fuente de su versión bajo la AGPL.

## Precio { #prix }

Hirzla es gratuito, sin suscripción ni versión de pago. La oferta de licencia comercial que
existía como opción se ha retirado; no se ofrece ninguna otra licencia. El editor puede ofrecer
servicios (alojamiento, soporte, integración), que no cambian en nada la licencia del software.

## Marca { #marque }

La licencia no otorga ningún derecho sobre el nombre «Hirzla», su logotipo ni la identidad
gráfica de la carpeta `brand/` (la AGPL lo permite, artículo 7 e). Una versión derivada
distribuida por un tercero lleva otro nombre, salvo acuerdo con el editor.

## Historial { #historique }

| Periodo | Licencia | Lo que queda de ella |
| --- | --- | --- |
| Hasta el 2026-11-15 | ninguna licencia publicada | No aplica. |
| Del 2026-11-15 al 2026-11-17 | Apache-2.0 ([ADR 0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md), en francés) | Los commits publicados antes del 2026-11-17 siguen disponibles bajo Apache-2.0 para quien los haya obtenido. |
| Del 2026-11-17 al 2026-12-12 | AGPL, con una licencia comercial opcional del autor ([ADR 0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md), en francés) | Las versiones 1.0.0 a 2.2.0 siguen bajo la AGPL. La opción comercial se ha retirado. |
| Desde el 2026-12-12 | Solo AGPL-3.0-or-later ([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), en francés) | Licencia actual. |

El motivo del paso a la AGPL como licencia única: obtener una firma Authenticode gratuita de los
instaladores de Windows a través de la SignPath Foundation, que la exige a los proyectos sin doble
licencia comercial.

!!! warning "Limitación"
    Las notas de las versiones 2.1.0 y 2.2.0 publicadas en GitHub todavía mencionan la doble
    licencia AGPL y comercial. Son anteriores al ADR 0095: la licencia vigente es únicamente la
    AGPL-3.0-or-later. La firma Authenticode todavía no está activa.

## Componentes de terceros { #composants-tiers }

El software incluye componentes bajo otras licencias compatibles, enumerados en
[`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE), por ejemplo la lista de palabras
francesa del generador de frases de contraseña (licencia MIT). Las licencias de las dependencias
de Rust se comprueban en cada cambio con `cargo deny`.

## Contribuciones y acuerdo de contribución { #contributions-et-accord-de-contribution }

Las contribuciones se aceptan con dos condiciones: una línea `Signed-off-by` en cada commit (DCO)
y la firma del acuerdo de licencia de contribución
([`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md), versión 1.1, en francés). Usted
conserva sus derechos de autor y concede al autor una licencia que le deja elegir la licencia del
proyecto en el futuro, con el compromiso de ofrecer siempre cada contribución bajo una licencia
libre. Detalles y estado actual del acuerdo:
[Contribuir](../contribuer/index.md#accord-de-contribution-cla).

!!! warning "Limitación"
    La elección de licencia del SDK de Go (`sdk/go`) sigue abierta: bajo la AGPL, impone
    obligaciones a los programas de terceros que lo integran. Una excepción de enlace o una
    licencia permisiva debe decidirse mediante un ADR.

## Contacto { #contact }

Preguntas sobre la licencia: contact@hirzla.fr. Titular de los derechos: Max, editor a título
personal (consulte `NOTICE`).
