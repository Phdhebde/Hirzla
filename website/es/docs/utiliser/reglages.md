---
title: Referencia de los ajustes
description: "Todos los ajustes de la aplicación Hirzla, sección por sección (General, Atajos, Seguridad, Uso compartido…), con sus valores predeterminados."
---

# Referencia de los ajustes

Esta página enumera cada ajuste de la aplicación de escritorio Hirzla 2.6.0, con su valor
predeterminado y el lugar donde se guarda. Abra **Ajustes** en la parte inferior de la barra
lateral (++ctrl+comma++) y elija una sección en la columna izquierda, con el ratón o con
++arrow-up++ y ++arrow-down++.

Una elección se aplica en cuanto la hace, sin botón que pulsar. Solo hay que confirmar el origen de
actualización, la contraseña maestra y el kit de recuperación.

Los ajustes se guardan en tres lugares:

| Dónde | Qué se guarda | Alcance |
| --- | --- | --- |
| En la bóveda | Bloqueo, portapapeles, suspensión, sesión | La bóveda, sea cual sea el equipo que la desbloquee |
| En este equipo (`preferences.json`) | Idioma, área de notificación, búsqueda rápida, avisos de escritura, permiso de Windows Hello / Touch ID | Este equipo |
| En este equipo (`mise-a-jour.json`) | Búsqueda de nuevas versiones y su origen | Este equipo |
| En la ventana de la aplicación | Tema, animaciones, duración de visualización, atajos de teclado, sincronización automática, «Primeros pasos» oculto | Este equipo |

![Ajustes, sección General: visualización, ventana y escritura](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Ajustes, sección General: visualización, ventana y escritura](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## General { #general }

### Visualización { #affichage }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Idioma | Sistema, Français, English, Español, Italiano, Deutsch | Sistema |
| Tema | El del sistema, Claro, Oscuro | El del sistema |
| Animaciones | Discretas, En todas partes, Ninguna | Discretas |
| Tiempo de visualización de un secreto revelado | 5, 10, 15 o 30 segundos | 15 segundos |

Cambiar de idioma recarga la ventana; la bóveda conserva su estado. «Sistema» sigue el idioma del
sistema; cuando no es ninguno de los cinco idiomas, la interfaz está en inglés. El idioma elegido
vale también para la línea de comandos, salvo si `HIRZLA_LANG` o las variables de idioma del
sistema indican otro.

«Discretas» anima lo que hace con el ratón; el teclado responde sin demora. Si el sistema pide
reducir las animaciones, prevalece su ajuste.

### Ventana y escritura { #fenetre-et-saisie }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Mantener Hirzla en el área de notificación | Marcado o no | Marcado |
| Búsqueda rápida con un atajo del sistema | Marcado o no | Desmarcado |
| Aplicaciones sin aviso de escritura | Lista de las aplicaciones para las que pidió no volver a ser avisado | Vacía |

Con el área de notificación marcada, cerrar la ventana la oculta sin bloquear la bóveda; sin
marcar, cerrar la ventana bloquea la bóveda y cierra Hirzla. En un escritorio sin área de
notificación, la ayuda indica que cerrar la ventana cierra Hirzla. Consulte [Bloquear y
desbloquear](deverrouillage.md).

La búsqueda rápida abre una pequeña ventana de búsqueda desde cualquier aplicación. **Cambiar**
permite elegir sus teclas. Consulte [Desde otra
aplicación](raccourcis.md#depuis-une-autre-application).

En la lista de aplicaciones, **Volver a avisar** restablece el aviso para una aplicación, y
**Volver a avisar para todas**, para todas. Consulte [Escritura automática](saisie-automatique.md).

![Sección General: área de notificación, búsqueda rápida y aplicaciones sin aviso de escritura](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Sección General: área de notificación, búsqueda rápida y aplicaciones sin aviso de escritura](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Atajos de teclado { #raccourcis-clavier }

Esta sección enumera todos los comandos con sus teclas y permite cambiarlas. **Restablecer**
recupera los atajos originales. Consulte [Atajos de teclado](raccourcis.md).

## Actualización { #mise-a-jour }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Buscar nuevas versiones | Marcada o no | Desmarcada: Hirzla no contacta con ningún servidor |
| Origen de actualización | Dirección `https://` que termina en `/` | Página de versiones publicadas en GitHub |

**Buscar ahora** consulta el origen de inmediato. Una política de la organización o el archivo
`mise-a-jour.conf` del equipo pueden imponer o prohibir el origen: la tarjeta lo indica («Ajuste
fijado por su organización.»). Consulte
[Actualizar](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

La sección muestra también la «Versión del núcleo» y la «Versión de la aplicación».

## Seguridad { #securite }

### Bloqueo { #verrouillage }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Bloquear después de | 1, 2, 5, 10, 15 o 30 minutos, 1, 4 u 8 horas | 5 minutos |
| Borrar la copia después de | 10, 15, 20 o 30 segundos, 1, 2 o 5 minutos | 30 segundos |
| Bloquear también la bóveda: al suspender el equipo | Marcado o no | Marcado |
| Bloquear también la bóveda: al bloquear su sesión | Marcado o no | Marcado |

Estos ajustes se guardan en la bóveda. La bóveda también se bloquea cuando sale de Hirzla.

En la línea de comandos, `hirzla settings` admite valores fuera de estas listas: bloqueo de 30
segundos a 24 horas, portapapeles de 5 a 600 segundos. Un valor así aparece tal cual en la lista de
la aplicación.

![Sección Seguridad: bloqueo a los 5 minutos, copia borrada a los 30 segundos, suspensión y sesión marcadas](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Sección Seguridad: bloqueo a los 5 minutos, copia borrada a los 30 segundos, suspensión y sesión marcadas](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

En modo Servidor, una política de la organización puede limitar estos dos plazos: se aplica el
valor más estricto, se muestra «Impuesto por la organización» y el ajuste de la bóveda no se
sobrescribe. Consulte [Tipos de cuenta y política de la organización](../equipe/organisation.md).

### Contraseña maestra { #mot-de-passe-maitre }

Campos «Contraseña actual», «Nueva contraseña» (12 caracteres como mínimo) y «Confirmación», botón
**Cambiar la contraseña**. El núcleo vuelve a
sellar la clave de la bóveda; sus secretos no se
vuelven a cifrar, y la contraseña anterior ya no desbloquea la bóveda.

### Desbloqueo { #deverrouillage }

| Elemento | Predeterminado |
| --- | --- |
| Lista de los métodos y su estado | Solo la contraseña maestra, «Siempre válida» |
| Permitir Windows Hello / Touch ID | Desmarcado (se guarda en este equipo) |
| Añadir Llave de seguridad FIDO2… / Añadir Windows Hello… / Añadir Touch ID… | Según lo que permita el equipo |
| Quitar | Solo en el último método |

Consulte [Bloquear y desbloquear](deverrouillage.md).

### Kit de recuperación { #kit-de-recouvrement }

| Ajuste | Límites | Predeterminado |
| --- | --- | --- |
| Fragmentos que crear | 2 a 16 | 3 |
| Fragmentos necesarios | 2 a 16 | 2 |

**Crear el kit…** escribe los fragmentos en una carpeta elegida; pasa a ser
**Sustituir el kit…** cuando existe un kit. **Quitar el kit** lo elimina. Consulte [Kit de
recuperación y contraseña maestra](recouvrement.md).

### Protección de los procesos { #protection-des-processus }

Una tabla, de solo lectura, indica para el **Núcleo** y la **Aplicación** el estado de tres medidas
del sistema:

| Medida | Significado |
| --- | --- |
| Memoria fuera del archivo de intercambio | La memoria del proceso no se escribe en el disco |
| Volcados de memoria prohibidos | Un bloqueo del programa no escribe la memoria en un archivo |
| Rastreo prohibido | Otro programa no puede leer la memoria del proceso |

Cada medida está «Aplicada», «Parcial», «Imposible en este sistema», «Error» o «No intentada (motor
web)». El bloqueo de la memoria solo es posible en Linux, y solo si el sistema lo permite
(`LimitMEMLOCK=infinity` para el servicio, por ejemplo): consulte
[Modelo de amenazas y limitaciones](../securite/modele-de-menace.md).

## Importar y exportar { #importer-et-exporter }

| Parte | Qué hace | Página |
| --- | --- | --- |
| Importar | **Importar secretos…** abre la página de importación. Todo va al casillero personal, salvo la exportación de un casillero, que crea un casillero nuevo. | [Importar](importer.md) |
| Exportación cifrada de un casillero | «Casillero» y luego «Frase de contraseña generada por Hirzla (ocho palabras, recomendado)» (predeterminado) o «Contraseña elegida» (16 caracteres como mínimo), y **Exportar…** | [Exportar un casillero](exporter-un-casier.md) |

## Eliminación { #suppression }

**Eliminar esta bóveda…** borra de este equipo la bóveda mostrada, tras dos confirmaciones.
Consulte [Eliminar una bóveda](supprimer-un-coffre.md).

## Uso compartido { #partage }

- **Servidor**: la conexión con el servidor Hirzla y la sincronización. Consulte [Unirse a un
  servidor](../equipe/index.md).
- **Sus dispositivos** y **Aprobaciones**: se muestran cuando la bóveda está conectada a un
  servidor.
- **Organización**: la política de su organización. Consulte [Tipos de cuenta y política de la
  organización](../equipe/organisation.md).

### Servidor { #serveur }

En modo Servidor, esta parte contiene los ajustes de la conexión:

| Ajuste | Opciones | Predeterminado | Se guarda |
| --- | --- | --- | --- |
| Sincronización automática | Desactivada, Cada minuto, Cada 5 minutos, Cada 15 minutos, Cada hora | Cada 5 minutos | En la ventana, en este equipo |
| Nombre visible (tarjeta Su identidad) | Texto libre, **Guardar el nombre** | Ninguno | Firmado e inscrito en el registro del servidor |

El núcleo solo se conecta al servidor durante una sincronización o una acción de uso compartido, y
solo con el servidor vinculado. El botón de sincronización, en la parte inferior de la barra
lateral junto al nombre de la bóveda, inicia una sincronización en cualquier momento. Consulte
[Unirse a un servidor](../equipe/index.md).

## Ajustes de la extensión { #reglages-de-lextension }

La ventana de la extensión tiene sus propios ajustes: **Llaves de acceso** (desactivadas de forma
predeterminada) y el generador (longitud 20, símbolos marcados). Consulte
[Llaves de acceso](cles-d-acces.md) y [Rellenar y guardar en el navegador](navigateur.md).
