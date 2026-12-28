---
title: Referenz der Einstellungen
description: Alle Einstellungen der Hirzla-Anwendung nach Registerkarte (Allgemein, Sicherheit, Daten) und in der Server-Ansicht, mit ihren Standardwerten.
---

# Referenz der Einstellungen

!!! info "Seit Version 2.6.0"

    Die Desktop-Anwendung hat eine neue Oberfläche: Eine Seitenleiste zeigt die Schließfächer, ihre
    Ordner, den Papierkorb und die Einstellungen, und die Detailansicht hat eine einzige
    Hauptschaltfläche. Die Bildschirmfotos und ein Teil der Beschriftungen und Tastenkombinationen
    auf dieser Seite zeigen noch die vorherige.

Diese Seite listet jede Einstellung der Hirzla-Desktop-Anwendung 2.3.0 auf, mit ihrem Standardwert
und dem Ort, an dem sie gespeichert wird. Öffnen Sie **Einstellungen** in der linken
Leiste: Die drei Registerkarten **Allgemein**, **Sicherheit** und
**Daten** wechseln Sie mit der Maus oder mit ++arrow-left++ und ++arrow-right++. Die
Einstellungen des Server-Modus befinden sich in der Ansicht **Server**.

Die Einstellungen werden an drei Orten gespeichert:

| Ort | Was dort gespeichert wird | Geltungsbereich |
| --- | --- | --- |
| Im Tresor | Sperren, Zwischenablage, Ruhezustand, Sitzung | Der Tresor, unabhängig vom Rechner, der ihn öffnet |
| Auf diesem Rechner (`preferences.json`) | Sprache, Infobereich, Eingabewarnungen, Erlaubnis für Windows Hello / Touch ID | Dieser Rechner |
| Auf diesem Rechner (`mise-a-jour.json`) | Suche nach neuen Versionen und ihre Quelle | Dieser Rechner |
| Im Fenster der Anwendung | Design, Anzeigedauer, automatische Synchronisierung, ausgeblendeter Block „Erste Schritte“ | Dieser Rechner |

![Einstellungen, Registerkarte Général: Karten Affichage und Sur ce poste](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Einstellungen, Registerkarte Général: Karten Affichage und Sur ce poste](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Registerkarte Général { #onglet-general }

### Affichage (*Anzeige*) { #affichage }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Sprache | System, Français, English, Español, Italiano, Deutsch | System |
| Design | Wie im System, Hell, Dunkel | Wie System |
| Anzeigedauer eines aufgedeckten Geheimnisses | 5, 10, 15 oder 30 Sekunden | 15 Sekunden |

Design und Anzeigedauer gelten sofort. Ein Sprachwechsel lädt das Fenster neu; der Tresor behält
seinen Zustand. „System“ folgt der Sprache des Systems; ist es keine der fünf Sprachen, erscheint
die Oberfläche auf Englisch. Die gewählte Sprache gilt auch für die Befehlszeile, sofern
`HIRZLA_LANG` oder die Sprachvariablen des Systems keine andere vorgeben.

### Sur ce poste (*Auf diesem Rechner*) { #sur-ce-poste }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Hirzla im Infobereich behalten | Aktiviert oder nicht | Aktiviert |
| Anwendungen ohne Auto-Type-Warnung | Liste der Anwendungen, für die Sie „Für diese Anwendung nicht mehr warnen“ aktiviert haben | Leer |

Ist das Kästchen aktiviert, blendet das Schließen des Fensters dieses aus, ohne den Tresor zu
sperren; ist es deaktiviert, sperrt das Schließen des Fensters den Tresor und beendet Hirzla. Auf
einem Desktop ohne Infobereich zeigt die Hilfe „Dieser Desktop hat keinen Infobereich: Das Schließen des Fensters sperrt den Tresor und beendet Hirzla.“ Siehe
[Sperren und entsperren](deverrouillage.md).

In der Liste der Anwendungen stellt **Wieder warnen** die Warnung für eine
Anwendung wieder her, **Für alle wieder warnen** für alle.
Siehe [Auto-Type](saisie-automatique.md).

![Karte Sur ce poste: Infobereich und Anwendungen ohne Eingabewarnung](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte Sur ce poste: Infobereich und Anwendungen ohne Eingabewarnung](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Aktualisierung { #mise-a-jour }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Nach neuen Versionen suchen | Aktiviert oder nicht | Nicht aktiviert: Hirzla kontaktiert keinen Server |
| Aktualisierungsquelle | `https://`-Adresse, die auf `/` endet | Seite der veröffentlichten Versionen auf GitHub |

**Jetzt suchen** fragt die Quelle sofort ab. Eine Organisationsrichtlinie oder die Datei
`mise-a-jour.conf` des Rechners kann die Quelle vorgeben oder verbieten: Die Karte zeigt das an
(„Einstellung von Ihrer Organisation festgelegt.“). Siehe
[Aktualisieren](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Registerkarte Sécurité { #onglet-securite }

### Coffre (*Tresor*) { #coffre }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Automatische Sperre nach Inaktivität | 1, 2, 5, 10, 15 oder 30 Minuten, 1, 4 oder 8 Stunden | 5 Minuten |
| Zwischenablage nach dem Kopieren leeren | 10, 20 oder 30 Sekunden, 1, 2 oder 5 Minuten | 30 Sekunden |
| Verrouiller aussi le coffre : à la mise en veille du poste (*Tresor auch sperren: beim Ruhezustand des Rechners*) | Aktiviert oder nicht | Aktiviert |
| Verrouiller aussi le coffre : au verrouillage de votre session (*Tresor auch sperren: beim Sperren Ihrer Sitzung*) | Aktiviert oder nicht | Aktiviert |

Klicken Sie auf **Enregistrer les réglages** (*Einstellungen speichern*; „Réglages du coffre
enregistrés.“, *Einstellungen des Tresors gespeichert.*). Diese Einstellungen werden im Tresor
gespeichert. Der Tresor wird auch gesperrt, wenn Sie Hirzla beenden.

Die Karte zeigt außerdem die „Version des Kerns“ und die „Version der Anwendung“.

Auf der Befehlszeile akzeptiert `hirzla settings` Werte außerhalb dieser Listen: Sperren nach
30 Sekunden bis 24 Stunden, Zwischenablage nach 5 bis 600 Sekunden. Ein solcher Wert erscheint
unverändert in der Liste der Anwendung.

![Karte Coffre: Sperren nach 5 Minuten, Zwischenablage 30 Sekunden, Ruhezustand und Sitzung aktiviert](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte Coffre: Sperren nach 5 Minuten, Zwischenablage 30 Sekunden, Ruhezustand und Sitzung aktiviert](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Im Server-Modus kann eine Organisationsrichtlinie die Sperrfrist und die Frist für das Leeren der
Zwischenablage begrenzen: Es gilt der strengere Wert, und die Einstellung des Tresors wird nicht
überschrieben. Siehe [Kontotypen und Organisationsrichtlinie](../equipe/organisation.md).

### Mot de passe maître (*Master-Passwort*) { #mot-de-passe-maitre }

Felder „Aktuelles Passwort“, „Nouveau mot de passe“ (*Neues Passwort*;
mindestens 12 Zeichen) und „Bestätigung“, Schaltfläche **Passwort ändern**. Der Kern versiegelt den Tresorschlüssel neu; Ihre Geheimnisse werden
nicht neu verschlüsselt, und das alte Passwort öffnet den Tresor nicht mehr.

### Déverrouillage (*Entsperren*) { #deverrouillage }

| Element | Standard |
| --- | --- |
| Liste der Methoden und ihr Zustand | Nur Master-Passwort, „Immer gültig“ |
| Windows Hello / Touch ID erlauben | Deaktiviert (auf diesem Rechner gespeichert) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*FIDO2-Sicherheitsschlüssel / Windows Hello / Touch ID hinzufügen …*) | Je nachdem, was der Rechner erlaubt |
| Entfernen | Nur bei der letzten Methode |

Siehe [Sperren und entsperren](deverrouillage.md).

### Kit de recouvrement (*Wiederherstellungskit*) { #kit-de-recouvrement }

| Einstellung | Grenzen | Standard |
| --- | --- | --- |
| Zu erstellende Anteile | 2 bis 16 | 3 |
| Benötigte Anteile | 2 bis 16 | 2 |

**Kit erstellen…** schreibt die Anteile in einen gewählten Ordner; die
Schaltfläche wird zu **Kit ersetzen…**, wenn ein Kit existiert. **Kit entfernen** löscht es. Siehe
[Wiederherstellungskit und Master-Passwort](recouvrement.md).

### Protection des processus (*Prozessschutz*) { #protection-des-processus }

Eine schreibgeschützte Tabelle zeigt für den **Kern** und die **Anwendung** den Zustand von drei Systemmaßnahmen:

| Maßnahme | Bedeutung |
| --- | --- |
| Speicher außerhalb der Auslagerungsdatei | Der Speicher des Prozesses wird nicht auf die Festplatte ausgelagert |
| Speicherabbilder verboten | Ein Absturz schreibt den Speicher nicht in eine Datei |
| Ablaufverfolgung verboten | Kein anderes Programm kann den Speicher des Prozesses lesen |

Jede Maßnahme ist „Angewendet“, „Teilweise“, „Auf diesem System nicht möglich“, „Fehlgeschlagen“ oder „Nicht versucht (Web-Engine)“. Das Sperren des Speichers ist nur unter Linux möglich und
nur, wenn das System es erlaubt (zum Beispiel `LimitMEMLOCK=infinity` für den Dienst): siehe
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).

## Registerkarte Données { #onglet-donnees }

| Karte | Was sie tut | Seite |
| --- | --- | --- |
| Importieren | **CSV-Datei importieren…**, **Aus KeePass importieren (KDBX)…**, **Schließfachexport importieren…**; alles landet im persönlichen Schließfach, außer dem Schließfach-Export, der ein neues Schließfach erstellt | [Importieren](importer.md) |
| Verschlüsselter Export eines Schließfachs | „Schließfach“, dann „Phrase de passe tirée par Hirzla (huit mots, recommandé)“ (*Von Hirzla erzeugte Passphrase (acht Wörter, empfohlen)*; Standard) oder „Mot de passe choisi“ (*Selbst gewähltes Passwort*; mindestens 16 Zeichen), und **Exportieren…** | [Schließfach exportieren](exporter-un-casier.md) |
| Diesen Tresor löschen | **Diesen Tresor löschen…** löscht den angezeigten Tresor nach zwei Bestätigungen von diesem Rechner | [Tresor löschen](supprimer-un-coffre.md) |

## Server-Ansicht { #vue-serveur }

Im Server-Modus befinden sich die Verbindungseinstellungen unter **Server**, nicht unter
**Einstellungen**:

| Einstellung | Auswahl | Standard | Gespeichert |
| --- | --- | --- | --- |
| Automatische Synchronisierung | Aus, Jede Minute, Alle 5 Minuten, Alle 15 Minuten, Jede Stunde | Alle 5 Minuten | Im Fenster, auf diesem Rechner |
| Nom affiché (*Anzeigename*; Karte Votre identité, *Ihre Identität*) | Freier Text, **Namen speichern** | Keiner | Signiert und im Verzeichnis des Servers eingetragen |

Der Kern verbindet sich nur während einer Synchronisierung oder einer Teilen-Aktion mit dem
Server, und nur mit dem angebundenen Server. Die Schaltfläche **Synchronisieren**
oben im Fenster startet jederzeit eine Synchronisierung. Siehe
[Einem Server beitreten](../equipe/index.md).

## Einstellungen der Erweiterung { #reglages-de-lextension }

Das Fenster der Erweiterung hat eigene Einstellungen: **Clés d'accès** (*Passkeys*; standardmäßig
deaktiviert) und den Generator (Länge 20, Symbole aktiviert). Siehe [Passkeys](cles-d-acces.md)
und [Im Browser ausfüllen und speichern](navigateur.md).
