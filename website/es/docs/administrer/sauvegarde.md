---
title: Copia de seguridad y restauración
description: Copia de seguridad del servidor hirzlad del gestor de contraseñas Hirzla y efectos de una restauración en el registro de transparencia de claves.
---

# Copia de seguridad y restauración

Esta página indica qué copiar en el servidor `hirzlad`, cómo obtener una copia coherente y, sobre
todo, qué provoca una restauración: los equipos la detectan, y esa detección tiene consecuencias
duraderas.

## Qué copiar { #quoi-sauvegarder }

| Elemento | Dónde | Observación |
| --- | --- | --- |
| Directorio de datos completo | `--data`: `hirzlad.seal`, `records.log`, `audit/` | Imprescindible. `hirzlad.seal` y `audit/` están en claro (metadatos), `records.log` está sellado. |
| Certificados y claves TLS del servidor | Por ejemplo, `/etc/hirzlad/tls/` | Las claves privadas son sensibles: cifre la copia de seguridad. |
| Certificados de las autoridades | AC del sitio, AC de administración | Sus claves privadas se guardan aparte, fuera del servidor. |
| Puntos de control de auditoría y clave de verificación | Equipo de administración | Sirven para verificar el registro restaurado ([Registro de auditoría](audit.md)). |
| Línea `fingerprint` de `hirzlad init` | Su documentación de explotación | Para transmitirla a los miembros ([Cuentas](comptes.md)). |

`hirzlad.lock` es un archivo de bloqueo vacío: no hace falta copiarlo, `hirzlad` lo vuelve a
crear. `records.log.tmp`, si existe, es una reescritura en curso: `hirzlad` lo elimina al
arrancar.

**Los fragmentos del sello no forman parte de la copia de seguridad.** Permanecen en manos de los
depositarios. Sin el quórum de fragmentos, una copia de seguridad no puede desellarse; con los fragmentos
y la copia reunidos, cualquiera puede desellar el servidor. No los almacene nunca juntos.

## Obtener una copia coherente { #obtenir-une-copie-coherente }

`hirzlad` reescribe `records.log` por completo al desellar y en cuanto hay 64 MiB por purgar
(archivo temporal y después renombrado), y escribe `hirzlad.seal` del mismo modo. Una copia en
caliente puede, por tanto, capturar un estado intermedio.

El método seguro es la copia **en frío**:

1. Detenga el servidor: `hirzlad admin arreter $ADM` (o `systemctl stop hirzlad`).
2. Copie el directorio de datos completo, por ejemplo con `tar` o `rsync -a`.
3. Reinicie el servidor y haga que los depositarios lo desellen ([Sello](sceau.md)).

Cada parada obliga, por tanto, a un desellado. Una instantánea del sistema de archivos (LVM, ZFS,
Btrfs) tomada de una sola vez sobre todo el directorio de datos ofrece una imagen equivalente a
una parada brusca, de la que `hirzlad` sabe recuperarse (un registro incompleto se corta al
arrancar); el proyecto no describe este método: pruébelo antes de confiar en él.

## Lo que implica una restauración { #ce-quimplique-une-restauration }

Los equipos no confían en el servidor a ciegas. Cada uno replica el **registro de transparencia
de claves** y conserva la última cabeza firmada que ha verificado. Restaurar una copia de
seguridad equivale a presentar un registro más corto que el que esos equipos ya han visto.

| Qué ocurre | Detalle |
| --- | --- |
| Detección | Todo equipo que haya sincronizado después de la fecha de la copia constata que el registro se ha acortado y lo marca como **sospechoso**. |
| Efecto en esos equipos | «Registre suspect : partage suspendu». No más casilleros compartidos nuevos, ni nuevas concesiones de rol, ni nuevos sobres de clave. La lectura y la escritura en los casilleros existentes continúan. |
| Duración | **Definitiva.** Un registro sospechoso no vuelve a ser sano por sí solo, y hoy ningún comando ni ninguna pantalla permite salir de ese estado. |
| Equipos no afectados | Un equipo que no ha sincronizado desde la copia, o un equipo nuevo que se une después, no detecta nada. |
| Datos perdidos | Las operaciones recibidas después de la copia faltan en el servidor. Según el protocolo, cada equipo reenvía sus propias operaciones publicadas que el servidor ha perdido: la recuperación depende de los equipos aún en servicio, y el proyecto no la describe como un procedimiento de restauración probado. |

Incluso la copia de seguridad más reciente activa la alerta en cuanto un equipo ha sincronizado
después de ella. Además, el servidor no detecta por sí mismo que se ha truncado su `records.log`
o que se ha sustituido por una versión más antigua: solo los equipos lo ven.

!!! warning "Limitación"
    La salida del estado «registro sospechoso» no está programada. La especificación prevé una
    decisión explícita del administrador (cambio de servidor, o nueva clave de servidor fijada),
    pero ninguna herramienta la implementa. Tras una restauración, los equipos afectados se
    quedan con el uso compartido suspendido.

## Recomendaciones { #recommandations }

- **Evite tener que restaurar.** Coloque el directorio de datos en un almacenamiento redundante
  (RAID, volumen replicado) y vigile el espacio en disco: es la protección principal, porque
  `hirzlad` no se replica.
- **Haga copias de seguridad de todos modos**, en frío, a intervalos regulares y antes de cada
  actualización: una copia sigue siendo el único recurso en caso de pérdida total del disco.
- **Antes de restaurar**, valore la consecuencia: los equipos que hayan sincronizado desde
  entonces marcarán el registro como sospechoso, sin vuelta atrás. Si el servidor original solo
  está indisponible, es preferible repararlo.
- **Tras una restauración**, avise a todos los miembros: explíqueles la alerta «Registre
  suspect» (*Registro sospechoso*), pídales que sincronicen y haga un recuento de los equipos
  afectados. Deje constancia de la restauración (fecha de la copia, fecha de vuelta al servicio)
  para que la alerta pueda relacionarse con un acto conocido y no con un ataque.
- **Verifique el registro de auditoría restaurado** con los puntos de control que ha conservado:
  también es más corto, y un `--known-checkpoint` posterior a la copia se rechazará, lo cual es
  lo esperado.
- Si el estado sospechoso bloquea el trabajo en equipo, la única salida hoy es instalar un nuevo
  servidor. Una bóveda ya vinculada a un servidor no puede unirse a otro: cada miembro crea una
  nueva bóveda vinculada al nuevo servidor
  ([Varias bóvedas](../utiliser/plusieurs-coffres.md)) y después se vuelven a crear los
  casilleros compartidos, se comparten de nuevo y se vuelven a introducir sus secretos. La
  exportación cifrada aún no se aplica a los casilleros compartidos. Esta migración es pesada:
  basta por sí sola para justificar que se eviten las restauraciones.

Véase también [Cuarentena, congelación, registro sospechoso](../equipe/alertes.md) para lo que
ven los miembros, y [Modelo de amenazas y limitaciones](../securite/modele-de-menace.md).
