---
title: Audit-Protokoll und SIEM
description: Das verkettete, signierte Audit-Protokoll von hirzlad, Server des Passwort-Managers Hirzla, prüfen und als CEF, JSON oder syslog an Ihr SIEM exportieren.
---

# Audit-Protokoll und SIEM

Diese Seite erklärt, was das Audit-Protokoll von `hirzlad` enthält, wie Sie es mit
`hirzla-audit-verify` prüfen und wie Sie seinen Inhalt an ein SIEM übergeben.

## Das Protokoll { #le-journal }

| Eigenschaft | Wert |
| --- | --- |
| Datei | `DATA/audit/server.log` (im Verzeichnis `--data`), bei der ersten Entsiegelung angelegt |
| Verkettung | Jeder Eintrag trägt den SHA3-256-Hash des vorherigen: Ein entfernter, eingefügter, verschobener oder veränderter Eintrag bricht die Kette |
| Signatur | Ein mit dem Schlüssel des Servers signierter Kontrollpunkt (hybride Signatur ECDSA P-384 und ML-DSA-87) alle 64 Einträge und auf Anforderung (`hirzlad admin point-de-controle`) |
| Schreiben | Jeder Eintrag wird auf die Festplatte geschrieben, bevor der Arbeitsplatz eine Antwort erhält |
| Lesbarkeit | Im Klartext, ohne Schlüssel: Es enthält kein Geheimnis, aber Metadaten (IP-Adressen, Kennungen von Mitgliedern, Geräten, Schließfächern und Operationen) |
| Verfügbarkeit | Seit Version 1.0.0 |

Das Protokoll ist auch bei versiegeltem Server lesbar. Schützen Sie es wie personenbezogene Daten:
Es verrät, wer sich wann und von wo verbunden hat.

## Wichtigste Ereignisse { #evenements-principaux }

| Code | Ereignis | Wann |
| --- | --- | --- |
| 1 | `session_opened` | Ein Gerät authentifiziert sich (Mitglied, Gerät, IP-Adresse). |
| 2 | `session_closed` | Seine Sitzung endet. |
| 3 | `authentication_failed` | Eine Authentifizierung schlägt fehl. Grund: `bad_signature`, `unknown_device`, `revoked`, `bad_certificate` oder `protocol`. |
| 10 | `operation_accepted` | Der Server nimmt eine Operation in einem Schließfach an. Der Typ einer Datenoperation bleibt versiegelt; nur der einer Steueroperation ist sichtbar. |
| 12 | `operation_quarantined` | Eine Operation, die mit einem Entfernen konkurriert, kommt in Quarantäne. |
| 14 | `locker_pulled` | Ein Gerät lädt ein Schließfach herunter. |
| 20, 21 | `role_granted`, `role_revoked` | Eine Rolle wird in einem Schließfach zugewiesen oder entzogen. |
| 22 | `locker_key_rotated` | Der Schlüssel eines Schließfachs wird gewechselt. |
| 23, 24 | `device_added`, `device_revoked` | Ein Gerät wird eingetragen oder widerrufen. |
| 25 | `quorum_changed` | Das Quorum eines Schließfachs ändert sich. |
| 40, 41 | `admin_login`, `admin_login_failed` | Verbindung zum Verwaltungsport, erfolgreich (aus dem Clientzertifikat abgeleitete Kennung, Adresse) oder abgelehnt. |
| 42 | `account_created` | `hirzlad admin creer-compte` legt ein Konto an. |
| 45 | `admin_events_dropped` | Bei versiegeltem Server beobachtete Verwaltungsverbindungen konnten nicht aufbewahrt werden (Version 2.2.0). |
| 50 | `log_started` | Erster Eintrag des Protokolls. |
| 51 | `log_resumed` | Wiederaufnahme nach einem Neustart; gibt an, ob ein unvollständiger Datensatz abgeschnitten wurde. |

Version 2.3.0 fügt `account_kind_set` (26), `org_policy_changed` (27) und den Fehlergrund
`expired` hinzu. Der vollständige Katalog steht in
[`docs/evenements.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) (auf Französisch).

Vorrangig zu überwachen: `admin_login_failed`, `admin_events_dropped`, gehäufte
`authentication_failed` und jedes unerwartete `admin_login`.

!!! info "Nächste Version"

    **Rotation** (ADR 0102). Ab 64 MiB (Option `--audit-file-max-mib`) schließt der Server
    `server.log`, benennt die Datei in `audit/server-<Datum>-<Kennung>.log` um und beginnt ein
    neues `server.log`, dessen erster Eintrag das vorherige und dessen letzten Kopf nennt. Die
    Sequenzen beginnen wieder bei 0. **Der Server löscht nie eine geschlossene Datei**: Kopieren
    Sie sie vom Server weg und löschen Sie sie dann gemäß Ihrer Aufbewahrungsdauer.

    **Gruppierte Fehlschläge.** Ab 8 Fehlschlägen in 10 Minuten für dieselbe Quelle oder dasselbe
    Gerät werden die weiteren in einem einzigen Ereignis gezählt:

    | Code | Ereignis | Was zu tun ist |
    | --- | --- | --- |
    | 4 | `authentication_failures_grouped` | Mit `ip`: Begrenzen oder sperren Sie die Quelle an der Firewall, oder korrigieren Sie den Arbeitsplatz. Mit `device`: Finden Sie dieses Gerät, es ist widerrufen oder abgelaufen. Ohne beides: Angriff von mehr als 256 Quellen, filtern Sie vorgelagert. |
    | 46 | `admin_login_failures_grouped` | Immer ungewöhnlich: Der Verwaltungsport darf nur von Verwaltungsarbeitsplätzen erreichbar sein. |

    Überwachen Sie auch den Speicherplatz des Datenverzeichnisses.

!!! warning "Einschränkung"
    Einige Typen des Katalogs werden vom Server nie ausgegeben: `operation_rejected` (11),
    `quarantine_resolved` (13), `decoy_triggered` (35), `account_disabled` (43),
    `policy_changed` (44), `audit_viewed` (52), `audit_exported` (53), `device_log_ingested` (54).
    Kein Ereignis markiert den Stopp des Servers.

## Den Prüfschlüssel des Servers beschaffen { #obtenir-la-cle-de-verification-du-serveur }

`hirzla-audit-verify` prüft die Signaturen mit dem öffentlichen Prüfschlüssel des Servers
(2 691 Byte), der an `--key` übergeben wird. Kein Befehl exportiert ihn: Er liegt im Klartext im
Kopf `hirzlad.seal`, unter dem Schlüssel 6 der CBOR-Struktur. Das folgende kurze Python-Skript
extrahiert ihn; es kopiert lediglich Bytes.

```python
# extraire-cle.py: kopiert den Prüfschlüssel des Servers aus hirzlad.seal
import sys
entete = open(sys.argv[1], "rb").read()
marque = b"\x06\x59\x0a\x83"  # Schlüssel 6, Bytefolge von 2 691 Byte
i = entete.find(marque)
if i < 0 or entete.find(marque, i + 1) >= 0:
    sys.exit("clé introuvable ou ambiguë")
open(sys.argv[2], "wb").write(entete[i + 4:i + 4 + 2691])
```

1. Kopieren Sie `hirzlad.seal` vom Server weg und extrahieren Sie dann den Schlüssel:

    ```sh
    python3 -I extraire-cle.py hirzlad.seal cle-serveur.bin
    sha384sum cle-serveur.bin
    ```

2. Vergleichen Sie das Ergebnis von `sha384sum` mit `server_key_fingerprint`, das Sie bei der
   Initialisierung notiert haben, oder mit der „Empreinte de la clé du serveur“ von
   `hirzlad admin etat`. Sie müssen identisch sein. `hirzla-audit-verify` zeigt diesen
   Fingerabdruck außerdem bei jeder Prüfung an.
3. Bewahren Sie `cle-serveur.bin` außerhalb des Servers auf, zusammen mit dem Prüfwerkzeug.

## Das Protokoll prüfen { #verifier-le-journal }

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

Exit-Codes: 0 gültiges Protokoll, 1 ungültiges Protokoll, 2 Bedienungs- oder Lesefehler. Eine
Ablehnung nennt die betroffene Sequenz (`chaîne rompue à la séquence 12…`).

### Eine im laufenden Betrieb gezogene Kopie prüfen { #verifier-une-copie-prise-serveur-en-marche }

Das Werkzeug verlangt, dass die Datei mit einem signierten Kontrollpunkt endet. Eine Kopie des
Protokolls eines laufenden Servers endet in der Regel mit noch nicht signierten Einträgen und wird
abgelehnt (`événements non couverts par un point de contrôle à partir de la séquence …`). Gehen
Sie vom Verwaltungsarbeitsplatz aus so vor:

1. Lassen Sie einen Kontrollpunkt signieren und bewahren Sie ihn außerhalb des Servers auf:

    ```sh
    hirzlad admin point-de-controle $ADM --sortie point-20261212.bin
    ```

2. Kopieren Sie `audit/server.log` vom Server weg (zum Beispiel `ssh hote sudo cat …`).
3. Schneiden Sie die Kopie direkt nach diesem Kontrollpunkt ab:

    ```python
    # couper.py: schneidet eine Kopie des Protokolls nach einem bekannten Kontrollpunkt ab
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

Mit `--known-checkpoint` prüft das Werkzeug zusätzlich, ob der außerhalb des Servers aufbewahrte
Kontrollpunkt tatsächlich im Protokoll steht: Ein seitdem gekürztes oder neu geschriebenes
Protokoll wird abgelehnt (`la tête connue de la séquence … est absente`). Bewahren Sie die
aufeinanderfolgenden Kontrollpunkte auf: Die Option ist wiederholbar, und jeder frühere
Kontrollpunkt muss sich im Protokoll wiederfinden.

!!! info "Nächste Version"

    `hirzla-audit-verify` nimmt mehrere Protokolle an, vom ältesten zum neuesten, und prüft, dass
    jedes das vorherige fortsetzt. Fehlt eine Datei in der Mitte der Reihe, wird sie abgelehnt.

    ```sh
    hirzla-audit-verify --key cle-serveur.bin server-*.log extrait.log
    ```

!!! note "Werkzeug 2.2.0 oder älter"
    Seit Version 2.3.0 akzeptiert `--known-checkpoint` die von `hirzlad admin point-de-controle`
    geschriebene Datei unverändert. Ein `hirzla-audit-verify` 2.2.0 oder älter lehnt ihre beiden
    ersten Hüllbytes (`82 02`) mit `Journal invalide : fichier mal formé ou non canonique.` ab:
    Aktualisieren Sie das Werkzeug oder entfernen Sie diese beiden Bytes (`tail -c +3`).

## An ein SIEM exportieren { #exporter-vers-un-siem }

`hirzla-audit-verify --export` schreibt das Protokoll **auf die Standardausgabe**, und zwar erst
nach einer erfolgreichen Prüfung (die Zusammenfassung geht dann auf die Standardfehlerausgabe):

| Format | Option | Inhalt |
| --- | --- | --- |
| JSON | `--export json` | Ein Objekt je Zeile, mit `seq`, `time`, `event`, `code`, `severity`, `fields`; die Kontrollpunkte enthalten ihre vollständige Kodierung (`cbor`), wiederverwendbar mit `--known-checkpoint` |
| CEF | `--export cef` | Eine CEF-Zeile (Version 0, Hersteller `Hirzla`) je Eintrag und je Kontrollpunkt |
| syslog | `--export syslog` | Nachrichten nach RFC 5424, gerahmt nach RFC 5425 (Längenpräfix), Facility 13; `--syslog-host` füllt das Feld HOSTNAME (standardmäßig `-`) |
| Nativ | `--export native` | Das Protokoll selbst, neu kodiert (nützlich mit `--scope-locker`) |

`--scope-locker ID` (wiederholbar) behält nur die Ereignisse eines Schließfachs; die anderen werden
maskiert, die Kette bleibt prüfbar. Nützlich, um einem Prüfer den Teil zu übergeben, der ihn
betrifft.

`hirzlad` selbst sendet nichts: Der Export ist eine Offline-Verarbeitung im Stapelbetrieb.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0022), aber noch nicht programmiert: die laufende Übertragung des Protokolls
    per syslog über TLS. Weder `hirzlad` noch `hirzla-audit-verify` öffnen eine Verbindung. Die
    Kennung der strukturierten Daten in den syslog-Nachrichten (`hirzla@32473`) ist vorläufig.

??? example "Beispiel: ein SIEM über eine Datei beliefern (anzupassen)"
    Dieses Skript läuft auf dem Verwaltungsarbeitsplatz, zum Beispiel stündlich über einen
    systemd-Timer oder `cron`. Es prüft das Protokoll und hängt nur die neuen Einträge an eine
    zeilenweise JSON-Datei an, die der Agent Ihres SIEM (rsyslog `imfile`, Filebeat, Fluent Bit…)
    liest und über seinen eigenen verschlüsselten Kanal weiterleitet. Es setzt ein installiertes
    `jq` voraus.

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

    # Durch die Rotation geschlossene Dateien: nur einmal kopiert.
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

    # Letzte bereits weitergeleitete Sequenz, je Protokoll.
    [ -e "$D/etat.json" ] || echo '{}' > "$D/etat.json"
    jq -c --slurpfile etat "$D/etat.json" \
        'select(.type == "entry" and .seq > ($etat[0][.log] // -1))' \
        "$D/copies/$T.jsonl" >> "$D/siem/hirzlad-audit.jsonl"
    jq -n --slurpfile etat "$D/etat.json" \
        'reduce (inputs | select(.type == "entry")) as $e ($etat[0]; .[$e.log] = $e.seq)' \
        "$D/copies/$T.jsonl" > "$D/etat.json.part"
    mv "$D/etat.json.part" "$D/etat.json"
    ```

    Bei einem ungültigen Protokoll beendet sich `hirzla-audit-verify` mit dem Code 1, schreibt
    nichts, und das Skript bricht ab: Behandeln Sie diesen Abbruch als Warnung.

## Siehe auch { #voir-aussi }

- [Referenz von `hirzla-audit-verify`](reference.md)
- [Bekannte Grenzen](limites.md): fortlaufender Export nicht programmiert
- [ADR 0022, syslog-Transport über TLS](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) (auf Französisch)
