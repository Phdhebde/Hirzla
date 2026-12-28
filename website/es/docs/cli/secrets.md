---
title: Secretos, TOTP y generador por línea de comandos
description: "Gestione las contraseñas de la bóveda con hirzla: leer, crear, generar, códigos TOTP, conexiones SSH y RDP, carpetas, importar KeePass, exportar cifrado."
---

# Secretos, TOTP, conexiones, generador, carpetas e importación

Esta página describe los comandos de `hirzla` que leen y escriben los secretos de la bóveda:
contraseñas, códigos TOTP, conexiones SSH y RDP, claves SSH, generador, carpetas, importación
de KeePass y exportación cifrada de un casillero. La bóveda debe estar desbloqueada
(`hirzla unlock`), salvo para `gen`, que inicia el núcleo por sí solo. Para el portapapeles y
el uso en scripts, consulte [Primeros pasos](index.md).

## Designar un secreto { #designer-un-secret }

| Forma | Significado |
| --- | --- |
| `NOM` | Título exacto del secreto, sin distinguir mayúsculas de minúsculas, entre los secretos activos (fuera de la papelera). Si varios secretos tienen ese título, la CLI los lista en la salida de error y pide que se precise con `--id`. |
| `--id ID` | Comienzo del identificador mostrado por `ls` (al menos 4 dígitos hexadecimales). Papelera incluida. |

Campos (`--champ`): `titre`, `identifiant`, `mot-de-passe`, `notes` (también `title`,
`username`, `password`, `note`).

`CASIER` (opción `--casier`): nombre de un casillero (`Personnel` para su casillero personal) o
comienzo de su identificador, al menos 4 dígitos hexadecimales.

## Leer y escribir secretos { #lire-et-ecrire-des-secrets }

### `ls` { #ls }

Lista los secretos, sin su valor.

```text
hirzla ls [RECHERCHE] [--corbeille] [--casier CASIER]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `RECHERCHE` | texto | ninguna | Conserva solo los secretos que coinciden. |
| `--corbeille` | ninguno | ausente | Incluye los secretos de la papelera. |
| `--casier` | casillero | todos | Lista solo ese casillero (nombre o inicio del identificador). Desde 2.6.0. |

Cada línea indica el identificador (8 dígitos hexadecimales), el tipo, el título y el nombre de
usuario.

```sh
hirzla ls messagerie
```

### `get` { #get }

Entrega un valor: en la salida estándar si no es un terminal; si no, en el portapapeles, que se
borra tras el plazo configurado.

```text
hirzla get NOM | --id ID [--champ CHAMP] [--stdout]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--champ` | campo | `mot-de-passe` (`notes` para una nota) | Campo que se entrega. |
| `--id` | identificador | ninguno | Designa el secreto por su identificador en lugar del título. |
| `--stdout` | ninguno | ausente | Escribe el valor en la salida estándar incluso en un terminal. |

```sh
hirzla get Messagerie --champ identifiant
```

### `set` { #set }

Crea el secreto NOM, o modifica el secreto activo con el mismo título. El valor se pide dos
veces en el terminal o se lee en la primera línea de la entrada estándar.

```text
hirzla set NOM [--identifiant U] [--url URL]… [--tag T]… [--note] [--generer [LONGUEUR]]
               [--casier CASIER] [--retirer-url URL]… [--retirer-tag T]…
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--identifiant` | texto | ninguno | Usuario. |
| `--url` | dirección, repetible | ninguna | Añade una dirección. |
| `--tag` | texto, repetible | ninguna | Añade una etiqueta. |
| `--note` | ninguno | ausente | Crea una nota segura. Fuera de un terminal, se lee toda la entrada estándar (1 MiB como máximo). |
| `--generer` | longitud opcional | 24 | Genera el valor en lugar de pedirlo, con todas las familias de caracteres. No usa los modos ni los perfiles de `gen`. |
| `--casier` | casillero | casillero personal | Casillero donde se crea el secreto. También limita a ese casillero la búsqueda de un secreto existente. |
| `--retirer-url` | dirección, repetible | ninguna | Secreto existente: retira una dirección. Desde 1.2.0. |
| `--retirer-tag` | texto, repetible | ninguna | Secreto existente: retira una etiqueta. Desde 1.2.0. |

En un secreto existente, si solo indica direcciones o etiquetas (sin `--identifiant` ni
`--generer`), el valor no se vuelve a pedir.

Respuesta: «Secreto creado.», «Secreto modificado.» o «Nada que modificar.»

```sh
hirzla set Messagerie --identifiant moi@exemple.fr --url https://mail.exemple.fr --generer 32
```

Para un valor generado con un modo o un perfil, use `gen`:

```sh
hirzla gen --mode phrase 7 | hirzla set "Wi-Fi bureau"
```

### `rm` { #rm }

Envía un secreto a la papelera, o lo elimina definitivamente.

```text
hirzla rm NOM | --id ID [--purger]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--purger` | ninguno | ausente | Eliminación definitiva, sin pasar por la papelera. |
| `--id` | identificador | ninguno | Designa el secreto por su identificador. |

```sh
hirzla rm "Ancien compte"
```

### `restore` { #restore }

Saca un secreto de la papelera, o restablece una versión anterior (que pasa a ser una nueva
versión).

```text
hirzla restore NOM | --id ID [--version N]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--version` | número, a partir de 1 | ninguna | Restablece la versión N mostrada por `history`. |
| `--id` | identificador | ninguno | Designa el secreto por su identificador (útil para un secreto de la papelera). |

```sh
hirzla restore --id 3f9a
```

### `history` { #history }

Muestra las versiones de un secreto, empezando por la más reciente: número, fecha (UTC),
título, estado y campos modificados. Con `--version` y `--champ`, entrega un campo de una
versión, como `get`.

```text
hirzla history NOM | --id ID [--version N --champ CHAMP] [--stdout]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--version` | número | ninguna | Versión que se lee. Va con `--champ`. |
| `--champ` | campo | ninguno | Campo que se entrega. Va con `--version`. |
| `--stdout` | ninguno | ausente | Escribe el valor en la salida estándar incluso en un terminal. |

```sh
hirzla history Messagerie --version 2 --champ mot-de-passe --stdout
```

## Generador { #generateur }

### `gen` { #gen }

Genera una contraseña y la entrega como `get`. La entropía se escribe en la salida de error:
«Entropie : X bits (Y face à une recherche quantique).» (*entropía: X bits, Y frente a una
búsqueda cuántica*). `gen` inicia el núcleo si es necesario y no guarda nada en la bóveda.
Consulte también [Generador](../utiliser/generateur.md).

```text
hirzla gen [TAILLE] [--mode MODE] [options du mode] [--stdout]
hirzla gen --profil PROFIL [--stdout]
```

| Modo (`--mode`) | TAILLE (por defecto; límites) | Opciones permitidas |
| --- | --- | --- |
| `caracteres` (por defecto) | caracteres (24; de 8 a 256) | `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles`, `--min`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition`, `--lettre-en-tete` |
| `phrase` | palabras (6; de 3 a 32) | `--separateur`, `--majuscule`, `--chiffres` |
| `prononcable` | sílabas (9; de 4 a 128) | `--majuscule`, `--chiffres`, `--sans-ambigus` |
| `pin` | dígitos (6; de 4 a 12) | `--sans-repetition`, `--sans-suite` |
| `modele` (implícito con `--modele`) | sin TAILLE | `--modele`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition` |

Se rechaza una opción que no se aplica al modo elegido.

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles` | ninguno | todas las familias | Retira una familia de caracteres. |
| `--min` | `MIN,MAJ,CHIFFRES,SYMBOLES` | 1 por familia elegida | Número mínimo de cada familia (9 como máximo cada una). |
| `--symboles` | lista | `!#$%&()*+,-./:;<=>?@[]^_{\|}~` | Símbolos permitidos. |
| `--exclure` | lista | ninguno | Caracteres que no se deben generar nunca. |
| `--sans-ambigus` | ninguno | ausente | Descarta `0 O o 1 l I`. |
| `--memes-touches` | ninguno | ausente | Solo las letras que se escriben con las mismas teclas en AZERTY y en QWERTY (se descartan dígitos y símbolos). |
| `--sans-repetition` | ninguno | ausente | Nunca dos veces seguidas el mismo carácter. |
| `--lettre-en-tete` | ninguno | ausente | Empieza por una letra. |
| `--sans-suite` | ninguno | ausente | Modo `pin`: sin tres dígitos consecutivos en orden ascendente o descendente (`123`, `987`). |
| `--separateur` | un carácter ASCII que no sea letra ni dígito | `-` | Modo `phrase`: separador de las palabras. |
| `--majuscule` | ninguno | ausente | Modo `phrase`: mayúscula al principio de cada palabra. Modo `prononcable`: primera letra en mayúscula. |
| `--chiffres` | de 0 a 4 | 0 | Modo `phrase`: un número de N dígitos colocado entre las palabras. Modo `prononcable`: un último bloque de N dígitos. |
| `--modele` | patrón | ninguno | `a` minúscula, `A` mayúscula, `9` dígito, `#` símbolo, `*` cualquier carácter; `\x` para una `x` literal; la puntuación y el espacio se copian tal cual, y se rechaza cualquier otra letra o dígito. 256 bytes como máximo. |
| `--profil` | perfil | ninguno | Ajustes predefinidos (véase más abajo). Excluye TAILLE, `--mode` y cualquier otra opción salvo `--stdout`. |
| `--stdout` | ninguno | ausente | Escribe el valor en la salida estándar incluso en un terminal. |

Perfiles, todos en modo caracteres:

| Perfil | Ajustes | Entropía objetivo |
| --- | --- | --- |
| `defaut` | 24 caracteres, 2 de cada familia, símbolos `!#$%&*+-=?@^_`, sin ambiguos, sin repetición, letra al principio | 128 bits |
| `longue-duree` | 40 caracteres, 1 de cada familia | 256 bits |
| `site-capricieux` | 16 caracteres, 1 de cada familia, símbolos `-_!`, sin repetición, letra al principio | 80 bits |
| `wifi` | 20 caracteres, sin símbolos, sin ambiguos | 80 bits |
| `compte-de-service` | 32 caracteres, 1 de cada familia, símbolos `-_.+=^~`, sin repetición | 128 bits |

```sh
hirzla gen --mode phrase 6 --separateur . --majuscule
hirzla gen --profil longue-duree --stdout
hirzla gen --modele 'Aaaa-9999-####'
```

Los ajustes imposibles (fuera de límites o contradictorios) se rechazan: «réglages refusés :
hors bornes, contradictoires…» (*ajustes rechazados: fuera de límites, contradictorios…*).

## Códigos TOTP (doble autenticación) { #codes-totp-double-authentification }

### `totp` { #totp }

Desde 1.1.0. Entrega, añade, retira o crea un código TOTP. Una sola acción por comando.
Consulte también [Códigos TOTP](../utiliser/totp.md).

```text
hirzla totp NOM | --id ID [--suivant] [--stdout]
hirzla totp NOM | --id ID --definir
hirzla totp NOM | --id ID --retirer
hirzla totp NOM --creer [--identifiant U] [--casier CASIER] [--tag T]…
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| (ninguna acción) | | | Entrega el código actual, como `get`. El tiempo de validez restante se muestra en la salida de error. |
| `--suivant` | ninguno | ausente | Entrega el código del periodo siguiente. |
| `--stdout` | ninguno | ausente | Escribe el código en la salida estándar incluso en un terminal. |
| `--definir` | ninguno | ausente | Añade o sustituye el TOTP de una contraseña o de un código TOTP. La URI `otpauth://` o el secreto base32 se pide sin eco. |
| `--retirer` | ninguno | ausente | Retira el TOTP de un secreto. |
| `--creer` | ninguno | ausente | Crea un secreto de tipo código TOTP llamado NOM (sin `--id`). La URI o el secreto se pide sin eco. |
| `--identifiant`, `--casier`, `--tag` | consulte `set` | | Solo con `--creer`. |

Se rechazan: las URI HOTP, los códigos de Steam, un secreto demasiado corto, y los códigos de
fuera de 6 a 8 dígitos o con un periodo fuera de 15 a 300 segundos.

```sh
hirzla totp Messagerie --definir
hirzla totp Messagerie
```

## Conexiones SSH y RDP { #connexions-ssh-et-rdp }

Una conexión guarda el host, el puerto, el usuario, la contraseña si la hay, la clave
SSH, los hosts de salto (bastión) y la huella esperada del host. La CLI no abre la conexión:
`connexion voir` muestra el comando `ssh` que debe usarse. Consulte
[SSH y RDP](../utiliser/connexions.md).

### `connexion ssh` y `connexion rdp` { #connexion-ssh-et-connexion-rdp }

```text
hirzla connexion ssh NOM --hote H [--port P] [--identifiant U] [--cle CLÉ] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
hirzla connexion rdp NOM --hote H [--port P] [--identifiant U] [--domaine D] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--hote` | nombre o dirección | obligatorio | Host de destino. |
| `--port` | de 1 a 65535 | 22 (SSH), 3389 (RDP) | Puerto. |
| `--identifiant` | texto | ninguno | Cuenta en el host. |
| `--cle` | título | ninguna | Solo SSH: título de una clave SSH de la bóveda (consulte `cle-ssh ajouter`). |
| `--domaine` | texto | ninguno | Solo RDP: dominio de Windows. |
| `--rebond` | título | ninguno | Título de una conexión SSH de la bóveda que sirve de host de salto. |
| `--empreinte` | texto | ninguna | Huella esperada de la clave del host. |
| `--mot-de-passe` | ninguno | ausente | Pide la contraseña dos veces y la guarda. |
| `--casier` | casillero | casillero personal | Casillero de la conexión. |
| `--tag` | texto, repetible | ninguna | Etiqueta. |

Respuesta: «Conexión creada (id).»

```sh
hirzla connexion ssh "Bastion" --hote bastion.exemple.fr --identifiant admin --cle "Clé admin"
hirzla connexion ssh "Base interne" --hote 10.0.4.12 --rebond "Bastion" --identifiant postgres
```

### `connexion voir` { #connexion-voir }

Muestra la ficha de una conexión, sin contraseña ni notas: tipo, título, host y puerto,
dominio, usuario, presencia de una contraseña, clave SSH y su clave pública, cadena
de hosts de salto (8 como máximo), huella, etiquetas y, para SSH, la línea
`Commande : ssh [-p P] [-J …] identifiant@hôte`.

```text
hirzla connexion voir NOM | --id ID
```

```sh
hirzla connexion voir "Base interne"
```

### `connexion modifier` { #connexion-modifier }

```text
hirzla connexion modifier NOM | --id ID [options de création] [--titre T] [--effacer CHAMP]…
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| opciones de creación | véase más arriba | | Todas salvo `--casier` y `--tag`. |
| `--titre` | texto | ninguno | Nuevo título. |
| `--effacer` | campo, repetible | ninguno | Vacía un campo: `port`, `identifiant`, `domaine`, `mot-de-passe`, `cle`, `rebond`, `empreinte`, `notes`. |

Respuesta: «Conexión modificada.»

```sh
hirzla connexion modifier "Bastion" --port 2222 --effacer empreinte
```

### `cle-ssh ajouter` { #cle-ssh-ajouter }

Guarda una clave SSH privada existente, en formato OpenSSH. El archivo de origen no se
modifica.

```text
hirzla cle-ssh ajouter NOM FICHIER [--publique FICHIER] [--identifiant U] [--phrase]
                       [--casier CASIER] [--tag T]…
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--publique` | archivo | `FICHIER.pub` si existe | Clave pública asociada. |
| `--identifiant` | texto | ninguno | Usuario asociado. |
| `--phrase` | ninguno | ausente | Pide la frase de contraseña de la clave y la guarda. |
| `--casier` | casillero | casillero personal | Casillero de la clave. |
| `--tag` | texto, repetible | ninguna | Etiqueta. |

```sh
hirzla cle-ssh ajouter "Clé admin" ~/.ssh/id_ed25519 --phrase
```

## Perfiles { #profils }

Un perfil guarda los datos de una persona. Vea [Perfiles](../utiliser/secrets.md#profils).

```text
hirzla profil ajouter NOM [--civilite T] [--prenom T] [--autres-prenoms T] [--nom T]
                      [--naissance AAAA-MM-JJ] [--societe T] [--mail M] [--telephone N]
                      [--adresse LIGNE]… [--code-postal C] [--ville V] [--region R] [--pays CODE]
                      [--casier CASIER] [--tag T]…
hirzla profil voir NOM | --id ID
hirzla profil modifier NOM | --id ID [opciones de creación] [--titre T] [--effacer CHAMP]…
```

Una dirección de varias líneas repite `--adresse`. `--pays` espera un código de dos letras. `modifier`
acepta las opciones de creación salvo `--casier` y `--tag`; `--effacer` toma el nombre de una opción sin
sus guiones, o `notes`. `profil voir` no muestra las notas. `get --champ` entrega un dato con ese mismo
nombre.

```sh
hirzla profil ajouter "Personnel" --prenom Marie --nom Durand --mail marie@exemple.fr \
  --adresse "12 rue des Lilas" --adresse "Bâtiment B" --code-postal 01000 --ville Bourg-en-Bresse --pays FR
hirzla get "Personnel" --champ mail
hirzla profil modifier "Personnel" --ville Lyon --effacer telephone
```

## Casilleros y carpetas { #casiers-et-dossiers }

Un secreto pertenece a un casillero (su casillero personal `Personnel`, o un casillero
compartido en modo Servidor) y puede guardarse en una carpeta de ese casillero. Para crear un
casillero compartido y añadirle miembros, consulte
[Servidor, dispositivos, aprobaciones](serveur.md#casiers-partages). Consulte también
[Casilleros y carpetas](../utiliser/casiers-et-dossiers.md).

### `dossier` { #dossier }

Desde 1.1.0. `CHEMIN`: nombres separados por `/` (`Banque/Comptes`), o `#` seguido del
comienzo del identificador de la carpeta (al menos 4 dígitos hexadecimales).

```text
hirzla dossier liste [--casier CASIER]
hirzla dossier creer CHEMIN [--casier CASIER]
hirzla dossier renommer CHEMIN NOM [--casier CASIER]
hirzla dossier deplacer CHEMIN DESTINATION [--casier CASIER]
hirzla dossier supprimer CHEMIN [--oui] [--casier CASIER]
```

| Subcomando | Efecto |
| --- | --- |
| `liste` | Árbol de carpetas, con el número de secretos y el identificador (`#…`) de cada una. |
| `creer` | Crea la carpeta y las carpetas superiores que falten. Respuesta: «Carpeta creada (#id).» |
| `renommer` | Cambia el nombre de la carpeta. |
| `deplacer` | Mueve la carpeta bajo DESTINATION (`/`: la raíz del casillero). |
| `supprimer` | Elimina la carpeta y sus subcarpetas; sus secretos van a la papelera. Sin `--oui`, muestra un resumen y pide escribir `oui` (se requiere un terminal). |

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--casier` | casillero | casillero personal | Casillero cuyas carpetas se gestionan. |
| `--oui` | ninguno | ausente | Solo `supprimer`: sin pregunta. Obligatoria fuera de un terminal. |

```sh
hirzla dossier creer Banque/Comptes
hirzla dossier liste
```

### `mv` { #mv }

Desde 1.1.0. Guarda un secreto en una carpeta de su casillero.

```text
hirzla mv NOM DESTINATION
hirzla mv --id ID DESTINATION
```

DESTINATION: ruta de carpeta, o `/` para la raíz del casillero. Respuesta: «Secret rangé dans
« … ».» (*secreto guardado en «…»*)

```sh
hirzla mv Messagerie Perso/Courriel
```

Con `--casier` (desde 2.6.0), el secreto pasa a **otro casillero** de la misma bóveda:

```text
hirzla mv NOM [DOSSIER] --casier CASIER [--oui]
hirzla mv --id ID [DOSSIER] --casier CASIER [--oui]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `DOSSIER` | ruta | raíz | Carpeta del casillero de destino. |
| `--casier` | casillero | ninguno | Casillero de destino (nombre o inicio del identificador). |
| `--oui` | ninguno | ausente | Confirma de antemano que se comparte; necesario fuera de un terminal. |

Hacia un casillero compartido, el comando nombra a los miembros que podrán leer el secreto y pide
confirmación. El original va a la papelera de su casillero, con sus versiones anteriores. Consulte
[Mover un secreto a otro casillero](../utiliser/casiers-et-dossiers.md#deplacer-vers-un-autre-casier).

```sh
hirzla mv Messagerie Outils --casier "Équipe"
```

## Importar y exportar { #importer-et-exporter }

### `import-kdbx` { #import-kdbx }

Importa una base de KeePass o KeePassXC en formato KDBX 3.1 o 4 (AES-KDF, Argon2d o Argon2id;
AES-256 o ChaCha20). Se pide la contraseña de la base. Consulte
[Pasar de KeePass a Hirzla](../guides/quitter-keepass.md).

```text
hirzla import-kdbx FICHIER [--fichier-cle FICHIER]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--fichier-cle` | archivo | ninguno | Archivo de clave de la base. En ese caso se permite una contraseña vacía. Desde 1.1.0. |

El informe indica el número de secretos importados y, si los hay, las entradas omitidas: vacías
(solo título), de la papelera de KeePass, rechazadas por la bóveda, adjuntos demasiado
grandes, versiones anteriores (el historial de KeePass no se importa), TOTP no convertibles
(conservados como campo oculto) y campos personalizados que superan los límites.

```sh
hirzla import-kdbx ~/Documents/perso.kdbx --fichier-cle ~/Documents/perso.keyx
```

### `casier exporter` { #casier-exporter }

Desde 1.1.0. Escribe una copia cifrada de un casillero de la bóveda, sin servidor, para
transmitirla o conservarla. No existe exportación en claro. Consulte
[Exportar un casillero](../utiliser/exporter-un-casier.md).

```text
hirzla casier exporter CASIER FICHIER [--mot-de-passe]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `CASIER` | casillero | ninguno | Casillero que se exporta, por ejemplo `Personnel`. |
| `--mot-de-passe` | ninguno | frase de contraseña generada | Elegir la contraseña de la exportación (al menos 16 caracteres, pedida dos veces). Sin esta opción, se genera una frase de contraseña que se muestra **una sola vez**, en la salida de error. |

Respuesta: «Export écrit : chemin (N secret(s), M pièce(s) jointe(s)).» (*exportación escrita:
ruta, N secretos, M adjuntos*). Los secretos de la papelera no se exportan; los vínculos a
otro casillero se retiran.

```sh
hirzla casier exporter Personnel ~/sauvegarde/personnel.hirzla-export
```

!!! warning "Limitación"
    Transmita la contraseña por un canal distinto del archivo. Quien posea ambos puede leer todo
    el casillero, y una exportación no se puede revocar.

### `casier importer` { #casier-importer }

Desde 1.1.0. Importa una exportación en un casillero **nuevo** de la bóveda. Se pide la
contraseña de la exportación.

```text
hirzla casier importer FICHIER [--nom NOM]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--nom` | texto | nombre de origen | Nombre del nuevo casillero. |

Respuesta: «Casier importé (id) : N secret(s), M pièce(s) jointe(s).» (*casillero importado:
N secretos, M adjuntos*), seguido del número de carpetas recreadas y de elementos no
recuperados.

```sh
hirzla casier importer personnel.hirzla-export --nom "Archive 2025"
```

## Lo que la CLI no hace { #ce-que-la-cli-ne-fait-pas }

| Función | Dónde encontrarla |
| --- | --- |
| Importación CSV (Bitwarden, navegadores, 1Password, hojas de cálculo) | Solo en la aplicación: [Importar](../utiliser/importer.md), [Importar un archivo CSV](../guides/migrer-csv.md). |
| Archivos adjuntos | Ni la CLI ni la aplicación los muestran. Solo se crean al importar desde KeePass o al importar una exportación de casillero. |
| Llaves de acceso (passkeys) | Aplicación y extensión: [Llaves de acceso](../utiliser/cles-d-acces.md). |
| Abrir una conexión SSH o RDP | `connexion voir` muestra el comando `ssh`; ejecútelo usted mismo. |
| Método TPM | Aún no se distribuye. |
