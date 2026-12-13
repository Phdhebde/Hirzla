---
title: Comunicar una vulnerabilidad
description: "Comunicar una vulnerabilidad de seguridad en el gestor de contraseñas Hirzla: aviso privado en GitHub o contact@hirzla.fr, plazos, versiones con soporte."
---

# Comunicar una vulnerabilidad

Esta página explica cómo comunicar una vulnerabilidad de seguridad en Hirzla. En resumen: no
publique nada, use el aviso privado de GitHub o escriba a **contact@hirzla.fr** con «Sécurité»
en el asunto. El proyecto acusa recibo en un plazo de 3 días hábiles. La política de referencia es
[`SECURITY.md`](https://github.com/Phdhebde/Hirzla/blob/main/SECURITY.md).

## Cómo comunicarla { #comment-signaler }

1. **No abra una incidencia pública** ni publique la vulnerabilidad antes de su corrección.
2. Use preferentemente el
   [aviso privado de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
   (pestaña **Security** › **Report a vulnerability** del repositorio).
3. Si no tiene cuenta de GitHub, escriba a **contact@hirzla.fr**, con «Sécurité» en el asunto.
4. Indique:
    - la versión de Hirzla (`hirzla --version`, o el nombre del archivo instalado);
    - el sistema operativo y su versión;
    - los pasos para reproducir el problema;
    - el impacto que estima.

El proyecto acusa recibo en un plazo de **3 días hábiles**.

!!! warning "Limitación"
    Todavía no es posible enviar un mensaje cifrado: la clave GPG prevista para ello no está
    publicada (solo su huella figura en `SECURITY.md`). Si su comunicación es sensible, use
    preferentemente el aviso privado de GitHub y no adjunte ningún secreto real.

## Qué entra en el perímetro { #ce-qui-entre-dans-le-perimetre }

Todo lo que permita:

- leer un secreto sin estar autorizado;
- usurpar un rol;
- falsificar el registro de auditoría;
- hacer aceptar una clave pública no legítima;
- extraer una clave del núcleo.

Las limitaciones ya declaradas (véase [Modelo de amenazas y limitaciones](modele-de-menace.md)),
por ejemplo un equipo comprometido mientras la bóveda está desbloqueada, no son vulnerabilidades en sí
mismas. Un medio de agravarlas o de eludirlas sí lo es.

## Versiones con soporte { #versions-prises-en-charge }

Solo la **última versión publicada** recibe correcciones de seguridad: la 2.2.0 a día de hoy.
Actualice antes de comunicar un problema y compruebe que sigue presente (véase
[Actualizar](../installer/mise-a-jour.md)).

Las aplicaciones Android e iOS no forman parte de los archivos publicados: por ese motivo, no
tienen soporte.

## Para un problema que no es una vulnerabilidad { #pour-un-probleme-qui-nest-pas-une-faille }

Para una pregunta, un defecto sin impacto en la seguridad o una sugerencia, escriba a
contact@hirzla.fr. Véase también [El proyecto](../aide/projet.md).
