---
title: Referenz der Einstellungen
description: Alle Einstellungen der Hirzla-Anwendung nach Registerkarte (Allgemein, Sicherheit, Daten) und in der Server-Ansicht, mit ihren Standardwerten.
---

# Referenz der Einstellungen

Diese Seite listet jede Einstellung der Hirzla-Desktop-Anwendung 2.2.0 auf, mit ihrem Standardwert
und dem Ort, an dem sie gespeichert wird. Öffnen Sie **Réglages** (*Einstellungen*) in der linken
Leiste: Die drei Registerkarten **Général** (*Allgemein*), **Sécurité** (*Sicherheit*) und
**Données** (*Daten*) wechseln Sie mit der Maus oder mit ++arrow-left++ und ++arrow-right++. Die
Einstellungen des Server-Modus befinden sich in der Ansicht **Serveur** (*Server*).

Die Einstellungen werden an drei Orten gespeichert:

| Ort | Was dort gespeichert wird | Geltungsbereich |
| --- | --- | --- |
| Im Tresor | Sperren, Zwischenablage, Ruhezustand, Sitzung | Der Tresor, unabhängig vom Rechner, der ihn öffnet |
| Auf diesem Rechner (`preferences.json`) | Infobereich, Eingabewarnungen, Erlaubnis für Windows Hello / Touch ID | Dieser Rechner |
| Im Fenster der Anwendung | Design, Anzeigedauer, automatische Synchronisierung, ausgeblendeter Block „Bien démarrer“ (*Gut starten*) | Dieser Rechner |

![Einstellungen, Registerkarte Général: Karten Affichage und Sur ce poste](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Einstellungen, Registerkarte Général: Karten Affichage und Sur ce poste](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Registerkarte Général { #onglet-general }

### Affichage (*Anzeige*) { #affichage }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Thème (*Design*) | Celui du système (*Wie System*), Clair (*Hell*), Sombre (*Dunkel*) | Wie System |
| Durée d'affichage d'un secret révélé (*Anzeigedauer eines angezeigten Geheimnisses*) | 5, 10, 15 oder 30 Sekunden | 15 Sekunden |

Diese beiden Einstellungen gelten sofort.

### Sur ce poste (*Auf diesem Rechner*) { #sur-ce-poste }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Garder Hirzla dans la zone de notification (*Hirzla im Infobereich behalten*) | Aktiviert oder nicht | Aktiviert |
| Applications sans avertissement de saisie (*Anwendungen ohne Eingabewarnung*) | Liste der Anwendungen, für die Sie „Ne plus m'avertir pour cette application“ (*Für diese Anwendung nicht mehr warnen*) aktiviert haben | Leer |

Ist das Kästchen aktiviert, blendet das Schließen des Fensters dieses aus, ohne den Tresor zu
sperren; ist es deaktiviert, sperrt das Schließen des Fensters den Tresor und beendet Hirzla. Auf
einem Desktop ohne Infobereich zeigt die Hilfe „Ce bureau n'a pas de zone de notification :
fermer la fenêtre verrouille le coffre et arrête Hirzla.“ (*Dieser Desktop hat keinen
Infobereich: Das Schließen des Fensters sperrt den Tresor und beendet Hirzla.*). Siehe
[Sperren und entsperren](deverrouillage.md).

In der Liste der Anwendungen stellt **Avertir de nouveau** (*Wieder warnen*) die Warnung für eine
Anwendung wieder her, **Avertir de nouveau pour toutes** (*Für alle wieder warnen*) für alle.
Siehe [Automatisches Ausfüllen](saisie-automatique.md).

![Karte Sur ce poste: Infobereich und Anwendungen ohne Eingabewarnung](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte Sur ce poste: Infobereich und Anwendungen ohne Eingabewarnung](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Registerkarte Sécurité { #onglet-securite }

### Coffre (*Tresor*) { #coffre }

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Verrouillage automatique après inactivité (*Automatisches Sperren nach Inaktivität*) | 1, 2, 5, 10, 15 oder 30 Minuten, 1, 4 oder 8 Stunden | 5 Minuten |
| Effacement du presse-papiers après une copie (*Leeren der Zwischenablage nach dem Kopieren*) | 10, 20 oder 30 Sekunden, 1, 2 oder 5 Minuten | 30 Sekunden |
| Verrouiller aussi le coffre : à la mise en veille du poste (*Tresor auch sperren: beim Ruhezustand des Rechners*) | Aktiviert oder nicht | Aktiviert |
| Verrouiller aussi le coffre : au verrouillage de votre session (*Tresor auch sperren: beim Sperren Ihrer Sitzung*) | Aktiviert oder nicht | Aktiviert |

Klicken Sie auf **Enregistrer les réglages** (*Einstellungen speichern*; „Réglages du coffre
enregistrés.“, *Einstellungen des Tresors gespeichert.*). Diese Einstellungen werden im Tresor
gespeichert. Der Tresor wird auch gesperrt, wenn Sie Hirzla beenden.

Die Karte zeigt außerdem die „Version du noyau“ (*Version des Kerns*) und die „Version de
l'application“ (*Version der Anwendung*).

Auf der Befehlszeile akzeptiert `hirzla settings` Werte außerhalb dieser Listen: Sperren nach
30 Sekunden bis 24 Stunden, Zwischenablage nach 5 bis 600 Sekunden. Ein solcher Wert erscheint
unverändert in der Liste der Anwendung.

![Karte Coffre: Sperren nach 5 Minuten, Zwischenablage 30 Sekunden, Ruhezustand und Sitzung aktiviert](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte Coffre: Sperren nach 5 Minuten, Zwischenablage 30 Sekunden, Ruhezustand und Sitzung aktiviert](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).
    Im Server-Modus kann eine Organisationsrichtlinie die Sperrfrist und die Frist für das Leeren
    der Zwischenablage begrenzen: Es gilt der strengere Wert. Siehe
    [Kontotypen und Organisationsrichtlinie](../equipe/organisation.md).

### Mot de passe maître (*Master-Passwort*) { #mot-de-passe-maitre }

Felder „Mot de passe actuel“ (*Aktuelles Passwort*), „Nouveau mot de passe“ (*Neues Passwort*;
mindestens 12 Zeichen) und „Confirmation“ (*Bestätigung*), Schaltfläche **Changer le mot de
passe** (*Passwort ändern*). Der Kern versiegelt den Tresorschlüssel neu; Ihre Geheimnisse werden
nicht neu verschlüsselt, und das alte Passwort öffnet den Tresor nicht mehr.

### Déverrouillage (*Entsperren*) { #deverrouillage }

| Element | Standard |
| --- | --- |
| Liste der Methoden und ihr Zustand | Nur Master-Passwort, „Toujours valable“ (*Immer gültig*) |
| Autoriser Windows Hello / Touch ID (*Windows Hello / Touch ID erlauben*) | Deaktiviert (auf diesem Rechner gespeichert) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*FIDO2-Sicherheitsschlüssel / Windows Hello / Touch ID hinzufügen …*) | Je nachdem, was der Rechner erlaubt |
| Retirer (*Entfernen*) | Nur bei der letzten Methode |

Siehe [Sperren und entsperren](deverrouillage.md).

### Kit de recouvrement (*Wiederherstellungskit*) { #kit-de-recouvrement }

| Einstellung | Grenzen | Standard |
| --- | --- | --- |
| Parts à créer (*Zu erstellende Teile*) | 2 bis 16 | 3 |
| Parts nécessaires (*Benötigte Teile*) | 2 bis 16 | 2 |

**Créer le kit…** (*Kit erstellen …*) schreibt die Teile in einen gewählten Ordner; die
Schaltfläche wird zu **Remplacer le kit…** (*Kit ersetzen …*), wenn ein Kit existiert. **Retirer
le kit** (*Kit entfernen*) löscht es. Siehe
[Wiederherstellungskit und Master-Passwort](recouvrement.md).

### Protection des processus (*Prozessschutz*) { #protection-des-processus }

Eine schreibgeschützte Tabelle zeigt für den **Noyau** (*Kern*) und die **Application**
(*Anwendung*) den Zustand von drei Systemmaßnahmen:

| Maßnahme | Bedeutung |
| --- | --- |
| Mémoire hors fichier d'échange (*Speicher außerhalb der Auslagerungsdatei*) | Der Speicher des Prozesses wird nicht auf die Festplatte ausgelagert |
| Vidages mémoire interdits (*Speicherabbilder verboten*) | Ein Absturz schreibt den Speicher nicht in eine Datei |
| Traçage interdit (*Ablaufverfolgung verboten*) | Kein anderes Programm kann den Speicher des Prozesses lesen |

Jede Maßnahme ist „Appliquée“ (*Angewendet*), „Partielle“ (*Teilweise*), „Impossible sur ce
système“ (*Auf diesem System nicht möglich*), „Échec“ (*Fehlgeschlagen*) oder „Non tentée (moteur
web)“ (*Nicht versucht (Web-Engine)*). Das Sperren des Speichers ist nur unter Linux möglich und
nur, wenn das System es erlaubt (zum Beispiel `LimitMEMLOCK=infinity` für den Dienst): siehe
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).

## Registerkarte Données { #onglet-donnees }

| Karte | Was sie tut | Seite |
| --- | --- | --- |
| Importer (*Importieren*) | **Importer un fichier CSV…** (*CSV-Datei importieren …*), **Importer depuis KeePass (KDBX)…** (*Aus KeePass importieren (KDBX) …*), **Importer un export de casier…** (*Schließfach-Export importieren …*); alles landet im persönlichen Schließfach, außer dem Schließfach-Export, der ein neues Schließfach erstellt | [Importieren](importer.md) |
| Export chiffré d'un casier (*Verschlüsselter Export eines Schließfachs*) | „Casier“ (*Schließfach*), dann „Phrase de passe tirée par Hirzla (huit mots, recommandé)“ (*Von Hirzla erzeugte Passphrase (acht Wörter, empfohlen)*; Standard) oder „Mot de passe choisi“ (*Selbst gewähltes Passwort*; mindestens 16 Zeichen), und **Exporter…** (*Exportieren …*) | [Schließfach exportieren](exporter-un-casier.md) |
| Supprimer ce coffre (*Diesen Tresor löschen*) | **Supprimer ce coffre…** löscht den angezeigten Tresor nach zwei Bestätigungen von diesem Rechner | [Tresor löschen](supprimer-un-coffre.md) |

## Server-Ansicht { #vue-serveur }

Im Server-Modus befinden sich die Verbindungseinstellungen unter **Serveur**, nicht unter
**Réglages**:

| Einstellung | Auswahl | Standard | Gespeichert |
| --- | --- | --- | --- |
| Synchronisation automatique (*Automatische Synchronisierung*) | Désactivée (*Deaktiviert*), Toutes les minutes (*Jede Minute*), Toutes les 5 minutes (*Alle 5 Minuten*), Toutes les 15 minutes (*Alle 15 Minuten*), Toutes les heures (*Stündlich*) | Alle 5 Minuten | Im Fenster, auf diesem Rechner |
| Nom affiché (*Anzeigename*; Karte Votre identité, *Ihre Identität*) | Freier Text, **Enregistrer le nom** (*Namen speichern*) | Keiner | Signiert und im Verzeichnis des Servers eingetragen |

Der Kern verbindet sich nur während einer Synchronisierung oder einer Teilen-Aktion mit dem
Server, und nur mit dem angebundenen Server. Die Schaltfläche **Synchroniser** (*Synchronisieren*)
oben im Fenster startet jederzeit eine Synchronisierung. Siehe
[Einem Server beitreten](../equipe/index.md).

## Einstellungen der Erweiterung { #reglages-de-lextension }

Das Fenster der Erweiterung hat eigene Einstellungen: **Clés d'accès** (*Passkeys*; standardmäßig
deaktiviert) und den Generator (Länge 20, Symbole aktiviert). Siehe [Passkeys](cles-d-acces.md)
und [Im Browser ausfüllen und speichern](navigateur.md).
