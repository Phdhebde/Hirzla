---
title: Importar desde KeePass o un archivo CSV
description: "Migre a Hirzla desde KeePass, KeePassXC, Bitwarden, Firefox o Chrome: importación de una base KDBX o de un CSV, columnas reconocidas y qué se importa."
---

# Importar desde KeePass o un archivo CSV

Hirzla importa una base de KeePass (KDBX 3.1 o 4) o un archivo CSV exportado de otro gestor de
contraseñas o de un navegador. La importación se hace en **Réglages › Données › Importer**
(*Configuración › Datos › Importar*). El núcleo crea cada entrada en su **casillero personal**;
no se envía nada fuera de su equipo.

![Tarjeta Importer de la configuración y cuadro de diálogo de importación de una base KeePass KDBX](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Importer de la configuración y cuadro de diálogo de importación de una base KeePass KDBX](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Origen | Aplicación | Línea de comandos |
| --- | --- | --- |
| Base de KeePass KDBX | Sí | Sí: `hirzla import-kdbx` |
| Archivo CSV | Sí | No |
| Exportación cifrada de un casillero de Hirzla | Sí | Sí: `hirzla casier importer` (consulte [Exportar un casillero](exporter-un-casier.md)) |

## Desde KeePass o KeePassXC (KDBX) { #depuis-keepass-ou-keepassxc-kdbx }

Es la vía preferible: la base permanece cifrada hasta llegar al núcleo, que la lee y la descifra
él mismo. Ningún archivo en claro pasa por el disco.

1. Haga clic en **Importer depuis KeePass (KDBX)…** (*Importar desde KeePass, KDBX…*).
2. Haga clic en **Choisir la base…** (*Elegir la base…*) y elija el archivo `.kdbx`.
3. Escriba la **Mot de passe de la base KeePass** (*Contraseña de la base de KeePass*). Si la base
   está protegida por un archivo de clave, elíjalo con **Fichier clé…** (*Archivo de clave…*);
   deje la contraseña vacía si la base no tiene.
4. Haga clic en **Importer** (*Importar*). Un informe indica lo que se ha creado y lo que no.

![Informe de una importación de KeePass: secretos importados y elementos no importados](/assets/captures/import-kdbx-compte-rendu-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Informe de una importación de KeePass: secretos importados y elementos no importados](/assets/captures/import-kdbx-compte-rendu-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Bases admitidas { #bases-acceptees }

| | Admitido | Rechazado |
| --- | --- | --- |
| Versión del formato | KDBX 3.0, 3.1, 4.0 y 4.1 (KeePass 2, KeePassXC) | KDBX 2 y anteriores (KeePass 1, `.kdb`) |
| Cifrado | AES-256 o ChaCha20 | Twofish |
| Derivación de claves | Argon2d, Argon2id o AES-KDF | |
| Flujo interno | Salsa20 (KDBX 3) o ChaCha20 | ArcFour |
| Protección | Contraseña, archivo de clave o ambos | |
| Archivo de clave | XML versión 1.0 y 2.0, archivo de 32 bytes, 64 caracteres hexadecimales o cualquier otro archivo (tomado por su huella SHA-256), como KeePass | Un archivo XML de clave ilegible |
| Tamaño | Archivo de hasta 64 MiB | Por encima |

!!! warning "Limitación"
    Una base rechazada por su formato muestra todavía un mensaje antiguo, «seules les bases
    KDBX 4 (Argon2d ou Argon2id, AES-256 ou ChaCha20) protégées par un mot de passe seul sont
    importées» (*solo se importan las bases KDBX 4, Argon2d o Argon2id, AES-256 o ChaCha20,
    protegidas solo por contraseña*). Este mensaje es inexacto: se admiten las bases KDBX 3.1, el
    AES-KDF y los archivos de clave. El rechazo se debe a otro punto de la tabla anterior, casi
    siempre Twofish o una base KDBX 2. La próxima versión muestra un mensaje exacto.

### Qué se importa { #ce-qui-est-repris }

| Elemento de KeePass | En Hirzla |
| --- | --- |
| Título, usuario, contraseña, dirección, notas | Los mismos campos |
| Grupos | Una carpeta del casillero personal, en el mismo lugar |
| Etiquetas | Etiquetas |
| Campos personalizados | Campos personalizados, ocultos si lo estaban |
| Archivos adjuntos | Archivos adjuntos del secreto (64 por entrada, 100 MiB cada uno como máximo) |
| Referencias entre entradas (`{REF:…@I:…}`) | Sustituidas por el valor al que apuntan |
| TOTP de KeePassXC (`otp`), de KeePass 2 (`TimeOtp-*`) y de KeeTrayTOTP | TOTP del secreto |
| Caducidad, autoescritura de KeePass, HOTP, TOTP no convertibles (Steam, fuera de límites) | Conservados tal cual en campos |
| Historial de las entradas, papelera de KeePass | No se importan; se contabilizan en el informe |

!!! warning "Limitación"
    Los archivos adjuntos importados se conservan en la bóveda, pero la aplicación 2.2.0 todavía
    no sabe mostrarlos ni guardarlos en el disco. Acompañan al secreto en una
    [exportación de casillero](exporter-un-casier.md).

En la línea de comandos:

```sh
hirzla import-kdbx ancienne-base.kdbx
hirzla import-kdbx ancienne-base.kdbx --fichier-cle ancienne-base.keyx
```

## Desde un archivo CSV { #depuis-un-fichier-csv }

La importación CSV solo existe en la aplicación.

1. Exporte sus contraseñas en CSV desde su gestor actual o desde su navegador.
2. En **Réglages › Données › Importer**, haga clic en **Importer un fichier CSV…** (*Importar un
   archivo CSV…*) y elija el archivo.
3. Lea el informe y, luego, elimine el archivo CSV.

![Informe de una importación CSV, con el recordatorio de eliminar el archivo](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Informe de una importación CSV, con el recordatorio de eliminar el archivo](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Hirzla no decide en función del software de origen: lee los nombres de columna de la primera
fila. Así se reconocen las exportaciones CSV de KeePass, KeePassXC, Bitwarden, Firefox y Chrome,
igual que cualquier hoja de cálculo cuya primera fila nombre las columnas. La guía
[Importar por CSV](../guides/migrer-csv.md) detalla las exportaciones de cada programa.

### Columnas reconocidas { #colonnes-reconnues }

En los nombres de columna se ignoran las mayúsculas y los acentos; `_`, `-` y `'` equivalen a un
espacio (`login_uri` equivale a `login uri`). Una columna con un nombre desconocido se ignora. Si
un nombre aparece dos veces, cuenta la primera columna.

| Función | Nombres de columna reconocidos |
| --- | --- |
| Título | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Usuario | `username`, `user name`, `user`, `login`, `login_username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Contraseña | `password`, `login_password`, `mot de passe`, `pass`, `passwd` |
| Dirección web | `url`, `uri`, `login_uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notas | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Grupo | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favorito | `favorite`, `favourite`, `favori`, `fav` (valores `1`, `true`, `yes`, `oui`, `vrai`, `x`) |
| Tipo | `type` (valor `note`, `securenote` o `secure note`: la fila se convierte en una nota) |
| TOTP | `totp`, `login_totp`, `otp`, `otpauth` |

La primera fila debe nombrar al menos una columna de **contraseña** o de **notas**, y al menos
una columna de **título**, **dirección web** o **usuario**. Si no, el archivo se rechaza
(«Colonnes non reconnues…», *Columnas no reconocidas…*).

### Cómo se crea cada fila { #comment-chaque-ligne-est-creee }

- Una fila sin contraseña ni notas se ignora (se contabiliza como «sans mot de passe ni note»,
  *sin contraseña ni nota*).
- Una fila que solo tiene notas, o cuyo tipo es `note`, se convierte en una **Note** (*Nota*).
  Las demás se convierten en **Mots de passe** (*Contraseñas*).
- Sin título, el título es el host de la dirección; si no, el usuario; si no, «Sans titre» (*Sin
  título*).
- Varias direcciones en una misma celda, una por línea, se convierten en varias direcciones web.
- El **grupo** se convierte en una **etiqueta** (sin su nivel raíz, «Root», «Racine»…), no en una
  carpeta. Para conservar las carpetas de una base de KeePass, es preferible la importación KDBX.
- Los códigos **TOTP** de un CSV **no** se importan: el informe los contabiliza. Añádalos después
  en cada secreto, o use la importación KDBX.

### Formato del archivo { #format-du-fichier }

| | |
| --- | --- |
| Codificación | Solo UTF-8 (un archivo en Latin-1 se rechaza) |
| Separador | Coma, punto y coma o tabulación, detectado automáticamente |
| Comillas | Celdas entre comillas, que pueden ocupar varias líneas |
| Límites | 32 MiB, 100 000 filas, 64 columnas, 1 MiB por celda |

!!! warning "Elimine el archivo CSV de inmediato"
    Una exportación CSV contiene todas sus contraseñas **en claro**. Elimínela en cuanto termine
    la importación y, luego, vacíe la papelera del sistema. En un disco SSD, el borrado físico no
    está garantizado: haga la exportación en un soporte que controle.

## Después de la importación { #apres-limport }

- Compruebe algunas entradas y, luego, cree un [kit de recuperación](recouvrement.md) si todavía
  no lo ha hecho.
- Importar dos veces el mismo archivo crea duplicados: Hirzla no fusiona.
- Conserve su base anterior unos días, el tiempo de validar la migración, y luego elimínela.
- Para pasar de KeePass a Hirzla paso a paso, consulte la guía
  [Pasar de KeePass a Hirzla](../guides/quitter-keepass.md).
