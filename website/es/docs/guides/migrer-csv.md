---
title: Importar desde un navegador o un gestor (CSV)
description: "Importe sus contraseñas en Hirzla desde Chrome, Firefox, Bitwarden o 1Password mediante CSV: columnas reconocidas, importación, eliminación del archivo."
---

# Importar desde un navegador o un gestor (CSV)

Para pasar a Hirzla desde un navegador (Chrome, Edge, Firefox…) u otro gestor de contraseñas
(Bitwarden, 1Password…), exporte sus credenciales a un archivo CSV, importe ese archivo en la
aplicación de escritorio (Réglages › Données › **Importer un fichier CSV…**, *Ajustes › Datos ›
Importar un archivo CSV…*) y después elimine el CSV, que contiene sus contraseñas en claro. Esta
página detalla cada paso y las columnas que Hirzla reconoce realmente.

¿Viene de KeePass o KeePassXC? Es preferible importar directamente la base `.kdbx`, sin archivo
en claro: consulte [Pasar de KeePass a Hirzla](quitter-keepass.md).

## Antes de empezar { #avant-de-commencer }

- Cree primero su bóveda Hirzla ([Primeros pasos](../utiliser/index.md)).
- Prevea una carpeta local para el archivo exportado, fuera de cualquier carpeta sincronizada con
  una nube (OneDrive, iCloud Drive, Dropbox…): el CSV se copiaría allí en claro.
- La importación CSV solo se hace en la **aplicación de escritorio**: la línea de comandos
  `hirzla` no tiene ningún comando de importación CSV.

## 1. Exportar sus credenciales { #1-exporter-vos-identifiants }

Los menús que se indican a continuación son los de los programas correspondientes: pueden cambiar
de una versión a otra. Elija siempre el formato **CSV**, sin cifrar.

=== "Chrome, Edge, Brave"

    Abra el gestor de contraseñas del navegador (en Chrome:
    `chrome://password-manager/settings`) y después la acción de exportar contraseñas. El
    navegador le pide la contraseña de su sesión y guarda un archivo `.csv`.

=== "Firefox"

    Abra `about:logins`, después el menú de la página y la acción de exportar credenciales.
    Firefox escribe un archivo `.csv`.

=== "Bitwarden"

    En la caja fuerte web o en la aplicación de escritorio, utilice la exportación de la caja
    fuerte y elija el formato `.csv` (no `.json` ni el formato cifrado).

=== "Otro gestor u hoja de cálculo"

    Exporte en formato CSV. Abra después el archivo en un editor de texto para comprobar que la
    **primera línea** nombra las columnas (consulte la tabla más abajo). También puede usar una
    hoja de cálculo para renombrar una columna antes de la importación; en ese caso, guarde en
    CSV UTF-8.

## 2. Importar en Hirzla { #2-importer-dans-hirzla }

1. Desbloquee su bóveda en la aplicación de escritorio.
2. Vaya a Réglages › Données. En la tarjeta **Importer** (*Importar*), haga clic en
   **Importer un fichier CSV…**.
3. Elija el archivo exportado.
4. Lea el informe: número de secretos importados, líneas ignoradas o rechazadas, códigos TOTP no
   importados, y el recordatorio «Pensez à supprimer le fichier CSV : il contient vos mots de
   passe en clair.» (*Recuerde eliminar el archivo CSV: contiene sus contraseñas en claro.*).

![Tarjeta Importer de los ajustes, con el informe de una importación CSV](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Importer de los ajustes, con el informe de una importación CSV](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Cada línea se convierte en un secreto, creado por el núcleo en su **casillero personal**. El
archivo se lee en su equipo y no se envía nada a ninguna otra parte.

## Columnas reconocidas { #colonnes-reconnues }

Hirzla reconoce una columna por su **encabezado**, en la primera línea del archivo. Se ignoran
las mayúsculas y los acentos, y `_`, `-` o un apóstrofo equivalen a un espacio: `login_uri`,
`Login URI` y `login uri` son equivalentes. Una columna cuyo encabezado no figure en esta tabla
se ignora.

| En qué se convierte la columna | Encabezados reconocidos |
| --- | --- |
| Título | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Usuario | `username`, `user name`, `user`, `login`, `login username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Contraseña | `password`, `login password`, `mot de passe`, `pass`, `passwd` |
| Dirección web | `url`, `uri`, `login uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notas | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Etiqueta (a partir de un grupo) | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favorito | `favorite`, `favourite`, `favori`, `fav` |
| Tipo | `type` |
| Código TOTP (no importado) | `totp`, `login totp`, `otp`, `otpauth` |

Reglas de interpretación:

- **Columnas obligatorias.** La primera línea debe nombrar al menos una columna de contraseña o
  de notas, **y** al menos una columna de título, de dirección o de usuario. Si no, el archivo se
  rechaza.
- **Título ausente.** Hirzla toma el nombre de host de la dirección, luego el usuario, luego
  «Sans titre» (*Sin título*). Es el caso de las exportaciones de Firefox, que no tienen columna
  de título.
- **Varias direcciones** en una celda, una por línea, dan lugar a varias direcciones web.
- **Grupo o carpeta.** El valor se convierte en una **etiqueta**, no en una carpeta de Hirzla. Se
  elimina un primer nivel llamado «Root», «Racine», «KeePass», «Database» o «Base de données»
  (`Root/Internet/Forums` da la etiqueta `Internet/Forums`).
- **Favorito.** `1`, `true`, `yes`, `oui`, `vrai` o `x` marcan el secreto como favorito.
- **Tipo.** `note`, `securenote` o `secure note` crean una **Note** (*Nota*). Una línea sin
  usuario ni contraseña pero con notas también se convierte en una nota. Una nota solo conserva
  su título y sus notas.
- **Línea vacía.** Una línea sin contraseña ni nota se ignora y se cuenta.
- **Gana la primera columna.** Si dos columnas tienen la misma función, solo se lee la primera.

!!! warning "Limitación"
    Los códigos TOTP de un archivo CSV **no se importan**: el informe indica «N code(s) TOTP non
    importé(s)» (*N código(s) TOTP no importado(s)*). Añádalos después a mano, modificando el
    secreto (campo **Double authentification (TOTP)**, *Autenticación de doble factor (TOTP)*).
    Los campos personalizados, los archivos adjuntos, las etiquetas de origen (columna `tags`) y
    el historial tampoco pasan por el CSV.

### Ejemplos de exportaciones { #exemples-dexports }

| Origen | Encabezados típicos | Lo que lee Hirzla |
| --- | --- | --- |
| Chrome y derivados | `name`, `url`, `username`, `password`, y `note` según la versión | todo |
| Firefox | `url`, `username`, `password`, y después columnas técnicas | dirección, usuario, contraseña; título tomado de la dirección |
| Bitwarden | `folder`, `favorite`, `type`, `name`, `notes`, `fields`, `reprompt`, `login_uri`, `login_username`, `login_password`, `login_totp` | todo salvo `fields`, `reprompt` y el TOTP |
| KeePassXC | `Group`, `Title`, `Username`, `Password`, `URL`, `Notes`, `TOTP`, … | todo salvo el TOTP; el grupo se convierte en una etiqueta |

Para otro gestor, compare la primera línea de su archivo con la tabla de columnas reconocidas. Si
un encabezado es distinto (por ejemplo, `Web Address`), renómbrelo en un editor de texto antes de
la importación.

### Formato del archivo { #format-du-fichier }

| Aspecto | Requisito |
| --- | --- |
| Codificación | UTF-8 (con o sin marca de orden de bytes) |
| Separador | coma, punto y coma o tabulación, deducido a partir de la primera línea |
| Comillas | se admiten celdas entre comillas, con `""` para una comilla |
| Tamaño | 32 MiB, 100 000 líneas, 64 columnas, 1 MiB por celda como máximo |

Posibles mensajes de rechazo: «Fichier refusé : il n'est pas encodé en UTF-8.» (*Archivo
rechazado: no está codificado en UTF-8.*), «Fichier refusé : un guillemet ouvert n'est jamais
fermé.» (*Archivo rechazado: unas comillas abiertas nunca se cierran.*), «Colonnes non reconnues :
la première ligne doit nommer au moins une colonne « mot de passe » (password) ou « notes ». »
(*Columnas no reconocidas: la primera línea debe nombrar al menos una columna «mot de passe»
(password) o «notes».*). Las líneas que el núcleo rechaza (valor demasiado largo o no permitido)
se enumeran por número; las demás se importan.

## 3. Eliminar el archivo CSV { #3-supprimer-le-fichier-csv }

El CSV contiene todas sus contraseñas **en claro**. Elimínelo en cuanto haya verificado la
importación:

1. Elimine el archivo y después vacíe la papelera del sistema.
2. Elimine también cualquier copia: descargas del navegador, archivo adjunto de correo, memoria
   USB, carpeta sincronizada.
3. Si el archivo ha pasado por una carpeta sincronizada, elimínelo también de la papelera del
   servicio en línea.

!!! warning "Limitación"
    En un SSD o en un sistema de archivos con registro en diario, eliminar un archivo no
    garantiza el borrado físico de su contenido. Si el CSV ha permanecido en un disco sin cifrar
    o en una nube, considere expuestas las contraseñas afectadas y cambie las más importantes.

## 4. Después de la importación { #4-apres-limport }

1. Compruebe algunos secretos: usuario, contraseña, dirección.
2. Añada los códigos TOTP que no se hayan importado.
3. Organice sus secretos en [carpetas](../utiliser/casiers-et-dossiers.md) si es necesario.
4. Instale la [extensión de navegador](../installer/extension.md). Después, desactive el gestor
   de contraseñas integrado del navegador, para evitar dos propuestas de autorrelleno, y elimine las
   contraseñas que guardaba si ya no las necesita.
5. Cree su [kit de recuperación](../utiliser/recouvrement.md) si aún no lo ha hecho.

## Consulte también { #voir-aussi }

- [Importar secretos](../utiliser/importer.md)
- [Elegir una contraseña maestra](mot-de-passe-maitre.md)
