---
title: Pasar de KeePass a Hirzla
description: "Pase de KeePass o KeePassXC a Hirzla: importación directa de una base KDBX 3.1 o 4, carpetas, adjuntos, TOTP y lo que no se conserva."
---

# Pasar de KeePass a Hirzla

Hirzla importa directamente una base de KeePass o KeePassXC (archivo `.kdbx`, formatos KDBX 3.1
y 4): el propio núcleo lee y descifra la base, crea un secreto por entrada en su casillero
personal, recrea sus grupos como carpetas y conserva los archivos adjuntos. No necesita pasar por
una exportación CSV en claro. Esta página explica cómo hacerlo y qué se conserva.

## Lo que Hirzla aporta frente a KeePass { #ce-que-hirzla-apporte-par-rapport-a-keepass }

Ambos guardan sus contraseñas en un archivo cifrado local, sin cuenta ni nube. Hirzla añade:

- un cifrado híbrido clásico y poscuántico para el uso compartido (consulte
  [Por qué lo poscuántico](post-quantique.md));
- un núcleo aislado: la interfaz, la extensión y la línea de comandos nunca ven las claves;
- un servidor `hirzlad` autoalojado y ciego para compartir casilleros en equipo
  ([modo Servidor](../decouvrir/modes.md));
- una extensión de navegador que solo rellena en el origen exacto, por https.

## Bases aceptadas { #bases-acceptees }

Hirzla acepta las bases KDBX 3.1 (y 3.0), 4.0 y 4.1, cifradas con AES-256 o ChaCha20, protegidas
por una contraseña, un archivo de clave o ambos, de hasta 64 MiB y 100 000 entradas. Las bases
de KeePass 1 (`.kdb`, KDBX 2) y el cifrado Twofish se rechazan. El detalle, y el mensaje de error
obsoleto que muestra una base rechazada, están en
[Importar desde KeePass o un archivo CSV](../utiliser/importer.md#bases-acceptees).

## Importar { #importer }

1. En KeePass o KeePassXC, haga una copia de seguridad de su base y anote su contraseña y, si
   procede, la ubicación de su archivo de clave.
2. Instale Hirzla y cree su bóveda ([Primeros pasos](../utiliser/index.md)).
3. Abra Réglages › Données › Importer (*Ajustes › Datos › Importar*) y haga clic en **Importer
   depuis KeePass (KDBX)…** (*Importar desde KeePass (KDBX)…*). Al final de la creación de la
   bóveda, la tarjeta **Importer** (*Importar*) de la pantalla «Votre coffre est prêt» (*Su
   bóveda está lista*) lleva al mismo lugar.
4. Haga clic en **Choisir la base…** (*Elegir la base…*) y seleccione el archivo `.kdbx`.
5. Introduzca la **Mot de passe de la base KeePass** (*Contraseña de la base de KeePass*). Si la
   base utiliza un archivo de clave, haga clic en **Fichier clé…** (*Archivo de clave…*) y
   elíjalo; deje la contraseña vacía si la base no tiene.
6. Haga clic en **Importer**. El informe indica el número de secretos creados y lo que no se ha
   podido conservar.

![Cuadro de diálogo de importación de una base KeePass KDBX](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo de importación de una base KeePass KDBX](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

En línea de comandos, con la bóveda desbloqueada: `hirzla import-kdbx BASE.kdbx`, con
`--fichier-cle FICHIER` si es necesario. La contraseña de la base se pide sin eco.

El archivo de la base no se modifica y no se envía a ninguna parte. Hirzla no guarda ninguna
copia: una vez verificada la importación, conserve o elimine su base anterior según sus
necesidades.

## Lo que se conserva { #ce-qui-est-repris }

| En KeePass | En Hirzla |
| --- | --- |
| Una entrada | Un secreto de tipo **Mot de passe** (*Contraseña*); una entrada sin usuario, contraseña, dirección ni código de un solo uso se convierte en una **Note** (*Nota*) |
| Título | Título; en su defecto, el nombre de host de la dirección, luego el usuario, luego «Sans titre» (*Sin título*) |
| Nombre de usuario, contraseña | Usuario, contraseña |
| URL | Dirección web, que la extensión usa para el autorrelleno |
| Notas | Notas |
| Grupo | **Dossier** (*Carpeta*) del casillero personal, con la misma estructura |
| Etiquetas (tags) | Etiquetas |
| Campos personalizados | Campos personalizados, protegidos si lo estaban en KeePass |
| Archivos adjuntos | Archivos adjuntos del secreto (64 como máximo por secreto) |
| Código TOTP (KeePass 2, KeePassXC, complemento KeeTrayTOTP) | Código TOTP calculado por Hirzla, cuando la configuración es convertible |
| Referencias entre entradas (`{REF:…@I:…}`) | Sustituidas por el valor al que apuntan |
| Fecha de caducidad | Campo personalizado «Expiration» |
| Ajustes de escritura automática no estándar | Campo personalizado «Saisie automatique KeePass» |

## Lo que no se conserva { #ce-qui-nest-pas-repris }

- **El historial de las entradas**: solo se importa la versión actual; el informe cuenta las
  versiones descartadas.
- **La papelera de KeePass**: sus entradas se ignoran y se cuentan.
- **Los códigos TOTP no convertibles**: se conservan tal cual en campos personalizados, y se
  cuentan.
- **Los valores fuera de los límites de la bóveda** (campo personalizado demasiado largo, más de
  64 campos, archivo adjunto demasiado grande o más allá de 64): se cuentan en el informe.
- **Las referencias por título o por nombre de usuario** (`@T:`, `@U:`…): quedan escritas tal
  cual.
- **Los iconos, los colores y las plantillas de escritura automática** de KeePass.

Todo se importa en el **casillero personal**. Las entradas de un mismo grupo quedan en la misma
carpeta, que después puede renombrar o mover.

!!! warning "Limitación"
    Los archivos adjuntos importados se conservan en la bóveda, cifrados, pero la aplicación
    2.2.0 todavía no permite mostrarlos ni descargarlos, y la línea de comandos tampoco. Se
    incluyen si exporta el casillero. Conserve su base de KeePass mientras pueda necesitar un
    archivo adjunto.

## Después de la importación { #apres-limport }

1. Revise algunos secretos y compruebe usuarios, contraseñas y direcciones.
2. Instale la [extensión de navegador](../installer/extension.md) para rellenar sus credenciales
   en los sitios.
3. Cree su [kit de recuperación](../utiliser/recouvrement.md) si aún no lo ha hecho.
4. Guarde o elimine la base anterior. Si la conserva, sigue protegida por su propia contraseña de
   KeePass.

!!! warning "Limitación"
    Eliminar la base `.kdbx` anterior no garantiza su borrado físico en un SSD. Sigue cifrada con
    su contraseña de KeePass: si esta era débil, cambie también las contraseñas más importantes.

## Consulte también { #voir-aussi }

- [Importar secretos](../utiliser/importer.md)
- [Importar mediante CSV](migrer-csv.md), si viene de otro gestor
- [Casilleros y carpetas](../utiliser/casiers-et-dossiers.md)
