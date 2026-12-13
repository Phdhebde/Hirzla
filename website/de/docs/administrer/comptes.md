---
title: Konten und Einladungen
description: Konten der Mitglieder auf hirzlad, dem selbst gehosteten Server von Hirzla, anlegen, ihren Fingerabdruck prüfen und den Einladungslink erzeugen.
---

# Konten und Einladungen

Diese Seite legt das Konto eines Mitglieds auf `hirzlad` an und erzeugt den Einladungslink, der
seinen Arbeitsplatz mit dem Server verbindet.

Ein **Konto** ist der öffentliche Mitgliedsschlüssel einer Person, eingetragen im
Transparenzprotokoll des Servers. Die Administratorin oder der Administrator sieht nie ein
Passwort oder einen privaten Schlüssel: Sie erhalten eine Datei mit öffentlichen Schlüsseln,
prüfen deren Fingerabdruck über einen anderen Kanal und tragen sie dann ein.

## Überblick { #vue-densemble }

| Schritt | Wer | Wie |
| --- | --- | --- |
| 1. Die eigene Identität exportieren | Das Mitglied | **Serveur › Votre identité › Enregistrer votre clé publique…** (*Server › Ihre Identität › Ihren öffentlichen Schlüssel speichern…*) oder `hirzla serveur identite --sortie membre.pub` |
| 2. Die Datei und den Fingerabdruck des eigenen Schlüssels übermitteln | Das Mitglied | Die Datei auf beliebigem Weg; den Fingerabdruck (20 Zeichen) über einen **anderen Kanal** (Telefon, persönlich) |
| 3. Das Konto anlegen | Die Administration | `hirzlad admin creer-compte` |
| 4. Den Einladungslink erzeugen | Die Administration | `hirzlad invitation` (einmal für alle) |
| 5. Den Link und den Fingerabdruck des Servers übermitteln | Die Administration | Den Link per interner Nachricht, den Fingerabdruck des Servers über einen anderen Kanal |
| 6. Beitreten | Das Mitglied | **Serveur › Rejoindre un serveur** (*Server › Einem Server beitreten*) oder `hirzla serveur rejoindre LIEN` ([Einem Server beitreten](../equipe/index.md)) |

Die Reihenfolge der Schritte 3 und 6 kann sich umkehren: Ein Arbeitsplatz, der vor dem Anlegen
seines Kontos beitritt, wird verbunden, aber der Server erkennt ihn erst an, wenn das Konto
angelegt ist.

## Ein Konto anlegen { #creer-un-compte }

Der Server muss entsiegelt sein ([Siegel](sceau.md)). Mit den gemeinsamen Optionen `$ADM`:

```sh
hirzlad admin creer-compte $ADM --membre membre.pub --empreinte "ABCDE FGHIJ KLMNO PQRS2"
```

```text
Compte créé.
Membre : 3f9c…
Empreinte de la clé de membre : ABCDE FGHIJ KLMNO PQRS2
Compte : 59eb…
Rang dans le journal des clés : 4
```

- `--membre`: die mit `hirzla serveur identite --sortie` erzeugte Datei (höchstens 64 KiB).
- `--empreinte`: der Fingerabdruck des Mitgliedsschlüssels, über einen anderen Kanal abgelesen.
  Er besteht aus 20 Zeichen (Buchstaben A bis Z, Ziffern 2 bis 7); Leerzeichen, Bindestriche und
  Kleinbuchstaben werden akzeptiert. Die Option ist für den Befehl optional, aber **geben Sie sie
  immer an**: `hirzlad` vergleicht den Fingerabdruck der Datei vor jeder Verbindung und lehnt ab,
  ohne etwas anzulegen, wenn sie voneinander abweichen.

| Meldung | Ursache |
| --- | --- |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | Die Datei passt nicht zum angegebenen Fingerabdruck: Datei ausgetauscht oder Tippfehler. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Das Mitglied hat bereits ein Konto, oder der Schlüssel ist ungültig. |
| `fichier de clé de membre non valide (attendu : « hirzla serveur identite --sortie »).` | Es handelt sich nicht um eine Identitätsdatei von Hirzla. |

Die Eintragung ist innerhalb des Servers öffentlich: Die Arbeitsplätze prüfen jeden Schlüssel im
Transparenzprotokoll, bevor sie ein Schließfach mit ihm teilen.

## Den Einladungslink erzeugen { #produire-le-lien-dinvitation }

Der Einladungslink bündelt, was ein Arbeitsplatz braucht, um dem Server beizutreten: die Adresse,
das Zertifikat der Zertifizierungsstelle des Standorts und den Fingerabdruck des Servers. Er ist
für alle Mitglieder **identisch** und enthält **kein Geheimnis**.

```sh
/opt/hirzlad/hirzlad invitation --data /var/lib/hirzlad \
    --address hirzla://coffre.exemple.fr --ca ac-site.pem > invitation.txt
```

- Der Link (`hirzla-invitation:…`) wird auf die Standardausgabe geschrieben.
- `--address`: `hirzla://HÔTE` oder `hirzla://HÔTE:PORT`, ohne `/`, `@`, `?` oder `#`. Der Host
  kann ein DNS-Name (den der Arbeitsplatz auflöst) oder eine IP-Adresse sein; er muss im
  Zertifikat des Geräteports stehen. Ohne Port verwendet der Arbeitsplatz 7443.
- `--ca`: das PEM-Zertifikat der Zertifizierungsstelle, die das Zertifikat des Geräteports
  ausgestellt hat (höchstens 64 KiB).
- Der Befehl liest den Klartext-Kopf des Datenverzeichnisses. Er entsiegelt nichts, nimmt die
  Sperre nicht und funktioniert, während der Server läuft. Führen Sie ihn unter einem Konto aus,
  das `hirzlad.seal` lesen kann (zum Beispiel `sudo -u hirzlad`).

## Den Fingerabdruck des Servers übermitteln { #transmettre-lempreinte-du-serveur }

Der Link enthält bereits den Fingerabdruck des Servers, und der Arbeitsplatz vergleicht ihn vor
der Authentifizierung mit dem vorgelegten Schlüssel. Geben Sie ihn trotzdem über einen anderen
Kanal weiter, damit ein Mitglied einen per Nachricht erhaltenen Link prüfen oder ohne Link
beitreten kann (Adresse, CA-Zertifikat und Fingerabdruck getrennt eingegeben).

Der zu übermittelnde Fingerabdruck ist die von `hirzlad init` angezeigte Zeile
**`fingerprint`**: 20 Zeichen in Base32, zum Beispiel `QLIZV4AESMWUVWVR3JJ3`. Nur diese Form
akzeptieren die Arbeitsplätze.

!!! warning "Übermitteln Sie nicht `server_key_fingerprint`"
    `server_key_fingerprint` (96 Hexadezimalzeichen) und die „Empreinte de la clé du serveur“
    von `hirzlad admin etat` sind der vollständige SHA-384 desselben Schlüssels. Die
    Arbeitsplätze akzeptieren ihn nicht.

Kein Befehl zeigt die Zeile `fingerprint` erneut an. Haben Sie sie verloren, lässt sie sich aus
der langen Form ableiten, die `hirzlad admin etat` liefert: Es sind die ersten 20 Zeichen der
Base32-Darstellung desselben SHA-384.

```sh
printf %s "EMPREINTE_HEXADECIMALE_DE_96_CARACTERES" | tr a-f A-F \
    | basenc --base16 -d | base32 -w0 | cut -c1-20
```

## Wenn ein Mitglied die Organisation verlässt { #quand-un-membre-quitte-lorganisation }

`hirzlad admin` hat **keinen Befehl, um ein Konto aufzulisten, zu deaktivieren oder zu
löschen**. Das Ausscheiden wird von den Arbeitsplätzen aus geregelt:

1. Die Eigentümer jedes geteilten Schließfachs entfernen das Mitglied; der Schlüssel des
   Schließfachs wird gewechselt ([Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md)).
2. Wenn es mitwirkt, widerruft das Mitglied seine Geräte von seinem Zertifizierungsgerät aus
   ([Ihre Geräte](../equipe/appareils.md)): Ein Widerruf wird mit seinem Mitgliedsschlüssel
   signiert, niemand sonst kann ihn vornehmen. Der Server lehnt danach jede Sitzung eines
   widerrufenen Geräts ab.
3. Ändern Sie die Passwörter der Geheimnisse, die das Mitglied lesen konnte.

!!! warning "Einschränkung"
    Das Entfernen aus einem Schließfach löscht noch nicht die Kopie, die die Geräte des Mitglieds
    davon behalten (ADR 0089, offener Punkt). Ein widerrufenes Gerät löscht seinen Tresor bei der
    nächsten Verbindung (Version 2.1.0, Server 2.1 oder neuer), aber ein Gerät, das sich nie
    wieder verbindet, behält, was es bereits gelesen hat.

## Kontotypen und Richtlinien-Schließfach { #types-de-compte-et-casier-de-politique }

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).

Die nächste Version führt Kontotypen (intern, externer Dienstleister, Maschine) und eine
Organisationsrichtlinie ein, die ein Eigentümer in einem **Richtlinien-Schließfach** veröffentlicht
(ADR 0086). Die Administration wählt oder ändert den Typ eines Kontos nicht; ihre Aufgabe
beschränkt sich darauf:

1. **Einmal** das Richtlinien-Schließfach zu registrieren, mit der Kennung (32
   Hexadezimalzeichen) und dem Fingerabdruck, die der Eigentümer ihr auf einem separaten Weg
   mitteilt:

    ```sh
    hirzlad admin casier-de-politique $ADM --casier ID --empreinte EMPREINTE
    ```

    Eine zweite Registrierung wird abgelehnt: Das Richtlinien-Schließfach zu wechseln bedeutet,
    die Organisation zu wechseln.

2. Danach Einladungslinks in **Version 2** zu erzeugen, die dieses Schließfach enthalten.
   `hirzlad invitation` tut das automatisch, sobald es registriert ist. Ein Arbeitsplatz mit
   Version 2.2.0 oder älter lehnt einen Link in Version 2 ab: Die Option `--v1` erzeugt weiterhin
   einen Link in Version 1.

In dieser Version lehnt der Server außerdem die Sitzung eines Kontos ab, dessen Ablaufdatum
überschritten ist. Die Registrierung des Richtlinien-Schließfachs hebt das Datenverzeichnis auf
Version 6, ohne Rückweg ([`hirzlad` aktualisieren](mise-a-jour.md)). Siehe auch
[Kontotypen und Organisationsrichtlinie](../equipe/organisation.md).
