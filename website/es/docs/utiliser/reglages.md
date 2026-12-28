---
title: Referencia de los ajustes
description: Todos los ajustes de la aplicación Hirzla, pestaña por pestaña (General, Seguridad, Datos) y en la vista Servidor, con sus valores predeterminados.
---

# Referencia de los ajustes

!!! info "Desde la versión 2.6.0"

    La aplicación de escritorio tiene una nueva presentación: una barra lateral muestra los
    casilleros, sus carpetas, la papelera y los ajustes, y la ficha tiene un único botón principal.
    Las capturas y parte de los textos y atajos de esta página muestran todavía la anterior.

Esta página enumera cada ajuste de la aplicación de escritorio Hirzla 2.3.0, con su valor
predeterminado y el lugar donde se guarda. Abra **Ajustes** en el panel
izquierdo: sus tres pestañas, **General**, **Seguridad** y **Datos**, se recorren con el ratón o con ++arrow-left++ y ++arrow-right++. Los ajustes del modo
Servidor están en la vista **Servidor**.

Los ajustes se guardan en tres lugares:

| Dónde | Qué se guarda | Alcance |
| --- | --- | --- |
| En la bóveda | Bloqueo, portapapeles, suspensión, sesión | La bóveda, sea cual sea el equipo que la desbloquee |
| En este equipo (`preferences.json`) | Idioma, área de notificación, avisos de escritura, permiso de Windows Hello / Touch ID | Este equipo |
| En este equipo (`mise-a-jour.json`) | Búsqueda de nuevas versiones y su origen | Este equipo |
| En la ventana de la aplicación | Tema, duración de visualización, sincronización automática, bloque «Primeros pasos» oculto | Este equipo |

![Ajustes, pestaña Général: tarjetas Affichage y Sur ce poste](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ajustes, pestaña Général: tarjetas Affichage y Sur ce poste](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Pestaña General { #onglet-general }

### Visualización { #affichage }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Idioma | Sistema, Français, English, Español, Italiano, Deutsch | Sistema |
| Tema | El del sistema, Claro, Oscuro | El del sistema |
| Tiempo de visualización de un secreto revelado | 5, 10, 15 o 30 segundos | 15 segundos |

El tema y el tiempo de visualización se aplican de inmediato. Cambiar de idioma recarga la
ventana; la bóveda conserva su estado. «Sistema» sigue el idioma del sistema; cuando no es
ninguno de los cinco idiomas, la interfaz está en inglés. El idioma elegido vale también para la
línea de comandos, salvo si `HIRZLA_LANG` o las variables de idioma del sistema indican otro.

### En este equipo { #sur-ce-poste }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Mantener Hirzla en el área de notificación | Marcado o no | Marcado |
| Aplicaciones sin aviso de escritura | Lista de las aplicaciones para las que marcó «No volver a avisarme para esta aplicación» | Vacía |

Si está marcado, cerrar la ventana la oculta sin bloquear la bóveda; si no, cerrar la ventana
bloquea la bóveda y cierra Hirzla. En un escritorio sin área de notificación, la ayuda indica «Este escritorio no tiene área de notificación: cerrar la ventana bloquea la bóveda y cierra Hirzla.» Consulte [Bloquear y desbloquear](deverrouillage.md).

En la lista de aplicaciones, **Volver a avisar** restablece el aviso para
una aplicación, y **Volver a avisar para todas**, para todas.
Consulte [Escritura automática](saisie-automatique.md).

![Tarjeta Sur ce poste: área de notificación y aplicaciones sin aviso de escritura](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Sur ce poste: área de notificación y aplicaciones sin aviso de escritura](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Actualización { #mise-a-jour }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Buscar nuevas versiones | Marcada o no | Desmarcada: Hirzla no contacta con ningún servidor |
| Origen de actualización | Dirección `https://` que termina en `/` | Página de versiones publicadas en GitHub |

**Buscar ahora** consulta el origen de inmediato. Una política de la organización o el archivo
`mise-a-jour.conf` del equipo pueden imponer o prohibir el origen: la tarjeta lo indica («Ajuste
fijado por su organización.»). Consulte
[Actualizar](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Pestaña Seguridad { #onglet-securite }

### Bóveda { #coffre }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Bloqueo automático tras inactividad | 1, 2, 5, 10, 15 o 30 minutos, 1, 4 u 8 horas | 5 minutos |
| Borrado del portapapeles tras una copia | 10, 20 o 30 segundos, 1, 2 o 5 minutos | 30 segundos |
| Bloquear también la bóveda: al suspender el equipo | Marcado o no | Marcado |
| Bloquear también la bóveda: al bloquear su sesión | Marcado o no | Marcado |

Haga clic en **Enregistrer les réglages** (*Guardar los ajustes*; «Réglages du coffre
enregistrés.», *Ajustes de la bóveda guardados.*). Estos ajustes se guardan en la bóveda. La
bóveda también se bloquea cuando sale de Hirzla.

La tarjeta muestra también la «Versión del núcleo» y la «Versión de la aplicación».

En la línea de comandos, `hirzla settings` admite valores fuera de estas listas: bloqueo de
30 segundos a 24 horas, portapapeles de 5 a 600 segundos. Un valor así aparece tal cual en la
lista de la aplicación.

![Tarjeta Coffre: bloqueo a los 5 minutos, portapapeles 30 segundos, suspensión y sesión marcadas](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Coffre: bloqueo a los 5 minutos, portapapeles 30 segundos, suspensión y sesión marcadas](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

En modo Servidor, una política de la organización puede limitar el plazo de bloqueo y el de
borrado del portapapeles: se aplica el valor más estricto, y el ajuste de la bóveda no se
sobrescribe. Consulte [Tipos de cuenta y política de la organización](../equipe/organisation.md).

### Contraseña maestra { #mot-de-passe-maitre }

Campos «Contraseña actual», «Nouveau mot de passe» (*Nueva contraseña*;
12 caracteres como mínimo) y «Confirmación», botón **Cambiar la contraseña**. El núcleo vuelve a sellar la clave de la bóveda; sus secretos no se
vuelven a cifrar, y la contraseña anterior ya no desbloquea la bóveda.

### Desbloqueo { #deverrouillage }

| Elemento | Predeterminado |
| --- | --- |
| Lista de los métodos y su estado | Solo la contraseña maestra, «Siempre válida» |
| Permitir Windows Hello / Touch ID | Desmarcado (se guarda en este equipo) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*Añadir llave de seguridad FIDO2… / Windows Hello… / Touch ID…*) | Según lo que permita el equipo |
| Quitar | Solo en el último método |

Consulte [Bloquear y desbloquear](deverrouillage.md).

### Kit de recuperación { #kit-de-recouvrement }

| Ajuste | Límites | Predeterminado |
| --- | --- | --- |
| Fragmentos que crear | 2 a 16 | 3 |
| Fragmentos necesarios | 2 a 16 | 2 |

**Crear el kit…** escribe los fragmentos en una carpeta elegida; pasa a ser
**Sustituir el kit…** cuando existe un kit. **Quitar el kit** lo elimina. Consulte [Kit de recuperación y contraseña maestra](recouvrement.md).

### Protección de los procesos { #protection-des-processus }

Una tabla, de solo lectura, indica para el **Núcleo** y la **Aplicación** el estado de tres medidas del sistema:

| Medida | Significado |
| --- | --- |
| Memoria fuera del archivo de intercambio | La memoria del proceso no se escribe en el disco |
| Volcados de memoria prohibidos | Un bloqueo del programa no escribe la memoria en un archivo |
| Rastreo prohibido | Otro programa no puede leer la memoria del proceso |

Cada medida está «Aplicada», «Parcial», «Imposible en este sistema», «Error» o «No intentada (motor web)». El bloqueo de la memoria solo es posible en Linux, y solo si el sistema lo permite
(`LimitMEMLOCK=infinity` para el servicio, por ejemplo): consulte
[Modelo de amenazas y limitaciones](../securite/modele-de-menace.md).

## Pestaña Datos { #onglet-donnees }

| Tarjeta | Qué hace | Página |
| --- | --- | --- |
| Importar | **Importar un archivo CSV…**, **Importar desde KeePass (KDBX)…**, **Importar una exportación de casillero…**; todo va al casillero personal, salvo la exportación de casillero, que crea un casillero nuevo | [Importar](importer.md) |
| Exportación cifrada de un casillero | «Casillero» y luego «Phrase de passe tirée par Hirzla (huit mots, recommandé)» (*Frase de contraseña generada por Hirzla, ocho palabras, recomendado*; predeterminado) o «Mot de passe choisi» (*Contraseña elegida*; 16 caracteres como mínimo), y **Exportar…** | [Exportar un casillero](exporter-un-casier.md) |
| Eliminar esta bóveda | **Eliminar esta bóveda…** borra de este equipo la bóveda mostrada, tras dos confirmaciones | [Eliminar una bóveda](supprimer-un-coffre.md) |

## Vista Servidor { #vue-serveur }

En modo Servidor, los ajustes de la conexión están en **Servidor**, no en **Ajustes**:

| Ajuste | Opciones | Predeterminado | Se guarda |
| --- | --- | --- | --- |
| Sincronización automática | Desactivada, Cada minuto, Cada 5 minutos, Cada 15 minutos, Cada hora | Cada 5 minutos | En la ventana, en este equipo |
| Nom affiché (*Nombre visible*; tarjeta Votre identité, *Su identidad*) | Texto libre, **Guardar el nombre** | Ninguno | Firmado e inscrito en el registro del servidor |

El núcleo solo se conecta al servidor durante una sincronización o una acción de uso compartido, y
solo con el servidor vinculado. El botón **Sincronizar**, en la parte superior de
la ventana, inicia una sincronización en cualquier momento. Consulte
[Unirse a un servidor](../equipe/index.md).

## Ajustes de la extensión { #reglages-de-lextension }

La ventana de la extensión tiene sus propios ajustes: **Clés d'accès** (*Llaves de acceso*;
desactivadas de forma predeterminada) y el generador (longitud 20, símbolos marcados). Consulte
[Llaves de acceso](cles-d-acces.md) y [Rellenar y guardar en el navegador](navigateur.md).
