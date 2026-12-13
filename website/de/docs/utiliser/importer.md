---
title: Aus KeePass oder einer CSV-Datei importieren
description: "Von KeePass, KeePassXC, Bitwarden, Firefox oder Chrome zu Hirzla wechseln: Import einer KDBX-Datenbank oder CSV-Datei, erkannte Spalten, übernommene Daten."
---

# Aus KeePass oder einer CSV-Datei importieren

Hirzla importiert eine KeePass-Datenbank (KDBX 3.1 oder 4) oder eine CSV-Datei, die aus einem
anderen Passwort-Manager oder einem Browser exportiert wurde. Der Import erfolgt unter **Réglages
› Données › Importer** (*Einstellungen › Daten › Importieren*). Jeder Eintrag wird vom Kern in
Ihrem **persönlichen Schließfach** erstellt; nichts verlässt Ihren Rechner.

![Karte Importer der Einstellungen und Importdialog für eine KeePass-KDBX-Datenbank](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte Importer der Einstellungen und Importdialog für eine KeePass-KDBX-Datenbank](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Quelle | Anwendung | Befehlszeile |
| --- | --- | --- |
| KeePass-KDBX-Datenbank | Ja | Ja: `hirzla import-kdbx` |
| CSV-Datei | Ja | Nein |
| Verschlüsselter Export eines Hirzla-Schließfachs | Ja | Ja: `hirzla casier importer` (siehe [Schließfach exportieren](exporter-un-casier.md)) |

## Aus KeePass oder KeePassXC (KDBX) { #depuis-keepass-ou-keepassxc-kdbx }

Das ist der bevorzugte Weg: Die Datenbank bleibt verschlüsselt, bis sie den Kern erreicht, der sie
selbst liest und entschlüsselt. Keine Klartextdatei landet auf der Festplatte.

1. Klicken Sie auf **Importer depuis KeePass (KDBX)…** (*Aus KeePass importieren (KDBX) …*).
2. Klicken Sie auf **Choisir la base…** (*Datenbank auswählen …*) und wählen Sie die Datei
   `.kdbx`.
3. Geben Sie das **Mot de passe de la base KeePass** (*Passwort der KeePass-Datenbank*) ein. Ist
   die Datenbank durch eine Schlüsseldatei geschützt, wählen Sie sie mit **Fichier clé…**
   (*Schlüsseldatei …*); lassen Sie das Passwort leer, wenn die Datenbank keines hat.
4. Klicken Sie auf **Importer** (*Importieren*). Ein Bericht nennt, was erstellt wurde und was
   nicht.

![Bericht eines KeePass-Imports: importierte Geheimnisse und nicht übernommene Elemente](/assets/captures/import-kdbx-compte-rendu-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bericht eines KeePass-Imports: importierte Geheimnisse und nicht übernommene Elemente](/assets/captures/import-kdbx-compte-rendu-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Akzeptierte Datenbanken { #bases-acceptees }

| | Unterstützt | Abgelehnt |
| --- | --- | --- |
| Formatversion | KDBX 3.0, 3.1, 4.0 und 4.1 (KeePass 2, KeePassXC) | KDBX 2 und älter (KeePass 1, `.kdb`) |
| Verschlüsselung | AES-256 oder ChaCha20 | Twofish |
| Schlüsselableitung | Argon2d, Argon2id oder AES-KDF | |
| Interner Datenstrom | Salsa20 (KDBX 3) oder ChaCha20 | ArcFour |
| Schutz | Passwort, Schlüsseldatei oder beides | |
| Schlüsseldatei | XML Version 1.0 und 2.0, Datei mit 32 Byte, 64 Hexadezimalzeichen oder jede andere Datei (über ihren SHA-256-Hash), wie bei KeePass | Eine unlesbare XML-Schlüsseldatei |
| Größe | Bis zu 64 MiB Dateigröße | Darüber |

!!! warning "Einschränkung"
    Eine wegen ihres Formats abgelehnte Datenbank zeigt noch eine alte Meldung an: „seules les
    bases KDBX 4 (Argon2d ou Argon2id, AES-256 ou ChaCha20) protégées par un mot de passe seul
    sont importées“ (*nur KDBX-4-Datenbanken (Argon2d oder Argon2id, AES-256 oder ChaCha20), die
    nur durch ein Passwort geschützt sind, werden importiert*). Diese Meldung ist falsch:
    KDBX-3.1-Datenbanken, AES-KDF und Schlüsseldateien werden akzeptiert. Die Ablehnung beruht
    auf einem anderen Punkt der obigen Tabelle, meist Twofish oder einer KDBX-2-Datenbank. Die
    nächste Version zeigt eine korrekte Meldung an.

### Was übernommen wird { #ce-qui-est-repris }

| KeePass-Element | In Hirzla |
| --- | --- |
| Titel, Benutzername, Passwort, Adresse, Notizen | Dieselben Felder |
| Gruppen | Ein Ordner des persönlichen Schließfachs an derselben Stelle |
| Tags | Schlagwörter |
| Benutzerdefinierte Felder | Benutzerdefinierte Felder, ausgeblendet, wenn sie es waren |
| Anhänge | Dateianhänge des Geheimnisses (höchstens 64 pro Eintrag, je höchstens 100 MiB) |
| Verweise zwischen Einträgen (`{REF:…@I:…}`) | Durch den referenzierten Wert ersetzt |
| TOTP von KeePassXC (`otp`), von KeePass 2 (`TimeOtp-*`) und von KeeTrayTOTP | TOTP des Geheimnisses |
| Ablaufdatum, Auto-Type von KeePass, HOTP, nicht umwandelbare TOTP (Steam, außerhalb der Grenzen) | Unverändert in Feldern aufbewahrt |
| Verlauf der Einträge, KeePass-Papierkorb | Nicht importiert, im Bericht gezählt |

!!! warning "Einschränkung"
    Importierte Dateianhänge werden im Tresor aufbewahrt, aber die Anwendung 2.2.0 kann sie noch
    nicht anzeigen oder auf der Festplatte speichern. Sie begleiten das Geheimnis in einem
    [Schließfach-Export](exporter-un-casier.md).

Auf der Befehlszeile:

```sh
hirzla import-kdbx ancienne-base.kdbx
hirzla import-kdbx ancienne-base.kdbx --fichier-cle ancienne-base.keyx
```

## Aus einer CSV-Datei { #depuis-un-fichier-csv }

Den CSV-Import gibt es nur in der Anwendung.

1. Exportieren Sie Ihre Passwörter aus Ihrem bisherigen Passwort-Manager oder Browser als CSV.
2. Klicken Sie unter **Réglages › Données › Importer** auf **Importer un fichier CSV…**
   (*CSV-Datei importieren …*) und wählen Sie die Datei.
3. Lesen Sie den Bericht und löschen Sie dann die CSV-Datei.

![Bericht eines CSV-Imports mit der Erinnerung, die Datei zu löschen](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bericht eines CSV-Imports mit der Erinnerung, die Datei zu löschen](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Hirzla richtet sich nicht nach der Ursprungssoftware: Es liest die Spaltennamen in der ersten
Zeile. Die CSV-Exporte von KeePass, KeePassXC, Bitwarden, Firefox und Chrome werden so erkannt,
ebenso jede Tabelle, deren erste Zeile die Spalten benennt. Die Anleitung
[Per CSV importieren](../guides/migrer-csv.md) beschreibt die Exporte der einzelnen Programme.

### Erkannte Spalten { #colonnes-reconnues }

Groß-/Kleinschreibung und Akzente in den Spaltennamen werden ignoriert; `_`, `-` und `'` gelten
als Leerzeichen (`login_uri` entspricht `login uri`). Eine Spalte mit unbekanntem Namen wird
ignoriert. Kommt ein Name zweimal vor, zählt die erste Spalte.

| Rolle | Erkannte Spaltennamen |
| --- | --- |
| Titel | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Benutzername | `username`, `user name`, `user`, `login`, `login_username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Passwort | `password`, `login_password`, `mot de passe`, `pass`, `passwd` |
| Webadresse | `url`, `uri`, `login_uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notizen | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Gruppe | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favorit | `favorite`, `favourite`, `favori`, `fav` (Werte `1`, `true`, `yes`, `oui`, `vrai`, `x`) |
| Typ | `type` (Wert `note`, `securenote` oder `secure note`: Die Zeile wird zu einer Notiz) |
| TOTP | `totp`, `login_totp`, `otp`, `otpauth` |

Die erste Zeile muss mindestens eine Spalte **Passwort** oder **Notizen** und mindestens eine
Spalte **Titel**, **Webadresse** oder **Benutzername** benennen. Andernfalls wird die Datei
abgelehnt („Colonnes non reconnues…“, *Spalten nicht erkannt …*).

### Wie jede Zeile angelegt wird { #comment-chaque-ligne-est-creee }

- Eine Zeile ohne Passwort und ohne Notizen wird ignoriert (als „sans mot de passe ni note“, *ohne
  Passwort und ohne Notiz*, gezählt).
- Eine Zeile, die nur Notizen enthält oder deren Typ `note` ist, wird zu einer **Notiz**. Die
  übrigen werden zu **Passwörtern**.
- Ohne Titel wird der Host der Adresse zum Titel, sonst der Benutzername, sonst „Sans titre“
  (*Ohne Titel*).
- Mehrere Adressen in einer Zelle, eine pro Zeile, werden zu mehreren Webadressen.
- Die **Gruppe** wird zu einem **Schlagwort** (ohne ihre oberste Ebene, „Root“, „Racine“ …),
  nicht zu einem Ordner. Um die Ordner einer KeePass-Datenbank zu behalten, verwenden Sie lieber
  den KDBX-Import.
- **TOTP**-Codes aus einer CSV-Datei werden **nicht** importiert: Der Bericht zählt sie. Fügen
  Sie sie danach bei jedem Geheimnis hinzu oder verwenden Sie den KDBX-Import.

### Dateiformat { #format-du-fichier }

| | |
| --- | --- |
| Kodierung | Nur UTF-8 (eine Datei in Latin-1 wird abgelehnt) |
| Trennzeichen | Komma, Semikolon oder Tabulator, automatisch erkannt |
| Anführungszeichen | Zellen in Anführungszeichen, auch über mehrere Zeilen |
| Grenzen | 32 MiB, 100 000 Zeilen, 64 Spalten, 1 MiB pro Zelle |

!!! warning "Löschen Sie die CSV-Datei sofort"
    Ein CSV-Export enthält alle Ihre Passwörter **im Klartext**. Löschen Sie ihn, sobald der
    Import abgeschlossen ist, und leeren Sie dann den Papierkorb des Systems. Auf einer SSD ist
    das physische Löschen nicht garantiert: Führen Sie den Export auf einem Datenträger durch,
    den Sie unter Kontrolle haben.

## Nach dem Import { #apres-limport }

- Prüfen Sie einige Einträge und erstellen Sie dann ein
  [Wiederherstellungskit](recouvrement.md), falls noch nicht geschehen.
- Wird dieselbe Datei zweimal importiert, entstehen Duplikate: Hirzla führt nichts zusammen.
- Behalten Sie Ihre alte Datenbank einige Tage, bis die Migration bestätigt ist, und löschen Sie
  sie dann.
- Um Schritt für Schritt von KeePass zu Hirzla zu wechseln, lesen Sie die Anleitung
  [Von KeePass zu Hirzla wechseln](../guides/quitter-keepass.md).
