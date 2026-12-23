---
title: Referenz von hirzlad und hirzla-audit-verify
description: Vollständige Referenz der Befehle und Optionen von hirzlad, hirzlad admin und hirzla-audit-verify, den Werkzeugen des Servers des Passwort-Managers Hirzla.
---

# Referenz von `hirzlad` und `hirzla-audit-verify`

Diese Seite listet alle Befehle und Optionen des Servers `hirzlad`, seines Verwaltungswerkzeugs
`hirzlad admin` und des Prüfwerkzeugs `hirzla-audit-verify` in Version 2.3.0 auf.

Gemeinsame Regeln für `hirzlad`:

- Keine Konfigurationsdatei und keine Umgebungsvariable: Alles läuft über die Optionen.
- Jede Option nimmt einen Wert (`--option valeur`), außer `--v1` von `invitation`.
- Eine unbekannte oder wiederholte Option wird abgelehnt.
- Adressen werden als literale IP angegeben (`192.0.2.10:7443`, `[2001:db8::10]:7443`), niemals
  als Hostname.

## `hirzlad` { #hirzlad }

| Befehl | Aufgabe |
| --- | --- |
| `hirzlad init` | Legt das Datenverzeichnis und die Anteile des Siegels an. Nur einmal. |
| `hirzlad invitation` | Schreibt den Einladungslink auf die Standardausgabe. |
| `hirzlad serve` | Startet den Server, versiegelt. |
| `hirzlad admin …` | Verwaltungswerkzeug, siehe unten. |
| `hirzlad --version` | Zeigt `hirzlad: X.Y.Z` auf der Standardfehlerausgabe an. |

Ausgaben: Die Meldungen für den Betreiber gehen auf die **Standardfehlerausgabe**, mit dem Präfix
`hirzlad:`; nur `invitation` schreibt auf die Standardausgabe. Exit-Codes: 0 Erfolg, 2 Fehler
(Konfiguration, Lesen, Ablehnung), gefolgt vom Hinweis zur Verwendung.

### `hirzlad init` { #hirzlad-init }

```text
hirzlad init --data DIR --threshold T --shares N --shares-out DIR
```

| Option | Pflicht | Wert |
| --- | --- | --- |
| `--data DIR` | ja | Anzulegendes Datenverzeichnis. Abgelehnt, wenn es bereits einen Server enthält oder von einem anderen `hirzlad` verwendet wird. |
| `--threshold T` | ja | Zahl der für die Entsiegelung nötigen Anteile, mindestens 2. |
| `--shares N` | ja | Zahl der Anteile, von `T` bis 255. |
| `--shares-out DIR` | ja | Ordner, in den `share-1.bin` bis `share-N.bin` geschrieben werden (Rechte `0600`, nie überschrieben). |

Ausgabe: `server_id` (32 Hexadezimalzeichen), `server_key_fingerprint` (SHA-384 des
Serverschlüssels, 96 Hexadezimalzeichen), `fingerprint` (an die Mitglieder weiterzugebender
Fingerabdruck, 20 Zeichen Base32), Hinweis auf den Schwellenwert.

### `hirzlad invitation` { #hirzlad-invitation }

```text
hirzlad invitation --data DIR --address hirzla://HOST[:PORT] --ca PEM [--v1]
```

| Option | Pflicht | Wert |
| --- | --- | --- |
| `--data DIR` | ja | Datenverzeichnis. Nur der Klartext-Kopf wird gelesen: weder Entsiegelung noch Sperre; bei laufendem Server verwendbar. |
| `--address hirzla://HOST[:PORT]` | ja | Adresse für die Arbeitsplätze. DNS-Name oder IP; ohne `/`, `@`, `?`, `#`. Ohne Port verwendet der Arbeitsplatz 7443. |
| `--ca PEM` | ja | Zertifikat der Zertifizierungsstelle, die das Zertifikat des Geräteports ausgestellt hat, höchstens 64 KiB. |
| `--v1` | nein | Erzwingt einen Link in Version 1, ohne Richtlinien-Schließfach, für Arbeitsplätze mit 2.2.0 oder älter. |

Seit Version 2.3.0 ist der Link in Version 2, sobald ein Richtlinien-Schließfach registriert ist.

### `hirzlad serve` { #hirzlad-serve }

```text
hirzlad serve --data DIR --listen IP:PORT --cert PEM --key PEM
              --admin-listen IP:PORT --admin-cert PEM --admin-key PEM --admin-client-ca PEM
              [--max-connections N] [--max-per-source N] [--auth-timeout SECONDES]
              [--admin-max-connections N] [--admin-max-per-source N]
              [--late-retention-days JOURS]
```

| Option | Pflicht | Standard | Wert |
| --- | --- | --- | --- |
| `--data DIR` | ja | | Von `init` angelegtes Datenverzeichnis. |
| `--listen IP:PORT` | ja | keiner | Lauschadresse des Geräteports. |
| `--cert PEM` | ja | | Zertifikat (Kette) des Geräteports. |
| `--key PEM` | ja | | Privater Schlüssel dieses Zertifikats. |
| `--admin-listen IP:PORT` | ja | keiner | Lauschadresse des Verwaltungsports, verschieden vom Geräteport. |
| `--admin-cert PEM` | ja | | Zertifikat des Verwaltungsports. |
| `--admin-key PEM` | ja | | Privater Schlüssel dieses Zertifikats. |
| `--admin-client-ca PEM` | ja | | Zertifizierungsstelle, die die Clientzertifikate der Administratoren ausstellt. |
| `--max-connections N` | nein | 1 024 | 1 bis 65 536. |
| `--max-per-source N` | nein | 32 | 1 bis 65 536, höchstens `--max-connections`. |
| `--auth-timeout SECONDES` | nein | 60 | 10 bis 3 600. |
| `--admin-max-connections N` | nein | 16 | 1 bis 65 536. |
| `--admin-max-per-source N` | nein | 4 | 1 bis 65 536, höchstens `--admin-max-connections`. |
| `--late-retention-days JOURS` | nein | 30 | 8 bis 365, in Ziffern (1 bis 3). |

!!! info "Nächste Version"

    `--audit-file-max-mib N`: Größe in MiB, ab der das Audit-Protokoll die Datei wechselt. 1 bis
    1 024, Standard 64 ([Audit-Protokoll](audit.md)).

Die Grenzen werden vor jedem Lesen eines Schlüssels und jedem Öffnen eines Ports geprüft. Beim
Start zeigt `hirzlad` die Lauschadressen, den versiegelten Zustand, die Aufbewahrung verspäteter
Operationen und die angewendeten Grenzen an. Der Prozess läuft bis `hirzlad admin arreter` oder
bis zu einem Signal.

## `hirzlad admin` { #hirzlad-admin }

```text
hirzlad admin COMMANDE OPTIONS [options propres]
hirzlad admin aide
```

Client des Verwaltungsports (ADR 0053). Befehle und Optionen bleiben französisch; die Meldungen
folgen `HIRZLA_LANG`, dann den Sprachvariablen des Systems, auf Französisch, Englisch, Spanisch,
Italienisch oder Deutsch (ADR 0096). Die lokalen Dateien werden **vor** der Verbindung gelesen und
geprüft: Eine ungültige Eingabe sendet nichts. Ausgabe auf der Standardfehlerausgabe; Code 0 bei
Erfolg, 1 bei Ablehnung (`Fehler: …` auf Deutsch). `aide`, `--help`, `-h` oder kein Befehl zeigen die Verwendung an.

### Gemeinsame Optionen, alle Pflicht { #options-communes-toutes-obligatoires }

| Option | Wert |
| --- | --- |
| `--serveur IP:PORT` | Adresse des Verwaltungsports, niemals ein Name. |
| `--nom NOM` | Im Zertifikat des Verwaltungsports eingetragener Name (nie aufgelöst). |
| `--ac PEM` | Zertifizierungsstelle, die das Zertifikat des Verwaltungsports ausgestellt hat. |
| `--certificat PEM` | Ihr Administratorzertifikat, ausgestellt von `--admin-client-ca`. |
| `--cle PEM` | Privater Schlüssel dieses Zertifikats. |

### Befehle { #commandes }

| Befehl | Eigene Optionen | Entsiegelter Server nötig | Wirkung |
| --- | --- | --- | --- |
| `etat` | keine | nein | Zeigt den Zustand (versiegelt oder entsiegelt), die erhaltenen Anteile („k sur T“ nach dem ersten), die Kennung des Servers und den SHA-384-Fingerabdruck seines Schlüssels an. |
| `desceller` | `--part FICHIER` (höchstens 64 KiB) | nein | Übergibt den Anteil eines Treuhänders. Zeigt den Zustand nach dem Anteil an. |
| `creer-compte` | `--membre FICHIER` (höchstens 64 KiB), `--empreinte E` (optional, empfohlen) | ja | Trägt den mit `hirzla serveur identite --sortie` exportierten Mitgliedsschlüssel ein. Mit `--empreinte` wird zuerst der Fingerabdruck verglichen (20 Zeichen Base32, Leerzeichen und Bindestriche werden ignoriert) und ohne Anlegen abgelehnt, wenn er abweicht. |
| `point-de-controle` | `--sortie FICHIER` (nie überschrieben) | ja | Lässt einen Kontrollpunkt des Audit-Protokolls signieren, trägt ihn ins Protokoll ein und schreibt ihn in die Datei. |
| `arreter` | keine | nein | Sauberer Stopp: Das Lauschen endet, die Verbindungen schließen ab, der Prozess beendet sich. |
| `casier-de-politique` | `--casier ID` (32 Hexadezimalzeichen), `--empreinte E` | ja | Seit Version 2.3.0. Registriert einmalig das Richtlinien-Schließfach der Organisation. |

### Ablehnungsmeldungen { #messages-de-refus }

| Meldung | Ursache |
| --- | --- |
| `option manquante : --…` | Pflichtoption fehlt. |
| `option inconnue pour COMMANDE : --…` | Für diesen Befehl nicht vorgesehene Option. |
| `--serveur attend une adresse IP:PORT, jamais un nom.` | Hostname an `--serveur` übergeben. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Netzwerk, `--nom`, `--ac` oder Clientzertifikat. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Befehl, der einen entsiegelten Server erfordert. |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Ungültiger oder bereits erhaltener Anteil. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum erreicht, aber Datenverzeichnis nicht lesbar; die Anteile müssen erneut übergeben werden. |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | `--empreinte` passt nicht zur Datei. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Konto existiert bereits oder Schlüssel ungültig. |
| `écriture impossible (le fichier existe-t-il déjà ?) : …` | `--sortie` bezeichnet eine bestehende Datei oder einen nicht zugänglichen Ordner. |

## `hirzla-audit-verify` { #hirzla-audit-verify }

```text
hirzla-audit-verify --key FICHIER [options] JOURNAL
```

Prüft ein Audit-Protokoll von Hirzla offline: vollständige SHA3-256-Kette, mit dem angegebenen
Schlüssel signierte Kontrollpunkte (ECDSA P-384 und ML-DSA-87), letztes Ereignis von einem
Kontrollpunkt abgedeckt. Öffnet keine Verbindung und schreibt nur auf seine Standardausgaben.

| Option | Pflicht | Wert |
| --- | --- | --- |
| `--key FICHIER` | ja | Prüfschlüssel des Protokollführers: 2 691 Byte roh oder hexadezimal. Sein SHA-384 wird in der Zusammenfassung angezeigt ([Serverschlüssel beschaffen](audit.md)). |
| `--keeper GARDIEN` | nein | Erwarteter Protokollführer: `server` (Standard) oder `device`. |
| `--known-checkpoint FICHIER` | nein, wiederholbar | Außerhalb des Protokolls aufbewahrter Kontrollpunkt (CBOR roh oder hexadezimal oder Feld `cbor` des JSON-Exports). Akzeptiert auch die von `hirzlad admin point-de-controle` geschriebene Datei unverändert (seit Version 2.3.0; siehe [Audit-Protokoll](audit.md)). |
| `--known-head SEQ:HEX` | nein, wiederholbar | Bekannter Kopf aus einer vertrauenswürdigen Quelle (SIEM): Sequenznummer und 32-Byte-Hash in hexadezimaler Form. |
| `--scope-locker HEX` | nein, wiederholbar | Behält nur die Ereignisse dieses Schließfachs (16 Byte hexadezimal); die anderen werden maskiert, die Kette bleibt prüfbar. |
| `--export FORMAT` | nein | `json`, `cef`, `syslog` oder `native`. Schreibt das Protokoll nach der Prüfung in diesem Format auf die Standardausgabe; die Zusammenfassung geht auf die Standardfehlerausgabe. |
| `--syslog-host NOM` | nein | Feld HOSTNAME der syslog-Nachrichten, standardmäßig `-`. |
| `-h`, `--help` | nein | Zeigt die Hilfe an. |

!!! info "Nächste Version"

    Mehrere Protokolle können nacheinander angegeben werden, vom ältesten zum neuesten:
    `hirzla-audit-verify --key FICHIER [options] JOURNAL...`. `--known-checkpoint` gilt für das
    Protokoll, das der Kontrollpunkt nennt; es muss unter den angegebenen Dateien sein.
    `--known-head` und `--export native` lassen nur ein Protokoll zu.

| Exit-Code | Bedeutung |
| --- | --- |
| 0 | Gültiges Protokoll (oder Hilfe angezeigt). |
| 1 | Ungültiges Protokoll: `Journal invalide : …` auf der Standardfehlerausgabe, mit der betroffenen Sequenz. |
| 2 | Bedienungs- oder Lesefehler: `Erreur : …`, gefolgt von der Hilfe. |

Wichtigste Ablehnungsgründe: `chaîne rompue à la séquence N`, `point de contrôle non signé par
la clé épinglée`, `événements non couverts par un point de contrôle à partir de la séquence N`,
`la tête connue de la séquence N est absente : journal tronqué ou réécrit`, `fichier tronqué`,
`version ou type d'événement inconnu` (Werkzeug älter als der Server).

## Datenverzeichnis { #repertoire-de-donnees }

| Datei | Aufgabe |
| --- | --- |
| `hirzlad.seal` | Klartext-Kopf (Kennung, Siegel, öffentlicher Prüfschlüssel, versiegelte Schlüssel, Version des Verzeichnisses). |
| `records.log` | Versiegelte Datensätze. |
| `records.log.tmp` | Laufendes Neuschreiben, beim Start gelöscht, falls noch vorhanden. |
| `audit/server.log` | Audit-Protokoll, im Klartext. |
| `audit/server-*.log` | Durch die Rotation geschlossene Audit-Protokolle, im Klartext (nächste Version). |
| `hirzlad.lock` | Exklusive Sperre; während des Betriebs nicht löschen. |

Version des Verzeichnisses: 5 bis Version 2.2.0; 6 seit 2.3.0, ab der Registrierung des
Richtlinien-Schließfachs (ab `init` bei einem neuen Server), unumkehrbar
([Aktualisieren](mise-a-jour.md)).
