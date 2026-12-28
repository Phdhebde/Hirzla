---
title: Límites, cuotas y retención
description: Límites de conexión, cuotas por casillero, retención y limitaciones conocidas de hirzlad, servidor autoalojado del gestor de contraseñas Hirzla.
---

# Límites, cuotas y retención

Esta página reúne los límites que aplica `hirzlad`, los que usted puede ajustar, el plazo de
retención de los datos y las limitaciones conocidas de la versión 2.4.0.

## Límites de conexión ajustables { #bornes-de-connexion-reglables }

Estas opciones de `hirzlad serve` existen desde la versión 1.0.0 (ADR 0051). Un valor nulo, fuera
de límites o no entero, un límite por origen superior al total, o una opción desconocida o
repetida detienen el arranque con el código 2, antes de leer ninguna clave.

| Opción | Puerto | Por defecto | Valores admitidos |
| --- | --- | --- | --- |
| `--max-connections N` | Dispositivos, conexiones simultáneas | 1024 | 1 a 65 536 |
| `--max-per-source N` | Dispositivos, por origen (dirección IPv4 o prefijo IPv6 /64) | 32 | 1 a 65 536, como máximo el total |
| `--auth-timeout SECONDES` | Dispositivos, plazo para autenticarse | 60 | 10 a 3600 |
| `--admin-max-connections N` | Administración, conexiones simultáneas | 16 | 1 a 65 536 |
| `--admin-max-per-source N` | Administración, por origen | 4 | 1 a 65 536, como máximo el total |

Un sitio en el que muchos equipos salen por la misma dirección (traducción de direcciones, NAT)
debe aumentar `--max-per-source`. `hirzlad` crea un hilo de ejecución por conexión: aumente
también los límites de descriptores y de tareas del sistema (`LimitNOFILE`, `TasksMax` en
systemd) si incrementa `--max-connections`. Los límites aplicados se muestran al arrancar
(`bounds: …`).

## Límites fijos { #bornes-fixes }

| Límite | Valor | Desde |
| --- | --- | --- |
| Negociación TLS | 10 segundos | 1.0.0 |
| Conexión inactiva | Se cierra tras 15 minutos | 1.0.0 |
| Pausa tras un fallo de aceptación | Progresiva, de 50 ms a 1 segundo | 1.0.0 |
| Trama antes de la autenticación (puerto de dispositivos) | 64 KiB; por encima, la conexión se corta antes de leerla | 2.2.0 |
| Trama en el puerto de administración | 128 KiB | 2.2.0 |
| Trama tras la autenticación | 16 MiB | 1.0.0 |
| Decodificación de una trama recibida de un dispositivo | 2^19 elementos CBOR como máximo | 2.2.0 |
| Parte del sello, archivo de clave de miembro, certificado de AC del enlace | 64 KiB cada uno | 1.0.0 |

## Cuotas por casillero { #quotas-par-casier }

No ajustables. Por encima, el equipo recibe el rechazo «quota dépassé» (código 8).

| Cuota | Valor | Desde |
| --- | --- | --- |
| Operaciones en el registro de un casillero | 1 000 000 | 1.0.0 |
| Bytes de operaciones en el registro de un casillero | 4 GiB | 1.0.0 |
| Fragmentos de archivos adjuntos, contados aparte | 1 GiB por casillero y 4 GiB para todo el servidor; por encima, se rechaza el envío de un archivo adjunto y las escrituras de secretos continúan | 2.4.0 (4 GiB por casillero, sin total, en la 2.2.0 y la 2.3.0) |
| Correo de aprobaciones entre propietarios | 256 paquetes por dispositivo destinatario, conservados 30 días como máximo | 1.0.0 |

Todo el estado, incluidos los fragmentos de archivos adjuntos, se vuelve a cargar en memoria al
desellar: la memoria RAM se dimensiona según el volumen realmente almacenado, acotado por estas
cuotas.

## Retención y purga { #retention-et-purge }

| Dato | Duración | Ajuste |
| --- | --- | --- |
| Operaciones tardías (escritas por un miembro o un dispositivo ya retirado) | Cuerpo conservado 30 días; después deja de servirse y se borra en la siguiente reescritura del registro | `--late-retention-days`: de 8 a 365 días, escrito solo con cifras (ADR 0047, ADR 0058) |
| Cuerpos de las operaciones podadas tras una compactación estable | Se borran con la reescritura completa del registro, al desellar y en cuanto haya 64 MiB por purgar | Ninguno (ADR 0040) |
| Dispositivo inactivo | Una compactación deja de esperarlo tras 90 días sin conexión | Ninguno |
| Paquetes de registro de un nuevo dispositivo | 10 minutos; 8 KiB por paquete, 256 en total | Ninguno |

Elija un `--late-retention-days` **más largo que el plazo de cuarentena más largo** configurado
en sus casilleros (7 días por defecto). El servidor no puede leer ese plazo, sellado en los
casilleros. La duración aplicada se muestra al arrancar (`late operations kept N days`), pero no
en `hirzlad admin etat`.

La reescritura del registro pasa por un archivo temporal: prevea aproximadamente el doble del
tamaño de `records.log` en el disco.

## Limitaciones conocidas { #limites-connues }

!!! warning "Limitación"
    **Parada con `SIGTERM` sin evento.** `hirzlad` no intercepta `SIGTERM` ni `SIGINT`: se
    detiene de inmediato. Las escrituras ya confirmadas no se pierden, pero no se inscribe
    ningún evento de parada en el registro de auditoría (ADR 0093, punto 5, pendiente de
    decisión). `hirzlad admin arreter` detiene el servidor de forma ordenada.

!!! warning "Limitación"
    **Fragmentos de archivos adjuntos nunca borrados.** Los fragmentos de un archivo adjunto
    retirado de un secreto permanecen en el servidor; solo la cuota de 1 GiB por casillero
    limita su crecimiento (ADR 0093, punto 4, pendiente de decisión). Vigile el tamaño del
    directorio de datos.

!!! warning "Limitación"
    **Sin replicación ni alta disponibilidad.** `hirzlad` funciona en un solo nodo. Una avería
    deja la sincronización indisponible hasta el reinicio y el desellado; los equipos siguen
    trabajando con su copia local. La replicación en tres nodos está especificada (ADR 0029)
    pero no programada.

!!! warning "Limitación"
    **Sello en HSM o TPM no programado.** Solo existe el sello con quórum de depositarios. Las
    variantes PKCS#11 y TPM solo existen como interfaz, sin opción para elegirlas (ADR 0028).

!!! warning "Limitación"
    **Los registros de auditoría cerrados nunca se purgan.** Desde la versión 2.4.0,
    `audit/server.log` cambia de archivo a partir de 64 MiB, pero el servidor nunca elimina un
    archivo cerrado. Archívelos fuera del servidor y vigile el espacio en disco
    ([Registro de auditoría](audit.md)). No trunque nunca un registro a mano: la cadena se
    rompería.

!!! warning "Limitación"
    **Sin gestión de las cuentas tras su creación.** Ningún comando lista, desactiva o elimina
    una cuenta ([Cuentas e invitaciones](comptes.md)).

!!! warning "Limitación"
    **Sin supervisión ni exportación continua.** Ni métricas ni sonda de estado; el registro de
    auditoría se exporta por lotes con `hirzla-audit-verify`, sin envío syslog sobre TLS
    ([Registro de auditoría](audit.md)).

!!! warning "Limitación"
    **Restauración detectada sin salida programada.** Restaurar una copia de seguridad hace que
    los equipos que han visto un estado más reciente marquen el registro como sospechoso, sin
    procedimiento de salida ([Copia de seguridad y restauración](sauvegarde.md)).

!!! warning "Limitación"
    **Solo direcciones IP.** `--listen`, `--admin-listen` y `hirzlad admin --serveur` no aceptan
    nombres de host: `hirzlad` no realiza ninguna resolución de nombres.

## Véase también { #voir-aussi }

- [ADR 0051, límites de conexión](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) (en francés)
- [ADR 0093, cuotas, tramas, bloqueo y parada](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) (en francés)
- [ADR 0058, retención de operaciones tardías](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) (en francés)
