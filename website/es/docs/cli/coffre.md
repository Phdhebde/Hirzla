---
title: Bóvedas, desbloqueo y recuperación por línea de comandos
description: "Crear, desbloquear y bloquear una bóveda de contraseñas con hirzla: varias bóvedas, Windows Hello, Touch ID, FIDO2 y kit de recuperación."
---

# Bóvedas, desbloqueo y recuperación

Esta página describe los comandos de `hirzla` que crean, desbloquean y bloquean una bóveda,
gestionan varias bóvedas en un equipo, añaden métodos de desbloqueo por hardware, crean un kit
de recuperación, cambian la contraseña maestra y eliminan una bóveda. Para la ubicación de la
CLI y la elección de la bóveda (`--coffre`), consulte [Primeros pasos](index.md).

## Crear y desbloquear una bóveda { #creer-et-ouvrir-un-coffre }

### `init` { #init }

Crea la bóveda y la desbloquea. La nueva contraseña maestra se pide dos veces.

```text
hirzla init [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--kdf-memory` | KiB | calibrado por el núcleo | Memoria de Argon2id (de 65 536 a 4 194 304 KiB). Va con `--kdf-passes`. |
| `--kdf-passes` | número | calibrado por el núcleo | Pasadas de Argon2id (de 3 a 64). Va con `--kdf-memory`. |
| `--kdf-lanes` | número | 1 | Paralelismo de Argon2id (de 1 a 16). No figura en la ayuda de la CLI. |

`init` crea la bóveda en la ubicación por defecto, o en la indicada con `--vault`. Si la bóveda
de destino ya está registrada en la lista de bóvedas, `init` remite a `hirzla coffres creer`.

```sh
hirzla init
```

`init` no impone una longitud mínima a la contraseña maestra: elíjala con cuidado
([Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md)).

### `unlock` { #unlock }

Desbloquea la bóveda con la contraseña maestra. Inicia el núcleo si es necesario.

```text
hirzla unlock
hirzla unlock --materiel [RANG]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--materiel` | `RANG` opcional | primer método utilizable | Desbloquea con Windows Hello, Touch ID o una llave de seguridad FIDO2 en lugar de la contraseña. Desde 1.1.0. |

Con `--materiel`, se pide el PIN de la llave FIDO2 si lo requiere y, después, la CLI muestra
la instrucción del gesto («Touchez votre clé…», *toque su llave*). Si falla, la contraseña
maestra sigue desbloqueando la bóveda.

Respuesta: «Coffre ouvert. Verrouillage automatique après N s d'inactivité.» (*bóveda
desbloqueada; bloqueo automático tras N s de inactividad*)

```sh
hirzla unlock --materiel
```

Una bóveda vinculada a otro equipo (consulte [`methods bind`](#methods-bind-et-methods-unbind))
no se desbloquea aquí solo con la contraseña: la CLI remite a `hirzla recovery unlock`.

### `lock`, `stop`, `status` { #lock-stop-status }

```text
hirzla lock
hirzla stop
hirzla status
```

| Comando | Efecto |
| --- | --- |
| `lock` | Bloquea la bóveda. Respuesta: «Coffre verrouillé.» (*bóveda bloqueada*) |
| `stop` | Bloquea la bóveda y detiene el núcleo. |
| `status` | Muestra la bóveda de destino (alias y ruta si está registrada), la versión del núcleo, el estado, el bloqueo automático, el borrado del portapapeles y las protecciones de la memoria (bloqueada, volcados prohibidos, depuración prohibida). |

Estos tres comandos no admiten ninguna opción y responden sin error si el núcleo está detenido.

En Linux, `status` avisa si no se ha podido bloquear la memoria del núcleo (límite
`LimitMEMLOCK` del sistema).

### `settings` { #settings }

Muestra los ajustes de la bóveda; con una opción, los cambia y luego los muestra.

```text
hirzla settings [--verrouillage S] [--presse-papiers S] [--veille oui|non] [--session oui|non]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--verrouillage` | segundos, de 30 a 86 400 | 300 | Plazo del bloqueo automático tras un periodo de inactividad. `0` restablece el plazo por defecto. |
| `--presse-papiers` | segundos, de 5 a 600 | 30 | Plazo antes del borrado del portapapeles. |
| `--veille` | `oui` o `non` | `oui` | Bloquea cuando el sistema entra en suspensión. |
| `--session` | `oui` o `non` | `oui` | Bloquea cuando se bloquea la sesión. |

También se aceptan `yes`, `no`, `1` y `0`.

```sh
hirzla settings --verrouillage 600 --presse-papiers 15
```

## Contraseña maestra { #mot-de-passe-maitre }

### `passwd` { #passwd }

Cambia la contraseña maestra. Se pide la contraseña actual y, después, la nueva dos veces (al
menos 12 caracteres cuando se introduce en el terminal).

```text
hirzla passwd
```

Ninguna opción. Respuesta: «Mot de passe maître changé.» (*contraseña maestra cambiada*)

```sh
hirzla passwd
```

Consulte también [Kit de recuperación y contraseña maestra](../utiliser/recouvrement.md).

## Métodos de desbloqueo { #methodes-de-deverrouillage }

Desde la versión 1.1.0, una bóveda también puede desbloquearse con Windows Hello, Touch ID o
una llave de seguridad FIDO2 (que debe admitir la extensión `hmac-secret`). La contraseña
maestra sigue siendo siempre válida. Una bóveda admite 8 métodos como máximo. Consulte
[Bloquear y desbloquear](../utiliser/deverrouillage.md).

### `methods` { #methods }

Lista los métodos de la bóveda, con su rango, y los que se pueden añadir en este equipo.

```text
hirzla methods
```

```sh
hirzla methods
```

### `methods add` { #methods-add }

Añade un método por hardware. La bóveda debe estar desbloqueada; se vuelve a pedir la
contraseña maestra y, después, el gesto (y el PIN de una llave FIDO2 si lo pide).

```text
hirzla methods add hello|touchid|fido2 [--accepter-risque-classique]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--accepter-risque-classique` | ninguno | ausente | Obligatoria para `hello` y `touchid`. Sin ella, la CLI muestra la advertencia y rechaza la operación. |

Windows Hello y Touch ID se basan en criptografía clásica: alguien que hubiera leído la clave
pública del método en su sesión y dispusiera más adelante de un ordenador cuántico podría
recuperar el secreto de ese método y desbloquear, sin la contraseña maestra, una copia de la
bóveda tomada ese día. Las llaves FIDO2 no presentan este riesgo.

Respuesta: «X ajouté au rang N. Le mot de passe maître reste valable.» (*X añadido en el rango
N; la contraseña maestra sigue siendo válida*)

```sh
hirzla methods add fido2
```

La CLI no añade un método TPM: no se distribuye.

### `methods remove` { #methods-remove }

Retira un método por hardware. Solo se puede retirar el último método añadido.

```text
hirzla methods remove RANG
```

```sh
hirzla methods remove 2
```

### `methods bind` y `methods unbind` { #methods-bind-et-methods-unbind }

Desde 2.1.0. Vincula la bóveda a este equipo: la contraseña maestra por sí sola ya no la
desbloquea en otro dispositivo. En este equipo, el desbloqueo no cambia. Entre los ordenadores,
solo el Mac (Secure Enclave) lo permite. Estos comandos solo existen en la línea de comandos.

```text
hirzla methods bind [--sans-kit]
hirzla methods unbind
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--sans-kit` | ninguno | ausente | Acepta vincular una bóveda que no tiene kit de recuperación. Sin kit, la bóveda se pierde con el equipo (Mac borrado, placa base sustituida). |

La contraseña maestra se pide en ambos casos. `unbind` devuelve a la contraseña maestra la
capacidad de desbloquear la bóveda en cualquier equipo.

```sh
hirzla recovery create 2 3 /Volumes/USB
hirzla methods bind
```

## Kit de recuperación { #kit-de-recouvrement }

Un kit divide la capacidad de desbloquear la bóveda en N fragmentos, de los que bastan T (reparto de
secreto con umbral). Sirve si olvida la contraseña maestra o pierde el equipo de una bóveda
vinculada. Consulte [Kit de recuperación y contraseña maestra](../utiliser/recouvrement.md).

```text
hirzla recovery status
hirzla recovery create T N DOSSIER
hirzla recovery unlock PART…
hirzla recovery remove
```

| Comando | Efecto |
| --- | --- |
| `recovery status` | «Kit id : T parts sur N rouvrent le coffre.» (*kit id: T fragmentos de N desbloquean la bóveda*), o la ausencia de kit. |
| `recovery create T N DOSSIER` | Crea un kit de N fragmentos (16 como máximo) de los que bastan T (2 como mínimo). Escribe los archivos `hirzla-part-<kit>-<i>.hirzla-part` en DOSSIER, legibles solo por usted, sin sobrescribir nunca un archivo. Un kit anterior deja de funcionar. |
| `recovery unlock PART…` | Desbloquea la bóveda con T fragmentos y, después, pide dos veces una nueva contraseña maestra (al menos 12 caracteres en el terminal). Inicia el núcleo si es necesario. |
| `recovery remove` | Retira el kit: sus fragmentos ya no desbloquean la bóveda. |

```sh
hirzla recovery create 2 3 ./kit
hirzla recovery unlock /media/cle1/hirzla-part-1a2b-1.hirzla-part /media/cle2/hirzla-part-1a2b-2.hirzla-part
```

Entregue cada fragmento a una persona o a un lugar distinto, nunca todos en el mismo sitio.

## Varias bóvedas { #plusieurs-coffres }

Desde la versión 2.1.0, un equipo puede alojar hasta 16 bóvedas. Cada una tiene su propio
núcleo, su contraseña maestra y sus métodos, y se desbloquea por separado. Los comandos
`coffres` ignoran `--coffre` y no desbloquean ninguna bóveda (salvo `coffres supprimer`).
Consulte [Varias bóvedas](../utiliser/plusieurs-coffres.md).

El alias de una bóveda (de 1 a 64 bytes) puede leerse sin desbloquear la bóveda: no ponga en él
nada confidencial.

### `coffres` { #coffres }

Lista las bóvedas registradas y su estado. Consulta cada núcleo en ejecución y no inicia
ninguno.

```text
hirzla coffres
```

Cada línea indica `*` para la bóveda por defecto, el alias, el identificador, el estado
(desbloqueada, bloqueada, núcleo detenido, archivo inexistente, otra bóveda a la escucha,
núcleo inaccesible), el modo (Self o Servidor con su dirección) y la ruta del archivo.

```sh
hirzla coffres
```

### `coffres ajouter` { #coffres-ajouter }

Registra una bóveda existente con un alias.

```text
hirzla coffres ajouter ALIAS FICHIER [--defaut]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--defaut` | ninguno | ausente | La convierte en la bóveda por defecto. |

```sh
hirzla coffres ajouter perso ~/coffres/perso.hirzla --defaut
```

### `coffres creer` { #coffres-creer }

Crea una bóveda adicional y la registra. La nueva contraseña maestra se pide dos veces. La
bóveda queda bloqueada: desbloquéela con `hirzla --coffre ALIAS unlock`.

```text
hirzla coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `FICHIER` | ruta | junto a la bóveda por defecto | Ubicación de la nueva bóveda. |
| `--defaut` | ninguno | ausente | La convierte en la bóveda por defecto. |
| `--kdf-memory`, `--kdf-passes`, `--kdf-lanes` | consulte [`init`](#init) | calibrado por el núcleo | Coste de Argon2id. |

```sh
hirzla coffres creer travail
hirzla --coffre travail unlock
```

### `coffres rejoindre` { #coffres-rejoindre }

Crea una bóveda y la vincula al servidor `hirzlad` de un enlace de invitación, con una cuenta
nueva. Si la vinculación falla, la bóveda se conserva y queda registrada.

```text
hirzla coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `LIEN` | texto `hirzla-invitation:…` o `@FICHIER` | ninguno | Enlace entregado por el administrador del servidor. |
| `FICHIER` | ruta | junto a la bóveda por defecto | Ubicación de la nueva bóveda. |
| `--defaut` | ninguno | ausente | La convierte en la bóveda por defecto. |

```sh
hirzla coffres rejoindre equipe @invitation.txt
```

Consulte [Unirse a un servidor](../equipe/index.md).

### `coffres enroler` { #coffres-enroler }

Añade este dispositivo a **su cuenta existente** en el servidor del enlace. Exige un terminal.

```text
hirzla coffres enroler ALIAS LIEN [FICHIER] [--defaut]
```

Opciones: las mismas que `coffres rejoindre`.

Desarrollo:

1. La CLI muestra un código de control.
2. Desde un dispositivo ya inscrito, certifique este dispositivo con
   `hirzla appareil ajouter CODE` (consulte [Servidor y dispositivos](serveur.md#appareil-ajouter)).
   La CLI espera 10 minutos como máximo.
3. Compare la huella mostrada, escriba `oui` y elija dos veces la contraseña maestra de esta
   bóveda.

```sh
hirzla coffres enroler portable "hirzla-invitation:…"
```

### `coffres renommer`, `coffres defaut`, `coffres retirer` { #coffres-renommer-coffres-defaut-coffres-retirer }

```text
hirzla coffres renommer ALIAS NOUVEL_ALIAS
hirzla coffres defaut ALIAS
hirzla coffres retirer ALIAS
```

| Comando | Efecto |
| --- | --- |
| `coffres renommer` | Cambia el alias de una bóveda registrada. |
| `coffres defaut` | Elige la bóveda de los comandos ejecutados sin `--coffre`. |
| `coffres retirer` | Detiene el núcleo de la bóveda y la retira de la lista. El archivo no se borra; se recuerda su ruta. |

```sh
hirzla coffres defaut travail
```

## Eliminar una bóveda { #supprimer-un-coffre }

### `coffres supprimer` { #coffres-supprimer }

Desde 2.2.0. Borra la bóveda de este dispositivo: su archivo, su anexo del modo Servidor y las
claves de sus métodos por hardware. Exige un terminal (entrada y salida de error).

```text
hirzla coffres supprimer ALIAS
```

Ninguna opción. Desarrollo:

1. La CLI muestra una advertencia y obliga a esperar 5 segundos.
2. Vuelva a escribir el alias de la bóveda.
3. La bóveda se bloquea y, después, se pide la contraseña maestra.

Respuesta: «Coffre « ALIAS » supprimé de cet appareil.» (*bóveda «ALIAS» eliminada de este
dispositivo*)

```sh
hirzla coffres supprimer ancien
```

!!! warning "Limitación"
    La eliminación no garantiza el borrado físico de los datos (discos SSD, sistemas de
    archivos con registro por diario, copias de seguridad). En modo Servidor, el dispositivo
    sigue inscrito en el servidor: revóquelo desde otro dispositivo
    (`hirzla appareil revoquer`). Consulte [Eliminar una bóveda](../utiliser/supprimer-un-coffre.md).
