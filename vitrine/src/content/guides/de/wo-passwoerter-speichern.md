---
title: "Passwörter sicher speichern: wo und wie?"
h1: "Wo speichert man Passwörter sicher?"
description: "Browser, Notizbuch, Datei, Online- oder lokaler Passwort-Manager: die Risiken jeder Art, Passwörter zu speichern, dazu Sicherungen und Wiederherstellung."
answer: "Am sichersten ist ein Passwort-Manager, der Ihre Geheimnisse auf Ihrem Gerät mit einem aus einem starken Master-Passwort abgeleiteten Schlüssel verschlüsselt, ergänzt durch eine Sicherung des Tresors und eine Wiederherstellungsmöglichkeit. Ein Notizbuch zu Hause ist besser als Wiederverwendung; eine Textdatei oder eine E-Mail sind ungeeignet."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 2
translationOf: ou-stocker-ses-mots-de-passe
productLinks:
  - href: "/de/offline-passwort-manager/"
    label: "Ein lokaler Tresor, der offline funktioniert"
  - href: "/de/sicherheit/"
    label: "Wie Hirzla Ihre Geheimnisse schützt"
  - href: "/de/open-source-passwort-manager/"
    label: "Hirzla, Open-Source-Passwort-Manager"
related:
  - de/passwort-manager-auswaehlen
  - de/master-passwort-erstellen
  - de/nach-einem-passwort-leak
sources:
  - label: "CNIL, Die Tipps der CNIL für ein gutes Passwort (auf Französisch)"
    href: "https://www.cnil.fr/fr/les-conseils-de-la-cnil-pour-un-bon-mot-de-passe"
  - label: "ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (2021, auf Französisch)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Warum und wie man seine Passwörter gut verwaltet (auf Französisch)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
---

## Was eine gute Aufbewahrung gewährleisten muss

Eine gute Aufbewahrung von Passwörtern schützt vor zwei gegensätzlichen Risiken: dem **Leak** (jemand anderes liest Ihre Passwörter) und dem **Verlust** (Sie können sie nicht mehr lesen). Eine Methode, die nur eines der beiden abdeckt, reicht nicht aus.

Konkret gilt für eine gute Methode:

- Sie verschlüsselt die Passwörter, damit eine gestohlene Kopie unbrauchbar ist;
- sie hängt nicht von einem einzigen Gerät oder einer einzigen Datei ohne Sicherung ab;
- sie erlaubt Ihnen ein eigenes Passwort pro Dienst, was voraussetzt, dass Sie sie sich nicht merken müssen;
- sie bleibt im Alltag praktikabel, sonst werden Sie sie früher oder später umgehen.

## Die gängigen Möglichkeiten und ihre Risiken

Jede Art, Passwörter aufzubewahren, hat ein anderes Risikoprofil. Die folgende Tabelle vergleicht sie; die anschließenden Abschnitte erläutern sie im Einzelnen.

| Methode | Leak, wenn Gerät oder Datenträger gestohlen wird | Leak aus der Ferne (Schadsoftware, Hackerangriff) | Verlust | Einzigartige Passwörter möglich |
| --- | --- | --- | --- | --- |
| Nur im Kopf | Keines | Gering | Häufiges Vergessen | In der Praxis nein |
| Notizbuch auf Papier | Hoch, wenn das Notizbuch gefunden wird | Keines | Verlust, Brand | Ja |
| Textdatei oder Tabelle | Hoch | Hoch | Je nach Sicherungen | Ja |
| E-Mail oder Notizen auf dem Telefon | Hoch | Hoch (Onlinekonto) | Gering | Ja |
| Browser | Je nach Verschlüsselung und Sitzung | Mittel | Gering, wenn synchronisiert | Ja |
| Online-Passwort-Manager | Gering (verschlüsselt) | Abhängig vom Anbieter und Ihrem Master-Passwort | Gering | Ja |
| Lokaler Passwort-Manager | Gering (verschlüsselt) | Abhängig von Ihrem Rechner und Ihrem Master-Passwort | Je nach Ihren Sicherungen | Ja |

Keine Zeile steht überall auf null. Den Unterschied macht, was Sie ergänzen: ein starkes Master-Passwort, Sicherungen, eine Wiederherstellungsmöglichkeit.

## Im Kopf behalten

Das Gedächtnis allein leakt nicht, aber es bewältigt die Menge nicht. Niemand merkt sich fünfzig lange, unterschiedliche Passwörter; am Ende verwendet man dasselbe mit Varianten wieder, und ein einziges Leak legt dann alle Konten offen. Behalten Sie das Gedächtnis für ein oder zwei Geheimnisse vor: das Master-Passwort Ihres Passwort-Managers und gegebenenfalls das Ihrer Benutzeranmeldung.

## Das Notizbuch auf Papier

Ein Notizbuch, das bei Ihnen zu Hause liegt, widersteht allen Angriffen aus der Ferne, und das ist nicht wenig. Seine Schwächen sind physischer Natur: Es geht verloren, man kann über die Schulter mitlesen, es lässt sich nicht sichern und hält schlecht Schritt, wenn Sie ein Passwort ändern. Die CNIL, die französische Datenschutzbehörde, weist darauf hin, dass Papiernotizen wie Haftzettel kein sicheres Mittel sind. Ein Notizbuch ist besser als ein überall wiederverwendetes Passwort; einen Passwort-Manager ersetzt es nicht, vor allem nicht im Büro.

## Die Textdatei, die Tabelle, die E-Mail

Eine Datei `passwoerter.txt`, eine Tabelle oder eine E-Mail an sich selbst sind die schlechtesten Optionen. Sie sind nicht oder nur schwach verschlüsselt, sie landen in Sicherungen, synchronisierten Ordnern und im Posteingang, und Schadsoftware sucht vorrangig nach ihnen. Die CNIL rät ausdrücklich davon ab, Textdateien, das Telefon oder das E-Mail-Postfach dafür zu verwenden. Haben Sie eine solche Datei, importieren Sie sie in einen Passwort-Manager, löschen Sie sie dann und leeren Sie den Papierkorb.

## Der Browser

Der im Browser integrierte Passwort-Manager ist weit besser als Wiederverwendung und hat den Vorteil, schon vorhanden zu sein. Seine Grenzen:

- Der Schutz hängt oft von Ihrer Sitzung ab: Wer Ihre geöffnete Sitzung benutzt, kann die gespeicherten Passwörter anzeigen, manchmal ohne weitere Eingabe;
- er verwaltet nur Websites, keine SSH-Zugänge, WLAN-Schlüssel oder vertraulichen Notizen;
- das Teilen mit anderen Personen ist eingeschränkt;
- er ist an einen Browserhersteller und oft an ein Onlinekonto gebunden.

Die CNIL rät davon ab, Passwörter im Browser eines gemeinsam genutzten Computers zu speichern.

## Der Passwort-Manager

Ein Passwort-Manager bewahrt Ihre Geheimnisse in einer verschlüsselten Datenbank auf, die ein einziges Master-Passwort öffnet. Das empfehlen die ANSSI (die französische Cybersicherheitsbehörde) und Cybermalveillance.gouv.fr. Es gibt zwei Familien.

**Online.** Die verschlüsselte Datenbank liegt beim Anbieter und auf Ihren Geräten. Die Synchronisierung ist einfach und der Zugriff überall möglich. Sie vertrauen dem Anbieter, dass er korrekt auf dem Gerät verschlüsselt, seine Infrastruktur schützt und Bestand hat.

**Lokal.** Die Datenbank ist eine Datei auf Ihrem Rechner. Kein Dritter besitzt eine Kopie, und nichts läuft über das Netzwerk. Im Gegenzug sind Sicherung und Synchronisierung Ihre Sache.

In beiden Fällen beruht die Sicherheit einer gestohlenen Kopie der Datenbank auf Ihrem Master-Passwort und auf der Funktion, die daraus den Schlüssel ableitet. Eine Funktion wie [Argon2id](/de/glossar/#argon2id) (RFC 9106) macht jeden Versuch speicher- und zeitaufwendig, was einen Angriff durch fortgesetztes Ausprobieren enorm verlangsamt. Ein zu kurzes Master-Passwort rettet sie nicht: siehe [Ein sicheres Master-Passwort erstellen](/de/ratgeber/master-passwort-erstellen/).

Wie Sie zwischen den beiden Familien und zwischen den Werkzeugen wählen, lesen Sie unter [Wie wählt man einen Passwort-Manager aus?](/de/ratgeber/passwort-manager-auswaehlen/).

## Den Tresor sichern

Ein lokaler Passwort-Manager ohne Sicherung macht aus einem Festplattendefekt den Verlust aller Ihrer Passwörter. Die Regel ist einfach: mindestens eine Kopie des Tresors auf einem anderen Datenträger, idealerweise eine zweite außer Haus.

- **Kopieren Sie die Tresordatei** mit Ihren üblichen Sicherungen: externe Festplatte, Systemsicherung, Onlinespeicher. Sie ist verschlüsselt, eine Kopie ist also nur mit dem Master-Passwort oder der Wiederherstellungsmöglichkeit lesbar.
- **Prüfen Sie die Wiederherstellung** einmal: Öffnen Sie die Kopie auf einem anderen Rechner oder in einem anderen Ordner.
- **Erstellen Sie die Kopie neu** nach wichtigen Änderungen, oder automatisieren Sie sie.

Eine verschlüsselte Sicherung in einem Onlinespeicher hebt den Vorteil des lokalen Tresors nicht auf: Der Anbieter besitzt eine unlesbare Kopie, aber nicht Ihr Master-Passwort.

## Für das Vergessen vorsorgen: das Wiederherstellungskit

Die Sicherung schützt die Datei, nicht das Master-Passwort. Ist ein Passwort-Manager gut konzipiert, kann niemand dieses Passwort für Sie zurücksetzen: Sie müssen also selbst einen Ausweg vorsehen.

Der robusteste ist ein [Wiederherstellungskit](/de/glossar/#kit-de-recouvrement) mit Anteilen: ein Notfallschlüssel, aufgeteilt in mehrere Anteile, die Vertrauenspersonen erhalten und von denen eine festgelegte Anzahl genügt, um den Tresor wieder zu öffnen. Wenn 2 von 3 Anteilen nötig sind, blockiert Sie der Verlust eines Anteils nicht, und kein Inhaber kann Ihren Tresor allein öffnen. Diese Technik beruht auf [Shamirs Secret Sharing](/de/glossar/#shamir).

Andernfalls notieren Sie das Master-Passwort auf Papier und bewahren es an einem sicheren Ort getrennt von Ihren Geräten auf (Safe, versiegelter Umschlag bei einer nahestehenden Person). Das ist weniger flexibel als ein Kit mit Anteilen, aber viel besser als gar kein Ausweg.

## Was Hirzla tut

Hirzla ist ein lokaler Passwort-Manager: Ihr Tresor ist eine verschlüsselte Datei, `coffre.hirzla`, auf Ihrem Rechner, und die Anwendung baut im Self-Modus keine Netzwerkverbindung auf. Es funktioniert [vollständig offline](/de/offline-passwort-manager/).

- Das Master-Passwort wird mit Argon2id abgeleitet, mit mindestens 64 MiB Speicher und auf Ihren Rechner kalibrierten Parametern. Die Geheimnisse werden mit AES-256-GCM verschlüsselt.
- Der Tresor lässt sich sichern wie jede andere Datei. Es gibt keine automatische Sicherung bei einem Dienst des Herausgebers, weil es keinen Dienst des Herausgebers gibt.
- Das Wiederherstellungskit teilt einen Notfallschlüssel in 2 bis 16 Anteile auf, mit einer Schwelle Ihrer Wahl. Die Anteile sind Dateien, die auf Offline-Datenträgern übergeben werden.
- Um Ihre Geheimnisse auf mehreren Rechnern zu nutzen, synchronisiert der Server-Modus die Schließfächer über einen Server, den Ihre Organisation hostet, ohne dass er sie lesen kann. Im Self-Modus gibt es keine automatische Synchronisierung.
- Die mobilen Apps sind in Entwicklung und noch nicht veröffentlicht: Derzeit bewahrt Hirzla Ihre Passwörter nicht auf Ihrem Telefon auf.

Die Dokumentation beschreibt [die Sicherung des Tresors und das Erstellen eines Wiederherstellungskits](https://docs.hirzla.fr/de/utiliser/recouvrement/) sowie [den Import aus einem Browser, aus KeePass oder einer CSV-Datei](https://docs.hirzla.fr/de/utiliser/importer/). Die Seite [Sicherheit von Hirzla](/de/sicherheit/) erläutert die Verschlüsselung und ihre Grenzen.

## Zusammengefasst

- Ein Passwort-Manager mit einem langen, einzigartigen Master-Passwort ist für die meisten Menschen die beste Option.
- Ein Notizbuch zu Hause ist akzeptabel, wenn es nichts Besseres gibt; eine Textdatei, eine Tabelle oder eine E-Mail sind es nicht.
- Sichern Sie den Tresor auf einem anderen Datenträger und prüfen Sie die Wiederherstellung.
- Sorgen Sie für das Vergessen des Master-Passworts vor, mit einem Wiederherstellungskit oder einer separat aufbewahrten Papierkopie.
- Hat ein Dienst, bei dem Sie ein Konto hatten, ein Leak erlitten, siehe [Was tun nach einem Passwort-Leak?](/de/ratgeber/nach-einem-passwort-leak/).
