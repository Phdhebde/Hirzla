---
title: Wie Hirzla Ihre Geheimnisse schützt
description: "Wie der Passwort-Manager Hirzla Ihre Geheimnisse schützt: isolierter Kern, lokale Post-Quanten-Verschlüsselung, blinder Server, keine Telemetrie."
---

# Wie Hirzla Ihre Geheimnisse schützt

Diese Seite fasst die Schutzmaßnahmen von Hirzla 2.3.0 zusammen und verweist auf die
ausführlichen Seiten. Kurz gesagt: Ihre Geheimnisse werden auf Ihrem Arbeitsplatz ver- und
entschlüsselt, von einem eigenen Prozess (dem Kern), der als einziger die Schlüssel besitzt. Der
Server `hirzlad` leitet im Server-Modus nur verschlüsselte Daten weiter und besitzt keinen
Schlüssel, der sie öffnen könnte.

Entwickelt nach den Empfehlungen der ANSSI (die französische Cybersicherheitsbehörde). Bis heute
weder zertifiziert noch qualifiziert. Es hat kein externes Audit stattgefunden (siehe
[Tests, Prüfung und Evaluierung](evaluation.md)).

## Ein isolierter Kern besitzt die Schlüssel { #un-noyau-isole-detient-les-cles }

Der Kern `hirzla-core` ist ein von der Anwendung, der Erweiterung und der Befehlszeile getrennter
Prozess. Seit 2.1.0 hat jeder geöffnete Tresor seinen eigenen Kern (höchstens 16 Tresore).

- Die Clients sprechen über einen lokalen Kanal mit ihm: Unix-Socket in einem Verzeichnis mit
  `0700` unter Linux und macOS, Named Pipe unter Windows. Es wird kein TCP-Port geöffnet.
- Der Kern prüft das Konto des Clients und dann dessen ausführbare Datei: In einer veröffentlichten
  Version muss jeder Client im **Manifest der Clients** stehen, das mit dem Herausgeberschlüssel
  signiert ist. Ebenso prüft jeder Client den Kern, bevor er ihm irgendetwas sendet. Es handelt
  sich nicht um eine Authenticode- oder Apple-Signatur (siehe
  [Einen Download prüfen](verifier.md)).
- Die Browsererweiterung erhält ein eingeschränktes Profil: Sie kann den Tresor nicht auflisten,
  liest nur die Zugangsdaten des exakten Ursprungs der Seite und sieht nie das Master-Passwort.
- Der Prozess wird je nach System gehärtet:

| System | Härtung des Kerns |
| --- | --- |
| Linux | Speicherabbild verboten (`PR_SET_DUMPABLE` auf 0, was auch `ptrace` für denselben Benutzer sperrt), `core`-Datei deaktiviert, Speicher durch `mlockall` gesperrt, **nur wenn** die Grenze `RLIMIT_MEMLOCK` es erlaubt |
| macOS | Debugging verweigert (`PT_DENY_ATTACH`), `core`-Datei deaktiviert, Speicher nicht gesperrt |
| Windows | Zugriffsrechte auf den Prozess eingeschränkt (Lesen und Schreiben seines Speichers für andere Prozesse verweigert), teilweiser Schutz, da das besitzende Konto diese Rechte ändern kann; Speicher nicht gesperrt, Speicherabbild nicht verboten |

!!! warning "Einschränkung"
    Unter macOS, unter Windows und unter Linux ohne `LimitMEMLOCK=infinity` (oder Gleichwertiges)
    ist der Speicher des Kerns nicht gesperrt: Ein Geheimnis kann in die Auslagerungsdatei
    geschrieben werden. Unter Linux meldet `hirzla status` das. Verwenden Sie eine verschlüsselte
    Auslagerungsdatei.

## Die Verschlüsselung erfolgt auf dem Arbeitsplatz { #le-chiffrement-se-fait-sur-le-poste }

Jede Version eines Geheimnisses wird mit AES-256-GCM unter einem eigenen Schlüssel verschlüsselt,
der seinerseits vom Schlüssel seines Schließfachs umhüllt wird. Die Schließfachschlüssel werden
den anderen Geräten über eine **hybride** Schlüsselvereinbarung übermittelt: elliptische Kurve
P-384 und ML-KEM-1024 (FIPS 203), so kombiniert, dass beide gebrochen werden müssten. Auch jede
Signatur ist hybrid: ECDSA P-384 und ML-DSA-87 (FIPS 204), wobei beide gültig sein müssen.

Der lokale Tresor ist mit einem Schlüssel versiegelt, den Ihr per Argon2id abgeleitetes
Master-Passwort schützt. Einzelheiten, Bibliotheken und klassische Ausnahmen:
[Post-Quanten-Kryptografie](cryptographie.md).

## Der Server ist blind { #le-serveur-est-aveugle }

Im Server-Modus speichert `hirzlad` verschlüsselte und signierte Operationen und leitet sie
weiter. Er besitzt keinen Schließfachschlüssel: Ein vollständig kompromittierter Server entsiegelt
kein Geheimnis und kann sich keine Rolle zuweisen. Er sieht dagegen Metadaten (Kennungen, Größen,
Uhrzeiten, Graph der Operationen). Siehe
[Blinder Server und Schlüsseltransparenz](serveur-aveugle.md).

## Rechte werden durch Schlüssel getragen { #les-droits-sont-portes-par-des-cles }

Ein Schließfach zu lesen setzt voraus, eine Hülle seines Schlüssels zu besitzen, die für Ihr Gerät
verschlüsselt ist. Schreiben setzt eine Gerätesignatur voraus, die die anderen Mitglieder
akzeptieren. Das Entfernen eines Mitglieds wechselt den Schlüssel des Schließfachs. Ein
**Transparenzprotokoll** erlaubt jedem Arbeitsplatz, einen vom Server untergeschobenen
öffentlichen Schlüssel zu erkennen.

## Offline, ohne Telemetrie { #hors-ligne-sans-telemetrie }

- Der Self-Modus funktioniert ganz ohne Netzwerk. Der Server-Modus kontaktiert nur den Server, den
  Sie konfiguriert haben.
- Keine Telemetrie, kein CDN, keine Online-Zertifikatsprüfung.
- Die Suche nach neuen Versionen der Desktop-Anwendung (ADR 0094) ist standardmäßig deaktiviert:
  Nichts verlässt den Rechner, solange der Nutzer, die Organisationsrichtlinie oder die
  Verwaltungsdatei des Rechners sie nicht aktiviert. Die Versionsmitteilung ist mit dem
  Herausgeberschlüssel signiert, und der SHA-384-Fingerabdruck des Installationsprogramms wird
  vor dem Start geprüft. In einem isolierten Netzwerk ändert sich nichts: signiertes
  Offline-Aktualisierungspaket und Installationsprogramm.
- `hirzlad` öffnet keine ausgehende Verbindung: Ein Test führt ihn während eines vollständigen
  Lebenszyklus unter `strace` aus und schlägt beim ersten `connect` fehl.
- Geben Sie den Server über einen Namen an, löst der Arbeitsplatz ihn über das DNS des Systems
  auf: Die Anfrage ist im Netzwerk sichtbar. Verwenden Sie in einem sensiblen Netzwerk eine
  IP-Adresse.

## Was Sie im Alltag sehen { #ce-que-lutilisateur-voit-au-quotidien }

| Schutzmaßnahme | Standardverhalten |
| --- | --- |
| Automatisches Sperren | Nach 300 s Inaktivität (einstellbar von 30 s bis 24 h), beim Ruhezustand, beim Sperren der Sitzung |
| Zwischenablage | Nach 30 s geleert (einstellbar von 5 bis 600 s), nur wenn sich ihr Inhalt in der Zwischenzeit nicht geändert hat |
| Passwortversuche | 3 freie Fehlversuche, danach eine wachsende Wartezeit bis 300 s |
| Ausfüllen | Auf dem exakten gespeicherten Ursprung, vom Kern entschieden |

!!! warning "Einschränkung"
    Unter Linux läuft das Sperren beim Ruhezustand und beim Sperren der Sitzung über die
    Desktop-Anwendung: Sie muss gestartet sein. Die Ruhezustandsbenachrichtigungen von Windows und
    macOS wurden nicht auf einem Bestand realer Arbeitsplätze erprobt.

## Weiterführend { #pour-aller-plus-loin }

| Seite | Frage |
| --- | --- |
| [Post-Quanten-Kryptografie](cryptographie.md) | Welche Algorithmen, welche Bibliotheken, was ist nicht postquantensicher? |
| [Bedrohungsmodell und Grenzen](modele-de-menace.md) | Vor wem schützt Hirzla, und wovor schützt es nicht? |
| [Blinder Server und Schlüsseltransparenz](serveur-aveugle.md) | Was sieht `hirzlad`, was erkennt das Protokoll? |
| [Einen Download prüfen](verifier.md) | Wie prüfe ich, ob eine Datei wirklich vom Herausgeber stammt? |
| [Tests, Prüfung und Evaluierung](evaluation.md) | Was wurde getestet, geprüft, evaluiert? |
| [Eine Sicherheitslücke melden](signaler.md) | Wie melde ich eine Sicherheitslücke? |

Allgemeine Vorstellung des Produkts: [hirzla.fr](https://hirzla.fr/de/).
