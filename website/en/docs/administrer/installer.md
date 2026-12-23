---
title: Installing and initialising hirzlad
description: "Install hirzlad, the self-hosted Hirzla password manager server, on Linux: dedicated user, quorum seal, TLS certificates, systemd, firewall."
---

# Installing and initialising `hirzlad`

This page installs the `hirzlad` server on a Linux x86-64 machine, from the archive to the
first start. Check the [prerequisites](index.md) first.

`hirzlad` creates no system user, no systemd unit and no certificate: the steps below prepare
them with the system's own tools. The paths (`/opt/hirzlad`, `/var/lib/hirzlad`,
`/etc/hirzlad`) and the addresses are examples.

## 1. Downloading and verifying the archive { #1-telecharger-et-verifier-larchive }

1. Download `hirzlad-<version>-linux-x86_64.tar.gz` and `SHA256SUMS` from the
   [releases page](https://github.com/Phdhebde/Hirzla/releases/latest).
2. Check the checksum: `sha256sum -c --ignore-missing SHA256SUMS`. The build provenance is
   checked from a machine connected to the Internet, as described in
   [Verifying a download](../securite/verifier.md). `hirzlad` is not listed in the client
   manifest: `SHA256SUMS` is authoritative.
3. Extract the archive and install the two executables:

    ```sh
    tar xzf hirzlad-2.4.0-linux-x86_64.tar.gz
    sudo install -d -m 0755 /opt/hirzlad
    sudo install -m 0755 hirzlad-2.4.0-linux-x86_64/hirzlad \
        hirzlad-2.4.0-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

The archive contains exactly `hirzlad`, `hirzla-audit-verify` (audit log verification),
`LICENSE` and `NOTICE`. `hirzlad --version` writes `hirzlad: 2.4.0` to standard error.

## 2. Creating the user and the data directory { #2-creer-lutilisateur-et-le-repertoire-de-donnees }

```sh
sudo useradd --system --home-dir /var/lib/hirzlad --shell /usr/sbin/nologin hirzlad
sudo install -d -m 0700 -o hirzlad -g hirzlad /var/lib/hirzlad
```

The data directory (`--data`) holds the server's entire state:

| File | Content | In clear? |
| --- | --- | --- |
| `hirzlad.seal` | Header: server identifier, seal type, wrapped storage key, server public verification key, sealed signing key, directory version | Yes (no readable private key) |
| `records.log` | Server records, sealed under the storage key | No |
| `records.log.tmp` | Log rewrite in progress; deleted at startup if it remains | No |
| `audit/server.log` | Audit log, created at the first unsealing | Yes: metadata (IP addresses, identifiers) |
| `hirzlad.lock` | Empty file that prevents two processes from using the same directory | Empty |

`hirzlad` creates its files with the current permission mask: run it with a `077` mask
(see the systemd unit below).

## 3. Initialising the server and producing the shares { #3-initialiser-le-serveur-et-produire-les-parts }

Initialisation draws the server's root key and splits it among **trustees**: `--threshold` of
the `--shares` are needed to unseal the server. Choose these numbers before you start
([Seal, trustees and unsealing](sceau.md)). It is done only once.

1. Create an in-memory folder for the shares, so that they never touch the disk:

    ```sh
    sudo install -d -m 0700 -o hirzlad -g hirzlad /run/hirzlad-parts
    ```

2. Initialise, as the `hirzlad` user:

    ```sh
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad init \
        --data /var/lib/hirzlad --threshold 3 --shares 5 \
        --shares-out /run/hirzlad-parts'
    ```

3. Note down the output, which looks like this:

    ```text
    hirzlad: server_id c5ef0db49dc1d6c92d0c09314c1c3577
    server_key_fingerprint 82d19af004932d4adab1da53b1f599e53a7a5be2d35516e6e5b0d6174fe639acd8c3035b38b77180d38fe599f8410e9c
    fingerprint QLIZV4AESMWUVWVR3JJ3
    shares 5, threshold 3: hand one to each custodian, then delete /run/hirzlad-parts
    ```

    - `fingerprint` (20 characters) is the **server fingerprint** that members compare when
      they join. This is the one you send them ([Accounts and invitations](comptes.md)).
    - `server_key_fingerprint` (96 hexadecimal characters) is the full SHA-384 of the same key.
      It is the form displayed by `hirzlad admin etat` and `hirzla-audit-verify`.

4. Copy each file `share-1.bin` to `share-5.bin` onto a separate medium (a USB stick, for
   example) and hand it to a different trustee.
5. Delete the folder: `sudo rm -r /run/hirzlad-parts`.

`init` refuses a directory that already contains a server. A threshold below 2, or above the
number of shares, is refused; the number of shares can go up to 255.

!!! warning "The shares are in clear"
    A `share-N.bin` file is not protected by a password. Anyone who gathers the threshold
    number of shares and a copy of the data directory can unseal the server. The shares open
    no user secret, but they expose the metadata that the server keeps sealed.

## 4. Preparing the TLS certificates { #4-preparer-les-certificats-tls }

`hirzlad` reads PEM files; it does not produce them. You need:

| Item | Option | Role |
| --- | --- | --- |
| Site authority (CA) | `--ca` of `hirzlad invitation` | Issues the device port certificate. Its certificate is included in the invitation link: workstations trust it for this server. |
| Device port certificate and key | `--cert`, `--key` | Its subject alternative name (SAN) must cover the host of the `hirzla://HÔTE` address given to members (DNS name or IP address). |
| Administration port certificate and key | `--admin-cert`, `--admin-key` | Presented to `hirzlad admin`. Its name is the one the administrator passes to `--nom`. |
| Administration authority | `--admin-client-ca` | Issues the administrators' client certificates. Without a client certificate issued by it, the administration port refuses the connection. |
| Administrators' certificates | `--certificat`, `--cle` of `hirzlad admin` | One per administrator, with the “client authentication” usage. |

The channel uses TLS 1.3 only, with a hybrid key exchange (`SecP384r1MLKEM1024`). The certificates
themselves remain classical (ECDSA P-384 recommended). The certificate is not the server's
identity: workstations pin its hybrid key, whose fingerprint is in the invitation link.

??? example "Example with OpenSSL 3 (to adapt to your PKI)"
    These commands create a site CA, an administration CA and the three certificates.
    Replace the names and addresses with your own, and keep the CA keys off the server.

    ```sh
    # Site CA
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-site.key -out ac-site.pem -days 3650 -subj "/CN=AC Hirzla du site" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Device port certificate
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout serveur.key -out serveur.csr -subj "/CN=coffre.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:coffre.exemple.fr,IP:192.0.2.10" > serveur.ext
    openssl x509 -req -in serveur.csr -CA ac-site.pem -CAkey ac-site.key -CAcreateserial \
      -out serveur.pem -days 825 -extfile serveur.ext

    # Administration CA
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-admin.key -out ac-admin.pem -days 3650 -subj "/CN=AC administration Hirzla" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Administration port certificate
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout admin.key -out admin.csr -subj "/CN=hirzlad-admin.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:hirzlad-admin.exemple.fr" > admin.ext
    openssl x509 -req -in admin.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out admin.pem -days 825 -extfile admin.ext

    # Client certificate for an administrator
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout administrateur.key -out administrateur.csr -subj "/CN=Administrateur 1"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=clientAuth" > client.ext
    openssl x509 -req -in administrateur.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out administrateur.pem -days 365 -extfile client.ext
    ```

    With this split, `hirzlad admin` receives `--ac ac-admin.pem` (the CA that issued the
    administration port certificate) and `--nom hirzlad-admin.exemple.fr`.

Install the server's files, readable by `hirzlad` only:

```sh
sudo install -d -m 0750 -o root -g hirzlad /etc/hirzlad/tls
sudo install -m 0640 -o root -g hirzlad serveur.pem serveur.key admin.pem admin.key \
    ac-admin.pem /etc/hirzlad/tls/
```

## 5. Starting the server { #5-demarrer-le-serveur }

`serve` requires two separate listen addresses, given as literal IP addresses
(`IP:PORT`, never a name):

```sh
sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem'
```

At startup, `hirzlad` writes two lines to standard error:

```text
hirzlad: listening 192.0.2.10:7443 admin 10.0.0.10:7444 (sealed), late operations kept 30 days
hirzlad: bounds: devices 1024 connections, 32 per source, authentication within 60 s; administration 16 connections, 4 per source
```

The server is then **sealed**: it refuses everything to workstations until the trustees unseal
it ([Seal](sceau.md)). The optional bound options are described in
[Limits, quotas and retention](limites.md) and the [Reference](reference.md).

An unknown, repeated or out-of-range option stops `hirzlad` before it reads the keys or opens a
port, with exit code 2. If another `hirzlad` is already using the directory, startup fails
with `the data directory is in use by another hirzlad process`.

## 6. Example systemd unit { #6-exemple-dunite-systemd }

!!! note "Example, not shipped"
    The project provides no systemd unit. This one is an example to adapt and check on your
    system (`systemd-analyze security hirzlad.service`). Its syntax is checked by
    `systemd-analyze verify`; it has not been tested in production.

```ini
# /etc/systemd/system/hirzlad.service (example)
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
# One thread and one descriptor per connection: above --max-connections.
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

Things to know with systemd:

- The addresses must exist on the machine at startup: `network-online.target` does not
  guarantee this on every system.
- `systemctl stop` sends `SIGTERM`. `hirzlad` does not catch this signal: it stops immediately,
  without losing any write already acknowledged, and without a shutdown event in the audit log.
  `hirzlad admin arreter` stops cleanly, letting connections finish.
- After any restart, including an automatic one (`Restart=on-failure`), the server is sealed
  and waits for the trustees.
- The two startup lines go to the system journal (`journalctl -u hirzlad`).

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now hirzlad
```

## 7. Firewall and network { #7-pare-feu-et-reseau }

- Open the device port to the workstations' networks only, and the administration port to
  the administration network only.
- `hirzlad` opens **no outbound connection** (checked by a test under `strace` in the
  repository): you can forbid all outbound traffic for the `hirzlad` user.
- The internal connection bounds do not replace upstream filtering and rate limiting.

??? example "nftables example (to adapt)"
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

    The `hirzlad` user must exist before the rules are loaded. Add the equivalent `ip6 saddr`
    rules if your workstations use IPv6.

## Next steps { #etapes-suivantes }

1. [Unseal the server](sceau.md#desceller-le-serveur).
2. [Create the accounts and produce the invitation link](comptes.md).
3. [Set up audit log verification](audit.md) and [backup](sauvegarde.md).
