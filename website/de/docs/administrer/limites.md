---
title: Grenzen, Kontingente und Aufbewahrung
description: Verbindungsgrenzen, Kontingente je Schließfach, Aufbewahrung verspäteter Operationen und bekannte Grenzen von hirzlad, Server des Passwort-Managers Hirzla.
---

# Grenzen, Kontingente und Aufbewahrung

Diese Seite fasst die Grenzen zusammen, die `hirzlad` anwendet, diejenigen, die Sie einstellen
können, die Aufbewahrungsdauer der Daten und die bekannten Grenzen der Version 2.4.0.

## Einstellbare Verbindungsgrenzen { #bornes-de-connexion-reglables }

Diese Optionen von `hirzlad serve` gibt es seit Version 1.0.0 (ADR 0051). Ein Wert von null, ein
Wert außerhalb der Grenzen oder kein ganzzahliger Wert, eine Grenze je Quelle über der
Gesamtgrenze, eine unbekannte oder wiederholte Option brechen den Start mit dem Code 2 ab, bevor
ein Schlüssel gelesen wird.

| Option | Port | Standard | Zulässige Werte |
| --- | --- | --- | --- |
| `--max-connections N` | Geräte, gleichzeitige Verbindungen | 1 024 | 1 bis 65 536 |
| `--max-per-source N` | Geräte, je Quelle (IPv4-Adresse oder IPv6-Präfix /64) | 32 | 1 bis 65 536, höchstens die Gesamtgrenze |
| `--auth-timeout SECONDES` | Geräte, Frist für die Authentifizierung | 60 | 10 bis 3 600 |
| `--admin-max-connections N` | Verwaltung, gleichzeitige Verbindungen | 16 | 1 bis 65 536 |
| `--admin-max-per-source N` | Verwaltung, je Quelle | 4 | 1 bis 65 536, höchstens die Gesamtgrenze |

Ein Standort, an dem viele Arbeitsplätze über dieselbe Adresse nach außen gehen
(Adressübersetzung, NAT), erhöht `--max-per-source`. `hirzlad` legt je Verbindung einen
Ausführungsthread an: Erhöhen Sie auch die Grenzen des Systems für Deskriptoren und Tasks
(`LimitNOFILE`, `TasksMax` unter systemd), wenn Sie `--max-connections` heraufsetzen. Die
angewendeten Grenzen werden beim Start angezeigt (`bounds: …`).

## Feste Grenzen { #bornes-fixes }

| Grenze | Wert | Seit |
| --- | --- | --- |
| TLS-Handshake | 10 Sekunden | 1.0.0 |
| Inaktive Verbindung | Nach 15 Minuten geschlossen | 1.0.0 |
| Pause nach einem fehlgeschlagenen Annehmen | Ansteigend, von 50 ms bis 1 Sekunde | 1.0.0 |
| Frame vor der Authentifizierung (Geräteport) | 64 KiB; darüber wird die Verbindung vor dem Lesen getrennt | 2.2.0 |
| Frame am Verwaltungsport | 128 KiB | 2.2.0 |
| Frame nach der Authentifizierung | 16 MiB | 1.0.0 |
| Dekodierung eines von einem Gerät empfangenen Frames | Höchstens 2^19 CBOR-Elemente | 2.2.0 |
| Siegelanteil, Mitgliedsschlüsseldatei, CA-Zertifikat des Links | Jeweils 64 KiB | 1.0.0 |

## Kontingente je Schließfach { #quotas-par-casier }

Nicht einstellbar. Darüber hinaus erhält der Arbeitsplatz die Ablehnung „quota dépassé“
(*Kontingent überschritten*, Code 8).

| Kontingent | Wert | Seit |
| --- | --- | --- |
| Operationen im Protokoll eines Schließfachs | 1 000 000 | 1.0.0 |
| Bytes an Operationen im Protokoll eines Schließfachs | 4 GiB | 1.0.0 |
| Teilstücke angehängter Dateien, getrennt gezählt | 1 GiB je Schließfach und 4 GiB für den gesamten Server; darüber wird das Hochladen einer angehängten Datei abgelehnt, das Schreiben von Geheimnissen geht weiter | 2.4.0 (4 GiB je Schließfach, ohne Gesamtgrenze, in 2.2.0 und 2.3.0) |
| Post für Zustimmungen zwischen Eigentümern | 256 Pakete je Empfängergerät, höchstens 30 Tage aufbewahrt | 1.0.0 |

Der gesamte Zustand, einschließlich der Teilstücke angehängter Dateien, wird bei der Entsiegelung
in den Speicher eingelesen: Der Arbeitsspeicher wird nach dem tatsächlich gespeicherten Volumen
bemessen, das durch diese Kontingente begrenzt ist.

## Aufbewahrung und Bereinigung { #retention-et-purge }

| Daten | Dauer | Einstellung |
| --- | --- | --- |
| Verspätete Operationen (geschrieben von einem bereits entfernten Mitglied oder Gerät) | Inhalt 30 Tage aufbewahrt, danach nicht mehr ausgeliefert und beim nächsten Neuschreiben des Protokolls gelöscht | `--late-retention-days`: 8 bis 365 Tage, nur in Ziffern angegeben (ADR 0047, ADR 0058) |
| Inhalte der nach einer stabilen Kompaktierung beschnittenen Operationen | Gelöscht durch das vollständige Neuschreiben des Protokolls, bei der Entsiegelung und sobald 64 MiB zu bereinigen sind | Keine (ADR 0040) |
| Inaktives Gerät | Nach 90 Tagen ohne Verbindung von einer Kompaktierung nicht mehr abgewartet | Keine |
| Pakete der Geräteregistrierung eines neuen Geräts | 10 Minuten; 8 KiB je Paket, insgesamt 256 | Keine |

Wählen Sie `--late-retention-days` **länger als die längste Quarantänefrist**, die in Ihren
Schließfächern eingestellt ist (standardmäßig 7 Tage). Der Server kann diese in den Schließfächern
versiegelte Frist nicht lesen. Die angewendete Dauer wird beim Start angezeigt
(`late operations kept N days`), aber nicht in `hirzlad admin etat`.

Das Neuschreiben des Protokolls erfolgt über eine temporäre Datei: Planen Sie etwa die doppelte
Größe von `records.log` auf der Festplatte ein.

## Bekannte Grenzen { #limites-connues }

!!! warning "Einschränkung"
    **Stopp bei `SIGTERM` ohne Ereignis.** `hirzlad` fängt weder `SIGTERM` noch `SIGINT` ab: Er
    beendet sich sofort. Bereits bestätigte Schreibvorgänge gehen nicht verloren, aber es wird
    kein Stopp-Ereignis im Audit-Protokoll eingetragen (ADR 0093, Punkt 5, noch zu entscheiden).
    `hirzlad admin arreter` beendet ihn sauber.

!!! warning "Einschränkung"
    **Teilstücke angehängter Dateien werden nie gelöscht.** Die Teilstücke einer aus einem
    Geheimnis entfernten angehängten Datei bleiben auf dem Server; nur das Kontingent von 1 GiB je
    Schließfach begrenzt ihr Wachstum (ADR 0093, Punkt 4, noch zu entscheiden). Überwachen Sie die
    Größe des Datenverzeichnisses.

!!! warning "Einschränkung"
    **Weder Replikation noch Hochverfügbarkeit.** `hirzlad` läuft auf einem einzigen Knoten. Ein
    Ausfall macht die Synchronisierung bis zum Neustart und zur Entsiegelung unmöglich; die
    Arbeitsplätze arbeiten mit ihrer lokalen Kopie weiter. Die Replikation auf drei Knoten ist
    spezifiziert (ADR 0029), aber nicht programmiert.

!!! warning "Einschränkung"
    **Siegel per HSM oder TPM nicht programmiert.** Es gibt nur das Siegel mit einem Quorum von
    Treuhändern. Die Varianten PKCS#11 und TPM existieren nur als Schnittstelle, ohne Option, um
    sie auszuwählen (ADR 0028).

!!! warning "Einschränkung"
    **Geschlossene Audit-Protokolle werden nie gelöscht.** Seit Version 2.4.0 wechselt
    `audit/server.log` ab 64 MiB die Datei, aber der Server löscht nie eine geschlossene Datei.
    Archivieren Sie sie außerhalb des Servers und überwachen Sie den Speicherplatz
    ([Audit-Protokoll](audit.md)). Kürzen Sie ein Protokoll nie von Hand: Die Kette wäre
    gebrochen.

!!! warning "Einschränkung"
    **Keine Kontoverwaltung nach dem Anlegen.** Kein Befehl listet, deaktiviert oder löscht ein
    Konto ([Konten und Einladungen](comptes.md)).

!!! warning "Einschränkung"
    **Weder Überwachung noch laufender Export.** Keine Metriken, keine Health-Check-Sonde; das
    Audit-Protokoll wird stapelweise mit `hirzla-audit-verify` exportiert, ohne Übertragung per
    syslog über TLS ([Audit-Protokoll](audit.md)).

!!! warning "Einschränkung"
    **Wiederherstellung wird erkannt, aber ohne programmierten Ausweg.** Die Wiederherstellung
    einer Sicherung führt dazu, dass die Arbeitsplätze, die einen neueren Zustand gesehen haben,
    das Protokoll als verdächtig markieren, ohne Verfahren, um diesen Zustand zu verlassen
    ([Sicherung und Wiederherstellung](sauvegarde.md)).

!!! warning "Einschränkung"
    **Nur IP-Adressen.** `--listen`, `--admin-listen` und `hirzlad admin --serveur` akzeptieren
    keinen Hostnamen: `hirzlad` führt keine Namensauflösung durch.

## Siehe auch { #voir-aussi }

- [ADR 0051, Verbindungsgrenzen](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) (auf Französisch)
- [ADR 0093, Kontingente, Frames, Sperre und Stopp](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) (auf Französisch)
- [ADR 0058, Aufbewahrung verspäteter Operationen](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) (auf Französisch)
