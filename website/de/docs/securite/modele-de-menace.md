---
title: Bedrohungsmodell und Grenzen
description: "Bedrohungsmodell des Passwort-Managers Hirzla: Schutzgüter, Angreifer, was geschützt ist und was nicht (kompromittierter Rechner, SSD, Widerruf)."
---

# Bedrohungsmodell und Grenzen

Diese Seite erklärt, vor wem und wovor Hirzla 2.2.0 Ihre Geheimnisse schützt, und vor allem, wovor
es sie nicht schützt. Der Ausgangspunkt ist pessimistisch: Festplatte, Netzwerk, Server und eine
einzelne Administratorin oder ein einzelner Administrator gelten als feindlich, und es wird
angenommen, dass der heutige Datenverkehr aufgezeichnet wird, um später von einem Quantencomputer
entschlüsselt zu werden.

Das Referenzdokument ist
[`docs/modele-de-menace.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md) (auf Französisch),
ergänzt durch das [Sicherheitsziel](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) (auf Französisch).
Beide Dokumente stammen vom 2026-11-15 und hinken dem Code in einigen Punkten hinterher
(Hardware-Entsperrung, Einfrieren, Zustimmungen und Quarantäne wurden seitdem ausgeliefert). Diese
Seite gibt den Stand von Version 2.2.0 wieder.

## Was geschützt wird (die Schutzgüter) { #ce-qui-est-protege-les-actifs }

- Die Geheimnisse, ihre Metadaten (Titel, Adressen, Namen der Schließfächer) und ihr Verlauf.
- Die Schlüssel: Geräteschlüssel, Mitgliedsschlüssel, Schlüssel der Geräte, Schließfachschlüssel,
  Schlüssel des Servers, Herausgeberschlüssel.
- Die Anteile des Wiederherstellungskits und des Siegels des Servers.
- Das Audit-Protokoll und das Transparenzprotokoll.
- Die Rollenzuweisungen und die Liste der Geräte jedes Mitglieds.
- Der Zustand des Server-Modus auf dem Arbeitsplatz (gepinnter Serverschlüssel, nicht gesendete
  Operationen).
- Die Lieferkette: Binärdateien, Manifest der Clients, Aktualisierungspakete.

## Die betrachteten Angreifer { #les-attaquants-consideres }

| Angreifer | Fähigkeit | Wichtigste Abwehr |
| --- | --- | --- |
| Netzwerklauscher mit künftiger Quantenfähigkeit | Den Verkehr aufzeichnen und später entschlüsseln | Hybride Ende-zu-Ende-Verschlüsselung (ML-KEM-1024 + P-384), hybrides TLS 1.3 |
| Kompromittierter oder aus einer Sicherung wiederhergestellter Server | Alles lesen und ändern, was der Server speichert; einen Widerruf vergessen machen | Blinder Server, signierte Operationen, von den Arbeitsplätzen repliziertes Transparenzprotokoll |
| Böswillige Serveradministration | Sich eine Rolle zuweisen, einen öffentlichen Schlüssel unterschieben | Von einem Eigentümer signierte Zuweisungen, gepinnter Serverschlüssel, Warnung an das Mitglied |
| Dieb eines ausgeschalteten Rechners | Den Tresor im kalten Zustand kopieren | Versiegelter Tresor, Argon2id; Widerruf nur dieses Geräts |
| Schadsoftware ohne Administratorrechte | Mit dem Kern sprechen, einen Client ersetzen | Authentifizierter lokaler Kanal, signiertes Manifest der Clients, gehärteter Kern |
| Phishing-Website | Ein Ausfüllen erwirken | Ausfüllen auf dem exakten Ursprung, vom Kern entschieden |
| Entferntes Mitglied oder Gerät | Weiter lesen oder schreiben | Wechsel des Schließfachschlüssels, Quarantäne der mit dem Entfernen konkurrierenden Schreibvorgänge |
| Böswilliger Eigentümer eines Schließfachs | Die anderen Eigentümer entfernen | Quorum, um einen dienstälteren Eigentümer zu entfernen |
| Angreifer auf die Lieferkette | Eine manipulierte Binärdatei oder Aktualisierung ausliefern | Festgeschriebene Abhängigkeiten, `cargo deny`, hybrid signierte Manifeste und Pakete, Sigstore-Herkunftsnachweis |
| Urheber einer manipulierten Datei (KeePass, CSV, Export, Tresor, Anteil) | Den Kern zum Absturz bringen oder erschöpfen | Strikte und begrenzte Decoder, 17 Fuzzing-Ziele |
| Dieb von Anteilen | Einen Tresor öffnen oder den Server entsiegeln | Shamir-Schwellenwert `t`, signierte und geprüfte Anteile, gebremste Versuche |

## Was Hirzla garantiert { #ce-que-hirzla-garantit }

- **Vertraulichkeit gegenüber Server und Netzwerk**, für den Inhalt der Geheimnisse auch gegenüber
  einem Quantenangreifer.
- **Integrität und Authentizität** der Operationen und Rollenzuweisungen: Eine Operation, die nicht
  von einem zugelassenen Gerät signiert ist, wird abgelehnt.
- **Erkennung eines vom Server untergeschobenen Schlüssels**, sobald das Transparenzprotokoll
  empfangen wurde.
- **Kalt kopierter Tresor**: Es braucht das Master-Passwort (Argon2id) oder eine andere
  registrierte Entsperrmethode.
- **Nicht signierter Client wird abgelehnt** vom Kern in einer veröffentlichten Version.
- **Signierte Offline-Aktualisierungen**, ohne Rückkehr zu einer älteren Version auf diesem Weg.
- **Fehlerhafte Eingaben werden begrenzt**, bevor eine aufwendige Berechnung beginnt.

## Wovor Hirzla nicht schützt { #ce-que-hirzla-ne-protege-pas }

### Der kompromittierte Rechner bei geöffnetem Tresor { #le-poste-compromis-pendant-que-le-coffre-est-ouvert }

Ein Angreifer mit Administratorrechten auf dem Rechner oder eine Schadsoftware, die in Ihrer
Sitzung aktiv ist, während der Tresor geöffnet ist, liest, was Sie lesen. Eine Software unter Ihrem
Konto kann auch einen echten signierten Client starten und steuern. Die Isolation des Kerns und das
automatische Sperren verkleinern das Zeitfenster, schließen es aber nicht.

### Ein schwaches Master-Passwort { #un-mot-de-passe-maitre-faible }

Außer beim an den Arbeitsplatz gebundenen Tresor (nur macOS) ist ein kopierter Tresor nur durch
Argon2id und die Stärke Ihres Passworts geschützt. Ein registrierter FIDO2-Schlüssel öffnet eine
Kopie des Tresors ebenfalls auf einem anderen Rechner, mit dem physischen Schlüssel und seiner PIN.

### Windows Hello und Touch ID { #windows-hello-et-touch-id }

Diese beiden Methoden beruhen auf RSA und P-256, ohne postquantensichere Variante. Sie sind
standardmäßig deaktiviert und erfordern eine ausdrückliche Annahme des Risikos. Siehe
[Post-Quanten-Kryptografie](cryptographie.md#ce-qui-nest-pas-post-quantique).

### Das physische Löschen { #leffacement-physique }

Auf einer SSD oder einem Journaling-Dateisystem ist das physische Löschen einer Datei nicht
garantiert. Einen Tresor vom Gerät zu entfernen beendet den Zugriff über die Anwendung,
überschreibt die Datei aber nicht. Die Bereinigung löscht die Datenschlüssel (kryptografisches
Löschen), ohne Garantie für die Kopien, die der Datenträger behält.

### Der Arbeitsspeicher { #la-memoire }

Der Speicher des Kerns ist unter macOS, unter Windows und unter Linux ohne
`LimitMEMLOCK=infinity` nicht gesperrt. Während eines KeePass-Imports werden die internen Puffer
zweier Analysebibliotheken (`flate2`, `quick-xml`) nicht gelöscht. Die Webansicht der Anwendung
behält das angezeigte Geheimnis, solange es auf dem Bildschirm ist.

### Was bereits gelesen wurde { #ce-qui-a-deja-ete-lu }

Ein entferntes Mitglied oder Gerät behält, was es bereits gelesen oder kopiert hat. Eine genau im
Moment seiner Entfernung geschriebene Version kann für es lesbar bleiben. Ändern Sie nach einem
Widerruf die sensiblen Passwörter: Die Anwendung listet die betroffenen Geheimnisse auf.

### Das widerrufene Gerät, das offline bleibt { #lappareil-revoque-hors-ligne }

Das Löschen auf einem widerrufenen Gerät (2.1.0) ist **kooperativ**: Das Gerät löscht seine
geteilten Schließfächer bei der nächsten Verbindung, nachdem es den mit dem Mitgliedsschlüssel
signierten Widerruf geprüft hat. Ein Gerät, das offline bleibt, oder ein veränderter Client wendet
es nicht an. Das Entfernen eines Mitglieds aus einem Schließfach löscht dieses Schließfach noch
nicht von seinen Geräten.

### Das Vertrauen beim ersten Kontakt { #la-confiance-au-premier-contact }

Bevor der Arbeitsplatz den ersten Kopf des Transparenzprotokolls erhalten hat, kann ein
böswilliger Server einen Schlüssel unterschieben: Nur ein Vergleich des Fingerabdrucks über einen
separaten Kanal (mündlich, per Telefon) deckt das auf. Vergleichen Sie den Fingerabdruck des
Servers beim Verbinden und den eines Mitglieds, bevor Sie ihm ein sensibles Schließfach anvertrauen.
Ein neuer Arbeitsplatz erkennt außerdem keinen aus einer Sicherung wiederhergestellten Server.

### Das Zurücksetzen eines lokalen Tresors { #le-retour-en-arriere-dun-coffre-local }

Das Ersetzen der Tresordatei durch eine ältere Kopie wird offline nicht erkannt: Es wird kein
Hardwarezähler verwendet. Im Server-Modus deckt die Synchronisierung es auf.

### Die vom Server gesehenen Metadaten { #les-metadonnees-vues-par-le-serveur }

Kennungen der Schließfächer und Mitglieder, (aufgefüllte) Größen, Verbindungszeiten, Graph der
Operationen, Kompaktierungsbestätigungen, Datum der letzten Authentifizierung auf den Tag genau.
Siehe [Blinder Server](serveur-aveugle.md).

### Die Eigentümer eines Schließfachs { #les-proprietaires-de-casier }

Ein böswilliger dienstälterer Eigentümer, der zuerst handelt, setzt sich durch. Bei zwei
Eigentümern und dem Standardquorum von 2 kann der jüngere den älteren nicht entfernen.

### Ein gestohlenes und entsperrtes Zertifizierungsgerät { #un-appareil-de-certification-vole-et-deverrouille }

Es kann im Namen des Mitglieds Geräte von Angreifern zertifizieren. Das wird **erkannt** (Warnung
„Unbekanntes Gerät auf Ihren Namen eingetragen“, *unbekanntes Gerät in Ihrem Namen registriert*), aber nicht
verhindert. Widerrufen Sie das fremde Gerät.

### Die Lieferkette { #la-chaine-de-livraison }

- Der Herausgeberschlüssel signiert die Manifeste der Clients in der Integrationspipeline von
  GitHub, wo er als Secret verwahrt wird (akzeptiertes Risiko,
  [ADR 0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md) (auf Französisch)).
- Keine Online-Prüfung: Ein widerrufenes Zertifikat oder ein widerrufener Schlüssel bleibt bis zur
  nächsten Aktualisierung akzeptiert.
- Die Suche nach neuen Versionen der Desktop-Anwendung
  ([ADR 0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md),
  auf Französisch) ist standardmäßig deaktiviert. Wenn der Nutzer, die Organisationsrichtlinie oder
  die Verwaltungsdatei des Rechners sie aktiviert, vertraut sie nur einer mit dem
  Herausgeberschlüssel signierten Versionsmitteilung und prüft den SHA-384-Fingerabdruck des
  Installationsprogramms vor dem Start. Eine abgeschnittene oder umgeleitete Quelle kann neue
  Mitteilungen zurückhalten, aber keine fälschen: Sie wird nach 30 Tagen ohne Antwort oder beim
  Ablauf der Mitteilung als „stumm“ gemeldet.
- Wer in das Installationsverzeichnis schreiben kann, kann eine vollständige ältere Version neu
  installieren. Die Installationsprogramme (MSI, deb, rpm, pkg) verhindern kein Zurücksetzen.

### Köder und andere angekündigte, nicht programmierte Funktionen { #leurres-et-autres-fonctions-annoncees-non-codees }

!!! warning "Noch nicht verfügbar"
    Spezifiziert, aber noch nicht programmiert: Die **Köder-Zugangsdaten** (Diebesfallen), die in
    `docs/architecture.md` angekündigt sind, existieren nicht; nur ein Audit-Ereignistyp ist
    reserviert, und er wird nie ausgegeben. Ebenso haben die Zustimmung eines Geräts vor der
    Entsiegelung (ADR 0084, vorgeschlagen) und der gesperrte Allokator (ADR 0060, vorgeschlagen)
    keinen Code.

### Der Rest { #le-reste }

- **Denial of Service**: durch Kontingente und Fristen begrenzt, ohne Garantie der
  Widerstandsfähigkeit.
- **Physische Seitenkanäle** (Abstrahlung, Stromverbrauch): außerhalb des Geltungsbereichs; der
  Code vergleicht Geheimnisse in konstanter Zeit.
- **Abhängigkeiten ohne veröffentlichtes Audit**: `argon2` und `vsss-rs`. SQLite, in C geschrieben,
  liest die Tresordatei, die von Dritten stammen kann.
- **Mobile Anwendungen**: nicht Teil der veröffentlichten Dateien. Unter iOS läuft der Kern im
  Prozess der Anwendung (keine Prozessisolation).

!!! note "In Entwicklung"
    Nicht Teil der veröffentlichten Dateien: Anwendungen für Android und iOS. Sie sind von dieser
    Seite nicht abgedeckt.

## Annahmen zur Nutzung { #hypotheses-dusage }

Diese Schutzmaßnahmen greifen, wenn:

- das System des Arbeitsplatzes nicht auf Administratorebene kompromittiert ist, während der
  Tresor geöffnet ist;
- das Verzeichnis der ausführbaren Dateien nur für die Administration beschreibbar ist;
- Sie ein starkes Master-Passwort wählen;
- die Treuhänder des Kits oder des Siegels ihre Anteile getrennt und offline aufbewahren;
- die Fingerabdrücke vor dem ersten sensiblen Teilen über einen separaten Kanal verglichen werden.

Siehe auch [Quarantäne, Einfrieren, verdächtiges Protokoll](../equipe/alertes.md) und
[Ihre Geräte](../equipe/appareils.md).
