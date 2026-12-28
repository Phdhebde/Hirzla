---
title: Instalar e inicializar hirzlad
description: "Instalar hirzlad, servidor autoalojado del gestor de contraseñas Hirzla, en Linux: usuario dedicado, sello con quórum, TLS, systemd, cortafuegos."
---

# Instalar e inicializar `hirzlad`

Esta página instala el servidor `hirzlad` en una máquina Linux x86-64, desde el archivo
comprimido hasta el primer arranque. Compruebe antes los [requisitos](index.md).

`hirzlad` no crea ni usuario del sistema, ni unidad systemd, ni certificado: los pasos siguientes
los preparan con las herramientas del sistema. Las rutas (`/opt/hirzlad`, `/var/lib/hirzlad`,
`/etc/hirzlad`) y las direcciones son ejemplos.

## 1. Descargar y verificar el archivo { #1-telecharger-et-verifier-larchive }

1. Descargue `hirzlad-<version>-linux-x86_64.tar.gz` y `SHA256SUMS` desde la
   [página de versiones](https://github.com/Phdhebde/Hirzla/releases/latest).
2. Verifique la suma: `sha256sum -c --ignore-missing SHA256SUMS`. La procedencia de la
   compilación se comprueba desde una máquina conectada a Internet, como se indica en
   [Verificar una descarga](../securite/verifier.md). `hirzlad` no figura en el manifiesto de
   los clientes: el documento de referencia es `SHA256SUMS`.
3. Descomprima el archivo e instale los dos ejecutables:

    ```sh
    tar xzf hirzlad-2.4.0-linux-x86_64.tar.gz
    sudo install -d -m 0755 /opt/hirzlad
    sudo install -m 0755 hirzlad-2.4.0-linux-x86_64/hirzlad \
        hirzlad-2.4.0-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

El archivo contiene exactamente `hirzlad`, `hirzla-audit-verify` (verificación del registro de
auditoría), `LICENSE` y `NOTICE`. `hirzlad --version` escribe `hirzlad: 2.4.0` en la salida de
error.

## 2. Crear el usuario y el directorio de datos { #2-creer-lutilisateur-et-le-repertoire-de-donnees }

```sh
sudo useradd --system --home-dir /var/lib/hirzlad --shell /usr/sbin/nologin hirzlad
sudo install -d -m 0700 -o hirzlad -g hirzlad /var/lib/hirzlad
```

El directorio de datos (`--data`) contiene todo el estado del servidor:

| Archivo | Contenido | ¿En claro? |
| --- | --- | --- |
| `hirzlad.seal` | Cabecera: identificador del servidor, tipo de sello, clave de almacenamiento envuelta, clave pública de verificación del servidor, clave de firma sellada, versión del directorio | Sí (ninguna clave privada legible) |
| `records.log` | Registros del servidor, sellados con la clave de almacenamiento | No |
| `records.log.tmp` | Reescritura en curso del registro; se elimina al arrancar si queda | No |
| `audit/server.log` | Registro de auditoría, creado en el primer desellado | Sí: metadatos (direcciones IP, identificadores) |
| `hirzlad.lock` | Archivo vacío que impide que dos procesos usen el mismo directorio | Vacío |

`hirzlad` crea sus archivos con la máscara de permisos vigente: ejecútelo con una máscara `077`
(véase la unidad systemd más abajo).

## 3. Inicializar el servidor y generar los fragmentos { #3-initialiser-le-serveur-et-produire-les-parts }

La inicialización genera la clave raíz del servidor y la reparte entre **depositarios**: hacen
falta `--threshold` de entre `--shares` para desellar el servidor. Elija estos números antes de
empezar ([Sello, depositarios y desellado](sceau.md)). Solo se hace una vez.

1. Cree una carpeta en memoria para los fragmentos, para que no toquen el disco:

    ```sh
    sudo install -d -m 0700 -o hirzlad -g hirzlad /run/hirzlad-parts
    ```

2. Inicialice, con el usuario `hirzlad`:

    ```sh
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad init \
        --data /var/lib/hirzlad --threshold 3 --shares 5 \
        --shares-out /run/hirzlad-parts'
    ```

3. Anote la salida, que tiene este aspecto:

    ```text
    hirzlad: server_id c5ef0db49dc1d6c92d0c09314c1c3577
    server_key_fingerprint 82d19af004932d4adab1da53b1f599e53a7a5be2d35516e6e5b0d6174fe639acd8c3035b38b77180d38fe599f8410e9c
    fingerprint QLIZV4AESMWUVWVR3JJ3
    shares 5, threshold 3: hand one to each custodian, then delete /run/hirzlad-parts
    ```

    - `fingerprint` (20 caracteres) es la **huella del servidor** que los miembros comparan al
      unirse. Es la que usted transmite ([Cuentas e invitaciones](comptes.md)).
    - `server_key_fingerprint` (96 caracteres hexadecimales) es el SHA-384 completo de la misma
      clave. Es la forma que muestran `hirzlad admin etat` y `hirzla-audit-verify`.

4. Copie cada archivo, de `share-1.bin` a `share-5.bin`, en un soporte distinto (una memoria
   USB, por ejemplo) y entréguelo a un depositario diferente.
5. Borre la carpeta: `sudo rm -r /run/hirzlad-parts`.

`init` rechaza un directorio que ya contiene un servidor. Se rechaza un umbral inferior a 2 o
superior al número de fragmentos; el número de fragmentos llega hasta 255.

!!! warning "Los fragmentos están en claro"
    Un archivo `share-N.bin` no está protegido por contraseña. Cualquiera que reúna el umbral de
    fragmentos y una copia del directorio de datos puede desellar el servidor. Los fragmentos no abren
    ningún secreto de usuario, pero exponen los metadatos que el servidor mantiene sellados.

## 4. Preparar los certificados TLS { #4-preparer-les-certificats-tls }

`hirzlad` lee archivos PEM; no los genera. Necesita:

| Elemento | Opción | Función |
| --- | --- | --- |
| Autoridad del sitio (AC) | `--ca` de `hirzlad invitation` | Emite el certificado del puerto de dispositivos. Su certificado se incluye en el enlace de invitación: los equipos confían en él para este servidor. |
| Certificado y clave del puerto de dispositivos | `--cert`, `--key` | Su nombre alternativo (SAN) debe cubrir el host de la dirección `hirzla://HÔTE` facilitada a los miembros (nombre DNS o dirección IP). |
| Certificado y clave del puerto de administración | `--admin-cert`, `--admin-key` | Se presenta a `hirzlad admin`. Su nombre es el que el administrador pasa a `--nom`. |
| Autoridad de administración | `--admin-client-ca` | Emite los certificados de cliente de los administradores. Sin un certificado de cliente emitido por ella, el puerto de administración rechaza la conexión. |
| Certificados de los administradores | `--certificat`, `--cle` de `hirzlad admin` | Uno por administrador, con el uso «autenticación de cliente». |

El canal usa exclusivamente TLS 1.3, con un intercambio de claves híbrido (`SecP384r1MLKEM1024`). Los
certificados en sí siguen siendo clásicos (se recomienda ECDSA P-384). El certificado no es la
identidad del servidor: los equipos fijan su clave híbrida, cuya huella figura en el enlace de
invitación.

??? example "Ejemplo con OpenSSL 3 (a adaptar a su PKI)"
    Estos comandos crean una AC del sitio, una AC de administración y los tres certificados.
    Sustituya los nombres y direcciones por los suyos, y guarde las claves de las AC fuera del
    servidor.

    ```sh
    # AC del sitio
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-site.key -out ac-site.pem -days 3650 -subj "/CN=AC Hirzla du site" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Certificado del puerto de dispositivos
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout serveur.key -out serveur.csr -subj "/CN=coffre.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:coffre.exemple.fr,IP:192.0.2.10" > serveur.ext
    openssl x509 -req -in serveur.csr -CA ac-site.pem -CAkey ac-site.key -CAcreateserial \
      -out serveur.pem -days 825 -extfile serveur.ext

    # AC de administración
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-admin.key -out ac-admin.pem -days 3650 -subj "/CN=AC administration Hirzla" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Certificado del puerto de administración
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout admin.key -out admin.csr -subj "/CN=hirzlad-admin.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:hirzlad-admin.exemple.fr" > admin.ext
    openssl x509 -req -in admin.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out admin.pem -days 825 -extfile admin.ext

    # Certificado de cliente de un administrador
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout administrateur.key -out administrateur.csr -subj "/CN=Administrateur 1"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=clientAuth" > client.ext
    openssl x509 -req -in administrateur.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out administrateur.pem -days 365 -extfile client.ext
    ```

    Con esta organización, `hirzlad admin` recibe `--ac ac-admin.pem` (la AC que emitió el
    certificado del puerto de administración) y `--nom hirzlad-admin.exemple.fr`.

Instale los archivos del servidor, legibles solo por `hirzlad`:

```sh
sudo install -d -m 0750 -o root -g hirzlad /etc/hirzlad/tls
sudo install -m 0640 -o root -g hirzlad serveur.pem serveur.key admin.pem admin.key \
    ac-admin.pem /etc/hirzlad/tls/
```

## 5. Arrancar el servidor { #5-demarrer-le-serveur }

`serve` exige dos direcciones de escucha distintas, indicadas como direcciones IP literales
(`IP:PORT`, nunca un nombre):

```sh
sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem'
```

Al arrancar, `hirzlad` escribe dos líneas en la salida de error:

```text
hirzlad: listening 192.0.2.10:7443 admin 10.0.0.10:7444 (sealed), late operations kept 30 days
hirzlad: bounds: devices 1024 connections, 32 per source, authentication within 60 s; administration 16 connections, 4 per source
```

El servidor queda entonces **sellado**: rechaza todo a los equipos hasta que los depositarios lo
desellen ([Sello](sceau.md)). Las opciones de límites facultativas se describen en
[Límites, cuotas y retención](limites.md) y en la [Referencia](reference.md).

Una opción desconocida, repetida o fuera de límites detiene `hirzlad` antes de que lea las claves
o abra un puerto, con el código de salida 2. Si otro `hirzlad` ya usa el directorio, el arranque
falla con `the data directory is in use by another hirzlad process`.

## 6. Ejemplo de unidad systemd { #6-exemple-dunite-systemd }

!!! note "Ejemplo, no incluido"
    El proyecto no proporciona ninguna unidad systemd. Esta es un ejemplo que debe adaptar y
    comprobar en su sistema (`systemd-analyze security hirzlad.service`). Su sintaxis se ha
    verificado con `systemd-analyze verify`; no se ha probado en producción.

```ini
# /etc/systemd/system/hirzlad.service (ejemplo)
[Unit]
Description=Hirzla server (hirzlad)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=hirzlad
Group=hirzlad
ExecStart=/opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem \
    --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem \
    --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem
Restart=on-failure
RestartSec=10s
UMask=0077
# Un hilo de ejecución y un descriptor por conexión: por encima de --max-connections.
LimitNOFILE=8192
TasksMax=4096

NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
ProtectSystem=strict
ReadWritePaths=/var/lib/hirzlad
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
ProtectClock=yes
ProtectHostname=yes
ProtectProc=invisible
ProcSubset=pid
RestrictAddressFamilies=AF_INET AF_INET6
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
LockPersonality=yes
MemoryDenyWriteExecute=yes
RemoveIPC=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service
SystemCallFilter=~@privileged
SystemCallErrorNumber=EPERM

[Install]
WantedBy=multi-user.target
```

Aspectos que conviene conocer con systemd:

- Las direcciones deben existir en la máquina en el momento del arranque: `network-online.target`
  no lo garantiza en todos los sistemas.
- `systemctl stop` envía `SIGTERM`. `hirzlad` no intercepta esta señal: se detiene de inmediato,
  sin perder ninguna escritura ya confirmada y sin evento de parada en el registro de auditoría.
  `hirzlad admin arreter` detiene el servidor de forma ordenada, dejando terminar las conexiones.
- Tras cualquier reinicio, incluido el automático (`Restart=on-failure`), el servidor está sellado
  y espera a los depositarios.
- Las dos líneas de arranque van al registro del sistema (`journalctl -u hirzlad`).

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now hirzlad
```

## 7. Cortafuegos y red { #7-pare-feu-et-reseau }

- Abra el puerto de dispositivos solo a las redes de los equipos, y el puerto de administración
  solo a la red de administración.
- `hirzlad` no abre **ninguna conexión saliente** (verificado por una prueba bajo `strace` en el
  repositorio): puede prohibir toda salida al usuario `hirzlad`.
- Los límites de conexión internos no sustituyen a un filtrado y una limitación de tasa previos.

??? example "Ejemplo de nftables (a adaptar)"
    ```text
    table inet hirzlad {
        chain entree {
            type filter hook input priority 0; policy accept;
            tcp dport 7443 ip saddr 192.0.2.0/24 accept
            tcp dport 7443 drop
            tcp dport 7444 ip saddr 10.0.0.0/24 accept
            tcp dport 7444 drop
        }
        chain sortie {
            type filter hook output priority 0; policy accept;
            meta skuid "hirzlad" ct state established,related accept
            meta skuid "hirzlad" drop
        }
    }
    ```

    El usuario `hirzlad` debe existir antes de cargar las reglas. Añada las reglas `ip6 saddr`
    equivalentes si sus equipos usan IPv6.

## Pasos siguientes { #etapes-suivantes }

1. [Desellar el servidor](sceau.md#desceller-le-serveur).
2. [Crear las cuentas y generar el enlace de invitación](comptes.md).
3. [Configurar la verificación del registro de auditoría](audit.md) y la
   [copia de seguridad](sauvegarde.md).
