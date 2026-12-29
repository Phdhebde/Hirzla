---
title: Referenz der Einstellungen
description: "Alle Einstellungen der Hirzla-Anwendung, Abschnitt für Abschnitt (Allgemein, Tastenkürzel, Sicherheit, Freigabe …), mit ihren Standardwerten."
---

# Referenz der Einstellungen

Diese Seite listet jede Einstellung der Hirzla-Desktop-Anwendung 2.6.0 auf, mit ihrem Standardwert
und dem Ort, an dem sie gespeichert wird. Öffnen Sie **Einstellungen** unten in der Seitenleiste
(++ctrl+comma++) und wählen Sie links einen Abschnitt, mit der Maus oder mit ++arrow-up++ und
++arrow-down++.

Eine Auswahl gilt sofort, ohne dass Sie eine Schaltfläche anklicken müssen. Nur die
Aktualisierungsquelle, das Master-Passwort und das Wiederherstellungskit müssen Sie bestätigen.

Die Einstellungen werden an drei Orten gespeichert:

| Ort | Was dort gespeichert wird | Geltungsbereich |
| --- | --- | --- |
| Im Tresor | Sperren, Zwischenablage, Ruhezustand, Sitzung | Der Tresor, unabhängig vom Rechner, der ihn öffnet |
| Auf diesem Rechner (`preferences.json`) | Sprache, Infobereich, Schnellsuche, Eingabewarnungen, Erlaubnis für Windows Hello / Touch ID | Dieser Rechner |
| Auf diesem Rechner (`mise-a-jour.json`) | Suche nach neuen Versionen und ihre Quelle | Dieser Rechner |
| Im Fenster der Anwendung | Design, Animationen, Anzeigedauer, Tastenkombinationen, automatische Synchronisierung, ausgeblendete „Erste Schritte“ | Dieser Rechner |

![Einstellungen, Abschnitt Allgemein: Anzeige, Fenster und Eingabe](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Einstellungen, Abschnitt Allgemein: Anzeige, Fenster und Eingabe](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Allgemein { #general }

### Anzeige { #affichage }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Sprache | System, Français, English, Español, Italiano, Deutsch | System |
| Design | Wie im System, Hell, Dunkel | Wie im System |
| Animationen | Dezent, Überall, Keine | Dezent |
| Anzeigedauer eines aufgedeckten Geheimnisses | 5, 10, 15 oder 30 Sekunden | 15 Sekunden |

Ein Sprachwechsel lädt das Fenster neu; der Tresor behält seinen Zustand. „System“ folgt der
Sprache des Systems; ist es keine der fünf Sprachen, erscheint die Oberfläche auf Englisch. Die
gewählte Sprache gilt auch für die Befehlszeile, sofern `HIRZLA_LANG` oder die Sprachvariablen des
Systems keine andere vorgeben.

„Dezent“ animiert, was Sie mit der Maus tun; die Tastatur reagiert ohne Verzögerung. Verlangt das
System weniger Animationen, hat dessen Einstellung Vorrang.

### Fenster und Eingabe { #fenetre-et-saisie }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Hirzla im Infobereich behalten | Aktiviert oder nicht | Aktiviert |
| Schnellsuche mit einer systemweiten Tastenkombination | Aktiviert oder nicht | Deaktiviert |
| Anwendungen ohne Auto-Type-Warnung | Liste der Anwendungen, für die Sie keine Warnung mehr wünschen | Leer |

Ist der Infobereich aktiviert, blendet das Schließen des Fensters dieses aus, ohne den Tresor zu
sperren; ist er deaktiviert, sperrt das Schließen des Fensters den Tresor und beendet Hirzla. Auf
einem Desktop ohne Infobereich weist die Hilfe darauf hin, dass das Schließen des Fensters Hirzla
beendet. Siehe [Sperren und entsperren](deverrouillage.md).

Die Schnellsuche öffnet aus jeder Anwendung ein kleines Suchfenster. Mit **Ändern** wählen Sie ihre
Tasten. Siehe [Aus einer anderen Anwendung](raccourcis.md#depuis-une-autre-application).

In der Liste der Anwendungen stellt **Wieder warnen** die Warnung für eine Anwendung wieder her,
**Für alle wieder warnen** für alle. Siehe [Auto-Type](saisie-automatique.md).

![Abschnitt Allgemein: Infobereich, Schnellsuche und Anwendungen ohne Eingabewarnung](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Abschnitt Allgemein: Infobereich, Schnellsuche und Anwendungen ohne Eingabewarnung](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Tastenkürzel { #raccourcis-clavier }

Dieser Abschnitt listet alle Befehle mit ihren Tasten auf und lässt Sie diese ändern.
**Zurücksetzen** stellt die ursprünglichen Tastenkombinationen wieder her. Siehe
[Tastenkombinationen](raccourcis.md).

## Aktualisierung { #mise-a-jour }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Nach neuen Versionen suchen | Aktiviert oder nicht | Nicht aktiviert: Hirzla kontaktiert keinen Server |
| Aktualisierungsquelle | `https://`-Adresse, die auf `/` endet | Seite der veröffentlichten Versionen auf GitHub |

**Jetzt suchen** fragt die Quelle sofort ab. Eine Organisationsrichtlinie oder die Datei
`mise-a-jour.conf` des Rechners kann die Quelle vorgeben oder verbieten: Die Karte zeigt das an
(„Einstellung von Ihrer Organisation festgelegt.“). Siehe
[Aktualisieren](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

Der Abschnitt zeigt außerdem die „Version des Kerns“ und die „Version der Anwendung“.

## Sicherheit { #securite }

### Sperren { #verrouillage }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Sperren nach | 1, 2, 5, 10, 15 oder 30 Minuten, 1, 4 oder 8 Stunden | 5 Minuten |
| Kopie löschen nach | 10, 15, 20 oder 30 Sekunden, 1, 2 oder 5 Minuten | 30 Sekunden |
| Tresor auch sperren: beim Ruhezustand des Computers | Aktiviert oder nicht | Aktiviert |
| Tresor auch sperren: beim Sperren Ihrer Sitzung | Aktiviert oder nicht | Aktiviert |

Diese Einstellungen werden im Tresor gespeichert. Der Tresor wird auch gesperrt, wenn Sie Hirzla
beenden.

Auf der Befehlszeile akzeptiert `hirzla settings` Werte außerhalb dieser Listen: Sperren nach 30
Sekunden bis 24 Stunden, Zwischenablage nach 5 bis 600 Sekunden. Ein solcher Wert erscheint
unverändert in der Liste der Anwendung.

![Abschnitt Sicherheit: Sperren nach 5 Minuten, Kopie nach 30 Sekunden gelöscht, Ruhezustand und Sitzung aktiviert](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Abschnitt Sicherheit: Sperren nach 5 Minuten, Kopie nach 30 Sekunden gelöscht, Ruhezustand und Sitzung aktiviert](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Im Server-Modus kann eine Organisationsrichtlinie diese beiden Fristen begrenzen: Es gilt der
strengere Wert, „Von der Organisation vorgegeben“ wird angezeigt, und die Einstellung des Tresors
wird nicht überschrieben. Siehe [Kontotypen und
Organisationsrichtlinie](../equipe/organisation.md).

### Master-Passwort { #mot-de-passe-maitre }

Felder „Aktuelles Passwort“, „Neues Passwort“ (mindestens 12 Zeichen) und „Bestätigung“,
Schaltfläche **Passwort ändern**. Der Kern versiegelt den
Tresorschlüssel neu; Ihre Geheimnisse werden
nicht neu verschlüsselt, und das alte Passwort öffnet den Tresor nicht mehr.

### Entsperren { #deverrouillage }

| Element | Standard |
| --- | --- |
| Liste der Methoden und ihr Zustand | Nur Master-Passwort, „Immer gültig“ |
| Windows Hello / Touch ID erlauben | Deaktiviert (auf diesem Rechner gespeichert) |
| FIDO2-Sicherheitsschlüssel hinzufügen… / Windows Hello hinzufügen… / Touch ID hinzufügen… | Je nachdem, was der Rechner erlaubt |
| Entfernen | Nur bei der letzten Methode |

Siehe [Sperren und entsperren](deverrouillage.md).

### Wiederherstellungskit { #kit-de-recouvrement }

| Einstellung | Grenzen | Standard |
| --- | --- | --- |
| Zu erstellende Anteile | 2 bis 16 | 3 |
| Benötigte Anteile | 2 bis 16 | 2 |

**Kit erstellen…** schreibt die Anteile in einen gewählten Ordner; die
Schaltfläche wird zu **Kit ersetzen…**, wenn ein Kit existiert. **Kit entfernen** löscht es. Siehe
[Wiederherstellungskit und Master-Passwort](recouvrement.md).

### Prozessschutz { #protection-des-processus }

Eine schreibgeschützte Tabelle zeigt für den **Kern** und die **Anwendung** den Zustand von drei
Systemmaßnahmen:

| Maßnahme | Bedeutung |
| --- | --- |
| Speicher außerhalb der Auslagerungsdatei | Der Speicher des Prozesses wird nicht auf die Festplatte ausgelagert |
| Speicherabbilder verboten | Ein Absturz schreibt den Speicher nicht in eine Datei |
| Ablaufverfolgung verboten | Kein anderes Programm kann den Speicher des Prozesses lesen |

Jede Maßnahme ist „Angewendet“, „Teilweise“, „Auf diesem System nicht möglich“, „Fehlgeschlagen“
oder „Nicht versucht (Web-Engine)“. Das Sperren des Speichers ist nur unter Linux möglich und
nur, wenn das System es erlaubt (zum Beispiel `LimitMEMLOCK=infinity` für den Dienst): siehe
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).

## Importieren und exportieren { #importer-et-exporter }

| Teil | Was er tut | Seite |
| --- | --- | --- |
| Importieren | **Geheimnisse importieren…** öffnet die Importseite. Alles landet im persönlichen Schließfach, außer dem Export eines Schließfachs, der ein neues Schließfach erstellt. | [Importieren](importer.md) |
| Verschlüsselter Export eines Schließfachs | „Schließfach“, dann „Von Hirzla gezogene Passphrase (acht Wörter, empfohlen)“ (Standard) oder „Gewähltes Passwort“ (mindestens 16 Zeichen), und **Exportieren…** | [Schließfach exportieren](exporter-un-casier.md) |

## Löschen { #suppression }

**Diesen Tresor löschen…** löscht den angezeigten Tresor nach zwei Bestätigungen von diesem
Rechner. Siehe [Tresor löschen](supprimer-un-coffre.md).

## Freigabe { #partage }

- **Server**: die Verbindung zum Hirzla-Server und die Synchronisierung. Siehe [Einem Server
  beitreten](../equipe/index.md).
- **Ihre Geräte** und **Zustimmungen**: sichtbar, wenn der Tresor mit einem Server verbunden ist.
- **Organisation**: die Richtlinie Ihrer Organisation. Siehe [Kontotypen und
  Organisationsrichtlinie](../equipe/organisation.md).

### Server { #serveur }

Im Server-Modus enthält dieser Teil die Einstellungen der Verbindung:

| Einstellung | Auswahl | Standard | Gespeichert |
| --- | --- | --- | --- |
| Automatische Synchronisierung | Aus, Jede Minute, Alle 5 Minuten, Alle 15 Minuten, Jede Stunde | Alle 5 Minuten | Im Fenster, auf diesem Rechner |
| Anzeigename (Karte Ihre Identität) | Freier Text, **Namen speichern** | Keiner | Signiert und im Verzeichnis des Servers eingetragen |

Der Kern verbindet sich nur während einer Synchronisierung oder einer Teilen-Aktion mit dem Server,
und nur mit dem angebundenen Server. Die Schaltfläche zum Synchronisieren, unten in der
Seitenleiste neben dem Namen des Tresors, startet jederzeit eine Synchronisierung. Siehe [Einem
Server beitreten](../equipe/index.md).

## Einstellungen der Erweiterung { #reglages-de-lextension }

Das Fenster der Erweiterung hat eigene Einstellungen: **Passkeys** (standardmäßig
deaktiviert) und den Generator (Länge 20, Symbole aktiviert). Siehe [Passkeys](cles-d-acces.md)
und [Im Browser ausfüllen und speichern](navigateur.md).
