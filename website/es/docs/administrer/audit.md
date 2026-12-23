---
title: Registro de auditoría y SIEM
description: Verificar el registro de auditoría encadenado de hirzlad, servidor del gestor de contraseñas Hirzla, y exportarlo a su SIEM en CEF, JSON o syslog.
---

# Registro de auditoría y SIEM

Esta página explica qué contiene el registro de auditoría de `hirzlad`, cómo verificarlo con
`hirzla-audit-verify` y cómo transmitir su contenido a un SIEM.

## El registro { #le-journal }

| Propiedad | Valor |
| --- | --- |
| Archivo | `DATA/audit/server.log` (bajo el directorio `--data`), creado en el primer desellado |
| Encadenamiento | Cada entrada lleva el hash SHA3-256 de la anterior: una entrada eliminada, insertada, desplazada o modificada rompe la cadena |
| Firma | Un punto de control firmado con la clave del servidor (firma híbrida ECDSA P-384 y ML-DSA-87) cada 64 entradas, y bajo demanda (`hirzlad admin point-de-controle`) |
| Escritura | Cada entrada se escribe en disco antes de responder al equipo |
| Legibilidad | En claro, sin clave: no contiene ningún secreto, pero sí metadatos (direcciones IP, identificadores de miembros, de dispositivos, de casilleros y de operaciones) |
| Disponibilidad | Desde la versión 1.0.0 |

El registro es legible incluso con el servidor sellado. Protéjalo como un dato personal: indica
quién se conectó, desde dónde y cuándo.

## Eventos principales { #evenements-principaux }

| Código | Evento | Cuándo |
| --- | --- | --- |
| 1 | `session_opened` | Un dispositivo se autentica (miembro, dispositivo, dirección IP). |
| 2 | `session_closed` | Su sesión termina. |
| 3 | `authentication_failed` | Una autenticación falla. Motivo: `bad_signature`, `unknown_device`, `revoked`, `bad_certificate` o `protocol`. |
| 10 | `operation_accepted` | El servidor acepta una operación en un casillero. El tipo de una operación de datos permanece sellado; solo es visible el de una operación de control. |
| 12 | `operation_quarantined` | Una operación concurrente con una retirada pasa a cuarentena. |
| 14 | `locker_pulled` | Un dispositivo descarga un casillero. |
| 20, 21 | `role_granted`, `role_revoked` | Se asigna o se retira un rol en un casillero. |
| 22 | `locker_key_rotated` | Se rota la clave de un casillero. |
| 23, 24 | `device_added`, `device_revoked` | Se inscribe o se revoca un dispositivo. |
| 25 | `quorum_changed` | Cambia el quórum de un casillero. |
| 40, 41 | `admin_login`, `admin_login_failed` | Conexión al puerto de administración, correcta (identificador derivado del certificado de cliente, dirección) o rechazada. |
| 42 | `account_created` | `hirzlad admin creer-compte` crea una cuenta. |
| 45 | `admin_events_dropped` | No se pudieron conservar conexiones de administración recibidas con el servidor sellado (versión 2.2.0). |
| 50 | `log_started` | Primera entrada del registro. |
| 51 | `log_resumed` | Reanudación tras un reinicio; indica si se cortó un registro incompleto. |

La versión 2.3.0 añade `account_kind_set` (26), `org_policy_changed` (27) y el motivo de
fallo `expired`. El catálogo completo está en
[`docs/evenements.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) (en francés).

Vigile con prioridad: `admin_login_failed`, `admin_events_dropped`, las ráfagas de
`authentication_failed` y cualquier `admin_login` inesperado.

!!! info "Próxima versión"

    **Rotación** (ADR 0102). A partir de 64 MiB (opción `--audit-file-max-mib`), el servidor
    cierra `server.log`, lo renombra `audit/server-<fecha>-<identificador>.log` y empieza un nuevo
    `server.log`, cuya primera entrada nombra el anterior y su última cabeza. Las secuencias
    vuelven a empezar en 0. **El servidor nunca elimina un archivo cerrado**: cópielos fuera del
    servidor y elimínelos después según su plazo de conservación.

    **Fallos agrupados.** A partir de 8 fallos en 10 minutos para un mismo origen o un mismo
    dispositivo, los siguientes se cuentan en un único evento:

    | Código | Evento | Qué hacer |
    | --- | --- | --- |
    | 4 | `authentication_failures_grouped` | Con `ip`: limite o bloquee el origen en el cortafuegos, o corrija el equipo. Con `device`: localice ese dispositivo, revocado o caducado. Sin ninguno de los dos: ataque desde más de 256 orígenes, filtre antes del servidor. |
    | 46 | `admin_login_failures_grouped` | Siempre anormal: el puerto de administración solo debe ser accesible desde los equipos de administración. |

    Vigile también el espacio en disco del directorio de datos.

!!! warning "Limitación"
    Algunos tipos del catálogo nunca los emite el servidor: `operation_rejected` (11),
    `quarantine_resolved` (13), `decoy_triggered` (35), `account_disabled` (43),
    `policy_changed` (44), `audit_viewed` (52), `audit_exported` (53), `device_log_ingested` (54).
    Ningún evento señala la parada del servidor.

## Obtener la clave de verificación del servidor { #obtenir-la-cle-de-verification-du-serveur }

`hirzla-audit-verify` verifica las firmas con la clave pública de verificación del servidor
(2691 bytes), que se pasa a `--key`. Ningún comando la exporta: se encuentra en claro en la
cabecera de `hirzlad.seal`, bajo la clave 6 de la estructura CBOR. El breve script de Python
siguiente la extrae; se limita a copiar bytes.

```python
# extraire-cle.py: copia la clave de verificación del servidor desde hirzlad.seal
import sys
entete = open(sys.argv[1], "rb").read()
marque = b"\x06\x59\x0a\x83"  # clave 6, cadena de bytes de 2691 bytes
i = entete.find(marque)
if i < 0 or entete.find(marque, i + 1) >= 0:
    sys.exit("clé introuvable ou ambiguë")
open(sys.argv[2], "wb").write(entete[i + 4:i + 4 + 2691])
```

1. Copie `hirzlad.seal` fuera del servidor y extraiga la clave:

    ```sh
    python3 -I extraire-cle.py hirzlad.seal cle-serveur.bin
    sha384sum cle-serveur.bin
    ```

2. Compare el resultado de `sha384sum` con `server_key_fingerprint`, anotado en la
   inicialización, o con la «Empreinte de la clé du serveur» de `hirzlad admin etat`. Deben ser
   idénticos. `hirzla-audit-verify` también muestra esta huella en cada verificación.
3. Guarde `cle-serveur.bin` fuera del servidor, junto con la herramienta de verificación.

## Verificar el registro { #verifier-le-journal }

```sh
hirzla-audit-verify --key cle-serveur.bin server.log
```

```text
Journal valide.
Journal          : 6142d1285629a806e2e092a066d35754
Gardien          : server
Empreinte de clé : 82d19af0…8410e9c
Séquences        : 0 à 6
Événements       : 7 visibles, 0 masqués
Points de contrôle : 2 (dernier : 6)
…
```

Códigos de salida: 0 registro válido, 1 registro no válido, 2 error de uso o de lectura. Un
rechazo indica la secuencia en cuestión (`chaîne rompue à la séquence 12…`).

### Verificar una copia tomada con el servidor en marcha { #verifier-une-copie-prise-serveur-en-marche }

La herramienta exige que el archivo termine con un punto de control firmado. Una copia del
registro de un servidor activo suele terminar con entradas aún no firmadas, y se rechaza
(`événements non couverts par un point de contrôle à partir de la séquence …`).
Proceda así, desde el equipo de administración:

1. Haga firmar un punto de control y guárdelo fuera del servidor:

    ```sh
    hirzlad admin point-de-controle $ADM --sortie point-20261212.bin
    ```

2. Copie `audit/server.log` fuera del servidor (por ejemplo, `ssh hote sudo cat …`).
3. Corte la copia justo después de ese punto de control:

    ```python
    # couper.py: corta una copia del registro tras un punto de control conocido
    import sys
    journal = open(sys.argv[1], "rb").read()
    point = open(sys.argv[2], "rb").read()
    i = journal.rfind(point)
    if i < 0:
        sys.exit("point de contrôle absent de cette copie")
    open(sys.argv[3], "wb").write(journal[:i + len(point)])
    ```

    ```sh
    python3 -I couper.py server.log point-20261212.bin extrait.log
    hirzla-audit-verify --key cle-serveur.bin --known-checkpoint point-20261212.bin extrait.log
    ```

Con `--known-checkpoint`, la herramienta verifica además que el punto de control conservado fuera
del servidor figura en el registro: un registro truncado o reescrito desde entonces se rechaza
(`la tête connue de la séquence … est absente`). Conserve los puntos de control sucesivos: la
opción se puede repetir y cada punto de control anterior debe encontrarse en el registro.

!!! info "Próxima versión"

    `hirzla-audit-verify` acepta varios registros, del más antiguo al más reciente, y verifica que
    cada uno continúa el anterior. Se rechaza la serie si falta un archivo intermedio.

    ```sh
    hirzla-audit-verify --key cle-serveur.bin server-*.log extrait.log
    ```

!!! note "Herramienta 2.2.0 o anterior"
    Desde la versión 2.3.0, `--known-checkpoint` acepta tal cual el archivo que escribe
    `hirzlad admin point-de-controle`. Un `hirzla-audit-verify` 2.2.0 o anterior rechaza sus dos
    primeros bytes de envoltorio (`82 02`) con
    `Journal invalide : fichier mal formé ou non canonique.`: actualice la herramienta o elimine
    esos dos bytes (`tail -c +3`).

## Exportar a un SIEM { #exporter-vers-un-siem }

`hirzla-audit-verify --export` escribe el registro **en la salida estándar**, solo después de
una verificación correcta (el resumen pasa entonces a la salida de error):

| Formato | Opción | Contenido |
| --- | --- | --- |
| JSON | `--export json` | Un objeto por línea, con `seq`, `time`, `event`, `code`, `severity`, `fields`; los puntos de control llevan su codificación completa (`cbor`), reutilizable con `--known-checkpoint` |
| CEF | `--export cef` | Una línea CEF (versión 0, fabricante `Hirzla`) por entrada y por punto de control |
| syslog | `--export syslog` | Mensajes RFC 5424, enmarcados según RFC 5425 (longitud al inicio), facility 13; `--syslog-host` rellena el campo HOSTNAME (`-` por defecto) |
| Nativo | `--export native` | El propio registro, recodificado (útil con `--scope-locker`) |

`--scope-locker ID` (se puede repetir) conserva solo los eventos de un casillero; los demás se
enmascaran y la cadena sigue siendo verificable. Resulta útil para entregar a un auditor la parte
que le concierne.

`hirzlad` en sí no envía nada: la exportación es un tratamiento sin conexión, por lotes.

!!! warning "Aún no disponible"
    Especificado (ADR 0022) pero aún no programado: el envío continuo del registro por syslog
    sobre TLS. Ni `hirzlad` ni `hirzla-audit-verify` abren ninguna conexión. El identificador de
    datos estructurados de los mensajes syslog (`hirzla@32473`) es provisional.

??? example "Ejemplo: alimentar un SIEM mediante un archivo (a adaptar)"
    Este script se ejecuta en el equipo de administración, por ejemplo cada hora mediante un
    temporizador systemd o `cron`. Verifica el registro y solo añade las entradas nuevas a un
    archivo JSON por líneas, que el agente de su SIEM (rsyslog `imfile`, Filebeat, Fluent Bit…)
    lee y transmite por su propio canal cifrado. Supone que `jq` está instalado.

    ```sh
    #!/bin/sh
    set -eu
    D=/srv/hirzla-audit
    A=/var/lib/hirzlad/audit
    T=$(date -u +%Y%m%dT%H%M%SZ)
    ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac $D/ac-admin.pem \
         --certificat $D/administrateur.pem --cle $D/administrateur.key"

    hirzlad admin point-de-controle $ADM --sortie "$D/points/$T.bin"
    ssh hirzlad-hote sudo cat "$A/server.log" > "$D/copies/$T.log"
    python3 -I "$D/couper.py" "$D/copies/$T.log" "$D/points/$T.bin" "$D/copies/$T.extrait"

    # Archivos cerrados por la rotación: se copian una sola vez.
    for F in $(ssh hirzlad-hote sudo ls "$A"); do
        case "$F" in server-*.log) ;; *) continue ;; esac
        [ -e "$D/fermes/$F" ] && continue
        ssh hirzlad-hote sudo cat "$A/$F" > "$D/copies/$F.part"
        mv "$D/copies/$F.part" "$D/fermes/$F"
    done
    set -- "$D"/fermes/server-*.log
    [ -e "$1" ] || shift

    hirzla-audit-verify --key "$D/cle-serveur.bin" --known-checkpoint "$D/points/$T.bin" \
        --export json "$@" "$D/copies/$T.extrait" > "$D/copies/$T.jsonl" 2> "$D/copies/$T.resume"

    # Última secuencia ya transmitida, por registro.
    [ -e "$D/etat.json" ] || echo '{}' > "$D/etat.json"
    jq -c --slurpfile etat "$D/etat.json" \
        'select(.type == "entry" and .seq > ($etat[0][.log] // -1))' \
        "$D/copies/$T.jsonl" >> "$D/siem/hirzlad-audit.jsonl"
    jq -n --slurpfile etat "$D/etat.json" \
        'reduce (inputs | select(.type == "entry")) as $e ($etat[0]; .[$e.log] = $e.seq)' \
        "$D/copies/$T.jsonl" > "$D/etat.json.part"
    mv "$D/etat.json.part" "$D/etat.json"
    ```

    Si el registro no es válido, `hirzla-audit-verify` sale con el código 1, no escribe nada y el
    script se detiene: trate esta parada como una alerta.

## Véase también { #voir-aussi }

- [Referencia de `hirzla-audit-verify`](reference.md)
- [Límites conocidos](limites.md): exportación continua no programada
- [ADR 0022, transporte syslog TLS](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) (en francés)
