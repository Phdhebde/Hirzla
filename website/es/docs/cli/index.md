---
title: Línea de comandos, primeros pasos
description: "Primeros pasos con hirzla, la línea de comandos del gestor de contraseñas poscuántico: instalación, elección de la bóveda, scripts y códigos de salida."
---

# Línea de comandos: primeros pasos

`hirzla` es la línea de comandos de la bóveda de contraseñas Hirzla. Se comunica con el mismo
núcleo que la aplicación y abre la misma bóveda: puede leer, escribir y generar secretos desde
un terminal o un script, sin red. Esta página explica dónde se encuentra, cómo elige la bóveda
y cómo usarla en un script.

La CLI no hace todo lo que hace la aplicación: no importa CSV, no gestiona llaves de acceso
(passkeys) y no abre las conexiones SSH o RDP (muestra el comando `ssh`). Tampoco muestra los
archivos adjuntos. Consulte [Secretos, TOTP, conexiones](secrets.md#ce-que-la-cli-ne-fait-pas).

## Dónde se encuentra `hirzla` { #ou-se-trouve-hirzla }

`hirzla` se instala con la aplicación. Necesita su núcleo, `hirzla-core`, ubicado en la misma
carpeta.

=== "Windows"

    El instalador `.msi` coloca `hirzla.exe` en `C:\Program Files\Hirzla\`. No añade esta
    carpeta al `PATH`: llame a la CLI por su ruta completa o añada la carpeta a su `PATH` de
    usuario.

    ```powershell
    & "C:\Program Files\Hirzla\hirzla.exe" status
    ```

=== "macOS"

    La CLI está dentro de la aplicación: `/Applications/Hirzla.app/Contents/MacOS/hirzla`. Esta
    carpeta no está en el `PATH`. Un enlace simbólico funciona, porque `hirzla` busca su núcleo
    junto al ejecutable real, una vez resueltos los enlaces:

    ```sh
    sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
    ```

    Si instaló Hirzla con Homebrew, compruebe con `which hirzla` si ya existe un enlace.

=== "Linux"

    Los paquetes `.deb` y `.rpm` instalan `/usr/bin/hirzla`, que ya está en el `PATH`.

    Para otras distribuciones, la release incluye un archivo
    `hirzla-cli-<version>-linux-x86_64.tar.gz` (solo x86_64): `hirzla`, `hirzla-core`,
    `hirzla-native-host`, `hirzla-clients.manifest`, las licencias y las plantillas de
    manifiesto del host nativo. Mantenga `hirzla`, `hirzla-core`, `hirzla-native-host` y
    `hirzla-clients.manifest` juntos en una misma carpeta.

    ```sh
    tar -xzf hirzla-cli-2.3.0-linux-x86_64.tar.gz
    ```

No existe un archivo con la CLI sola para Windows ni para macOS. Antes de instalar, verifique
el archivo descargado: [Verificar una descarga](../securite/verifier.md).

Para conocer la versión:

```sh
hirzla --version
```

`hirzla` sin argumentos, `hirzla -h`, `hirzla --help` o `hirzla help` muestran la lista
completa de comandos (en la salida de error). No hay ayuda por subcomando.

## Cómo encuentra la CLI el núcleo { #comment-la-cli-trouve-le-noyau }

Las claves de la bóveda solo viven en el núcleo, `hirzla-core`. La CLI le envía solicitudes por
un canal local y solo recibe el secreto solicitado.

- Por defecto, `hirzla` inicia el `hirzla-core` situado junto a su propio ejecutable (enlaces
  simbólicos resueltos). La opción global `--core EXÉCUTABLE` designa otro ejecutable.
- Antes de enviar nada, la CLI comprueba que el núcleo se ejecuta con su cuenta y, en una
  versión publicada, que está correctamente firmado (manifiesto de clientes firmado por el
  editor, o firma del sistema). El núcleo verifica la CLI de la misma manera.
- Un núcleo atiende a una sola bóveda. La CLI comprueba que el núcleo a la escucha atiende a la
  bóveda solicitada; de lo contrario, rechaza la conexión.

Solo estos comandos inician el núcleo si no está en ejecución: `init`, `unlock`,
`unlock --materiel`, `gen`, `recovery unlock`, `coffres creer`, `coffres rejoindre`,
`coffres enroler` y `coffres supprimer`. Los demás responden «Le noyau Hirzla n'est pas
démarré ou ne répond pas. Relancez Hirzla, puis réessayez. Commande : « hirzla unlock ».»
(*El núcleo de Hirzla no está iniciado o no responde. Reinicie Hirzla y vuelva a intentarlo.
Comando: «hirzla unlock».*). `lock`, `status` y `stop` responden sin error cuando el núcleo está detenido.

La CLI, la aplicación, el host nativo y el núcleo de un mismo equipo deben tener la misma
versión. Tras una actualización, un núcleo antiguo que siga en ejecución rechaza los nuevos
clientes («accès refusé», *acceso denegado*): deténgalo con `hirzla stop` o cierre su sesión.

## Opciones globales { #options-globales }

Las opciones globales se colocan **antes** del comando; las opciones de un comando se colocan
después de él.

```sh
hirzla --coffre travail ls
```

| Opción | Variable de entorno | Efecto |
| --- | --- | --- |
| `--coffre ALIAS` | `HIRZLA_COFFRE` | Bóveda registrada a la que se dirige el comando. La opción prevalece sobre la variable; una variable vacía no elige nada. Desde 2.1.0. |
| `--socket POINT` | `HIRZLA_SOCKET` | Punto de conexión de un núcleo que no figura en la lista de bóvedas. |
| `--vault FICHIER` | `HIRZLA_VAULT` | Archivo de bóveda que se transmite al núcleo cuando `hirzla` lo inicia, fuera de la lista de bóvedas. |
| `--core EXÉCUTABLE` | ninguna | Ejecutable del núcleo esperado. Por defecto: `hirzla-core` junto a `hirzla`. |
| `-V`, `--version` | ninguna | Muestra `hirzla X.Y.Z` sin iniciar el núcleo. |
| `-h`, `--help` | ninguna | Muestra la ayuda y sale con el código 2. |

## Elegir la bóveda { #choisir-le-coffre }

Desde la versión 2.1.0, un equipo puede alojar varias bóvedas, cada una con su núcleo (consulte
[Bóvedas, desbloqueo, recuperación](coffre.md#plusieurs-coffres)). El comando se dirige a:

1. la bóveda indicada con `--coffre ALIAS`;
2. si no, la de `HIRZLA_COFFRE`;
3. si no, la bóveda por defecto, marcada con `*` en `hirzla coffres`.

Si hay varias bóvedas registradas, ninguna bóveda por defecto y ninguna elección, el comando se
rechaza y se muestra la lista de alias. Si no hay lista de bóvedas, la CLI usa la bóveda única,
en su ubicación por defecto.

`--socket` y `--vault` (opción o variable) omiten la lista de bóvedas. Son incompatibles con
`--coffre`: la combinación se rechaza (código 2). `HIRZLA_COFFRE`, en cambio, simplemente cede
ante ellas.

| Sistema | Lista de bóvedas | Bóveda por defecto |
| --- | --- | --- |
| Linux | `$XDG_CONFIG_HOME/hirzla/coffres` (o `~/.config/hirzla/coffres`) | `$XDG_DATA_HOME/hirzla/coffre.hirzla` (o `~/.local/share/hirzla/coffre.hirzla`) |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |

El punto de conexión del núcleo es, en Linux, `$XDG_RUNTIME_DIR/hirzla/core.sock` (un
`core-<id>.sock` por bóveda registrada); en macOS, bajo `$TMPDIR/hirzla/`; en Windows, la
tubería con nombre `\\.\pipe\hirzla-core-<SID>` seguida del identificador de la bóveda. Solo
necesita `--socket` para un núcleo iniciado a mano fuera de esta lista.

## Contraseñas y secretos introducidos { #mots-de-passe-et-secrets-saisis }

No se acepta ningún secreto como argumento: aparecería en la lista de procesos.

- Si la entrada estándar es un terminal, la contraseña o el valor se introduce sin eco. Una
  nueva contraseña maestra y un nuevo valor de `set` se piden dos veces.
- Si no, `hirzla` lee la **primera línea** de la entrada estándar. Excepción: `set --note`
  lee toda la entrada estándar (1 MiB como máximo).
- `coffres supprimer`, `coffres enroler` y `appareil ajouter` exigen un terminal.
  `dossier supprimer` y `appareil revoquer` fuera de un terminal exigen `--oui`.

`passwd` y `recovery unlock` exigen una nueva contraseña maestra de al menos 12 caracteres,
al igual que `init` y `coffres creer`: el núcleo rechaza una contraseña más corta, incluso si se
lee de la entrada estándar. El desbloqueo de una bóveda existente no se ve afectado. Consulte [Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md).

## Portapapeles { #presse-papiers }

`get`, `totp`, `gen` y `history --version N --champ C` entregan un valor:

- si la salida estándar no es un terminal (redirección, `$(…)`, tubería), o con `--stdout`,
  el valor se escribe en la salida estándar, seguido de un salto de línea;
- si no, se copia en el portapapeles y se muestra el mensaje «Copiado en el portapapeles. Se borrará dentro de N s.»

La copia se confía a un pequeño proceso separado que excluye el valor del historial del
portapapeles (y, en Windows, de la sincronización en la nube), espera el plazo y luego borra
el portapapeles **solo si todavía contiene ese secreto**. Cerrar el terminal o pulsar
++ctrl+c++ no deja el secreto en el portapapeles.

El plazo es el ajuste de la bóveda `settings --presse-papiers` (de 5 a 600 segundos, 30 por
defecto). Consulte [`settings`](coffre.md#settings).

!!! warning "Limitación"
    En Linux, el portapapeles pasa por X11 o XWayland. Una sesión Wayland sin XWayland no es
    compatible: la CLI responde «presse-papiers indisponible. Utilisez --stdout…»
    (*portapapeles no disponible; use --stdout*).

## Códigos de salida { #codes-de-sortie }

| Código | Significado |
| --- | --- |
| `0` | Éxito. |
| `1` | Fallo. El mensaje empieza por `hirzla : ` en la salida de error. |
| `2` | Error de argumentos, ayuda mostrada o ningún comando. |

No hay ningún otro código. Los mensajes informativos («Copié…», entropía, instrucciones) van a
la salida de error; solo los valores solicitados van a la salida estándar.

## Ejemplos de script { #exemples-de-script }

Leer una contraseña en una variable (la bóveda debe estar desbloqueada):

```sh
motdepasse=$(hirzla get "Sauvegarde nocturne")
```

Leer otro campo, o dirigirse a una bóveda concreta:

```sh
utilisateur=$(hirzla --coffre travail get "Base clients" --champ identifiant)
```

Generar una contraseña y guardarla directamente en un nuevo secreto:

```sh
hirzla gen --profil compte-de-service | hirzla set "Compte de service CI" --identifiant ci-runner
```

Desbloquear la bóveda sin terminal, desde un archivo que solo usted puede leer:

```sh
hirzla unlock < "$HOME/.config/hirzla-unlock"   # primera línea: la contraseña maestra
```

!!! warning "Limitación"
    Una contraseña maestra escrita en un archivo o en una variable de entorno queda expuesta a
    cualquiera que lea ese archivo o ese proceso. Reserve este uso para cuentas de servicio
    cuyo equipo controle, y prefiera una bóveda dedicada que contenga solo los secretos
    necesarios.

Comprobar el resultado de un comando:

```sh
if ! hirzla get "Jeton API" > /dev/null; then
  echo "Bóveda bloqueada o secreto inexistente" >&2
fi
```
