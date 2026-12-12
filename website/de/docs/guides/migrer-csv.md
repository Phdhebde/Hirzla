---
title: Aus einem Browser oder Passwort-Manager importieren (CSV)
description: "Passwörter per CSV aus Chrome, Firefox, Bitwarden oder 1Password in Hirzla importieren: erkannte Spalten, Import, Löschen der Datei."
---

# Aus einem Browser oder Passwort-Manager importieren (CSV)

Um von einem Browser (Chrome, Edge, Firefox…) oder einem anderen Passwort-Manager (Bitwarden,
1Password…) zu Hirzla zu wechseln, exportieren Sie Ihre Zugangsdaten in eine CSV-Datei,
importieren diese Datei in die Desktop-Anwendung (Réglages › Données ›
**Importer un fichier CSV…** (*Einstellungen › Daten › CSV-Datei importieren…*)) und löschen
dann die CSV-Datei, die Ihre Passwörter im Klartext enthält. Diese Seite beschreibt jeden Schritt
und die Spalten, die Hirzla tatsächlich erkennt.

Sie kommen von KeePass oder KeePassXC? Importieren Sie stattdessen direkt die Datenbank `.kdbx`,
ohne Klartextdatei: siehe [Von KeePass zu Hirzla wechseln](quitter-keepass.md).

## Bevor Sie beginnen { #avant-de-commencer }

- Legen Sie zuerst Ihren Hirzla-Tresor an ([Erste Schritte](../utiliser/index.md)).
- Sehen Sie für die exportierte Datei einen lokalen Ordner vor, der nicht mit einer Cloud
  synchronisiert wird (OneDrive, iCloud Drive, Dropbox…): Die CSV-Datei würde sonst im Klartext
  dorthin kopiert.
- Der CSV-Import erfolgt nur in der **Desktop-Anwendung**: Die Kommandozeile `hirzla` hat keinen
  Befehl für den CSV-Import.

## 1. Ihre Zugangsdaten exportieren { #1-exporter-vos-identifiants }

Die folgenden Menüs sind die der jeweiligen Programme: Sie können sich von Version zu Version
ändern. Wählen Sie immer das unverschlüsselte Format **CSV**.

=== "Chrome, Edge, Brave"

    Öffnen Sie den Passwortmanager des Browsers (in Chrome:
    `chrome://password-manager/settings`) und dann die Aktion zum Exportieren der Passwörter. Der
    Browser fragt das Passwort Ihrer Sitzung ab und speichert eine `.csv`-Datei.

=== "Firefox"

    Öffnen Sie `about:logins`, dann das Menü der Seite und die Aktion zum Exportieren der
    Zugangsdaten. Firefox schreibt eine `.csv`-Datei.

=== "Bitwarden"

    Verwenden Sie im Web-Tresor oder in der Desktop-App den Tresorexport und wählen Sie das
    Format `.csv` (nicht `.json`, nicht das verschlüsselte Format).

=== "Anderer Passwort-Manager oder Tabellenkalkulation"

    Exportieren Sie im CSV-Format. Öffnen Sie die Datei anschließend in einem Texteditor, um zu
    prüfen, dass die **erste Zeile** die Spalten benennt (siehe Tabelle weiter unten). Mit einer
    Tabellenkalkulation können Sie vor dem Import auch eine Spalte umbenennen; speichern Sie dann
    als CSV UTF-8.

## 2. In Hirzla importieren { #2-importer-dans-hirzla }

1. Entsperren Sie Ihren Tresor in der Desktop-Anwendung.
2. Gehen Sie zu Réglages › Données. Klicken Sie in der Karte **Importer** (*Importieren*) auf
   **Importer un fichier CSV…**.
3. Wählen Sie die exportierte Datei aus.
4. Lesen Sie den Bericht: Anzahl der importierten Geheimnisse, ignorierte oder abgelehnte Zeilen,
   nicht importierte TOTP-Codes und den Hinweis „Pensez à supprimer le fichier CSV : il contient
   vos mots de passe en clair.“ (*Denken Sie daran, die CSV-Datei zu löschen: Sie enthält Ihre
   Passwörter im Klartext.*).

![Karte „Importer“ der Einstellungen, mit dem Bericht eines CSV-Imports](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte „Importer“ der Einstellungen, mit dem Bericht eines CSV-Imports](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Jede Zeile wird zu einem Geheimnis, das der Kern in Ihrem **persönlichen Schließfach** anlegt.
Die Datei wird auf Ihrem Rechner gelesen, und nichts wird anderswohin gesendet.

## Erkannte Spalten { #colonnes-reconnues }

Hirzla erkennt eine Spalte an ihrer **Überschrift** in der ersten Zeile der Datei. Groß- und
Kleinschreibung sowie Akzente werden ignoriert, und `_`, `-` oder ein Apostroph gelten als
Leerzeichen: `login_uri`, `Login URI` und `login uri` sind gleichwertig. Eine Spalte, deren
Überschrift nicht in dieser Tabelle steht, wird ignoriert.

| Was aus der Spalte wird | Erkannte Überschriften |
| --- | --- |
| Titel | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Benutzername | `username`, `user name`, `user`, `login`, `login username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Passwort | `password`, `login password`, `mot de passe`, `pass`, `passwd` |
| Webadresse | `url`, `uri`, `login uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notizen | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Schlagwort (aus einer Gruppe) | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favorit | `favorite`, `favourite`, `favori`, `fav` |
| Typ | `type` |
| TOTP-Code (nicht importiert) | `totp`, `login totp`, `otp`, `otpauth` |

Auslegungsregeln:

- **Pflichtspalten.** Die erste Zeile muss mindestens eine Passwort- oder Notizspalte benennen
  **und** mindestens eine Titel-, Adress- oder Benutzernamenspalte. Andernfalls wird die Datei
  abgelehnt.
- **Fehlender Titel.** Hirzla nimmt den Hostnamen der Adresse, dann den Benutzernamen, dann
  „Sans titre“ (*Ohne Titel*). Das betrifft die Exporte von Firefox, die keine Titelspalte
  haben.
- **Mehrere Adressen** in einer Zelle, eine pro Zeile, ergeben mehrere Webadressen.
- **Gruppe oder Ordner.** Der Wert wird zu einem **Schlagwort**, nicht zu einem Hirzla-Ordner. Eine
  oberste Ebene namens „Root“, „Racine“, „KeePass“, „Database“ oder „Base de données“ wird
  entfernt (`Root/Internet/Forums` ergibt das Schlagwort `Internet/Forums`).
- **Favorit.** `1`, `true`, `yes`, `oui`, `vrai` oder `x` markieren das Geheimnis als Favorit.
- **Typ.** `note`, `securenote` oder `secure note` legen eine **Note** (*Notiz*) an. Eine Zeile
  ohne Benutzername und Passwort, aber mit Notizen wird ebenfalls zu einer Notiz. Eine Notiz
  behält nur ihren Titel und ihre Notizen.
- **Leere Zeile.** Eine Zeile ohne Passwort und ohne Notiz wird ignoriert und gezählt.
- **Die erste Spalte gewinnt.** Wenn zwei Spalten dieselbe Rolle haben, wird nur die erste
  gelesen.

!!! warning "Einschränkung"
    Die TOTP-Codes einer CSV-Datei **werden nicht importiert**: Der Bericht meldet „N code(s)
    TOTP non importé(s)“ (*N TOTP-Code(s) nicht importiert*). Fügen Sie sie anschließend von Hand
    hinzu, indem Sie das Geheimnis bearbeiten (Feld **Double authentification (TOTP)**
    (*Zwei-Faktor-Authentifizierung (TOTP)*)). Benutzerdefinierte Felder, Anhänge, die
    ursprünglichen Schlagwörter (Spalte `tags`) und der Verlauf werden über CSV ebenfalls nicht
    übernommen.

### Beispiele für Exporte { #exemples-dexports }

| Quelle | Typische Überschriften | Was Hirzla liest |
| --- | --- | --- |
| Chrome und Ableger | `name`, `url`, `username`, `password` und je nach Version `note` | alles |
| Firefox | `url`, `username`, `password`, dann technische Spalten | Adresse, Benutzername, Passwort; Titel aus der Adresse abgeleitet |
| Bitwarden | `folder`, `favorite`, `type`, `name`, `notes`, `fields`, `reprompt`, `login_uri`, `login_username`, `login_password`, `login_totp` | alles außer `fields`, `reprompt` und dem TOTP |
| KeePassXC | `Group`, `Title`, `Username`, `Password`, `URL`, `Notes`, `TOTP`, … | alles außer dem TOTP; die Gruppe wird zu einem Schlagwort |

Vergleichen Sie bei einem anderen Passwort-Manager die erste Zeile Ihrer Datei mit der Tabelle
der erkannten Spalten. Weicht eine Überschrift ab (zum Beispiel `Web Address`), benennen Sie sie
vor dem Import in einem Texteditor um.

### Dateiformat { #format-du-fichier }

| Punkt | Anforderung |
| --- | --- |
| Kodierung | UTF-8 (mit oder ohne Byte-Order-Mark) |
| Trennzeichen | Komma, Semikolon oder Tabulator, anhand der ersten Zeile erkannt |
| Anführungszeichen | Zellen in Anführungszeichen erlaubt, mit `""` für ein Anführungszeichen |
| Größe | höchstens 32 MiB, 100 000 Zeilen, 64 Spalten, 1 MiB pro Zelle |

Mögliche Ablehnungsmeldungen: „Fichier refusé : il n'est pas encodé en UTF-8.“ (*Datei
abgelehnt: Sie ist nicht UTF-8-kodiert.*), „Fichier refusé : un guillemet ouvert n'est jamais
fermé.“ (*Datei abgelehnt: Ein geöffnetes Anführungszeichen wird nie geschlossen.*), „Colonnes
non reconnues : la première ligne doit nommer au moins une colonne « mot de passe » (password)
ou « notes ».“ (*Spalten nicht erkannt: Die erste Zeile muss mindestens eine Spalte
„mot de passe“ (password) oder „notes“ benennen.*). Die Zeilen, die der Kern ablehnt (zu langer
oder nicht erlaubter Wert), werden mit ihrer Nummer aufgeführt; die übrigen werden importiert.

## 3. Die CSV-Datei löschen { #3-supprimer-le-fichier-csv }

Die CSV-Datei enthält alle Ihre Passwörter **im Klartext**. Löschen Sie sie, sobald Sie den
Import überprüft haben:

1. Löschen Sie die Datei und leeren Sie dann den Papierkorb des Systems.
2. Löschen Sie auch jede Kopie: Downloads des Browsers, E-Mail-Anhang, USB-Stick,
   synchronisierter Ordner.
3. Wenn die Datei über einen synchronisierten Ordner gelaufen ist, löschen Sie sie auch aus dem
   Papierkorb des Onlinedienstes.

!!! warning "Einschränkung"
    Auf einer SSD oder einem Journaling-Dateisystem garantiert das Löschen einer Datei nicht das
    physische Löschen ihres Inhalts. Wenn die CSV-Datei auf einem unverschlüsselten Datenträger
    oder in einer Cloud lag, betrachten Sie die betroffenen Passwörter als offengelegt und ändern
    Sie die wichtigsten.

## 4. Nach dem Import { #4-apres-limport }

1. Prüfen Sie einige Geheimnisse: Benutzername, Passwort, Adresse.
2. Fügen Sie die TOTP-Codes hinzu, die nicht importiert wurden.
3. Ordnen Sie Ihre Geheimnisse bei Bedarf in [Ordner](../utiliser/casiers-et-dossiers.md) ein.
4. Installieren Sie die [Browsererweiterung](../installer/extension.md). Deaktivieren Sie danach
   den integrierten Passwortmanager des Browsers, um doppelte Ausfüllvorschläge zu vermeiden, und
   löschen Sie die dort gespeicherten Passwörter, wenn Sie sie nicht mehr brauchen.
5. Erstellen Sie Ihr [Wiederherstellungskit](../utiliser/recouvrement.md), falls noch nicht
   geschehen.

## Siehe auch { #voir-aussi }

- [Geheimnisse importieren](../utiliser/importer.md)
- [Ein Master-Passwort wählen](mot-de-passe-maitre.md)
