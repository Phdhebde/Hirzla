---
title: Von KeePass zu Hirzla wechseln
description: "Von KeePass oder KeePassXC zu Hirzla wechseln: direkter Import einer KDBX-3.1- oder -4-Datenbank, Ordner, Anhänge, TOTP und was nicht übernommen wird."
---

# Von KeePass zu Hirzla wechseln

Hirzla importiert eine KeePass- oder KeePassXC-Datenbank direkt (Datei `.kdbx`, Formate KDBX 3.1
und 4): Der Kern liest und entschlüsselt die Datenbank selbst, legt für jeden Eintrag ein
Geheimnis in Ihrem persönlichen Schließfach an, bildet Ihre Gruppen als Ordner nach und behält
die Anhänge. Sie müssen nicht den Umweg über einen unverschlüsselten CSV-Export gehen. Diese
Seite erklärt, wie das geht und was übernommen wird.

## Was Hirzla gegenüber KeePass bietet { #ce-que-hirzla-apporte-par-rapport-a-keepass }

Beide bewahren Ihre Passwörter in einer lokalen verschlüsselten Datei auf, ohne Konto und ohne
Cloud. Hirzla fügt hinzu:

- eine hybride klassische und Post-Quanten-Verschlüsselung für das Teilen (siehe
  [Warum Post-Quanten-Kryptografie](post-quantique.md));
- einen isolierten Kern: Die Oberfläche, die Erweiterung und die Kommandozeile sehen nie die
  Schlüssel;
- einen selbst gehosteten, blinden Server `hirzlad`, um Schließfächer im Team zu teilen
  ([Server-Modus](../decouvrir/modes.md));
- eine Browsererweiterung, die nur auf dem exakten Ursprung und über https ausfüllt.

## Akzeptierte Datenbanken { #bases-acceptees }

Hirzla akzeptiert Datenbanken im Format KDBX 3.1 (und 3.0), 4.0 und 4.1, verschlüsselt mit
AES-256 oder ChaCha20, geschützt durch ein Passwort, eine Schlüsseldatei oder beides, bis zu
64 MiB und 100 000 Einträge. Datenbanken von KeePass 1 (`.kdb`, KDBX 2) und die
Twofish-Verschlüsselung werden abgelehnt. Die Einzelheiten und die veraltete Fehlermeldung, die
bei einer abgelehnten Datenbank erscheint, stehen unter
[Aus KeePass oder einer CSV-Datei importieren](../utiliser/importer.md#bases-acceptees).

## Importieren { #importer }

1. Erstellen Sie in KeePass oder KeePassXC eine Sicherung Ihrer Datenbank und notieren Sie ihr
   Passwort und gegebenenfalls den Speicherort ihrer Schlüsseldatei.
2. Installieren Sie Hirzla und legen Sie Ihren Tresor an ([Erste Schritte](../utiliser/index.md)).
3. Öffnen Sie Réglages › Données › Importer (*Einstellungen › Daten › Importieren*) und klicken
   Sie dann auf **Importer depuis KeePass (KDBX)…** (*Aus KeePass importieren (KDBX)…*). Am Ende
   der Tresoreinrichtung führt die Karte **Importer** (*Importieren*) des Bildschirms „Votre
   coffre est prêt“ (*Ihr Tresor ist bereit*) an dieselbe Stelle.
4. Klicken Sie auf **Choisir la base…** (*Datenbank wählen…*) und wählen Sie die Datei `.kdbx`.
5. Geben Sie das **Mot de passe de la base KeePass** (*Passwort der KeePass-Datenbank*) ein.
   Wenn die Datenbank eine Schlüsseldatei verwendet, klicken Sie auf **Fichier clé…**
   (*Schlüsseldatei…*) und wählen Sie sie aus; lassen Sie das Passwort leer, wenn die Datenbank
   keines hat.
6. Klicken Sie auf **Importer**. Der Bericht nennt die Anzahl der angelegten Geheimnisse und
   das, was nicht übernommen werden konnte.

![Importdialog für eine KeePass-KDBX-Datenbank](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Importdialog für eine KeePass-KDBX-Datenbank](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Über die Kommandozeile, bei entsperrtem Tresor: `hirzla import-kdbx BASE.kdbx`, bei Bedarf mit
`--fichier-cle FICHIER`. Das Passwort der Datenbank wird ohne Echo abgefragt.

Die Datenbankdatei wird nicht verändert und nirgendwohin gesendet. Hirzla behält keine Kopie
davon: Sobald Sie den Import überprüft haben, behalten oder löschen Sie Ihre alte Datenbank nach
Bedarf.

## Was übernommen wird { #ce-qui-est-repris }

| In KeePass | In Hirzla |
| --- | --- |
| Ein Eintrag | Ein Geheimnis vom Typ **Mot de passe** (*Passwort*); ein Eintrag ohne Benutzername, Passwort, Adresse und Einmalcode wird zu einer **Note** (*Notiz*) |
| Titel | Titel; ersatzweise der Hostname der Adresse, dann der Benutzername, dann „Sans titre“ (*Ohne Titel*) |
| Benutzername, Passwort | Benutzername, Passwort |
| URL | Webadresse, von der Erweiterung zum Ausfüllen verwendet |
| Notizen | Notizen |
| Gruppe | **Ordner** des persönlichen Schließfachs, mit derselben Baumstruktur |
| Tags | Schlagwörter |
| Benutzerdefinierte Felder | Benutzerdefinierte Felder, geschützt, wenn sie es in KeePass waren |
| Anhänge | Anhänge des Geheimnisses (höchstens 64 pro Geheimnis) |
| TOTP-Code (KeePass 2, KeePassXC, Plug-in KeeTrayTOTP) | Von Hirzla berechneter TOTP-Code, sofern die Konfiguration umwandelbar ist |
| Verweise zwischen Einträgen (`{REF:…@I:…}`) | Durch den referenzierten Wert ersetzt |
| Ablaufdatum | Benutzerdefiniertes Feld „Expiration“ (*Ablauf*) |
| Nicht standardmäßige Einstellungen für Auto-Type | Benutzerdefiniertes Feld „Saisie automatique KeePass“ (*KeePass Auto-Type*) |

## Was nicht übernommen wird { #ce-qui-nest-pas-repris }

- **Der Verlauf der Einträge**: Nur die aktuelle Version wird importiert; der Bericht zählt die
  ausgelassenen Versionen.
- **Der Papierkorb von KeePass**: Seine Einträge werden ignoriert und gezählt.
- **Nicht umwandelbare TOTP-Codes**: Sie werden unverändert in benutzerdefinierten Feldern
  behalten und gezählt.
- **Werte außerhalb der Grenzen des Tresors** (zu langes benutzerdefiniertes Feld, mehr als
  64 Felder, zu großer Anhang oder mehr als 64): im Bericht gezählt.
- **Verweise über Titel oder Benutzername** (`@T:`, `@U:`…): Sie bleiben unverändert stehen.
- **Die Symbole, Farben und Auto-Type-Sequenzen** von KeePass.

Alles wird in das **persönliche Schließfach** importiert. Die Einträge einer Gruppe landen im
selben Ordner, den Sie anschließend umbenennen oder verschieben können.

!!! warning "Einschränkung"
    Die importierten Anhänge werden verschlüsselt im Tresor aufbewahrt, aber die Anwendung 2.2.0
    kann sie noch nicht anzeigen oder herunterladen, und die Kommandozeile ebenso wenig. Sie
    werden übernommen, wenn Sie das Schließfach exportieren. Behalten Sie Ihre KeePass-Datenbank,
    solange Sie einen Anhang noch brauchen könnten.

## Nach dem Import { #apres-limport }

1. Sehen Sie sich einige Geheimnisse an und prüfen Sie Benutzernamen, Passwörter und Adressen.
2. Installieren Sie die [Browsererweiterung](../installer/extension.md), um Ihre Zugangsdaten auf
   Websites auszufüllen.
3. Erstellen Sie Ihr [Wiederherstellungskit](../utiliser/recouvrement.md), falls noch nicht
   geschehen.
4. Archivieren oder löschen Sie die alte Datenbank. Wenn Sie sie behalten, bleibt sie durch ihr
   eigenes KeePass-Passwort geschützt.

!!! warning "Einschränkung"
    Das Löschen der alten Datenbank `.kdbx` garantiert nicht ihr physisches Löschen auf einer
    SSD. Sie bleibt durch ihr KeePass-Passwort verschlüsselt: Falls dieses schwach war, ändern
    Sie auch die wichtigsten Passwörter.

## Siehe auch { #voir-aussi }

- [Geheimnisse importieren](../utiliser/importer.md)
- [Per CSV importieren](migrer-csv.md), wenn Sie von einem anderen Passwort-Manager kommen
- [Schließfächer und Ordner](../utiliser/casiers-et-dossiers.md)
