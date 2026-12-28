---
title: Actualizar hirzlad
description: "Actualizar hirzlad, servidor autoalojado del gestor de contraseñas Hirzla: orden servidor y equipos, hirzla-audit-verify, versión de los datos."
---

# Actualizar `hirzlad`

Esta página describe la actualización del servidor `hirzlad` y de la herramienta
`hirzla-audit-verify`, y el orden que debe seguirse entre el servidor y los equipos.

`hirzlad` no se actualiza solo: no realiza ninguna conexión saliente y no figura en los paquetes
de actualización sin conexión de los equipos (`.hirzla-maj`). Usted mismo sustituye el binario.

!!! danger "2.3.0: haga una copia de seguridad del directorio de datos antes de actualizar"
    `hirzlad` 2.3.0 hace pasar el directorio de datos a la **versión 6** en cuanto se registra
    un casillero de política de la organización (`hirzlad admin casier-de-politique`). Un
    directorio creado por `init` en la 2.3.0 está en versión 6 desde el principio.

    Este paso **no tiene vuelta atrás**: un `hirzlad` 2.2.0 o anterior **rechaza** después ese
    directorio, y ningún comando lo devuelve a la versión 5. La única forma de volver atrás es
    restaurar la copia de seguridad. Haga por tanto una copia de seguridad en frío del
    directorio de datos **antes** de instalar la 2.3.0 ([Copia de seguridad](sauvegarde.md)).

    Antes de establecer la regla 11 (clave `source_maj`) en una política de la organización,
    actualice `hirzla-audit-verify` y todos los equipos: un equipo 2.2.0 o anterior se niega a
    abrir una bóveda cuya política contiene esa regla.

## En qué orden { #dans-quel-ordre }

El protocolo de sincronización sigue en la versión 1 desde la versión 1.0.0 (la 2.3.0 solo le
añade elementos compatibles): un equipo y un servidor de versiones distintas siguen
entendiéndose. Sin embargo, algunas funciones requieren un
servidor actualizado. **Cuando las notas de la versión pidan actualizar el servidor, hágalo
antes que los equipos.**

| Versión | Indicación para el servidor |
| --- | --- |
| 2.1.0 | **Actualice el servidor.** Avisa a un dispositivo revocado, que entonces borra su bóveda en su próxima conexión. Un servidor anterior sigue rechazando el dispositivo sin hacerle borrar nada. |
| 2.2.0 | **Actualice el servidor.** Correcciones de límites de recursos surgidas de una revisión interna (cuota de fragmentos de archivos adjuntos, tamaño de las tramas antes de la autenticación, bloqueo del directorio de datos, cola acotada de eventos de administración). |
| 2.3.0 | **Haga una copia de seguridad del directorio de datos antes de actualizar** (paso a la versión 6, sin vuelta atrás, véase arriba). Actualice `hirzla-audit-verify` al mismo tiempo que el servidor. Actualice todos los equipos antes de establecer la regla 11 (clave `source_maj`) en una política de la organización: un equipo 2.2.0 o anterior se niega a abrir una bóveda cuya política la contiene. |
| 2.4.0 | **Actualice `hirzla-audit-verify` al mismo tiempo que el servidor**: una herramienta anterior rechaza un registro que contiene los eventos 4 o 46. El registro de auditoría cambia de archivo a partir de 64 MiB: adapte los scripts que solo leen `server.log` y archive los archivos cerrados, que el servidor nunca elimina. La cuota de archivos adjuntos pasa a 1 GiB por casillero y 4 GiB para todo el servidor. |

Lea las notas de cada versión en la
[página de versiones](https://github.com/Phdhebde/Hirzla/releases/latest) antes de actualizar.

## Actualizar `hirzla-audit-verify` al mismo tiempo { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

El archivo del servidor también contiene `hirzla-audit-verify`. Instale siempre los dos juntos,
en el servidor y en el equipo que verifica el registro de auditoría: una versión más antigua de
la herramienta rechaza un registro que contenga un tipo de evento que no conoce
(`version ou type d'événement inconnu`).

- La versión 2.2.0 añade el evento 45 (`admin_events_dropped`): una herramienta anterior rechaza
  el registro en cuanto figura este evento.
- La versión 2.3.0 añade los eventos 26 (`account_kind_set`) y 27 (`org_policy_changed`):
  actualice la herramienta antes de registrar un casillero de política, asignar un tipo a una
  cuenta o publicar una política. También acepta tal cual el archivo de
  `hirzlad admin point-de-controle` pasado a `--known-checkpoint`.
- La versión 2.4.0 añade los eventos 4 (`authentication_failures_grouped`) y 46
  (`admin_login_failures_grouped`): una herramienta anterior rechaza un registro que los contiene.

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
   No establezca la regla 11 (clave `source_maj`) en la política de la organización hasta que
   todos los equipos tengan la 2.3.0 o posterior.

## Volver a la versión anterior { #revenir-a-la-version-precedente }

Hasta la versión 2.2.0, el directorio de datos permanece en la versión 5: basta con volver a
poner el ejecutable anterior. Con la 2.3.0 sigue siendo así mientras no se registre ningún
casillero de política. Una vez el directorio en versión 6, un `hirzlad` 2.2.0 o anterior lo
rechaza: solo la copia de seguridad hecha antes de la actualización permite volver atrás, y una
restauración tiene consecuencias para los equipos
([Copia de seguridad y restauración](sauvegarde.md)).

Los equipos con la versión 2.2.0 o anterior también rechazan los enlaces de invitación
versión 2, generados en cuanto se registra un casillero de política; `hirzlad invitation --v1`
sigue generando un enlace versión 1 ([Cuentas e invitaciones](comptes.md)).
