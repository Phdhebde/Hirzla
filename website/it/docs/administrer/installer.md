---
title: Installare e inizializzare hirzlad
description: "Installare hirzlad, server self-hosted del gestore di password Hirzla, su Linux: utente dedicato, sigillo a quorum, certificati TLS, systemd, firewall."
---

# Installare e inizializzare `hirzlad`

Questa pagina installa il server `hirzlad` su una macchina Linux x86-64, dall'archivio fino al
primo avvio. Verifichi prima i [requisiti](index.md).

`hirzlad` non crea né utente di sistema, né unità systemd, né certificati: i passaggi seguenti
li preparano con gli strumenti del sistema. I percorsi (`/opt/hirzlad`, `/var/lib/hirzlad`,
`/etc/hirzlad`) e gli indirizzi sono esempi.

## 1. Scaricare e verificare l'archivio { #1-telecharger-et-verifier-larchive }

1. Scarichi `hirzlad-<version>-linux-x86_64.tar.gz` e `SHA256SUMS` dalla
   [pagina delle versioni](https://github.com/Phdhebde/Hirzla/releases/latest).
2. Verifichi il checksum: `sha256sum -c --ignore-missing SHA256SUMS`. La provenienza della
   compilazione si controlla da una macchina collegata a Internet, come indicato in
   [Verificare un download](../securite/verifier.md). `hirzlad` non compare nel manifesto dei
   client: fa fede `SHA256SUMS`.
3. Decomprima l'archivio e installi i due eseguibili:

    ```sh
    tar xzf hirzlad-2.4.0-linux-x86_64.tar.gz
    sudo install -d -m 0755 /opt/hirzlad
    sudo install -m 0755 hirzlad-2.4.0-linux-x86_64/hirzlad \
        hirzlad-2.4.0-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

L'archivio contiene esattamente `hirzlad`, `hirzla-audit-verify` (verifica del registro di
audit), `LICENSE` e `NOTICE`. `hirzlad --version` scrive `hirzlad: 2.4.0` sullo standard
error.

## 2. Creare l'utente e la directory dei dati { #2-creer-lutilisateur-et-le-repertoire-de-donnees }

```sh
sudo useradd --system --home-dir /var/lib/hirzlad --shell /usr/sbin/nologin hirzlad
sudo install -d -m 0700 -o hirzlad -g hirzlad /var/lib/hirzlad
```

La directory dei dati (`--data`) contiene tutto lo stato del server:

| File | Contenuto | In chiaro? |
| --- | --- | --- |
| `hirzlad.seal` | Intestazione: identificativo del server, tipo di sigillo, chiave di archiviazione incapsulata, chiave pubblica di verifica del server, chiave di firma sigillata, versione della directory | Sì (nessuna chiave privata leggibile) |
| `records.log` | Record del server, sigillati con la chiave di archiviazione | No |
| `records.log.tmp` | Riscrittura in corso del registro; eliminato all'avvio se rimane | No |
| `audit/server.log` | Registro di audit, creato al primo dissigillo | Sì: metadati (indirizzi IP, identificativi) |
| `hirzlad.lock` | File vuoto che impedisce a due processi di usare la stessa directory | Vuoto |

`hirzlad` crea i propri file con la maschera dei permessi corrente: lo avvii con una maschera
`077` (veda l'unità systemd più sotto).

## 3. Inizializzare il server e produrre le parti { #3-initialiser-le-serveur-et-produire-les-parts }

L'inizializzazione genera la chiave radice del server e la suddivide tra i **depositari**: ne
servono `--threshold` su `--shares` per dissigillare il server. Scelga questi numeri prima di
cominciare ([Sigillo, depositari e dissigillo](sceau.md)). Si esegue una sola volta.

1. Crei una cartella in memoria per le parti, in modo che non tocchino il disco:

    ```sh
    sudo install -d -m 0700 -o hirzlad -g hirzlad /run/hirzlad-parts
    ```

2. Inizializzi, con l'utente `hirzlad`:

    ```sh
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad init \
        --data /var/lib/hirzlad --threshold 3 --shares 5 \
        --shares-out /run/hirzlad-parts'
    ```

3. Annoti l'output, che ha questo aspetto:

    ```text
    hirzlad: server_id c5ef0db49dc1d6c92d0c09314c1c3577
    server_key_fingerprint 82d19af004932d4adab1da53b1f599e53a7a5be2d35516e6e5b0d6174fe639acd8c3035b38b77180d38fe599f8410e9c
    fingerprint QLIZV4AESMWUVWVR3JJ3
    shares 5, threshold 3: hand one to each custodian, then delete /run/hirzlad-parts
    ```

    - `fingerprint` (20 caratteri) è l'**impronta del server** che i membri confrontano quando
      si uniscono. È questa che Lei comunica ([Account e inviti](comptes.md)).
    - `server_key_fingerprint` (96 caratteri esadecimali) è lo SHA-384 completo della stessa
      chiave. È la forma mostrata da `hirzlad admin etat` e `hirzla-audit-verify`.

4. Copi ciascun file da `share-1.bin` a `share-5.bin` su un supporto distinto (ad esempio una
   chiavetta USB) e lo consegni a un depositario diverso.
5. Cancelli la cartella: `sudo rm -r /run/hirzlad-parts`.

`init` rifiuta una directory che contiene già un server. Una soglia inferiore a 2, o superiore
al numero di parti, viene rifiutata; il numero di parti arriva fino a 255.

!!! warning "Le parti sono in chiaro"
    Un file `share-N.bin` non è protetto da password. Chiunque riunisca la soglia di parti e
    una copia della directory dei dati può dissigillare il server. Le parti non aprono alcun
    segreto degli utenti, ma espongono i metadati che il server conserva sigillati.

## 4. Preparare i certificati TLS { #4-preparer-les-certificats-tls }

`hirzlad` legge file PEM; non ne produce. Le servono:

| Elemento | Opzione | Ruolo |
| --- | --- | --- |
| Autorità del sito (CA) | `--ca` di `hirzlad invitation` | Emette il certificato della porta dei dispositivi. Il suo certificato è incluso nel link di invito: le postazioni vi si affidano per questo server. |
| Certificato e chiave della porta dei dispositivi | `--cert`, `--key` | Il suo nome alternativo (SAN) deve coprire l'host dell'indirizzo `hirzla://HÔTE` fornito ai membri (nome DNS o indirizzo IP). |
| Certificato e chiave della porta di amministrazione | `--admin-cert`, `--admin-key` | Presentato a `hirzlad admin`. Il suo nome è quello che l'amministratore passa a `--nom`. |
| Autorità di amministrazione | `--admin-client-ca` | Emette i certificati client degli amministratori. Senza un certificato client emesso da essa, la porta di amministrazione rifiuta la connessione. |
| Certificati degli amministratori | `--certificat`, `--cle` di `hirzlad admin` | Uno per amministratore, con l'utilizzo «autenticazione client». |

Il canale è solo in TLS 1.3, con uno scambio di chiavi ibrido (`SecP384r1MLKEM1024`). I certificati
in sé restano classici (consigliato ECDSA P-384). Il certificato non è l'identità del server:
le postazioni fissano (pinning) la sua chiave ibrida, la cui impronta figura nel link di invito.

??? example "Esempio con OpenSSL 3 (da adattare alla Sua PKI)"
    Questi comandi creano una CA del sito, una CA di amministrazione e i tre certificati.
    Sostituisca nomi e indirizzi con i Suoi, e tenga le chiavi delle CA fuori dal server.

    ```sh
    # CA del sito
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-site.key -out ac-site.pem -days 3650 -subj "/CN=AC Hirzla du site" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Certificato della porta dei dispositivi
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout serveur.key -out serveur.csr -subj "/CN=coffre.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:coffre.exemple.fr,IP:192.0.2.10" > serveur.ext
    openssl x509 -req -in serveur.csr -CA ac-site.pem -CAkey ac-site.key -CAcreateserial \
      -out serveur.pem -days 825 -extfile serveur.ext

    # CA di amministrazione
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-admin.key -out ac-admin.pem -days 3650 -subj "/CN=AC administration Hirzla" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Certificato della porta di amministrazione
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout admin.key -out admin.csr -subj "/CN=hirzlad-admin.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:hirzlad-admin.exemple.fr" > admin.ext
    openssl x509 -req -in admin.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out admin.pem -days 825 -extfile admin.ext

    # Certificato client di un amministratore
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout administrateur.key -out administrateur.csr -subj "/CN=Administrateur 1"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=clientAuth" > client.ext
    openssl x509 -req -in administrateur.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out administrateur.pem -days 365 -extfile client.ext
    ```

    Con questa suddivisione, `hirzlad admin` riceve `--ac ac-admin.pem` (la CA che ha emesso il
    certificato della porta di amministrazione) e `--nom hirzlad-admin.exemple.fr`.

Installi i file del server, leggibili solo da `hirzlad`:

```sh
sudo install -d -m 0750 -o root -g hirzlad /etc/hirzlad/tls
sudo install -m 0640 -o root -g hirzlad serveur.pem serveur.key admin.pem admin.key \
    ac-admin.pem /etc/hirzlad/tls/
```

## 5. Avviare il server { #5-demarrer-le-serveur }

`serve` richiede due indirizzi di ascolto distinti, espressi come indirizzi IP letterali
(`IP:PORT`, mai un nome):

```sh
sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem'
```

All'avvio, `hirzlad` scrive due righe sullo standard error:

```text
hirzlad: listening 192.0.2.10:7443 admin 10.0.0.10:7444 (sealed), late operations kept 30 days
hirzlad: bounds: devices 1024 connections, 32 per source, authentication within 60 s; administration 16 connections, 4 per source
```

Il server è allora **sigillato**: rifiuta tutto alle postazioni fino al dissigillo da parte dei
depositari ([Sigillo](sceau.md)). Le opzioni facoltative sui limiti sono descritte in
[Limiti, quote e conservazione](limites.md) e nel [Riferimento](reference.md).

Un'opzione sconosciuta, ripetuta o fuori dai limiti arresta `hirzlad` prima che legga le chiavi
o apra una porta, con il codice di uscita 2. Se un altro `hirzlad` usa già la directory, l'avvio
fallisce con `the data directory is in use by another hirzlad process`.

## 6. Esempio di unità systemd { #6-exemple-dunite-systemd }

!!! note "Esempio, non fornito"
    Il progetto non fornisce alcuna unità systemd. Questa è un esempio da adattare e da
    controllare sul Suo sistema (`systemd-analyze security hirzlad.service`). La sua sintassi è
    verificata da `systemd-analyze verify`; non è stata collaudata in produzione.

```ini
# /etc/systemd/system/hirzlad.service (esempio)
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
# Un thread e un descrittore per connessione: oltre --max-connections.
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

Punti da conoscere con systemd:

- Gli indirizzi devono esistere sulla macchina all'avvio: `network-online.target` non lo
  garantisce su tutti i sistemi.
- `systemctl stop` invia `SIGTERM`. `hirzlad` non intercetta questo segnale: si arresta
  immediatamente, senza perdere scritture già confermate, e senza evento di arresto nel
  registro di audit. `hirzlad admin arreter` arresta in modo ordinato lasciando terminare le
  connessioni.
- Dopo qualsiasi riavvio, anche automatico (`Restart=on-failure`), il server è sigillato e
  attende i depositari.
- Le due righe di avvio finiscono nel journal del sistema (`journalctl -u hirzlad`).

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now hirzlad
```

## 7. Firewall e rete { #7-pare-feu-et-reseau }

- Apra la porta dei dispositivi solo alle reti delle postazioni, e la porta di amministrazione
  solo alla rete di amministrazione.
- `hirzlad` non apre **alcuna connessione in uscita** (verificato da un test con `strace` nel
  repository): può vietare qualsiasi uscita all'utente `hirzlad`.
- I limiti di connessione interni non sostituiscono un filtraggio e una limitazione della
  velocità a monte.

??? example "Esempio nftables (da adattare)"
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

    L'utente `hirzlad` deve esistere prima del caricamento delle regole. Aggiunga le regole
    `ip6 saddr` equivalenti se le Sue postazioni passano per IPv6.

## Passaggi successivi { #etapes-suivantes }

1. [Dissigillare il server](sceau.md#desceller-le-serveur).
2. [Creare gli account e produrre il link di invito](comptes.md).
3. [Predisporre la verifica del registro di audit](audit.md) e il
   [backup](sauvegarde.md).
