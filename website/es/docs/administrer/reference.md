---
title: Referencia de hirzlad y hirzla-audit-verify
description: Referencia de los comandos y opciones de hirzlad, hirzlad admin y hirzla-audit-verify, servidor autoalojado del gestor de contraseñas Hirzla.
---

# Referencia de `hirzlad` y `hirzla-audit-verify`

Esta página enumera todos los comandos y opciones del servidor `hirzlad`, de su herramienta de
administración `hirzlad admin` y de la herramienta de verificación `hirzla-audit-verify`, en la
versión 2.3.0.

Reglas comunes a `hirzlad`:

- Sin archivo de configuración ni variables de entorno: todo pasa por las opciones.
- Cada opción toma un valor (`--option valeur`), salvo `--v1` de `invitation`.
- Una opción desconocida o repetida se rechaza.
- Las direcciones se escriben como IP literal (`192.0.2.10:7443`, `[2001:db8::10]:7443`), nunca
  como nombre de host.

## `hirzlad` { #hirzlad }

| Comando | Función |
| --- | --- |
| `hirzlad init` | Crea el directorio de datos y los fragmentos del sello. Una sola vez. |
| `hirzlad invitation` | Escribe el enlace de invitación en la salida estándar. |
| `hirzlad serve` | Arranca el servidor, sellado. |
| `hirzlad admin …` | Herramienta de administración, véase más abajo. |
| `hirzlad --version` | Muestra `hirzlad: X.Y.Z` en la salida de error. |

Salidas: los mensajes para el operador van a la **salida de error**, precedidos de `hirzlad:`;
solo `invitation` escribe en la salida estándar. Códigos de salida: 0 éxito, 2 error
(configuración, lectura, rechazo), seguido del recordatorio de uso.

### `hirzlad init` { #hirzlad-init }

```text
hirzlad init --data DIR --threshold T --shares N --shares-out DIR
```

| Opción | Obligatoria | Valor |
| --- | --- | --- |
| `--data DIR` | sí | Directorio de datos que se va a crear. Se rechaza si ya contiene un servidor o si lo usa otro `hirzlad`. |
| `--threshold T` | sí | Número de fragmentos necesarios para desellar, como mínimo 2. |
| `--shares N` | sí | Número de fragmentos, de `T` a 255. |
| `--shares-out DIR` | sí | Carpeta donde se escriben `share-1.bin` a `share-N.bin` (permisos `0600`, nunca se sobrescriben). |

Salida: `server_id` (32 caracteres hexadecimales), `server_key_fingerprint` (SHA-384 de la clave
del servidor, 96 caracteres hexadecimales), `fingerprint` (huella que se transmite a los
miembros, 20 caracteres base32), recordatorio del umbral.

### `hirzlad invitation` { #hirzlad-invitation }

```text
hirzlad invitation --data DIR --address hirzla://HOST[:PORT] --ca PEM [--v1]
```

| Opción | Obligatoria | Valor |
| --- | --- | --- |
| `--data DIR` | sí | Directorio de datos. Solo se lee la cabecera en claro: ni desellado ni bloqueo; se puede usar con el servidor en marcha. |
| `--address hirzla://HOST[:PORT]` | sí | Dirección facilitada a los equipos. Nombre DNS o IP; sin `/`, `@`, `?`, `#`. Sin puerto, el equipo usa el 7443. |
| `--ca PEM` | sí | Certificado de la autoridad que emitió el certificado del puerto de dispositivos, 64 KiB como máximo. |
| `--v1` | no | Fuerza un enlace versión 1, sin casillero de política, para los equipos 2.2.0 o anteriores. |

Desde la versión 2.3.0, el enlace es de versión 2 en cuanto se registra un casillero de política.

### `hirzlad serve` { #hirzlad-serve }

```text
hirzlad serve --data DIR --listen IP:PORT --cert PEM --key PEM
              --admin-listen IP:PORT --admin-cert PEM --admin-key PEM --admin-client-ca PEM
              [--max-connections N] [--max-per-source N] [--auth-timeout SECONDES]
              [--admin-max-connections N] [--admin-max-per-source N]
              [--late-retention-days JOURS]
```

| Opción | Obligatoria | Por defecto | Valor |
| --- | --- | --- | --- |
| `--data DIR` | sí | | Directorio de datos creado por `init`. |
| `--listen IP:PORT` | sí | ninguno | Escucha del puerto de dispositivos. |
| `--cert PEM` | sí | | Certificado (cadena) del puerto de dispositivos. |
| `--key PEM` | sí | | Clave privada de ese certificado. |
| `--admin-listen IP:PORT` | sí | ninguno | Escucha del puerto de administración, distinto del puerto de dispositivos. |
| `--admin-cert PEM` | sí | | Certificado del puerto de administración. |
| `--admin-key PEM` | sí | | Clave privada de ese certificado. |
| `--admin-client-ca PEM` | sí | | Autoridad que emite los certificados de cliente de los administradores. |
| `--max-connections N` | no | 1024 | 1 a 65 536. |
| `--max-per-source N` | no | 32 | 1 a 65 536, como máximo `--max-connections`. |
| `--auth-timeout SECONDES` | no | 60 | 10 a 3600. |
| `--admin-max-connections N` | no | 16 | 1 a 65 536. |
| `--admin-max-per-source N` | no | 4 | 1 a 65 536, como máximo `--admin-max-connections`. |
| `--late-retention-days JOURS` | no | 30 | 8 a 365, en cifras (de 1 a 3). |

!!! info "Próxima versión"

    `--audit-file-max-mib N`: tamaño a partir del cual el registro de auditoría cambia de archivo,
    en MiB. De 1 a 1024, 64 por defecto ([Registro de auditoría](audit.md)).

Los límites se comprueban antes de leer ninguna clave y de abrir ningún puerto. Al arrancar,
`hirzlad` muestra las direcciones de escucha, el estado sellado, la retención de las operaciones
tardías y los límites aplicados. El proceso se ejecuta hasta `hirzlad admin arreter` o una señal.

## `hirzlad admin` { #hirzlad-admin }

```text
hirzlad admin COMMANDE OPTIONS [options propres]
hirzlad admin aide
```

Cliente del puerto de administración (ADR 0053). Sus comandos y opciones siguen en francés; sus
mensajes siguen `HIRZLA_LANG` y, después, las variables de idioma del sistema, en francés, inglés,
español, italiano o alemán (ADR 0096). Los archivos locales se leen y se comprueban **antes** de la
conexión: una entrada no válida no envía nada. Salida en la salida de error; código 0 en caso de
éxito, 1 en caso de rechazo (`error: …` en español). `aide`, `--help`, `-h` o la ausencia de comando muestran el uso.

### Opciones comunes, todas obligatorias { #options-communes-toutes-obligatoires }

| Opción | Valor |
| --- | --- |
| `--serveur IP:PORT` | Dirección del puerto de administración, nunca un nombre. |
| `--nom NOM` | Nombre inscrito en el certificado del puerto de administración (nunca se resuelve). |
| `--ac PEM` | Autoridad que emitió el certificado del puerto de administración. |
| `--certificat PEM` | Su certificado de administrador, emitido por `--admin-client-ca`. |
| `--cle PEM` | Clave privada de ese certificado. |

### Comandos { #commandes }

| Comando | Opciones propias | Requiere servidor desellado | Efecto |
| --- | --- | --- | --- |
| `etat` | ninguna | no | Muestra el estado (sellado o desellado), los fragmentos recibidos («k sur T» a partir del primero), el identificador del servidor y la huella SHA-384 de su clave. |
| `desceller` | `--part FICHIER` (64 KiB como máximo) | no | Entrega el fragmento de un depositario. Muestra el estado tras el fragmento. |
| `creer-compte` | `--membre FICHIER` (64 KiB como máximo), `--empreinte E` (facultativa, recomendada) | sí | Inscribe la clave de miembro exportada por `hirzla serveur identite --sortie`. Con `--empreinte`, compara antes la huella (20 caracteres base32, se ignoran espacios y guiones) y, si difiere, se niega sin crear nada. |
| `point-de-controle` | `--sortie FICHIER` (nunca se sobrescribe) | sí | Hace firmar un punto de control del registro de auditoría, lo inscribe en el registro y lo escribe en el archivo. |
| `arreter` | ninguna | no | Parada ordenada: cesan las escuchas, las conexiones terminan y el proceso sale. |
| `casier-de-politique` | `--casier ID` (32 caracteres hexadecimales), `--empreinte E` | sí | Desde la versión 2.3.0. Registra una sola vez el casillero de política de la organización. |

### Mensajes de rechazo { #messages-de-refus }

| Mensaje | Causa |
| --- | --- |
| `option manquante : --…` | Falta una opción obligatoria. |
| `option inconnue pour COMMANDE : --…` | Opción no prevista para este comando. |
| `--serveur attend une adresse IP:PORT, jamais un nom.` | Se ha indicado un nombre de host en `--serveur`. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Red, `--nom`, `--ac` o certificado de cliente. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Comando que requiere un servidor desellado. |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Fragmento no válido o ya recibido. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quórum alcanzado, pero directorio de datos ilegible; hay que volver a entregar los fragmentos. |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | `--empreinte` no corresponde al archivo. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | La cuenta ya existe o la clave no es válida. |
| `écriture impossible (le fichier existe-t-il déjà ?) : …` | `--sortie` designa un archivo existente o una carpeta inaccesible. |

## `hirzla-audit-verify` { #hirzla-audit-verify }

```text
hirzla-audit-verify --key FICHIER [options] JOURNAL
```

Verifica sin conexión un registro de auditoría de Hirzla: cadena SHA3-256 completa, puntos de
control firmados (ECDSA P-384 y ML-DSA-87) por la clave indicada, último evento cubierto por un
punto de control. No abre ninguna conexión y solo escribe en sus salidas estándar.

| Opción | Obligatoria | Valor |
| --- | --- | --- |
| `--key FICHIER` | sí | Clave de verificación del custodio: 2691 bytes en bruto o en hexadecimal. Su SHA-384 se muestra en el resumen ([obtener la clave del servidor](audit.md)). |
| `--keeper GARDIEN` | no | Custodio esperado: `server` (por defecto) o `device`. |
| `--known-checkpoint FICHIER` | no, se puede repetir | Punto de control conservado fuera del registro (CBOR en bruto o hexadecimal, o campo `cbor` de la exportación JSON). También acepta tal cual el archivo escrito por `hirzlad admin point-de-controle` (desde la versión 2.3.0; consulte [Registro de auditoría](audit.md)). |
| `--known-head SEQ:HEX` | no, se puede repetir | Cabeza conocida procedente de una fuente de confianza (SIEM): número de secuencia y hash de 32 bytes en hexadecimal. |
| `--scope-locker HEX` | no, se puede repetir | Conserva solo los eventos de este casillero (16 bytes en hexadecimal); los demás se enmascaran y la cadena sigue siendo verificable. |
| `--export FORMAT` | no | `json`, `cef`, `syslog` o `native`. Tras la verificación, escribe el registro en la salida estándar en ese formato; el resumen pasa a la salida de error. |
| `--syslog-host NOM` | no | Campo HOSTNAME de los mensajes syslog, `-` por defecto. |
| `-h`, `--help` | no | Muestra la ayuda. |

!!! info "Próxima versión"

    Se pueden indicar varios registros seguidos, del más antiguo al más reciente:
    `hirzla-audit-verify --key FICHIER [options] JOURNAL...`. `--known-checkpoint` se aplica al
    registro que nombra el punto de control, que debe estar entre los archivos indicados.
    `--known-head` y `--export native` solo admiten un registro.

| Código de salida | Significado |
| --- | --- |
| 0 | Registro válido (o ayuda mostrada). |
| 1 | Registro no válido: `Journal invalide : …` en la salida de error, con la secuencia en cuestión. |
| 2 | Error de uso o de lectura: `Erreur : …` seguido de la ayuda. |

Principales motivos de rechazo: `chaîne rompue à la séquence N`, `point de contrôle non signé par
la clé épinglée`, `événements non couverts par un point de contrôle à partir de la séquence N`,
`la tête connue de la séquence N est absente : journal tronqué ou réécrit`, `fichier tronqué`,
`version ou type d'événement inconnu` (herramienta más antigua que el servidor).

## Directorio de datos { #repertoire-de-donnees }

| Archivo | Función |
| --- | --- |
| `hirzlad.seal` | Cabecera en claro (identificador, sello, clave pública de verificación, claves selladas, versión del directorio). |
| `records.log` | Registros sellados. |
| `records.log.tmp` | Reescritura en curso; se elimina al arrancar si queda. |
| `audit/server.log` | Registro de auditoría, en claro. |
| `audit/server-*.log` | Registros de auditoría cerrados por la rotación, en claro (próxima versión). |
| `hirzlad.lock` | Bloqueo exclusivo; no lo elimine mientras el servicio esté en marcha. |

Versión del directorio: 5 hasta la versión 2.2.0; 6 desde la 2.3.0, a partir del registro del
casillero de política (desde `init` para un servidor nuevo), de forma irreversible
([Actualizar](mise-a-jour.md)).
