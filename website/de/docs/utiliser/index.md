---
title: Erste Schritte mit Hirzla
description: "Ihren Hirzla-Passwort-Tresor in zwei Schritten einrichten, Passwörter übernehmen, Wiederherstellungskit erstellen und das Fenster kennenlernen."
---

# Erste Schritte

Beim ersten Start erstellt Hirzla Ihren Tresor in zwei Schritten: Master-Passwort wählen, dann Ihre
Passwörter übernehmen. Sie erhalten einen lokalen Tresor im Self-Modus, verschlüsselt auf Ihrem
Rechner, der ohne Server und offline funktioniert. Diese Seite beschreibt die Desktop-Anwendung in
Version 2.6.0.

Hirzla muss zuerst [installiert](../installer/index.md) sein. Beim Start zeigt die Anwendung
„Verbindung zum Kern…“, solange der Kern startet, der einzige Prozess, der die Schlüssel hält.
Antwortet der Kern nicht, bietet ein Bildschirm **Erneut versuchen** an.

## Loslegen { #commencer }

Der Bildschirm „Nur ein Passwort zu merken“ bietet zwei Schaltflächen:

- **Meinen Tresor erstellen** für einen neuen Tresor;
- **Ich habe schon einen Tresor**, wenn Ihre Geheimnisse schon auf einem anderen Gerät in Hirzla
  liegen. Wählen Sie, woher sie kommen: „Er ist mit einem Hirzla-Server verbunden“ (siehe [Einem
  Server beitreten](../equipe/index.md)) oder „Ich habe die Exportdatei eines Schließfachs“ (siehe
  [Schließfach exportieren](exporter-un-casier.md)). Danach erstellen Sie den Tresor dieses
  Rechners und übernehmen Ihre Geheimnisse.

![Bildschirm „Nur ein Passwort zu merken“ mit den Schaltflächen Meinen Tresor erstellen und Ich habe schon einen Tresor](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Bildschirm „Nur ein Passwort zu merken“ mit den Schaltflächen Meinen Tresor erstellen und Ich habe schon einen Tresor](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Schritt 1: Master-Passwort wählen { #etape-1-choisir-le-mot-de-passe-maitre }

1. Geben Sie Ihr Master-Passwort in „Master-Passwort“ ein. Hirzla zeigt, wie viele Zeichen fehlen,
   und ab 12 Zeichen „Lang genug“.
2. Geben Sie es unter „Bestätigung“ noch einmal ein: „Beide Eingaben stimmen überein“ erscheint.
3. Klicken Sie auf **Tresor erstellen**. Dabei wird die Verschlüsselung auf diesen Rechner
   abgestimmt, das dauert einige Sekunden.

![Schritt 1 von 2: Bildschirm „Wählen Sie Ihr Master-Passwort“](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Schritt 1 von 2: Bildschirm „Wählen Sie Ihr Master-Passwort“](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

!!! warning "Das Master-Passwort lässt sich nicht wiederherstellen"
    Es wird nirgends gespeichert, und niemand kann es zurücksetzen, auch nicht der Herausgeber.
    Ohne das Passwort öffnet nur ein Wiederherstellungskit den Tresor. Eine Passphrase aus mehreren
    Wörtern ist leichter zu merken und schwerer zu erraten: siehe [Ein Master-Passwort
    wählen](../guides/mot-de-passe-maitre.md).

## Schritt 2: Passwörter übernehmen { #etape-2-reprendre-vos-mots-de-passe }

Der Tresor ist erstellt und entsperrt. Der Bildschirm „Übernehmen Sie Ihre Passwörter“ fragt, woher
Ihre Passwörter kommen: Chrome, Firefox, Bitwarden, KeePass oder KeePassXC oder eine andere
CSV-Datei. Die Datei wird auf diesem Rechner gelesen, nichts wird gesendet. Siehe
[Importieren](importer.md).

Um das später zu tun, klicken Sie auf **Mit einem leeren Tresor beginnen**.

![Schritt 2 von 2: Bildschirm „Übernehmen Sie Ihre Passwörter“ mit der Liste der Quellen](/assets/captures/parcours-reprendre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Schritt 2 von 2: Bildschirm „Übernehmen Sie Ihre Passwörter“ mit der Liste der Quellen](/assets/captures/parcours-reprendre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Wiederherstellungskit erstellen { #creer-le-kit-de-recouvrement }

Solange es nicht erstellt ist, bleibt **Wiederherstellungskit** in der Seitenleiste. Wenn Sie Ihr
Master-Passwort vergessen, öffnet nur dieses Kit Ihren Tresor wieder.

1. Öffnen Sie **Wiederherstellungskit** und klicken Sie auf **Kit erstellen**.
2. Wählen Sie den Ordner für die Anteile. Hirzla schreibt drei Dateien `.hirzla-part` hinein; zwei
   genügen, um den Tresor wieder zu öffnen.
3. Übergeben Sie jeden Anteil einer anderen Vertrauensperson und löschen Sie danach die Dateien aus
   dem Ordner. Ein einzelner Anteil verrät nichts.
4. Klicken Sie auf **Fertig**.

Über den Link **Andere Anzahl von Anteilen wählen** erstellen Sie mehr oder weniger Anteile. Siehe
[Wiederherstellungskit und Master-Passwort](recouvrement.md).

![Seite des Wiederherstellungskits vor dem Erstellen](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Seite des Wiederherstellungskits vor dem Erstellen](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }
![Kit erstellt: 2 von 3 Anteilen öffnen den Tresor wieder, mit der Liste der drei Dateien](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Kit erstellt: 2 von 3 Anteilen öffnen den Tresor wieder, mit der Liste der drei Dateien](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Das Hirzla-Fenster { #la-fenetre-de-hirzla }

Der Tresor öffnet sich mit **Alle Geheimnisse**, der Cursor steht in der Suche: Tippen Sie einige
Buchstaben und dann ++enter++, um das Passwort zu kopieren.

![Entsperrter Tresor: Seitenleiste, Liste aller Geheimnisse und Detailansicht des gewählten Geheimnisses](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Entsperrter Tresor: Seitenleiste, Liste aller Geheimnisse und Detailansicht des gewählten Geheimnisses](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Das Fenster besteht aus vier Teilen:

- **links** die Seitenleiste: **Alle Geheimnisse**, **Favoriten**, Ihre Schließfächer und deren
  Ordner, dann **Generator**, **Papierkorb** und **Einstellungen**. Unten stehen Name und Zustand
  des Tresors sowie **Sperren**;
- **oben** die Suche „Alle Geheimnisse durchsuchen“ und die Schaltfläche **Hinzufügen**;
- **in der Mitte** die Liste des gewählten Orts;
- **rechts** die Detailansicht des gewählten Geheimnisses mit einer einzigen Hauptschaltfläche.

### Liste der ersten Schritte { #bien-demarrer }

**Erste Schritte** in der Seitenleiste zeigt, was noch zu tun ist:

| Schritt | Aktion | Wann er erscheint |
| --- | --- | --- |
| Schnelles Öffnen | **Einrichten** | Wenn Windows Hello, Touch ID oder ein FIDO2-Schlüssel auf diesem Rechner möglich ist |
| Ihre ersten Geheimnisse | **Importieren** | Wenn der Tresor leer ist |
| Ihre Organisation | **Beitreten** | Wenn der Tresor mit keinem Server verbunden ist |

Ein erledigter Schritt verschwindet aus der Liste. **„Erste Schritte“ ausblenden** entfernt den
Eintrag; diese Wahl wird auf diesem Rechner gespeichert.

## Ihr erster Eintrag { #votre-premiere-entree }

1. Klicken Sie auf **Hinzufügen › Passwort** (oder drücken Sie ++ctrl+n++).
2. Geben Sie **Titel** und **Benutzername** ein. Hirzla hat bereits ein Passwort erzeugt; tippen
   Sie Ihr eigenes, wenn das Konto schon besteht.
3. Geben Sie unter „Webadressen (eine pro Zeile)“ die Adresse der Website ein: Die
   Browsererweiterung schlägt diesen Benutzernamen nur auf genau dieser Website vor.
4. Klicken Sie auf **Speichern**.

Die Schaltfläche **Passwort kopieren** in der Detailansicht kopiert es; die Zwischenablage wird
standardmäßig nach 30 Sekunden geleert. Einzelheiten unter [Geheimnisse verwalten](secrets.md).

## Sperren einstellen { #regler-le-verrouillage }

Der Tresor sperrt sich von selbst nach 5 Minuten Inaktivität, wenn der Rechner in den Ruhezustand
wechselt und wenn Ihre Sitzung gesperrt wird. Die Schaltfläche **Sperren** (oder ++ctrl+l++)
sperrt ihn jederzeit. Um diese Werte zu ändern oder den Tresor mit Windows Hello, Touch ID oder
einem FIDO2-Schlüssel zu entsperren: siehe [Sperren und entsperren](deverrouillage.md).

## Wo liegt der Tresor? { #ou-est-le-coffre }

Der Tresor ist eine verschlüsselte Datei:

| System | Speicherort des ersten Tresors |
| --- | --- |
| Windows | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.local/share/hirzla/coffre.hirzla` (oder `$XDG_DATA_HOME/hirzla/`) |

Sichern Sie ihn wie jede andere Datei: Ohne das Master-Passwort oder das Wiederherstellungskit
ist er unbrauchbar. Wie Sie mehrere Tresore auf einem Rechner führen, lesen Sie unter
[Mehrere Tresore](plusieurs-coffres.md).

## Wie geht es weiter? { #ensuite }

- [Browsererweiterung installieren](../installer/extension.md), dann
  [im Browser ausfüllen und speichern](navigateur.md)
- [Aus einem anderen Passwort-Manager importieren](importer.md)
- [Dem Server Ihrer Organisation beitreten](../equipe/index.md)
- [Die Befehlszeile verwenden](../cli/index.md)
