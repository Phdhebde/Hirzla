---
title: Referencia de la configuración
description: Todos los ajustes de la aplicación Hirzla, pestaña por pestaña (General, Seguridad, Datos) y en la vista Servidor, con sus valores predeterminados.
---

# Referencia de la configuración

Esta página enumera cada ajuste de la aplicación de escritorio Hirzla 2.2.0, con su valor
predeterminado y el lugar donde se guarda. Abra **Réglages** (*Configuración*) en el panel
izquierdo: sus tres pestañas, **Général** (*General*), **Sécurité** (*Seguridad*) y **Données**
(*Datos*), se recorren con el ratón o con ++arrow-left++ y ++arrow-right++. Los ajustes del modo
Servidor están en la vista **Serveur** (*Servidor*).

Los ajustes se guardan en tres lugares:

| Dónde | Qué se guarda | Alcance |
| --- | --- | --- |
| En la bóveda | Bloqueo, portapapeles, suspensión, sesión | La bóveda, sea cual sea el equipo que la desbloquee |
| En este equipo (`preferences.json`) | Área de notificación, avisos de escritura, permiso de Windows Hello / Touch ID | Este equipo |
| En la ventana de la aplicación | Tema, duración de visualización, sincronización automática, bloque «Bien démarrer» oculto | Este equipo |

![Configuración, pestaña Général: tarjetas Affichage y Sur ce poste](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Configuración, pestaña Général: tarjetas Affichage y Sur ce poste](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Pestaña General { #onglet-general }

### Visualización { #affichage }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Thème (*Tema*) | Celui du système (*El del sistema*), Clair (*Claro*), Sombre (*Oscuro*) | El del sistema |
| Durée d'affichage d'un secret révélé (*Duración de visualización de un secreto revelado*) | 5, 10, 15 o 30 segundos | 15 segundos |

Estas dos opciones se aplican de inmediato.

### En este equipo { #sur-ce-poste }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Garder Hirzla dans la zone de notification (*Mantener Hirzla en el área de notificación*) | Marcado o no | Marcado |
| Applications sans avertissement de saisie (*Aplicaciones sin aviso de escritura*) | Lista de las aplicaciones para las que marcó «Ne plus m'avertir pour cette application» (*No volver a avisarme para esta aplicación*) | Vacía |

Si está marcado, cerrar la ventana la oculta sin bloquear la bóveda; si no, cerrar la ventana
bloquea la bóveda y cierra Hirzla. En un escritorio sin área de notificación, la ayuda indica «Ce
bureau n'a pas de zone de notification : fermer la fenêtre verrouille le coffre et arrête
Hirzla.» (*Este escritorio no tiene área de notificación: cerrar la ventana bloquea la bóveda y
cierra Hirzla.*). Consulte [Bloquear y desbloquear](deverrouillage.md).

En la lista de aplicaciones, **Avertir de nouveau** (*Volver a avisar*) restablece el aviso para
una aplicación, y **Avertir de nouveau pour toutes** (*Volver a avisar para todas*), para todas.
Consulte [Autocompletado](saisie-automatique.md).

![Tarjeta Sur ce poste: área de notificación y aplicaciones sin aviso de escritura](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Sur ce poste: área de notificación y aplicaciones sin aviso de escritura](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Pestaña Seguridad { #onglet-securite }

### Bóveda { #coffre }

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Bloqueo automático tras inactividad | 1, 2, 5, 10, 15 o 30 minutos, 1, 4 u 8 horas | 5 minutos |
| Borrado del portapapeles tras una copia | 10, 20 o 30 segundos, 1, 2 o 5 minutos | 30 segundos |
| Bloquear también la bóveda: al suspender el equipo | Marcado o no | Marcado |
| Bloquear también la bóveda: al bloquear su sesión | Marcado o no | Marcado |

Haga clic en **Enregistrer les réglages** (*Guardar la configuración*; «Réglages du coffre
enregistrés.», *Configuración de la bóveda guardada.*). Estos ajustes se guardan en la bóveda. La
bóveda también se bloquea cuando sale de Hirzla.

La tarjeta muestra también la «Version du noyau» (*Versión del núcleo*) y la «Version de
l'application» (*Versión de la aplicación*).

En la línea de comandos, `hirzla settings` admite valores fuera de estas listas: bloqueo de
30 segundos a 24 horas, portapapeles de 5 a 600 segundos. Un valor así aparece tal cual en la
lista de la aplicación.

![Tarjeta Coffre: bloqueo a los 5 minutos, portapapeles 30 segundos, suspensión y sesión marcadas](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Coffre: bloqueo a los 5 minutos, portapapeles 30 segundos, suspensión y sesión marcadas](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0). En modo
    Servidor, una política de la organización podrá limitar el plazo de bloqueo y el de borrado
    del portapapeles: se aplicará el valor más estricto. Consulte
    [Tipos de cuenta y política de la organización](../equipe/organisation.md).

### Contraseña maestra { #mot-de-passe-maitre }

Campos «Mot de passe actuel» (*Contraseña actual*), «Nouveau mot de passe» (*Nueva contraseña*;
12 caracteres como mínimo) y «Confirmation» (*Confirmación*), botón **Changer le mot de passe**
(*Cambiar la contraseña*). El núcleo vuelve a sellar la clave de la bóveda; sus secretos no se
vuelven a cifrar, y la contraseña anterior ya no desbloquea la bóveda.

### Desbloqueo { #deverrouillage }

| Elemento | Predeterminado |
| --- | --- |
| Lista de los métodos y su estado | Solo la contraseña maestra, «Toujours valable» (*Siempre válido*) |
| Autoriser Windows Hello / Touch ID (*Permitir Windows Hello / Touch ID*) | Desmarcado (se guarda en este equipo) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*Añadir llave de seguridad FIDO2… / Windows Hello… / Touch ID…*) | Según lo que permita el equipo |
| Retirer (*Retirar*) | Solo en el último método |

Consulte [Bloquear y desbloquear](deverrouillage.md).

### Kit de recuperación { #kit-de-recouvrement }

| Ajuste | Límites | Predeterminado |
| --- | --- | --- |
| Parts à créer (*Partes que crear*) | 2 a 16 | 3 |
| Parts nécessaires (*Partes necesarias*) | 2 a 16 | 2 |

**Créer le kit…** (*Crear el kit…*) escribe las partes en una carpeta elegida; pasa a ser
**Remplacer le kit…** (*Sustituir el kit…*) cuando existe un kit. **Retirer le kit** (*Retirar el
kit*) lo elimina. Consulte [Kit de recuperación y contraseña maestra](recouvrement.md).

### Protección de los procesos { #protection-des-processus }

Una tabla, de solo lectura, indica para el **Noyau** (*Núcleo*) y la **Application**
(*Aplicación*) el estado de tres medidas del sistema:

| Medida | Significado |
| --- | --- |
| Mémoire hors fichier d'échange (*Memoria fuera del archivo de paginación*) | La memoria del proceso no se escribe en el disco |
| Vidages mémoire interdits (*Volcados de memoria prohibidos*) | Un bloqueo del programa no escribe la memoria en un archivo |
| Traçage interdit (*Depuración prohibida*) | Otro programa no puede leer la memoria del proceso |

Cada medida está «Appliquée» (*Aplicada*), «Partielle» (*Parcial*), «Impossible sur ce système»
(*Imposible en este sistema*), «Échec» (*Fallo*) o «Non tentée (moteur web)» (*No intentada,
motor web*). El bloqueo de la memoria solo es posible en Linux, y solo si el sistema lo permite
(`LimitMEMLOCK=infinity` para el servicio, por ejemplo): consulte
[Modelo de amenazas y limitaciones](../securite/modele-de-menace.md).

## Pestaña Datos { #onglet-donnees }

| Tarjeta | Qué hace | Página |
| --- | --- | --- |
| Importer (*Importar*) | **Importer un fichier CSV…** (*Importar un archivo CSV…*), **Importer depuis KeePass (KDBX)…** (*Importar desde KeePass, KDBX…*), **Importer un export de casier…** (*Importar una exportación de casillero…*); todo va al casillero personal, salvo la exportación de casillero, que crea un casillero nuevo | [Importar](importer.md) |
| Export chiffré d'un casier (*Exportación cifrada de un casillero*) | «Casier» (*Casillero*) y luego «Phrase de passe tirée par Hirzla (huit mots, recommandé)» (*Frase de contraseña generada por Hirzla, ocho palabras, recomendado*; predeterminado) o «Mot de passe choisi» (*Contraseña elegida*; 16 caracteres como mínimo), y **Exporter…** (*Exportar…*) | [Exportar un casillero](exporter-un-casier.md) |
| Supprimer ce coffre (*Eliminar esta bóveda*) | **Supprimer ce coffre…** (*Eliminar esta bóveda…*) borra de este equipo la bóveda mostrada, tras dos confirmaciones | [Eliminar una bóveda](supprimer-un-coffre.md) |

## Vista Servidor { #vue-serveur }

En modo Servidor, los ajustes de la conexión están en **Serveur**, no en **Réglages**:

| Ajuste | Opciones | Predeterminado | Se guarda |
| --- | --- | --- | --- |
| Synchronisation automatique (*Sincronización automática*) | Désactivée (*Desactivada*), Toutes les minutes (*Cada minuto*), Toutes les 5 minutes (*Cada 5 minutos*), Toutes les 15 minutes (*Cada 15 minutos*), Toutes les heures (*Cada hora*) | Cada 5 minutos | En la ventana, en este equipo |
| Nom affiché (*Nombre visible*; tarjeta Votre identité, *Su identidad*) | Texto libre, **Enregistrer le nom** (*Guardar el nombre*) | Ninguno | Firmado e inscrito en el registro del servidor |

El núcleo solo se conecta al servidor durante una sincronización o una acción de uso compartido, y
solo con el servidor vinculado. El botón **Synchroniser** (*Sincronizar*), en la parte superior de
la ventana, inicia una sincronización en cualquier momento. Consulte
[Unirse a un servidor](../equipe/index.md).

## Configuración de la extensión { #reglages-de-lextension }

La ventana de la extensión tiene su propia configuración: **Clés d'accès** (*Llaves de acceso*;
desactivadas de forma predeterminada) y el generador (longitud 20, símbolos marcados). Consulte
[Llaves de acceso](cles-d-acces.md) y [Rellenar y guardar en el navegador](navigateur.md).
