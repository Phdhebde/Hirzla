---
title: Actualizar hirzlad
description: "Actualizar hirzlad, servidor autoalojado del gestor de contraseñas Hirzla: orden servidor y equipos, hirzla-audit-verify, versión de los datos."
---

# Actualizar `hirzlad`

Esta página describe la actualización del servidor `hirzlad` y de la herramienta
`hirzla-audit-verify`, y el orden que debe seguirse entre el servidor y los equipos.

`hirzlad` no se actualiza solo: no realiza ninguna conexión saliente y no figura en los paquetes
de actualización sin conexión de los equipos (`.hirzla-maj`). Usted mismo sustituye el binario.

## En qué orden { #dans-quel-ordre }

El protocolo de sincronización no ha cambiado desde la versión 1.0.0: un equipo y un servidor
de versiones distintas siguen entendiéndose. Sin embargo, algunas funciones requieren un
servidor actualizado. **Cuando las notas de la versión pidan actualizar el servidor, hágalo
antes que los equipos.**

| Versión | Indicación para el servidor |
| --- | --- |
| 2.1.0 | **Actualice el servidor.** Avisa a un dispositivo revocado, que entonces borra su bóveda en su próxima conexión. Un servidor anterior sigue rechazando el dispositivo sin hacerle borrar nada. |
| 2.2.0 | **Actualice el servidor.** Correcciones de límites de recursos surgidas de una revisión interna (cuota de fragmentos de archivos adjuntos, tamaño de las tramas antes de la autenticación, bloqueo del directorio de datos, cola acotada de eventos de administración). |

Lea las notas de cada versión en la
[página de versiones](https://github.com/Phdhebde/Hirzla/releases/latest) antes de actualizar.

## Actualizar `hirzla-audit-verify` al mismo tiempo { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

El archivo del servidor también contiene `hirzla-audit-verify`. Instale siempre los dos juntos,
en el servidor y en el equipo que verifica el registro de auditoría: una versión más antigua de
la herramienta rechaza un registro que contenga un tipo de evento que no conoce
(`version ou type d'événement inconnu`).

- La versión 2.2.0 añade el evento 45 (`admin_events_dropped`): una herramienta anterior rechaza
  el registro en cuanto figura este evento.
- La próxima versión añade los eventos 26 y 27.

## Procedimiento { #procedure }

1. Lea las notas de la versión.
2. Descargue y verifique el nuevo archivo ([Instalar](installer.md)).
3. Avise a los depositarios: habrá que desellar el servidor tras el reinicio.
4. Detenga el servidor: `hirzlad admin arreter $ADM` (o `systemctl stop hirzlad`).
5. Haga una copia de seguridad en frío del directorio de datos ([Copia de seguridad](sauvegarde.md)).
6. Sustituya los dos ejecutables:

    ```sh
    sudo install -m 0755 hirzlad-<version>-linux-x86_64/hirzlad \
        hirzlad-<version>-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

7. Reinicie el servidor y haga que lo desellen ([Sello](sceau.md)).
8. Compruebe el estado con `hirzlad admin etat` y, después, el registro de auditoría con la
   nueva versión de `hirzla-audit-verify`.
9. A continuación, actualice los equipos ([Actualización de los equipos](../installer/mise-a-jour.md)).

## Volver a la versión anterior { #revenir-a-la-version-precedente }

Hasta la versión 2.2.0, el directorio de datos permanece en la versión 5: basta con volver a
poner el ejecutable anterior. La copia de seguridad del paso 5 sigue siendo el recurso si el
directorio ha cambiado de versión, pero una restauración tiene consecuencias para los equipos
([Copia de seguridad y restauración](sauvegarde.md)).

## Próxima versión: directorio de datos en versión 6 { #prochaine-version-repertoire-de-donnees-en-version-6 }

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, aún no en una versión publicada (2.2.0).

!!! danger "Cambio irreversible"
    La próxima versión hace pasar el directorio de datos a la **versión 6** con el primer
    registro que lo requiera: el registro del casillero de política de la organización
    (`hirzlad admin casier-de-politique`). Un directorio creado por `init` con esta versión está
    en versión 6 desde el principio. Un `hirzlad` 2.2.0 o anterior **rechaza** después ese
    directorio, y ningún comando lo devuelve a la versión 5.

    Antes de registrar el casillero de política, haga una copia de seguridad en frío y asegúrese
    de que no volverá a una versión anterior. Los equipos con la versión 2.2.0 o anterior
    también rechazan los enlaces de invitación versión 2; `hirzlad invitation --v1` sigue
    generando un enlace versión 1 ([Cuentas e invitaciones](comptes.md)).
