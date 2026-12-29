---
title: "Stand der Funktionen, Version für Version"
description: "Alle Funktionen des Passwort-Managers Hirzla mit ihrer Version: was verfügbar ist, was als Nächstes kommt, was fehlt und bekannte Einschränkungen."
---

# Stand der Funktionen, Version für Version

Diese Seite gibt für jede Funktion von Hirzla an, ob sie verfügbar ist und seit welcher Version,
ob sie mit der nächsten Version kommt oder ob es sie noch nicht gibt. Sie beruht auf dem Code und
den veröffentlichten Dateien der Version **2.6.1** (29. Dezember 2026).

## Die Statusangaben lesen { #comment-lire-les-statuts }

| Status | Bedeutung |
| --- | --- |
| **Verfügbar (vX.Y)** | In den veröffentlichten Dateien seit Version X.Y enthalten |
| **Nächste Version** | Auf dem Entwicklungszweig (`dev`) programmiert, nicht in 2.6.1 enthalten |
| **Noch nicht verfügbar** | Spezifiziert (ADR oder Spezifikation), noch nicht programmiert oder noch nicht integriert |
| **In Entwicklung** | Programmiert, aber nicht Teil der veröffentlichten Dateien (Apps für Android und iOS) |

Die veröffentlichten Versionen sind 1.0.0, 1.1.0, 1.1.1, 1.1.2, 1.2.0, 2.1.0, 2.2.0, 2.3.0, 2.5.0, 2.6.0 und 2.6.1. Version
2.0.0 wurde nie veröffentlicht: Die in ihren Versionshinweisen beschriebenen Funktionen kamen mit
**2.1.0**, und die Tabelle vermerkt das als „v2.1 (Hinweise 2.0)“.

## Tresor und Geheimnisse { #coffre-et-secrets }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| Lokaler verschlüsselter Tresor, Master-Passwort | Verfügbar (v1.0) | Argon2id, auf den Rechner kalibriert |
| Einrichtung in vier Schritten, Startseite „Erste Schritte“ | Verfügbar (v2.1) | |
| Typ Passwort, Typ Notiz | Verfügbar (v1.0) | |
| SSH- und RDP-Verbindungen (Aufbewahrung) | Verfügbar (v1.0) | Die Versionshinweise ordnen sie 1.1.0 zu, aber die Dateien von 1.0.0 enthalten sie bereits. Hirzla öffnet die Sitzung nicht |
| SSH-Schlüssel (aus einer OpenSSH-Datei) | Verfügbar (v1.0) | Der private Schlüssel wird nie herausgegeben; nach dem Anlegen nicht änderbar |
| TOTP-Codes (Zwei-Faktor-Authentifizierung) | Verfügbar (v1.1) | Typ „TOTP-Code“ oder einem Passwort zugeordneter TOTP |
| Webadressen und Schlagwörter nach dem Anlegen änderbar | Verfügbar (v1.2) | |
| Karte „Passkey“ | Verfügbar (v1.2) | Nur von der Erweiterung erstellt |
| Anhänge: anzeigen, hinzufügen, herunterladen | Noch nicht verfügbar | Werden aus KeePass oder einem Schließfach-Export importiert und dann nur gezählt; keine Oberfläche und kein Befehl |
| Prüfsumme des Inhalts angehängter Dateien | Verfügbar (v2.5) | Der Tresor wechselt mit der ersten importierten angehängten Datei unumkehrbar zu Format 6 |
| Favoriten, Papierkorb, Versionsverlauf und Wiederherstellung | Verfügbar (v1.0) | |
| Suche, Befehlspalette ++ctrl+k++ | Verfügbar (v1.0) | Palette in v2.1 gruppiert |
| Tastenkürzel ++ctrl+n++, ++ctrl+l++, ++ctrl+g++, ++ctrl+f++ | Verfügbar (v1.0) | ++cmd++ unter macOS |
| Doppelklick auf ein Geheimnis: öffnet seine Website | Verfügbar (v2.3) | Erste `http`- oder `https`-Adresse, im Browser des Systems |
| Anklickbare Websites in der Detailansicht eines Geheimnisses | Verfügbar (v2.5) | Öffnet die erste `http`- oder `https`-Adresse des Geheimnisses auf dieser Website |
| Mehrere Benutzernamen für ein Geheimnis | Verfügbar (v2.6) | Der Tresor wechselt beim ersten Hinzufügen unumkehrbar zu Format 7 |
| Profile: Name, E-Mail, Telefon und Adresse einer Person | Verfügbar (v2.6) | Der Tresor wechselt mit dem ersten Profil unumkehrbar zu Format 7 |
| Ein Geheimnis in ein anderes Schließfach verschieben | Verfügbar (v2.6) | Das Fenster zeigt vor der Bestätigung, wer das Geheimnis lesen kann |
| Schnellsuche aus einer anderen Anwendung | Verfügbar (v2.6) | Standardmäßig deaktiviert; nicht unter Wayland |
| Ordner in Schließfächern | Verfügbar (v1.1) | In v1.1.2 korrigiert („Erreur inattendue“ (*Unerwarteter Fehler*) beim Klick) |
| Persönliches Schließfach | Verfügbar (v1.0) | Die Anwendung legt kein nicht geteiltes Schließfach an und benennt keines um |
| Generator: fünf Modi (Zeichen, Passphrase, aussprechbar, PIN-Code, Muster) und fünf Profile | Verfügbar (v1.0) | Schnellgenerator unter dem Passwortfeld in v2.1 |
| CSV-Import (KeePass, KeePassXC, Bitwarden, Firefox, Chrome, Tabellenkalkulationen) | Verfügbar (v1.0) | Immer in das persönliche Schließfach |
| Import KeePass KDBX 4 | Verfügbar (v1.0) | KDBX 3.1 und Schlüsseldatei seit v1.1 |
| Verschlüsselter Export eines Schließfachs (`.hirzla-export`) und Import | Verfügbar (v1.1) | Nur Schließfächer des Tresors |
| Wiederherstellungskit (*t* von *n* Anteilen) | Verfügbar (v1.0) | |
| Ändern des Master-Passworts | Verfügbar (v1.0) | |
| Einstellungen in drei Registerkarten (Général, Sécurité, Données) | Verfügbar (v2.1) | |
| Oberfläche auf Französisch, Englisch, Spanisch, Italienisch und Deutsch | Verfügbar (v2.3) | Einstellung „Sprache“ (standardmäßig „System“); Erweiterung: Sprache des Browsers; Kommandozeilen: `HIRZLA_LANG`, dann die POSIX-Variablen; Englisch, wenn keine der fünf Sprachen gefunden wird. App für iOS sowie die Wortliste des Generators auf Französisch |
| Mehrere Tresore auf einem Gerät: Registerkarten, gemeinsame Palette | Verfügbar (v2.1, Hinweise 2.0) | Bis zu 16 Tresore, ein Kern pro Tresor |
| Mehrere Tresore: registrieren, umbenennen, entfernen, Standardtresor wählen | Verfügbar (v2.1, Hinweise 2.0) | Nur über die Kommandozeile (`hirzla coffres`) |
| Einen Tresor vom Gerät löschen | Verfügbar (v2.2) | Anwendung und `hirzla coffres supprimer` |
| Ein Geheimnis von einem Tresor in einen anderen kopieren | Noch nicht verfügbar | Keine Spezifikation des Kopiervorgangs selbst |

## Entsperren und Schutz des Rechners { #deverrouillage-et-protection-du-poste }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| Automatisches Sperren, bei Ruhezustand und bei Sperren der Sitzung | Verfügbar (v1.0) | Standardmäßig 5 Min.; unter Linux wird der Ruhezustand von der Anwendung verfolgt |
| Zwischenablage nach einer Frist geleert, vom Verlauf und von der Cloud ausgenommen | Verfügbar (v1.0) | Standardmäßig 30 s, sofern sie sich nicht geändert hat |
| Windows Hello, Touch ID | Verfügbar (v1.1) | Standardmäßig deaktiviert (klassische Kryptografie); Touch ID in v1.1.1 korrigiert |
| FIDO2-Sicherheitsschlüssel (`hmac-secret`) | Verfügbar (v1.1) | Windows, macOS, Linux; unter Windows 11 in v1.1.2 korrigiert |
| An den Rechner gebundener Tresor (Secure Enclave) | Verfügbar (v2.1) | macOS, nur über die Kommandozeile (`hirzla methods bind`); in der Anwendung seit 2.3.0 als „An den Computer gebundener Tresor“ angezeigt („Unbekannte Methode“ in 2.2.0) |
| TPM-Chip | Noch nicht verfügbar | Spezifiziert (ADR 0014, 0052), Prototyp nicht Teil der veröffentlichten Dateien |
| Infobereich | Verfügbar (v1.0) | Zustand jedes Tresors und „Alle sperren“ in v2.1 |
| Verkleinertes Entsperrfenster | Noch nicht verfügbar | Spezifiziert (ADR 0071 § 3) |
| Auto-Type in einer Anwendung | Verfügbar (v1.0) | Nur Windows und Linux X11 |
| Auto-Type unter macOS | Verfügbar (v2.6) | Mit Ihrer Zustimmung, nach der macOS fragt |
| Auto-Type eines TOTP-Codes | Noch nicht verfügbar | Spezifiziert (ADR 0072 § 3) |
| Isolierter und gehärteter Kern (Tracing und Speicherabbilder untersagt) | Verfügbar (v1.0) | Gesperrter Speicher nur unter Linux, sofern das `memlock`-Limit es erlaubt |

## Browser { #navigateur }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| Erweiterung für Firefox und Chromium: Ausfüllen auf Anforderung auf der exakten `https`-Website | Verfügbar (v1.0) | Manuelle Installation (siehe [Erweiterung](../installer/extension.md)) |
| In einer Seite eingegebene Zugangsdaten speichern | Verfügbar (v1.0) | Ersetzt nie vorhandene Zugangsdaten |
| Generator der Erweiterung | Verfügbar (v1.0) | Nur Länge und Sonderzeichen |
| Passkeys | Verfügbar (v1.2) | Standardmäßig deaktiviert; ES256 oder Ed25519 |
| Hinweis „Hirzla verwenden“ auf Anmeldeseiten | Verfügbar (v2.6) | Standardmäßig deaktiviert; ein Klick öffnet das Fenster der Erweiterung und füllt nichts aus |
| Tastenkombinationen der Erweiterung: Seite ausfüllen, Generator öffnen | Verfügbar (v2.6.1) | Alt+Umschalt+F und Alt+Umschalt+G, im Browser änderbar |
| Speichern eines eingegebenen Passworts anbieten | Verfügbar (v2.6.1) | Standardmäßig deaktiviert; ohne Ihren Klick wird nichts gespeichert |
| Zugangsdaten und Passkeys jedes entsperrten Tresors | Verfügbar (v2.1, Hinweise 2.0) | |
| Zugangsdaten aus geteilten Schließfächern zum Ausfüllen angeboten | Verfügbar (v2.2) | |
| Wahl von Schließfach und Ordner beim Speichern (Zugangsdaten und Passkey) | Verfügbar (v2.3) | |
| „Speichern und ausfüllen“ für ein generiertes Passwort | Verfügbar (v2.3) | |
| Zuverlässige Aktivierung der Passkeys, wenn der Browser das Fenster schließt | Verfügbar (v2.3) | |
| Erweiterung in den Stores, signiertes Firefox-Paket, vom Installationsprogramm eingerichteter nativer Host | Noch nicht verfügbar | Keines dieser Elemente existiert heute |

## Server-Modus, Anwenderseite { #mode-serveur-cote-utilisateur }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| Einem Server per Einladungslink oder per Adresse und Fingerabdruck beitreten | Verfügbar (v1.0) | |
| Manuelle und automatische Synchronisierung, offline zuerst | Verfügbar (v1.0) | Standardmäßig alle 5 Min. |
| Geteilte Schließfächer, sechs Rollen, Mitglieder, Eigentümer-Quorum | Verfügbar (v1.0) | |
| Zustimmungen zwischen Eigentümern, über den Server oder per Kopie übermittelt | Verfügbar (v1.0) | |
| Quarantäne, Einfrieren der Schreibvorgänge, Transparenzprotokoll der Schlüssel | Verfügbar (v1.0) | |
| Anzeigename der Mitglieder, Vergleich des Fingerabdrucks | Verfügbar (v1.0) | |
| Das eigene Gerät aus einer Warnung heraus widerrufen | Verfügbar (v1.0) | |
| Ein Gerät zum eigenen Konto hinzufügen (Geräteregistrierung) | Verfügbar (v2.1, Hinweise 2.0) | Auf einem Rechner nutzt das beitretende Gerät `hirzla coffres enroler` |
| „Ihre Geräte“, Widerruf, Liste der zu ändernden Geheimnisse | Verfügbar (v2.1) | |
| Löschen der geteilten Schließfächer eines widerrufenen Geräts | Verfügbar (v2.1) | Kooperative Maßnahme: Ein Gerät, das offline bleibt, führt sie nicht aus |
| Kontotypen und Organisationsrichtlinie | Verfügbar (v2.3) | Kommandozeile (`hirzla organisation`); Ansichten in der Anwendung seit v2.5 |
| Ansicht „Organisation“ in der Anwendung | Verfügbar (v2.5) | Seite Server; das Richtlinien-Schließfach wird weiterhin auf der Kommandozeile angelegt |
| Gruppen und Rechte pro Geheimnis | Noch nicht verfügbar | Spezifiziert (ADR 0020), ohne Oberfläche und ohne Befehl |
| Protokoll des Schließfachs für den Prüfer sichtbar | Noch nicht verfügbar | Keine Ansicht |
| Zustimmung eines Geräts vor der Entsiegelung | Noch nicht verfügbar | ADR 0084 angenommen, noch nicht implementiert |
| Ein Schließfach bei einem entfernten Mitglied löschen | Noch nicht verfügbar | Offener Punkt von ADR 0089 |
| Den Server verlassen, wenn man den Tresor löscht | Noch nicht verfügbar | ADR 0091, Teil B |
| Verschlüsselter Export eines geteilten Schließfachs | Noch nicht verfügbar | Vom Kern abgelehnt |

## Server `hirzlad` { #serveur-hirzlad }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| Blinder Server: Synchronisierungsrelais, Schlüsselverzeichnis | Verfügbar (v1.0) | Linux x86-64 |
| Siegel mit Quorum (Shamir), Entsiegelung, Administrationsport | Verfügbar (v1.0) | `hirzlad admin` |
| Konten und Einladungslink | Verfügbar (v1.0) | |
| Verkettetes und signiertes Audit-Protokoll, Export als Datei, `hirzla-audit-verify` | Verfügbar (v1.0) | |
| Verbindungsgrenzen, konfigurierbare Aufbewahrung verspäteter Operationen | Verfügbar (v1.0) | |
| Ressourcenkontingente, Sperrdatei `hirzlad.lock` | Verfügbar (v2.2) | |
| Einladungslink Version 2, Richtlinien-Schließfach | Verfügbar (v2.3) | Ein Rechner mit 2.2.0 lehnt einen v2-Link ab; das Datenverzeichnis wechselt unumkehrbar zu Version 6 |
| TLS `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) | Verfügbar (v2.5) | `X25519MLKEM768` für die Versionen 2.3.0 und älter weiterhin akzeptiert |
| Rotation des Audit-Protokolls, gruppierte Authentifizierungsfehler | Verfügbar (v2.5) | Geschlossene Dateien werden nie gelöscht; `hirzla-audit-verify` zusammen mit dem Server aktualisieren |
| Syslog-Transport über TLS zu einem SIEM | Noch nicht verfügbar | Spezifiziert (ADR 0022); nur das Format existiert |
| Replikation auf drei Knoten | Noch nicht verfügbar | Spezifiziert (ADR 0029); ein einziger Knoten |
| Siegel per HSM oder TPM | Noch nicht verfügbar | Nur die Schnittstelle (ADR 0028) |

## Installation und Updates { #installation-et-mises-a-jour }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| MSI für Windows x64, `.pkg` für macOS Apple Silicon, deb und rpm für Linux x86-64 | Verfügbar (v1.0) | Siehe [Herunterladen](../installer/index.md) |
| Archiv der Kommandozeile und Archiv des Servers (Linux x86-64) | Verfügbar (v1.0) | |
| Homebrew (Cask) | Verfügbar (v1.1.1) | |
| `SHA256SUMS`, Sigstore-Provenienz, CycloneDX-Stücklisten | Verfügbar (v1.0) | |
| Mit dem Herausgeberschlüssel signiertes Manifest der ausführbaren Dateien | Verfügbar (v1.0) | Vom Kern und von jedem Client überprüft |
| Befehl für das Offline-Update (`hirzla mise-a-jour`) | Verfügbar (v1.0) | Bisher kein `.hirzla-maj`-Paket veröffentlicht |
| Update aus der Anwendung | Verfügbar (v2.3) | Standardmäßig deaktiviert; mit dem Herausgeberschlüssel signierter Hinweis, SHA-384-Prüfsumme des Installationsprogramms geprüft; unter Linux wird die Version nur gemeldet. Siehe [Updates](../installer/mise-a-jour.md) |
| Ausschließlich Lizenz AGPL-3.0-or-later, ohne kommerzielle Option | Seit 2.3.0 in Kraft; die Dateien 1.0.0 bis 2.2.0 nennen noch die Doppellizenz | ADR 0095; siehe [Lizenz](../aide/licence.md) |

## Mobile Apps { #applications-mobiles }

| Funktion | Status | Anmerkungen |
| --- | --- | --- |
| Android-App | In Entwicklung | Nicht Teil der veröffentlichten Dateien (ADR 0080) |
| iOS-App | In Entwicklung | Nicht Teil der veröffentlichten Dateien (ADR 0090) |

!!! note "In Entwicklung"
    Nicht Teil der veröffentlichten Dateien: Die Apps für Android und iOS werden aus den Quellen
    auf einem Entwicklerrechner gebaut. Siehe [Hirzla auf dem Smartphone](../installer/telephones.md).

## Bekannte Einschränkungen { #limites-connues }

!!! warning "Einschränkung"
    Diese Einschränkungen gelten für 2.6.1. Sie geben die Versionshinweise und das wieder, was
    der Code zeigt.

- **Signatur der Installationsprogramme**: weder Authenticode unter Windows noch eine
  Apple-Signatur unter macOS. SmartScreen und Gatekeeper warnen bei der Installation. Die
  GPG-Signatur von `SHA256SUMS` liegt nur 1.0.0 bei.
- **Kein AppImage** wurde je veröffentlicht. Linux: deb, rpm oder Archiv der Kommandozeile.
- **Architekturen**: kein Windows ARM64, kein Intel-Mac, kein Linux ARM.
- **Erweiterung**: kein Ausfüllen in einem Frame, einem Shadow DOM oder einer `http`-Seite; keine
  Aktualisierung eines vorhandenen Passworts; keine Eingabe von TOTP-Codes. Firefox ist nicht
  durch die automatisierten Tests abgedeckt.
- **Entfernen eines Mitglieds**: Seine Geräte behalten ihre Kopie der Schließfächer, aus denen es
  entfernt wurde. Ändern Sie die Passwörter, die es lesen konnte.
- **Löschen beim Widerruf**: kooperativ; ein Gerät, das offline bleibt, oder ein veränderter
  Client führt es nicht aus.
- **Löschen eines Tresors**: garantiert nicht das physische Löschen auf einer SSD; ein mit einem
  Server verbundener Tresor bleibt beim Server registriert.
- **Server**: Die Blöcke eines entfernten Anhangs werden noch nicht gelöscht (Kontingent von
  1 GiB pro Schließfach); `hirzlad` beendet sich bei `SIGTERM` sofort, ohne Beendigungsereignis
  im Protokoll; kein Befehl löscht ein Konto.
- **Eindeutige Nummer der lokalen API pro Auslieferung** (ADR 0088): noch nicht umgesetzt.
- **Windows Hello und Touch ID** beruhen auf klassischer Kryptografie: Deshalb sind sie
  standardmäßig deaktiviert.

Zu den Sicherheitsgrenzen siehe [Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).
