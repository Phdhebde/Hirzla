---
title: hirzlad installieren und initialisieren
description: "hirzlad, den Server des Passwort-Managers Hirzla, unter Linux installieren: eigener Benutzer, Quorum-Siegel, TLS-Zertifikate, systemd, Firewall."
---

# `hirzlad` installieren und initialisieren

Diese Seite installiert den Server `hirzlad` auf einem Linux-Rechner mit x86-64, vom Archiv bis zum
ersten Start. Prüfen Sie zuerst die [Voraussetzungen](index.md).

`hirzlad` legt weder einen Systembenutzer noch eine systemd-Unit noch ein Zertifikat an: Die
folgenden Schritte bereiten sie mit den Werkzeugen des Systems vor. Die Pfade (`/opt/hirzlad`,
`/var/lib/hirzlad`, `/etc/hirzlad`) und die Adressen sind Beispiele.

## 1. Archiv herunterladen und prüfen { #1-telecharger-et-verifier-larchive }

1. Laden Sie `hirzlad-<version>-linux-x86_64.tar.gz` und `SHA256SUMS` von der
   [Seite der Versionen](https://github.com/Phdhebde/Hirzla/releases/latest) herunter.
2. Prüfen Sie die Prüfsumme: `sha256sum -c --ignore-missing SHA256SUMS`. Die Build-Herkunft
   lässt sich von einem mit dem Internet verbundenen Rechner aus kontrollieren, wie unter
   [Einen Download prüfen](../securite/verifier.md) beschrieben. `hirzlad` steht nicht im
   Manifest der Clients: Maßgeblich ist `SHA256SUMS`.
3. Entpacken Sie das Archiv und installieren Sie die beiden ausführbaren Dateien:

    ```sh
    tar xzf hirzlad-2.4.0-linux-x86_64.tar.gz
    sudo install -d -m 0755 /opt/hirzlad
    sudo install -m 0755 hirzlad-2.4.0-linux-x86_64/hirzlad \
        hirzlad-2.4.0-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

Das Archiv enthält genau `hirzlad`, `hirzla-audit-verify` (Prüfung des Audit-Protokolls),
`LICENSE` und `NOTICE`. `hirzlad --version` schreibt `hirzlad: 2.4.0` auf die
Standardfehlerausgabe.

## 2. Benutzer und Datenverzeichnis anlegen { #2-creer-lutilisateur-et-le-repertoire-de-donnees }

```sh
sudo useradd --system --home-dir /var/lib/hirzlad --shell /usr/sbin/nologin hirzlad
sudo install -d -m 0700 -o hirzlad -g hirzlad /var/lib/hirzlad
```

Das Datenverzeichnis (`--data`) enthält den gesamten Zustand des Servers:

| Datei | Inhalt | Im Klartext? |
| --- | --- | --- |
| `hirzlad.seal` | Kopf: Kennung des Servers, Art des Siegels, umhüllter Speicherschlüssel, öffentlicher Prüfschlüssel des Servers, versiegelter Signaturschlüssel, Version des Verzeichnisses | Ja (kein lesbarer privater Schlüssel) |
| `records.log` | Datensätze des Servers, versiegelt unter dem Speicherschlüssel | Nein |
| `records.log.tmp` | Laufendes Neuschreiben des Protokolls; wird beim Start gelöscht, falls noch vorhanden | Nein |
| `audit/server.log` | Audit-Protokoll, bei der ersten Entsiegelung angelegt | Ja: Metadaten (IP-Adressen, Kennungen) |
| `hirzlad.lock` | Leere Datei, die verhindert, dass zwei Prozesse dasselbe Verzeichnis verwenden | Leer |

`hirzlad` legt seine Dateien mit der aktuellen Rechtemaske an: Starten Sie ihn mit der Maske `077`
(siehe die systemd-Unit weiter unten).

## 3. Server initialisieren und Anteile erzeugen { #3-initialiser-le-serveur-et-produire-les-parts }

Die Initialisierung erzeugt den Wurzelschlüssel des Servers und teilt ihn auf **Treuhänder** auf:
`--threshold` von `--shares` Anteilen sind nötig, um den Server zu entsiegeln. Legen Sie diese
Zahlen fest, bevor Sie beginnen ([Siegel, Treuhänder und Entsiegelung](sceau.md)). Die
Initialisierung erfolgt nur ein einziges Mal.

1. Legen Sie einen Ordner im Arbeitsspeicher für die Anteile an, damit sie nie auf die Festplatte
   gelangen:

    ```sh
    sudo install -d -m 0700 -o hirzlad -g hirzlad /run/hirzlad-parts
    ```

2. Initialisieren Sie als Benutzer `hirzlad`:

    ```sh
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad init \
        --data /var/lib/hirzlad --threshold 3 --shares 5 \
        --shares-out /run/hirzlad-parts'
    ```

3. Notieren Sie die Ausgabe, die etwa so aussieht:

    ```text
    hirzlad: server_id c5ef0db49dc1d6c92d0c09314c1c3577
    server_key_fingerprint 82d19af004932d4adab1da53b1f599e53a7a5be2d35516e6e5b0d6174fe639acd8c3035b38b77180d38fe599f8410e9c
    fingerprint QLIZV4AESMWUVWVR3JJ3
    shares 5, threshold 3: hand one to each custodian, then delete /run/hirzlad-parts
    ```

    - `fingerprint` (20 Zeichen) ist der **Fingerabdruck des Servers**, den die Mitglieder beim
      Beitritt vergleichen. Diesen geben Sie weiter ([Konten und Einladungen](comptes.md)).
    - `server_key_fingerprint` (96 Hexadezimalzeichen) ist der vollständige SHA-384 desselben
      Schlüssels. In dieser Form zeigen ihn `hirzlad admin etat` und `hirzla-audit-verify` an.

4. Kopieren Sie jede Datei `share-1.bin` bis `share-5.bin` auf einen eigenen Datenträger
   (zum Beispiel einen USB-Stick) und übergeben Sie sie jeweils einem anderen Treuhänder.
5. Löschen Sie den Ordner: `sudo rm -r /run/hirzlad-parts`.

`init` lehnt ein Verzeichnis ab, das bereits einen Server enthält. Ein Schwellenwert unter 2 oder
über der Zahl der Anteile wird abgelehnt; die Zahl der Anteile reicht bis 255.

!!! warning "Die Anteile liegen im Klartext vor"
    Eine Datei `share-N.bin` ist nicht durch ein Passwort geschützt. Wer den Schwellenwert an
    Anteilen und eine Kopie des Datenverzeichnisses zusammenbringt, kann den Server entsiegeln.
    Die Anteile öffnen kein Geheimnis der Benutzer, legen aber die Metadaten offen, die der Server
    versiegelt aufbewahrt.

## 4. TLS-Zertifikate vorbereiten { #4-preparer-les-certificats-tls }

`hirzlad` liest PEM-Dateien; er erzeugt keine. Sie benötigen:

| Element | Option | Aufgabe |
| --- | --- | --- |
| Zertifizierungsstelle des Standorts (CA) | `--ca` von `hirzlad invitation` | Stellt das Zertifikat des Geräteports aus. Ihr Zertifikat ist im Einladungslink enthalten: Die Arbeitsplätze vertrauen ihr für diesen Server. |
| Zertifikat und Schlüssel des Geräteports | `--cert`, `--key` | Sein alternativer Name (SAN) muss den Host der Adresse `hirzla://HÔTE` abdecken, die die Mitglieder erhalten (DNS-Name oder IP-Adresse). |
| Zertifikat und Schlüssel des Verwaltungsports | `--admin-cert`, `--admin-key` | Wird `hirzlad admin` vorgelegt. Sein Name ist derjenige, den die Administratorin oder der Administrator an `--nom` übergibt. |
| Verwaltungs-Zertifizierungsstelle | `--admin-client-ca` | Stellt die Clientzertifikate der Administratoren aus. Ohne ein von ihr ausgestelltes Clientzertifikat lehnt der Verwaltungsport die Verbindung ab. |
| Zertifikate der Administratoren | `--certificat`, `--cle` von `hirzlad admin` | Eines je Administrator, mit dem Verwendungszweck „Clientauthentifizierung“. |

Der Kanal verwendet ausschließlich TLS 1.3 mit hybridem Schlüsselaustausch (`SecP384r1MLKEM1024`).
Die Zertifikate selbst bleiben klassisch (ECDSA P-384 empfohlen). Das Zertifikat ist nicht die
Identität des Servers: Die Arbeitsplätze pinnen seinen hybriden Schlüssel, dessen Fingerabdruck im
Einladungslink steht.

??? example "Beispiel mit OpenSSL 3 (an Ihre PKI anzupassen)"
    Diese Befehle erzeugen eine CA des Standorts, eine Verwaltungs-CA und die drei Zertifikate.
    Ersetzen Sie Namen und Adressen durch Ihre eigenen und bewahren Sie die Schlüssel der CAs
    außerhalb des Servers auf.

    ```sh
    # CA des Standorts
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-site.key -out ac-site.pem -days 3650 -subj "/CN=AC Hirzla du site" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Zertifikat des Geräteports
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout serveur.key -out serveur.csr -subj "/CN=coffre.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:coffre.exemple.fr,IP:192.0.2.10" > serveur.ext
    openssl x509 -req -in serveur.csr -CA ac-site.pem -CAkey ac-site.key -CAcreateserial \
      -out serveur.pem -days 825 -extfile serveur.ext

    # Verwaltungs-CA
    openssl req -x509 -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout ac-admin.key -out ac-admin.pem -days 3650 -subj "/CN=AC administration Hirzla" \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign"

    # Zertifikat des Verwaltungsports
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout admin.key -out admin.csr -subj "/CN=hirzlad-admin.exemple.fr"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=serverAuth" "subjectAltName=DNS:hirzlad-admin.exemple.fr" > admin.ext
    openssl x509 -req -in admin.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out admin.pem -days 825 -extfile admin.ext

    # Clientzertifikat einer Administratorin oder eines Administrators
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-384 -nodes \
      -keyout administrateur.key -out administrateur.csr -subj "/CN=Administrateur 1"
    printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
      "extendedKeyUsage=clientAuth" > client.ext
    openssl x509 -req -in administrateur.csr -CA ac-admin.pem -CAkey ac-admin.key -CAcreateserial \
      -out administrateur.pem -days 365 -extfile client.ext
    ```

    Bei dieser Aufteilung erhält `hirzlad admin` `--ac ac-admin.pem` (die CA, die das Zertifikat
    des Verwaltungsports ausgestellt hat) und `--nom hirzlad-admin.exemple.fr`.

Installieren Sie die Dateien des Servers so, dass nur `hirzlad` sie lesen kann:

```sh
sudo install -d -m 0750 -o root -g hirzlad /etc/hirzlad/tls
sudo install -m 0640 -o root -g hirzlad serveur.pem serveur.key admin.pem admin.key \
    ac-admin.pem /etc/hirzlad/tls/
```

## 5. Server starten { #5-demarrer-le-serveur }

`serve` verlangt zwei verschiedene Lauschadressen, angegeben als literale IP-Adressen
(`IP:PORT`, niemals ein Name):

```sh
sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad serve \
    --data /var/lib/hirzlad \
    --listen 192.0.2.10:7443 \
    --cert /etc/hirzlad/tls/serveur.pem --key /etc/hirzlad/tls/serveur.key \
    --admin-listen 10.0.0.10:7444 \
    --admin-cert /etc/hirzlad/tls/admin.pem --admin-key /etc/hirzlad/tls/admin.key \
    --admin-client-ca /etc/hirzlad/tls/ac-admin.pem'
```

Beim Start schreibt `hirzlad` zwei Zeilen auf die Standardfehlerausgabe:

```text
hirzlad: listening 192.0.2.10:7443 admin 10.0.0.10:7444 (sealed), late operations kept 30 days
hirzlad: bounds: devices 1024 connections, 32 per source, authentication within 60 s; administration 16 connections, 4 per source
```

Der Server ist dann **versiegelt**: Er weist alle Anfragen der Arbeitsplätze ab, bis die
Treuhänder ihn entsiegeln ([Siegel](sceau.md)). Die optionalen Grenzoptionen sind unter
[Grenzen, Kontingente und Aufbewahrung](limites.md) und in der [Referenz](reference.md)
beschrieben.

Eine unbekannte, wiederholte oder außerhalb der Grenzen liegende Option beendet `hirzlad`, bevor er
die Schlüssel liest oder einen Port öffnet, mit dem Exit-Code 2. Verwendet bereits ein anderer
`hirzlad` das Verzeichnis, schlägt der Start mit
`the data directory is in use by another hirzlad process` fehl.

## 6. Beispiel für eine systemd-Unit { #6-exemple-dunite-systemd }

!!! note "Beispiel, nicht mitgeliefert"
    Das Projekt stellt keine systemd-Unit bereit. Diese hier ist ein Beispiel, das Sie auf Ihrem
    System anpassen und prüfen müssen (`systemd-analyze security hirzlad.service`). Ihre Syntax
    ist mit `systemd-analyze verify` geprüft; im Produktivbetrieb erprobt wurde sie nicht.

```ini
# /etc/systemd/system/hirzlad.service (Beispiel)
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
# Ein Ausführungsthread und ein Deskriptor je Verbindung: über --max-connections ansetzen.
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

Was Sie bei systemd wissen sollten:

- Die Adressen müssen beim Start auf dem Rechner vorhanden sein: `network-online.target`
  garantiert das nicht auf allen Systemen.
- `systemctl stop` sendet `SIGTERM`. `hirzlad` fängt dieses Signal nicht ab: Er beendet sich
  sofort, ohne bereits bestätigte Schreibvorgänge zu verlieren und ohne Stopp-Ereignis im
  Audit-Protokoll. `hirzlad admin arreter` beendet ihn sauber und lässt die Verbindungen
  abschließen.
- Nach jedem Neustart, auch einem automatischen (`Restart=on-failure`), ist der Server versiegelt
  und wartet auf die Treuhänder.
- Die beiden Startzeilen landen im Systemjournal (`journalctl -u hirzlad`).

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now hirzlad
```

## 7. Firewall und Netzwerk { #7-pare-feu-et-reseau }

- Öffnen Sie den Geräteport nur für die Netze der Arbeitsplätze und den Verwaltungsport nur für
  das Verwaltungsnetz.
- `hirzlad` öffnet **keine ausgehende Verbindung** (geprüft durch einen Test unter `strace` im
  Repository): Sie können dem Benutzer `hirzlad` jeden ausgehenden Verkehr verbieten.
- Die internen Verbindungsgrenzen ersetzen keine vorgelagerte Filterung und Ratenbegrenzung.

??? example "Beispiel mit nftables (anzupassen)"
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

    Der Benutzer `hirzlad` muss existieren, bevor die Regeln geladen werden. Fügen Sie die
    entsprechenden `ip6 saddr`-Regeln hinzu, wenn Ihre Arbeitsplätze IPv6 verwenden.

## Nächste Schritte { #etapes-suivantes }

1. [Den Server entsiegeln](sceau.md#desceller-le-serveur).
2. [Die Konten anlegen und den Einladungslink erzeugen](comptes.md).
3. [Die Prüfung des Audit-Protokolls einrichten](audit.md) und die
   [Sicherung](sauvegarde.md).
