---
title: Von KeePass oder Bitwarden zu Hirzla wechseln
h1: Wie wechseln Sie von KeePass, Bitwarden oder Ihrem Browser zu Hirzla?
description: Eine KeePass-Datenbank (KDBX 3.1 oder 4) oder einen CSV-Export aus KeePassXC, Bitwarden, Firefox oder Chrome importieren. Was übernommen wird, was nicht.
answer: Hirzla importiert eine KeePass- oder KeePassXC-Datenbank im Format KDBX 3.1 oder 4 direkt und entschlüsselt sie im Kern, außerdem CSV-Exporte aus KeePass, KeePassXC, Bitwarden, Firefox und Chrome. Die KDBX-Datenbank ist der bevorzugte Weg; ein CSV-Export enthält Ihre Passwörter im Klartext und muss gelöscht werden, sobald der Import abgeschlossen ist.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 6
translationOf: migrer-vers-hirzla
productLinks:
  - href: /de/keepass-alternative/
    label: Hirzla, eine Alternative zu KeePass
  - href: /de/herunterladen/
    label: Hirzla für Windows, macOS oder Linux herunterladen
  - href: /de/offline-passwort-manager/
    label: Ein Passwort-Manager, der offline funktioniert
related:
  - de/passwort-manager-auswaehlen
  - de/master-passwort-erstellen
  - de/totp-und-passkeys
sources:
  - label: Hirzla-Dokumentation, Aus KeePass oder einer CSV-Datei importieren
    href: https://docs.hirzla.fr/de/utiliser/importer/
  - label: ADR 0025, Import von KeePass-Datenbanken (KDBX) (auf Französisch)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md
  - label: ADR 0078, TOTP-Codes (auf Französisch)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (ANSSI-PG-078, 2021, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
---

Der Wechsel des Passwort-Managers gelingt in einem Schritt, sofern Sie wissen, welches Format Sie exportieren müssen. Hirzla akzeptiert zwei Formate, und nur diese zwei: die **KeePass-Datenbank im KDBX-Format** (Versionen 3.1 und 4) und die **CSV-Datei**. Dieser Ratgeber hilft Ihnen, den richtigen Weg zu wählen, zu wissen, was übernommen wird, und hinterher aufzuräumen. Die Schritt-für-Schritt-Anleitung, Bildschirm für Bildschirm, finden Sie in der [Import-Dokumentation von Hirzla](https://docs.hirzla.fr/de/utiliser/importer/).

## Welche Formate kann Hirzla importieren?

Hirzla importiert eine KDBX-3.1- oder KDBX-4-Datenbank und eine CSV-Datei, deren erste Zeile die Spalten benennt. Kein anderes Format wird derzeit gelesen: weder der verschlüsselte JSON-Export von Bitwarden noch das 1Password-Format noch das FIDO-Austauschformat CXF.

| Sie kommen von … | Zu verwendendes Format | Hinweis |
| --- | --- | --- |
| KeePass 2 | Direkt die `.kdbx`-Datenbank | KDBX 3.1 oder 4, AES-256 oder ChaCha20 |
| KeePassXC | Direkt die `.kdbx`-Datenbank | Standardeinstellungen von KeePassXC werden akzeptiert |
| Bitwarden | CSV-Export | Das „.csv“-Format von Bitwarden wird erkannt |
| Firefox | CSV-Export der Zugangsdaten | Spalten werden an ihrem Namen erkannt |
| Chrome (und Chromium-Browser) | CSV-Export der Passwörter | Spalten werden an ihrem Namen erkannt |
| Eine Tabellenkalkulation | CSV mit Kopfzeile | Titel, Benutzername, Passwort, URL, Notizen, Gruppe; auf Französisch oder Englisch |

Steht Ihr aktueller Passwort-Manager nicht in der Liste, prüfen Sie, ob er eine CSV-Datei erzeugen kann: Das ist fast immer der Fall. Die Spalten werden an ihrem Namen erkannt, nicht an ihrer Position. Die Spaltennamen müssen dabei französisch oder englisch sein, deutsche Spaltennamen werden nicht erkannt.

## Warum ist der KDBX-Import vorzuziehen, wenn er möglich ist?

Der KDBX-Import legt nie eine Klartextdatei auf Ihrer Festplatte an. Die KeePass-Datenbank bleibt verschlüsselt, bis sie den Kern von Hirzla erreicht, den einzigen Prozess, der Schlüssel hält: Er liest die Datei, leitet den Schlüssel aus dem Passwort der Datenbank (und gegebenenfalls aus der Schlüsseldatei) ab, prüft die Integrität und entschlüsselt dann. Die Anwendung und die Befehlszeile übermitteln ihm nur den Dateipfad und das Passwort. Diese Entscheidung wird in [ADR 0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) (auf Französisch) begründet.

Akzeptierte Datenbanken:

- KDBX 3.1 und KDBX 4 (KeePass 2, KeePassXC);
- geschützt durch ein Passwort, eine Schlüsseldatei oder beides;
- verschlüsselt mit AES-256 oder ChaCha20;
- Ableitung mit AES-KDF oder Argon2.

Eine mit **Twofish** verschlüsselte Datenbank wird abgelehnt. Trifft das auf Sie zu, ändern Sie zuerst den Verschlüsselungsalgorithmus in KeePass (Datenbankeinstellungen), speichern Sie und importieren Sie dann.

Den KDBX-Import gibt es auch auf der Befehlszeile, mit `hirzla import-kdbx` (siehe die [Dokumentation der Befehlszeile](https://docs.hirzla.fr/de/utiliser/ligne-de-commande/)).

## Was wird aus einer KeePass-Datenbank übernommen?

Aus einer KDBX-Datenbank übernimmt Hirzla fast alles, was ein Eintrag enthält, und zählt, was es nicht behalten kann. Nichts geht verloren, ohne im Bericht vermerkt zu werden, der am Ende des Imports angezeigt wird.

| KeePass-Element | In Hirzla |
| --- | --- |
| Titel, Benutzername, Passwort, Adresse, Notizen | Übernommen (ein Eintrag ohne Passwort, aber mit Benutzername wird behalten) |
| Tags | Schlagwörter |
| Gruppen | Ordner des Schließfachs, an derselben Stelle |
| Benutzerdefinierte Felder | Übernommen, als sensibel markiert, wenn sie geschützt waren |
| Anhänge | Angehängte Dateien, verschlüsselt im Schließfach |
| Verweise zwischen Einträgen (`{REF:…@I:…}`) | Durch den referenzierten Wert ersetzt |
| TOTP (KeePassXC `otp`, KeePass 2 `TimeOtp-*`, KeeTrayTOTP) | In Hirzla nutzbare TOTP-Codes |
| Ablaufdatum, Auto-Type, HOTP, Steam-TOTP | Unverändert in benutzerdefinierten Feldern behalten |
| Verlauf der Einträge, KeePass-Papierkorb | Nicht importiert, im Bericht gezählt |

Zwei Einschränkungen sollten Sie kennen: Hirzla berechnet weder **HOTP**-Codes (zählerbasiert) noch **Steam**-Codes. Diese Werte bleiben im Eintrag erhalten, als sensibles Feld, erzeugen aber keinen Code.

## Was wird aus einer CSV-Datei übernommen?

Eine CSV-Datei enthält nur einfache Spalten: Titel, Benutzername, Passwort, Adresse, Notizen, Gruppe oder Ordner und manchmal Favorit und Typ. Hirzla übernimmt diese Spalten, mit drei Unterschieden zum KDBX-Import:

- **Ordner oder Gruppen werden zu Schlagwörtern**, nicht zu Ordnern. Sie können die Geheimnisse nachträglich in Ordner einsortieren.
- **TOTP-Codes aus einer CSV-Datei werden nicht importiert.** Enthält Ihr Export eine TOTP-Spalte (bei Bitwarden ist das `login_totp`), gibt der Bericht an, wie viele Zeilen eine hatten. Diese TOTP müssen Sie von Hand hinzufügen, indem Sie den Schlüssel oder die `otpauth://`-Adresse in das Formular des Geheimnisses einfügen (siehe unseren Ratgeber zu [TOTP-Codes und Passkeys](/de/ratgeber/totp-und-passkeys/)).
- **Anhänge, Verlauf und Passkeys werden nicht über eine CSV-Datei übertragen**, unabhängig vom bisherigen Passwort-Manager. Das ist eine Einschränkung des Formats selbst.

Die Datei wird abgelehnt, wenn sie 32 MiB, 100.000 Zeilen oder 64 Spalten überschreitet oder nicht in UTF-8 kodiert ist. Der CSV-Import erfolgt in der Anwendung; die Befehlszeile importiert nur KDBX-Datenbanken.

## Ein CSV-Export ist eine Klartextdatei: Wie werden Sie sie los?

Ein CSV-Export enthält alle Ihre Passwörter, lesbar für jedes Programm und jede Person mit Zugriff auf die Datei. Die Zeit, in der sie existiert, muss deshalb so kurz wie möglich sein, und sie darf niemals herumliegen.

1. **Exportieren Sie im letzten Moment**, unmittelbar vor dem Import, und in einen lokalen Ordner (keinen Ordner, den ein Onlinedienst synchronisiert, keinen USB-Stick, den Sie verleihen).
2. **Importieren Sie sofort** und prüfen Sie dann den Bericht.
3. **Löschen Sie die Datei** und **leeren Sie den Papierkorb des Systems**. Denken Sie auch an den Ordner „Downloads“, falls der Browser den Export dort abgelegt hat.
4. Wurde die Datei in einem synchronisierten oder automatisch gesicherten Ordner abgelegt, löschen Sie sie auch aus den früheren Versionen und aus dem Papierkorb des betreffenden Dienstes.

Auf einer SSD ist das „sichere“ Löschen einer einzelnen Datei nicht garantiert: Die vollständige Festplattenverschlüsselung (BitLocker, FileVault, LUKS) bleibt der beste Schutz davor, dass gelöschte Daten gelesen werden. Ein Grund mehr, den KDBX-Import zu bevorzugen, wenn Sie von KeePass kommen.

## Was tun nach dem Import?

Ein Umzug ist erst abgeschlossen, wenn das alte Werkzeug nicht mehr die Referenz ist. Ein paar einfache Schritte ersparen böse Überraschungen:

- **Prüfen Sie einige Einträge** stichprobenartig: Benutzername, Passwort, Adresse, TOTP.
- **Erstellen Sie ein Wiederherstellungskit** mit Anteilen, um nicht von einem einzigen Master-Passwort abzuhängen (siehe die [Dokumentation zur Wiederherstellung](https://docs.hirzla.fr/de/utiliser/recouvrement/)).
- **Behalten Sie die alte Datenbank einige Tage**, bis der Umzug bestätigt ist, und löschen Sie sie dann. Bei einem Onlinedienst wie Bitwarden entscheiden Sie, ob Sie das Konto schließen oder leeren.
- **Deaktivieren Sie das Speichern von Passwörtern im Browser**, sonst schlägt er weiter alte Werte vor. Das Ausfüllen übernimmt dann die [Hirzla-Erweiterung](https://docs.hirzla.fr/de/installer/extension/), die nur auf Anforderung und nur auf der exakt gespeicherten Adresse ausfüllt.
- **Nutzen Sie die Gelegenheit, schwache oder wiederverwendete Passwörter zu ersetzen.** Die ANSSI (die französische Cybersicherheitsbehörde) empfiehlt für jeden Dienst ein anderes Passwort (Empfehlung R33 ihres Leitfadens zur Authentifizierung); der [Passwort-Generator](/de/passwort-generator/) hilft Ihnen dabei.

## Was Sie vor dem Wechsel wissen sollten

Hirzla macht manche Dinge anders als KeePass oder Bitwarden, und das sollten Sie vor dem Umzug wissen:

- **Nur Desktop-Anwendungen.** Hirzla läuft unter Windows 10 und 11, macOS 11 und neuer (nur mit Apple-Chip) und Linux x86-64. Die Apps für Android und iOS sind in Entwicklung und noch nicht veröffentlicht.
- **Manuell installierte Erweiterung.** Die Erweiterung für Firefox und Chromium-Browser ist nicht in den Stores: Sie wird manuell geladen, zusammen mit der Registrierung eines nativen Hosts.
- **Kein Onlinedienst.** Im Self-Modus bleibt Ihr Tresor auf Ihrem Rechner. Um mehrere Geräte zu synchronisieren oder im Team zu teilen, brauchen Sie einen `hirzlad`-Server, den Sie selbst hosten (siehe die Seite [Hirzla im Server-Modus](/de/server/)).
- **Installationsprogramme weder von Microsoft noch von Apple signiert.** SmartScreen und Gatekeeper zeigen bei der Installation eine Warnung an; die Seite [Herunterladen](/de/herunterladen/) erklärt mehr dazu.
- **Oberfläche auf Französisch.** Die Anwendung ist derzeit nur auf Französisch verfügbar.

Wenn Sie noch zwischen mehreren Werkzeugen schwanken, erläutert unser Ratgeber [Einen Passwort-Manager auswählen](/de/ratgeber/passwort-manager-auswaehlen/) die Kriterien, auf die es ankommt.
