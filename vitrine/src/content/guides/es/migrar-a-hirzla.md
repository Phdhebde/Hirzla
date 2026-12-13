---
title: Migrar a Hirzla desde KeePass o Bitwarden
h1: ¿Cómo migrar a Hirzla desde KeePass, Bitwarden o su navegador?
description: Importar en Hirzla una base KeePass KDBX 3.1 o 4, o una exportación CSV de KeePassXC, Bitwarden, Firefox o Chrome. Lo que se conserva y lo que no.
answer: Hirzla importa directamente una base KeePass o KeePassXC en formato KDBX 3.1 o 4, descifrada en el núcleo, así como las exportaciones CSV de KeePass, KeePassXC, Bitwarden, Firefox y Chrome. La base KDBX es la vía preferible; una exportación CSV contiene sus contraseñas en claro y debe borrarse en cuanto termine la importación.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 6
translationOf: migrer-vers-hirzla
productLinks:
  - href: /es/alternativa-a-keepass/
    label: Hirzla, una alternativa a KeePass
  - href: /es/descargar/
    label: Descargar Hirzla para Windows, macOS o Linux
  - href: /es/gestor-de-contrasenas-sin-conexion/
    label: Un gestor que funciona sin conexión
related:
  - es/elegir-un-gestor-de-contrasenas
  - es/crear-una-contrasena-maestra
  - es/totp-y-passkeys
sources:
  - label: Documentación de Hirzla, Importar desde KeePass o un archivo CSV
    href: https://docs.hirzla.fr/es/utiliser/importer/
  - label: ADR 0025, importación de bases KeePass (KDBX) (en francés)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md
  - label: ADR 0078, códigos TOTP (en francés)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (ANSSI-PG-078, 2021, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
---

Cambiar de gestor de contraseñas se hace de una sola vez, siempre que sepa qué formato exportar. Hirzla acepta dos formatos, y solo dos: la **base KeePass en formato KDBX** (versiones 3.1 y 4) y el **archivo CSV**. Esta guía le ayuda a elegir la vía adecuada, a saber qué se conservará y a no dejar rastros detrás. El procedimiento paso a paso, pantalla por pantalla, se encuentra en la [documentación de importación de Hirzla](https://docs.hirzla.fr/es/utiliser/importer/).

## ¿Qué formatos puede importar Hirzla?

Hirzla importa una base KDBX 3.1 o 4 y un archivo CSV cuya primera línea nombra las columnas. Hoy no se lee ningún otro formato: ni la exportación JSON cifrada de Bitwarden, ni el formato de 1Password, ni el formato de intercambio FIDO CXF.

| Viene de… | Formato que debe usar | Observación |
| --- | --- | --- |
| KeePass 2 | Base `.kdbx` directamente | KDBX 3.1 o 4, AES-256 o ChaCha20 |
| KeePassXC | Base `.kdbx` directamente | Se aceptan los ajustes predeterminados de KeePassXC |
| Bitwarden | Exportación CSV | Se reconoce el formato «.csv» de Bitwarden |
| Firefox | Exportación CSV de los inicios de sesión | Columnas reconocidas por su nombre |
| Chrome (y navegadores Chromium) | Exportación CSV de las contraseñas | Columnas reconocidas por su nombre |
| Una hoja de cálculo | CSV con una línea de encabezado | Título, identificador, contraseña, URL, notas, grupo; encabezados en francés o en inglés |

Si su gestor actual no está en la lista, compruebe si puede generar un CSV: casi siempre es así. Las columnas se reconocen por su nombre, no por su posición.

## ¿Por qué preferir la importación KDBX cuando es posible?

La importación KDBX nunca crea un archivo en claro en su disco. La base KeePass permanece cifrada hasta llegar al núcleo de Hirzla, el único proceso que tiene claves: es él quien lee el archivo, deriva la clave a partir de la contraseña de la base (y del archivo de clave, si lo hay), verifica la integridad y después descifra. La aplicación y la línea de comandos solo le transmiten la ruta del archivo y la contraseña. Esta decisión se explica en el [ADR 0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) (en francés).

Bases aceptadas:

- KDBX 3.1 y KDBX 4 (KeePass 2, KeePassXC);
- protegidas con una contraseña, un archivo de clave o ambos;
- cifradas con AES-256 o ChaCha20;
- derivación AES-KDF o Argon2.

Una base cifrada con **Twofish** se rechaza. Si es su caso, cambie primero el algoritmo de cifrado en KeePass (ajustes de la base), guarde y después importe.

La importación KDBX también existe en la línea de comandos, con `hirzla import-kdbx` (consulte la [documentación de la línea de comandos](https://docs.hirzla.fr/es/utiliser/ligne-de-commande/)).

## ¿Qué se conserva de una base KeePass?

De una base KDBX, Hirzla conserva casi todo lo que contiene una entrada, y lleva la cuenta de lo que no puede guardar. Nada se pierde sin que se indique en el informe que se muestra al final de la importación.

| Elemento de KeePass | En Hirzla |
| --- | --- |
| Título, identificador, contraseña, dirección, notas | Conservados (se guarda una entrada sin contraseña pero con identificador) |
| Etiquetas | Etiquetas |
| Grupos | Carpetas del casillero, en el mismo lugar |
| Campos personalizados | Conservados, sensibles si estaban protegidos |
| Archivos adjuntos | Archivos adjuntos, cifrados en el casillero |
| Referencias entre entradas (`{REF:…@I:…}`) | Sustituidas por el valor al que apuntan |
| TOTP (KeePassXC `otp`, KeePass 2 `TimeOtp-*`, KeeTrayTOTP) | Códigos TOTP utilizables en Hirzla |
| Caducidad, escritura automática, HOTP, TOTP de Steam | Guardados tal cual en campos personalizados |
| Historial de las entradas, papelera de KeePass | No importados, contabilizados en el informe |

Dos límites que conviene conocer: Hirzla no calcula ni los códigos **HOTP** (con contador) ni los códigos **Steam**. Esos valores permanecen en la entrada, como campo sensible, pero no generan ningún código.

## ¿Qué se conserva de un archivo CSV?

Un CSV solo contiene columnas sencillas: título, identificador, contraseña, dirección, notas, grupo o carpeta y, a veces, favorito y tipo. Hirzla conserva esas columnas, con tres diferencias respecto a la importación KDBX:

- **Las carpetas o grupos se convierten en etiquetas**, no en carpetas. Podrá ordenar los secretos en carpetas más adelante.
- **Los códigos TOTP de un CSV no se importan.** Si su exportación contiene una columna TOTP (es el caso de Bitwarden, con `login_totp`), el informe indica cuántas líneas la tenían. Tendrá que añadir esos TOTP a mano, pegando la clave o la dirección `otpauth://` en la ficha del secreto (consulte nuestra guía sobre los [códigos TOTP y las llaves de acceso](/es/guias/totp-y-passkeys/)).
- **Los archivos adjuntos, el historial y las llaves de acceso no pasan por un CSV**, sea cual sea el gestor de origen. Es un límite del propio formato.

El archivo se rechaza si supera 32 MiB, 100 000 líneas o 64 columnas, o si no está codificado en UTF-8. La importación CSV se hace desde la aplicación; la línea de comandos solo importa bases KDBX.

## Una exportación CSV es un archivo en claro: ¿cómo deshacerse de ella?

Una exportación CSV contiene todas sus contraseñas, legibles por cualquier programa o persona que tenga acceso al archivo. Por eso hay que reducir al mínimo el tiempo durante el que existe, y no dejarla nunca por ahí.

1. **Exporte en el último momento**, justo antes de la importación, y en una carpeta local (no una carpeta sincronizada por un servicio en línea, ni una memoria USB que preste).
2. **Importe de inmediato** y después revise el informe.
3. **Borre el archivo** y **vacíe la papelera del sistema**. Piense también en la carpeta «Descargas» si el navegador dejó allí la exportación.
4. Si el archivo se colocó en una carpeta sincronizada o con copia de seguridad automática, bórrelo también de las versiones anteriores y de la papelera del servicio correspondiente.

En un disco SSD, el borrado «seguro» de un archivo aislado no está garantizado: el cifrado completo del disco (BitLocker, FileVault, LUKS) sigue siendo la mejor protección contra la lectura de datos borrados. Es una razón más para preferir la importación KDBX si viene de KeePass.

## ¿Qué hacer después de la importación?

Una migración solo termina cuando la herramienta antigua deja de ser la referencia. Unos pocos pasos sencillos evitan sorpresas desagradables:

- **Compruebe algunas entradas** al azar: identificador, contraseña, dirección, TOTP.
- **Cree un kit de recuperación** repartido en fragmentos, para no depender de una sola contraseña maestra (consulte la [documentación sobre la recuperación](https://docs.hirzla.fr/es/utiliser/recouvrement/)).
- **Conserve la base antigua unos días**, el tiempo de validar la migración, y después bórrela. Para un servicio en línea como Bitwarden, decida si cierra la cuenta o si la vacía.
- **Desactive el guardado de contraseñas en el navegador**; si no, seguirá proponiendo valores antiguos. El autorrelleno pasa entonces por la [extensión de Hirzla](https://docs.hirzla.fr/es/installer/extension/), que solo rellena cuando usted lo pide y únicamente en la dirección exacta registrada.
- **Aproveche para sustituir las contraseñas débiles o reutilizadas.** La ANSSI (la agencia nacional de ciberseguridad de Francia) recomienda una contraseña distinta para cada servicio (recomendación R33 de su guía sobre la autenticación); el [generador de contraseñas](/es/generador-de-contrasenas/) le ayuda a conseguirlo.

## Lo que conviene saber antes de cambiar de herramienta

Hirzla hace algunas cosas de forma distinta a KeePass o Bitwarden, y es mejor saberlo antes de migrar:

- **Solo aplicaciones de escritorio.** Hirzla funciona en Windows 10 y 11, macOS 11 y posteriores (solo con chip de Apple) y Linux x86-64. Las aplicaciones para Android e iOS están en desarrollo, todavía no publicadas.
- **Interfaz en francés.** Por ahora, la aplicación Hirzla solo está disponible en francés.
- **Extensión instalada a mano.** La extensión para Firefox y los navegadores Chromium no está en las tiendas: se carga manualmente, declarando un host nativo.
- **Ningún servicio en línea.** En modo Self, su bóveda permanece en su equipo. Para sincronizar varios dispositivos o compartir en equipo, hace falta un servidor `hirzlad` que usted aloje (consulte la página [Hirzla en modo Servidor](/es/servidor/)).
- **Instaladores sin firma de Microsoft ni de Apple.** SmartScreen y Gatekeeper muestran una advertencia durante la instalación; la página [Descargar](/es/descargar/) ofrece más detalles.

Si todavía duda entre varias herramientas, nuestra guía para [elegir un gestor de contraseñas](/es/guias/elegir-un-gestor-de-contrasenas/) detalla los criterios que importan.
