---
title: Geheimnisse, TOTP und Generator per Kommandozeile
description: "Passwörter im Tresor mit hirzla verwalten: lesen, anlegen, erzeugen, TOTP-Codes, SSH- und RDP-Verbindungen, Ordner, KeePass-Import, verschlüsselter Export."
---

# Geheimnisse, TOTP, Verbindungen, Generator, Ordner und Import

Diese Seite beschreibt die `hirzla`-Befehle, die die Geheimnisse des Tresors lesen und schreiben:
Passwörter, TOTP-Codes, SSH- und RDP-Verbindungen, SSH-Schlüssel, Generator, Ordner,
KeePass-Import und verschlüsselter Export eines Schließfachs. Der Tresor muss entsperrt sein
(`hirzla unlock`), außer für `gen`, das den Kern selbst startet. Zur Zwischenablage und zur
Verwendung in Skripten siehe [Einstieg](index.md).

## Ein Geheimnis angeben { #designer-un-secret }

| Form | Bedeutung |
| --- | --- |
| `NOM` | Exakter Titel des Geheimnisses, ohne Beachtung der Groß- und Kleinschreibung, unter den aktiven Geheimnissen (ohne Papierkorb). Tragen mehrere Geheimnisse diesen Titel, listet die CLI sie auf der Fehlerausgabe auf und bittet um Präzisierung mit `--id`. |
| `--id ID` | Anfang der von `ls` angezeigten Kennung (mindestens 4 Hexadezimalziffern). Papierkorb eingeschlossen. |

Felder (`--champ`): `titre`, `identifiant`, `mot-de-passe`, `notes` (auch `title`,
`username`, `password`, `note`).

`CASIER` (Option `--casier`): Name eines Schließfachs (`Personnel` für Ihr persönliches
Schließfach) oder Anfang seiner Kennung, mindestens 4 Hexadezimalziffern.

## Geheimnisse lesen und schreiben { #lire-et-ecrire-des-secrets }

### `ls` { #ls }

Listet die Geheimnisse auf, ohne ihren Wert.

```text
hirzla ls [RECHERCHE] [--corbeille] [--casier CASIER]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `RECHERCHE` | Text | keiner | Behält nur die passenden Geheimnisse. |
| `--corbeille` | keiner | nicht gesetzt | Schließt die Geheimnisse im Papierkorb ein. |
| `--casier` | Schließfach | alle | Listet nur dieses Schließfach auf (Name oder Anfang der Kennung). Seit 2.6.0. |

Jede Zeile zeigt die Kennung (8 Hexadezimalziffern), den Typ, den Titel und den Benutzernamen.

```sh
hirzla ls messagerie
```

### `get` { #get }

Liefert einen Wert: auf die Standardausgabe, wenn sie kein Terminal ist, sonst in die
Zwischenablage, die nach der eingestellten Frist geleert wird.

```text
hirzla get NOM | --id ID [--champ CHAMP] [--stdout]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--champ` | Feld | `mot-de-passe` (`notes` bei einer Notiz) | Zu lieferndes Feld. |
| `--id` | Kennung | keine | Gibt das Geheimnis über seine Kennung statt über den Titel an. |
| `--stdout` | keiner | nicht gesetzt | Schreibt den Wert auch in einem Terminal auf die Standardausgabe. |

```sh
hirzla get Messagerie --champ identifiant
```

### `set` { #set }

Legt das Geheimnis NOM an oder ändert das aktive Geheimnis mit demselben Titel. Der Wert wird am
Terminal zweimal abgefragt oder aus der ersten Zeile der Standardeingabe gelesen.

```text
hirzla set NOM [--identifiant U] [--url URL]… [--tag T]… [--note] [--generer [LONGUEUR]]
               [--casier CASIER] [--retirer-url URL]… [--retirer-tag T]…
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--identifiant` | Text | keiner | Benutzername. |
| `--url` | Adresse, wiederholbar | keine | Fügt eine Adresse hinzu. |
| `--tag` | Text, wiederholbar | keine | Fügt ein Schlagwort hinzu. |
| `--note` | keiner | nicht gesetzt | Legt eine sichere Notiz an. Ohne Terminal wird die gesamte Standardeingabe gelesen (höchstens 1 MiB). |
| `--generer` | optionale Länge | 24 | Erzeugt den Wert, statt ihn abzufragen, mit allen Zeichenklassen. Verwendet weder die Modi noch die Profile von `gen`. |
| `--casier` | Schließfach | persönliches Schließfach | Schließfach, in dem das Geheimnis angelegt wird. Beschränkt auch die Suche nach einem vorhandenen Geheimnis auf dieses Schließfach. |
| `--retirer-url` | Adresse, wiederholbar | keine | Vorhandenes Geheimnis: entfernt eine Adresse. Seit 1.2.0. |
| `--retirer-tag` | Text, wiederholbar | keine | Vorhandenes Geheimnis: entfernt ein Schlagwort. Seit 1.2.0. |

Geben Sie bei einem vorhandenen Geheimnis nur Adressen oder Schlagwörter an (ohne
`--identifiant` und ohne `--generer`), wird der Wert nicht erneut abgefragt.

Antwort: „Geheimnis erstellt.“, „Geheimnis geändert.“
oder „Nichts zu ändern.“

```sh
hirzla set Messagerie --identifiant moi@exemple.fr --url https://mail.exemple.fr --generer 32
```

Für einen Wert, der mit einem Modus oder Profil gezogen wird, verwenden Sie `gen`:

```sh
hirzla gen --mode phrase 7 | hirzla set "Wi-Fi bureau"
```

### `rm` { #rm }

Verschiebt ein Geheimnis in den Papierkorb oder löscht es endgültig.

```text
hirzla rm NOM | --id ID [--purger]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--purger` | keiner | nicht gesetzt | Endgültige Löschung, ohne Umweg über den Papierkorb. |
| `--id` | Kennung | keine | Gibt das Geheimnis über seine Kennung an. |

```sh
hirzla rm "Ancien compte"
```

### `restore` { #restore }

Holt ein Geheimnis aus dem Papierkorb zurück oder stellt eine frühere Version wieder her (die zu
einer neuen Version wird).

```text
hirzla restore NOM | --id ID [--version N]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--version` | Nummer, ab 1 | keine | Stellt die von `history` angezeigte Version N wieder her. |
| `--id` | Kennung | keine | Gibt das Geheimnis über seine Kennung an (nützlich für ein Geheimnis im Papierkorb). |

```sh
hirzla restore --id 3f9a
```

### `history` { #history }

Zeigt die Versionen eines Geheimnisses an, die neueste zuerst: Nummer, Datum (UTC), Titel,
Zustand und geänderte Felder. Mit `--version` und `--champ` liefert es ein Feld einer Version,
wie `get`.

```text
hirzla history NOM | --id ID [--version N --champ CHAMP] [--stdout]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--version` | Nummer | keine | Zu lesende Version. Gehört zu `--champ`. |
| `--champ` | Feld | keines | Zu lieferndes Feld. Gehört zu `--version`. |
| `--stdout` | keiner | nicht gesetzt | Schreibt den Wert auch in einem Terminal auf die Standardausgabe. |

```sh
hirzla history Messagerie --version 2 --champ mot-de-passe --stdout
```

## Generator { #generateur }

### `gen` { #gen }

Erzeugt ein Passwort und liefert es wie `get`. Die Entropie wird auf die Fehlerausgabe
geschrieben: „Entropie : X bits (Y face à une recherche quantique).“ (*Entropie: X Bit (Y
gegenüber einer Quantensuche).*) `gen` startet den Kern bei Bedarf und speichert nichts im
Tresor. Siehe auch [Generator](../utiliser/generateur.md).

```text
hirzla gen [TAILLE] [--mode MODE] [options du mode] [--stdout]
hirzla gen --profil PROFIL [--stdout]
```

| Modus (`--mode`) | TAILLE (Standard; Grenzen) | Zulässige Optionen |
| --- | --- | --- |
| `caracteres` (Standard) | Zeichen (24; 8 bis 256) | `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles`, `--min`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition`, `--lettre-en-tete` |
| `phrase` | Wörter (6; 3 bis 32) | `--separateur`, `--majuscule`, `--chiffres` |
| `prononcable` | Silben (9; 4 bis 128) | `--majuscule`, `--chiffres`, `--sans-ambigus` |
| `pin` | Ziffern (6; 4 bis 12) | `--sans-repetition`, `--sans-suite` |
| `modele` (implizit mit `--modele`) | ohne TAILLE | `--modele`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition` |

Eine Option, die für den gewählten Modus nicht gilt, wird abgelehnt.

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles` | keiner | alle Klassen | Entfernt eine Zeichenklasse. |
| `--min` | `MIN,MAJ,CHIFFRES,SYMBOLES` | 1 pro gewählter Klasse | Mindestanzahl jeder Klasse (jeweils höchstens 9). |
| `--symboles` | Liste | `!#$%&()*+,-./:;<=>?@[]^_{\|}~` | Zulässige Sonderzeichen. |
| `--exclure` | Liste | keine | Zeichen, die nie gezogen werden. |
| `--sans-ambigus` | keiner | nicht gesetzt | Schließt `0 O o 1 l I` aus. |
| `--memes-touches` | keiner | nicht gesetzt | Nur Buchstaben, die auf AZERTY und QWERTY mit denselben Tasten getippt werden (Ziffern und Sonderzeichen ausgeschlossen). |
| `--sans-repetition` | keiner | nicht gesetzt | Nie zweimal dasselbe Zeichen hintereinander. |
| `--lettre-en-tete` | keiner | nicht gesetzt | Beginnt mit einem Buchstaben. |
| `--sans-suite` | keiner | nicht gesetzt | Modus `pin`: keine drei auf- oder absteigend aufeinanderfolgenden Ziffern (`123`, `987`). |
| `--separateur` | ein ASCII-Zeichen, weder Buchstabe noch Ziffer | `-` | Modus `phrase`: Trennzeichen zwischen den Wörtern. |
| `--majuscule` | keiner | nicht gesetzt | Modus `phrase`: Großbuchstabe am Anfang jedes Wortes. Modus `prononcable`: erster Buchstabe groß. |
| `--chiffres` | 0 bis 4 | 0 | Modus `phrase`: eine N-stellige Zahl zwischen den Wörtern. Modus `prononcable`: ein letzter Block aus N Ziffern. |
| `--modele` | Muster | keine | `a` Kleinbuchstabe, `A` Großbuchstabe, `9` Ziffer, `#` Sonderzeichen, `*` beliebiges Zeichen; `\x` für ein wörtliches `x`; Satzzeichen und Leerzeichen werden übernommen, jeder andere Buchstabe oder jede andere Ziffer wird abgelehnt. Höchstens 256 Byte. |
| `--profil` | Profil | keines | Fertige Einstellungen (siehe unten). Schließt TAILLE, `--mode` und jede andere Option außer `--stdout` aus. |
| `--stdout` | keiner | nicht gesetzt | Schreibt den Wert auch in einem Terminal auf die Standardausgabe. |

Profile, alle im Zeichenmodus:

| Profil | Einstellungen | Angestrebte Entropie |
| --- | --- | --- |
| `defaut` | 24 Zeichen, 2 aus jeder Klasse, Sonderzeichen `!#$%&*+-=?@^_`, ohne mehrdeutige Zeichen, ohne Wiederholung, Buchstabe am Anfang | 128 Bit |
| `longue-duree` | 40 Zeichen, 1 aus jeder Klasse | 256 Bit |
| `site-capricieux` | 16 Zeichen, 1 aus jeder Klasse, Sonderzeichen `-_!`, ohne Wiederholung, Buchstabe am Anfang | 80 Bit |
| `wifi` | 20 Zeichen, ohne Sonderzeichen, ohne mehrdeutige Zeichen | 80 Bit |
| `compte-de-service` | 32 Zeichen, 1 aus jeder Klasse, Sonderzeichen `-_.+=^~`, ohne Wiederholung | 128 Bit |

```sh
hirzla gen --mode phrase 6 --separateur . --majuscule
hirzla gen --profil longue-duree --stdout
hirzla gen --modele 'Aaaa-9999-####'
```

Unmögliche Einstellungen (außerhalb der Grenzen oder widersprüchlich) werden abgelehnt:
„réglages refusés : hors bornes, contradictoires…“ (*Einstellungen abgelehnt: außerhalb der
Grenzen, widersprüchlich…*).

## TOTP-Codes (Zwei-Faktor-Authentifizierung) { #codes-totp-double-authentification }

### `totp` { #totp }

Seit 1.1.0. Liefert, ergänzt, entfernt oder erstellt einen TOTP-Code. Nur eine Aktion pro Befehl.
Siehe auch [TOTP-Codes](../utiliser/totp.md).

```text
hirzla totp NOM | --id ID [--suivant] [--stdout]
hirzla totp NOM | --id ID --definir
hirzla totp NOM | --id ID --retirer
hirzla totp NOM --creer [--identifiant U] [--casier CASIER] [--tag T]…
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| (keine Aktion) | | | Liefert den aktuellen Code, wie `get`. Die verbleibende Gültigkeitsdauer erscheint auf der Fehlerausgabe. |
| `--suivant` | keiner | nicht gesetzt | Liefert den Code des nächsten Zeitraums. |
| `--stdout` | keiner | nicht gesetzt | Schreibt den Code auch in einem Terminal auf die Standardausgabe. |
| `--definir` | keiner | nicht gesetzt | Fügt das TOTP eines Passworts oder eines TOTP-Codes hinzu oder ersetzt es. Die `otpauth://`-URI oder das Base32-Geheimnis wird ohne Echo abgefragt. |
| `--retirer` | keiner | nicht gesetzt | Entfernt das TOTP eines Geheimnisses. |
| `--creer` | keiner | nicht gesetzt | Legt ein Geheimnis vom Typ TOTP-Code namens NOM an (kein `--id`). Die URI oder das Geheimnis wird ohne Echo abgefragt. |
| `--identifiant`, `--casier`, `--tag` | siehe `set` | | Nur mit `--creer`. |

Abgelehnt werden: HOTP-URIs, Steam-Codes, ein zu kurzes Geheimnis sowie Codes außerhalb von 6 bis
8 Ziffern oder mit einem Zeitraum außerhalb von 15 bis 300 Sekunden.

```sh
hirzla totp Messagerie --definir
hirzla totp Messagerie
```

## SSH- und RDP-Verbindungen { #connexions-ssh-et-rdp }

Eine Verbindung speichert Host, Port, Benutzernamen, gegebenenfalls das Passwort, den
SSH-Schlüssel, die Sprunghosts und den erwarteten Host-Fingerabdruck. Die CLI startet die
Verbindung nicht: `connexion voir` zeigt den zu verwendenden `ssh`-Befehl an. Siehe
[SSH und RDP](../utiliser/connexions.md).

### `connexion ssh` und `connexion rdp` { #connexion-ssh-et-connexion-rdp }

```text
hirzla connexion ssh NOM --hote H [--port P] [--identifiant U] [--cle CLÉ] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
hirzla connexion rdp NOM --hote H [--port P] [--identifiant U] [--domaine D] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--hote` | Name oder Adresse | Pflicht | Zielhost. |
| `--port` | 1 bis 65535 | 22 (SSH), 3389 (RDP) | Port. |
| `--identifiant` | Text | keiner | Konto auf dem Host. |
| `--cle` | Titel | keiner | Nur SSH: Titel eines SSH-Schlüssels im Tresor (siehe `cle-ssh ajouter`). |
| `--domaine` | Text | keine | Nur RDP: Windows-Domäne. |
| `--rebond` | Titel | keiner | Titel einer SSH-Verbindung im Tresor, die als Sprunghost dient. |
| `--empreinte` | Text | keiner | Erwarteter Fingerabdruck des Host-Schlüssels. |
| `--mot-de-passe` | keiner | nicht gesetzt | Fragt das Passwort zweimal ab und speichert es. |
| `--casier` | Schließfach | persönliches Schließfach | Schließfach der Verbindung. |
| `--tag` | Text, wiederholbar | keine | Schlagwort. |

Antwort: „Verbindung erstellt (id).“

```sh
hirzla connexion ssh "Bastion" --hote bastion.exemple.fr --identifiant admin --cle "Clé admin"
hirzla connexion ssh "Base interne" --hote 10.0.4.12 --rebond "Bastion" --identifiant postgres
```

### `connexion voir` { #connexion-voir }

Zeigt den Eintrag einer Verbindung an, ohne Passwort und Notizen: Typ, Titel, Host und Port,
Domäne, Benutzername, ob ein Passwort vorhanden ist, SSH-Schlüssel und sein öffentlicher
Schlüssel, Kette der Sprunghosts (höchstens 8), Fingerabdruck, Schlagwörter und bei SSH die
Zeile `Commande : ssh [-p P] [-J …] identifiant@hôte`.

```text
hirzla connexion voir NOM | --id ID
```

```sh
hirzla connexion voir "Base interne"
```

### `connexion modifier` { #connexion-modifier }

```text
hirzla connexion modifier NOM | --id ID [options de création] [--titre T] [--effacer CHAMP]…
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| Optionen beim Anlegen | siehe oben | | Alle außer `--casier` und `--tag`. |
| `--titre` | Text | keiner | Neuer Titel. |
| `--effacer` | Feld, wiederholbar | keines | Leert ein Feld: `port`, `identifiant`, `domaine`, `mot-de-passe`, `cle`, `rebond`, `empreinte`, `notes`. |

Antwort: „Verbindung geändert.“

```sh
hirzla connexion modifier "Bastion" --port 2222 --effacer empreinte
```

### `cle-ssh ajouter` { #cle-ssh-ajouter }

Speichert einen vorhandenen privaten SSH-Schlüssel im OpenSSH-Format. Die Originaldatei wird
nicht verändert.

```text
hirzla cle-ssh ajouter NOM FICHIER [--publique FICHIER] [--identifiant U] [--phrase]
                       [--casier CASIER] [--tag T]…
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--publique` | Datei | `FICHIER.pub`, falls vorhanden | Zugehöriger öffentlicher Schlüssel. |
| `--identifiant` | Text | keiner | Zugehöriger Benutzername. |
| `--phrase` | keiner | nicht gesetzt | Fragt die Passphrase des Schlüssels ab und speichert sie. |
| `--casier` | Schließfach | persönliches Schließfach | Schließfach des Schlüssels. |
| `--tag` | Text, wiederholbar | keine | Schlagwort. |

```sh
hirzla cle-ssh ajouter "Clé admin" ~/.ssh/id_ed25519 --phrase
```

## Profile { #profils }

Ein Profil bewahrt die Kontaktdaten einer Person auf. Siehe [Profile](../utiliser/secrets.md#profils).

```text
hirzla profil ajouter NOM [--civilite T] [--prenom T] [--autres-prenoms T] [--nom T]
                      [--naissance AAAA-MM-JJ] [--societe T] [--mail M] [--telephone N]
                      [--adresse LIGNE]… [--code-postal C] [--ville V] [--region R] [--pays CODE]
                      [--casier CASIER] [--tag T]…
hirzla profil voir NOM | --id ID
hirzla profil modifier NOM | --id ID [Optionen zum Erstellen] [--titre T] [--effacer CHAMP]…
```

Eine mehrzeilige Adresse wiederholt `--adresse`. `--pays` erwartet einen Code aus zwei Buchstaben.
`modifier` nimmt die Optionen zum Erstellen außer `--casier` und `--tag`; `--effacer` nimmt den Namen
einer Option ohne Striche oder `notes`. `profil voir` zeigt die Notizen nicht. `get --champ` liefert
eine Angabe unter demselben Namen.

```sh
hirzla profil ajouter "Personnel" --prenom Marie --nom Durand --mail marie@exemple.fr \
  --adresse "12 rue des Lilas" --adresse "Bâtiment B" --code-postal 01000 --ville Bourg-en-Bresse --pays FR
hirzla get "Personnel" --champ mail
hirzla profil modifier "Personnel" --ville Lyon --effacer telephone
```

## Schließfächer und Ordner { #casiers-et-dossiers }

Ein Geheimnis gehört zu einem Schließfach (Ihrem persönlichen Schließfach `Personnel` oder einem
geteilten Schließfach im Server-Modus) und kann in einem Ordner dieses Schließfachs abgelegt
werden. Wie Sie ein geteiltes Schließfach anlegen und Mitglieder hinzufügen, steht unter
[Server, Geräte, Zustimmungen](serveur.md#casiers-partages). Siehe auch
[Schließfächer und Ordner](../utiliser/casiers-et-dossiers.md).

### `dossier` { #dossier }

Seit 1.1.0. `CHEMIN`: durch `/` getrennte Namen (`Banque/Comptes`) oder `#`, gefolgt vom Anfang
der Ordnerkennung (mindestens 4 Hexadezimalziffern).

```text
hirzla dossier liste [--casier CASIER]
hirzla dossier creer CHEMIN [--casier CASIER]
hirzla dossier renommer CHEMIN NOM [--casier CASIER]
hirzla dossier deplacer CHEMIN DESTINATION [--casier CASIER]
hirzla dossier supprimer CHEMIN [--oui] [--casier CASIER]
```

| Unterbefehl | Wirkung |
| --- | --- |
| `liste` | Ordnerbaum, mit der Anzahl der Geheimnisse und der Kennung (`#…`) jedes Ordners. |
| `creer` | Legt den Ordner und seine fehlenden übergeordneten Ordner an. Antwort: „Ordner erstellt (#id).“ |
| `renommer` | Benennt den Ordner um. |
| `deplacer` | Verschiebt den Ordner unter DESTINATION (`/`: Wurzel des Schließfachs). |
| `supprimer` | Löscht den Ordner und seine Unterordner; ihre Geheimnisse wandern in den Papierkorb. Ohne `--oui` wird eine Zusammenfassung angezeigt und die Eingabe von `oui` verlangt (Terminal erforderlich). |

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--casier` | Schließfach | persönliches Schließfach | Schließfach, dessen Ordner verwaltet werden. |
| `--oui` | keiner | nicht gesetzt | Nur `supprimer`: ohne Rückfrage. Ohne Terminal Pflicht. |

```sh
hirzla dossier creer Banque/Comptes
hirzla dossier liste
```

### `mv` { #mv }

Seit 1.1.0. Legt ein Geheimnis in einem Ordner seines Schließfachs ab.

```text
hirzla mv NOM DESTINATION
hirzla mv --id ID DESTINATION
```

DESTINATION: Ordnerpfad oder `/` für die Wurzel des Schließfachs. Antwort: „Geheimnis nach ‚…‘ verschoben.“

```sh
hirzla mv Messagerie Perso/Courriel
```

Mit `--casier` (seit 2.6.0) gelangt das Geheimnis in ein **anderes Schließfach** desselben Tresors:

```text
hirzla mv NOM [DOSSIER] --casier CASIER [--oui]
hirzla mv --id ID [DOSSIER] --casier CASIER [--oui]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `DOSSIER` | Pfad | Wurzel | Ordner des Zielschließfachs. |
| `--casier` | Schließfach | keines | Zielschließfach (Name oder Anfang der Kennung). |
| `--oui` | keiner | nicht gesetzt | Bestätigt das Teilen im Voraus; außerhalb eines Terminals erforderlich. |

Bei einem geteilten Schließfach nennt der Befehl die Mitglieder, die das Geheimnis lesen können
werden, und verlangt eine Bestätigung. Das Original kommt mit seinen früheren Versionen in den
Papierkorb seines Schließfachs. Siehe
[Ein Geheimnis in ein anderes Schließfach verschieben](../utiliser/casiers-et-dossiers.md#deplacer-vers-un-autre-casier).

```sh
hirzla mv Messagerie Outils --casier "Équipe"
```

## Importieren und exportieren { #importer-et-exporter }

### `import-kdbx` { #import-kdbx }

Importiert eine KeePass- oder KeePassXC-Datenbank im Format KDBX 3.1 oder 4 (AES-KDF, Argon2d
oder Argon2id; AES-256 oder ChaCha20). Das Passwort der Datenbank wird abgefragt. Siehe
[Von KeePass zu Hirzla wechseln](../guides/quitter-keepass.md).

```text
hirzla import-kdbx FICHIER [--fichier-cle FICHIER]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--fichier-cle` | Datei | keine | Schlüsseldatei der Datenbank. Ein leeres Passwort ist dann zulässig. Seit 1.1.0. |

Der Bericht nennt die Anzahl der importierten Geheimnisse und gegebenenfalls die übersprungenen
Einträge: leere (nur Titel), aus dem KeePass-Papierkorb, vom Tresor abgelehnte, zu große Anhänge,
frühere Versionen (der KeePass-Verlauf wird nicht importiert), nicht umwandelbare TOTP (als
verborgenes Feld behalten), benutzerdefinierte Felder jenseits der Grenzen.

```sh
hirzla import-kdbx ~/Documents/perso.kdbx --fichier-cle ~/Documents/perso.keyx
```

### `casier exporter` { #casier-exporter }

Seit 1.1.0. Schreibt eine verschlüsselte Kopie eines Schließfachs des Tresors, ohne Server, um
sie weiterzugeben oder aufzubewahren. Einen Klartext-Export gibt es nicht. Siehe
[Schließfach exportieren](../utiliser/exporter-un-casier.md).

```text
hirzla casier exporter CASIER FICHIER [--mot-de-passe]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `CASIER` | Schließfach | keines | Zu exportierendes Schließfach, zum Beispiel `Personnel`. |
| `--mot-de-passe` | keiner | gezogene Passphrase | Das Passwort des Exports selbst wählen (mindestens 16 Zeichen, zweimal abgefragt). Ohne diese Option wird eine Passphrase gezogen und **ein einziges Mal** auf der Fehlerausgabe angezeigt. |

Antwort: „Export écrit : chemin (N secret(s), M pièce(s) jointe(s)).“ (*Export geschrieben:
Pfad (N Geheimnis(se), M Anhang/Anhänge).*) Geheimnisse im Papierkorb werden nicht exportiert;
Verweise auf ein anderes Schließfach werden entfernt.

```sh
hirzla casier exporter Personnel ~/sauvegarde/personnel.hirzla-export
```

!!! warning "Einschränkung"
    Übermitteln Sie das Passwort über einen anderen Kanal als die Datei. Wer beides besitzt,
    liest das ganze Schließfach, und ein Export lässt sich nicht widerrufen.

### `casier importer` { #casier-importer }

Seit 1.1.0. Importiert einen Export in ein **neues** Schließfach des Tresors. Das Passwort des
Exports wird abgefragt.

```text
hirzla casier importer FICHIER [--nom NOM]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--nom` | Text | ursprünglicher Name | Name des neuen Schließfachs. |

Antwort: „Casier importé (id) : N secret(s), M pièce(s) jointe(s).“ (*Schließfach importiert
(id): N Geheimnis(se), M Anhang/Anhänge.*), dann die Anzahl der wiederhergestellten Ordner und
der nicht übernommenen Elemente.

```sh
hirzla casier importer personnel.hirzla-export --nom "Archive 2025"
```

## Was die CLI nicht kann { #ce-que-la-cli-ne-fait-pas }

| Funktion | Wo Sie sie finden |
| --- | --- |
| CSV-Import (Bitwarden, Browser, 1Password, Tabellenkalkulationen) | Nur in der Anwendung: [Importieren](../utiliser/importer.md), [CSV-Datei importieren](../guides/migrer-csv.md). |
| Angehängte Dateien | Weder die CLI noch die Anwendung zeigt sie an. Sie entstehen nur durch den KeePass-Import und den Import eines Schließfach-Exports. |
| Passkeys | Anwendung und Erweiterung: [Passkeys](../utiliser/cles-d-acces.md). |
| SSH- oder RDP-Verbindung starten | `connexion voir` zeigt den `ssh`-Befehl an; starten Sie ihn selbst. |
| TPM-Methode | Noch nicht ausgeliefert. |
