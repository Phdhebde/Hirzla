---
title: Server, Geräte und Zustimmungen per Kommandozeile
description: "Einen Tresor mit hirzla an einen hirzlad-Server anbinden: Einladung, Synchronisierung, geteilte Schließfächer und Rollen, Zustimmungen, Quarantäne, Geräte."
---

# Server, Geräte, Zustimmungen und Organisation

Diese Seite beschreibt die `hirzla`-Befehle des Server-Modus: den Tresor an einen
`hirzlad`-Server anbinden, synchronisieren, Schließfächer teilen, die Zustimmung anderer
Eigentümer einholen, die Quarantäne bearbeiten und Ihre Geräte verwalten. Der Server ist blind:
Er transportiert verschlüsselte Operationen und sieht kein Geheimnis. Zu den Grundbegriffen siehe
[Einem Server beitreten](../equipe/index.md) und
[Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md).

Diese Befehle richten sich an den ausgewählten Tresor (`--coffre`, siehe [Einstieg](index.md)),
der entsperrt sein muss.

## Schreibweisen { #notations }

| Schreibweise | Bedeutung |
| --- | --- |
| `CASIER` | Name eines geteilten Schließfachs oder Anfang seiner Kennung (mindestens 4 Hexadezimalziffern). |
| `MEMBRE` | Kennung eines Mitglieds des Servers (32 Hexadezimalziffern), angezeigt von `serveur identite` oder `serveur chercher`. |
| `ROLE` | `proprietaire`, `gestionnaire`, `editeur`, `lecteur`, `sans-divulgation`, `auditeur` (die Schreibweisen mit Akzent `propriétaire` und `éditeur` werden akzeptiert). |
| `DEMANDE`, `ACCORD`, `LIEN` | Der Text selbst (`hirzla-demande:…`, `hirzla-accord:…`, `hirzla-invitation:…`) oder `@FICHIER`, um ihn aus einer Datei zu lesen. |
| `ID` | Anfang der Kennung einer Zustimmungsanfrage (mindestens 4 Hexadezimalziffern). |
| `OP` | Anfang der Kennung einer Operation in Quarantäne (mindestens 8 Hexadezimalziffern). |
| `APPAREIL` | Kennung eines Geräts (32 Hexadezimalziffern), angezeigt von `appareil liste`. |

## Tresor an einen Server anbinden { #rattacher-le-coffre-a-un-serveur }

### `serveur identite` { #serveur-identite }

Zeigt Ihre Mitgliedskennung, Ihren Anzeigenamen, den Fingerabdruck Ihres Mitgliedsschlüssels
(Gruppen zu 5 Zeichen), den Arbeitsplatz und seinen Kontrollcode an.

```text
hirzla serveur identite [--sortie FICHIER]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--sortie` | Datei | keine | Schreibt Ihren öffentlichen Mitgliedsschlüssel in FICHIER, zur Übergabe an den Serveradministrator. |

```sh
hirzla serveur identite --sortie ma-cle.pub
```

Übermitteln Sie dem Administrator den angezeigten Fingerabdruck zusätzlich über einen anderen
Kanal (zum Beispiel mündlich): Er vergleicht ihn, bevor er Ihr Konto anlegt.

### `serveur rejoindre` { #serveur-rejoindre }

Bindet den Tresor an den Server an. Übliche Form, mit dem vom Administrator übergebenen
Einladungslink (Adresse, Zertifizierungsstelle des Standorts und Fingerabdruck des Servers in
einem einzigen Text):

```text
hirzla serveur rejoindre LIEN
hirzla serveur rejoindre ADRESSE --ac PEM [--empreinte E]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `LIEN` | `hirzla-invitation:…` oder `@FICHIER` | keiner | Einladungslink. Der darin enthaltene Fingerabdruck wird vor jeder Übertragung mit dem vom Server vorgelegten Schlüssel verglichen. |
| `ADRESSE` | `hirzla://hôte[:port]` | keine | Adresse des Servers, ohne Einladungslink. |
| `--ac` | PEM-Datei | Pflicht mit ADRESSE | Zertifikat der Zertifizierungsstelle des Standorts. |
| `--empreinte` | 20 Zeichen | keiner | Fingerabdruck des Servers. Ohne ihn wird der Server als nicht verifiziert gespeichert, und vor `serveur confirmer` wird ihm nichts gesendet. |

```sh
hirzla serveur rejoindre @invitation.txt
```

Wie Sie direkt einen neuen angebundenen Tresor anlegen oder dieses Gerät Ihrem Konto hinzufügen,
steht unter [`coffres rejoindre` und `coffres enroler`](coffre.md#coffres-rejoindre).

### `serveur confirmer` { #serveur-confirmer }

Bestätigt den Fingerabdruck des Servers, der außerhalb des Kanals beim Administrator geprüft
wurde. Nur nach `serveur rejoindre ADRESSE` ohne `--empreinte` nötig.

```text
hirzla serveur confirmer EMPREINTE
```

EMPREINTE: 20 Zeichen (Buchstaben A bis Z und Ziffern 2 bis 7).

```sh
hirzla serveur confirmer ABCDEFGHIJKLMNOPQRST
```

Weicht der angezeigte Fingerabdruck von dem ab, den Ihnen der Administrator übermittelt hat,
bestätigen Sie nicht und benachrichtigen Sie ihn.

### `serveur invitation` { #serveur-invitation }

Seit 2.1.0. Zeigt den Einladungslink des angebundenen Servers an. In einem Terminal zeigt es auch
seinen QR-Code an, den Sie mit dem hinzuzufügenden Gerät scannen.

```text
hirzla serveur invitation
```

```sh
hirzla serveur invitation
```

## Synchronisieren { #synchroniser }

### `serveur etat` und `serveur sync` { #serveur-etat-et-serveur-sync }

```text
hirzla serveur etat
hirzla serveur sync
```

| Befehl | Wirkung |
| --- | --- |
| `serveur etat` | Adresse des Servers, Fingerabdruck (verifiziert oder nicht), Zustand des Schlüsselprotokolls und für jedes geteilte Schließfach: Kennung, Name, Ihre Rolle, zu sendende, ausstehende und in Quarantäne befindliche Änderungen, entzogener Zugriff, eingefrorene Schreibvorgänge. Im Self-Modus: „Aucun serveur rattaché (mode Self).“ (*Kein Server angebunden (Self-Modus).*) |
| `serveur sync` | Synchronisiert die geteilten Schließfächer und zeigt pro Schließfach die empfangenen, gesendeten und abgelehnten Operationen sowie einen eventuell entzogenen Zugriff an. |

```sh
hirzla serveur sync
```

Nur die geteilten Schließfächer gehen an den Server; das persönliche Schließfach wird nie
synchronisiert. Zu den gemeldeten Zuständen siehe
[Quarantäne, Einfrieren, verdächtiges Protokoll](../equipe/alertes.md).

## Andere Mitglieder identifizieren { #identifier-les-autres-membres }

### `serveur nom` { #serveur-nom }

Gibt Ihrem Mitgliedsschlüssel den Anzeigenamen, den andere Mitglieder sehen (höchstens 64 Byte),
signiert mit Ihrem Schlüssel und im Protokoll eingetragen. Ein Mitglied erscheint in der Suche
erst, nachdem es seinen Namen eingetragen hat.

```text
hirzla serveur nom NOM
```

`""` entfernt den Namen.

```sh
hirzla serveur nom "Camille Martin"
```

### `serveur chercher` { #serveur-chercher }

Sucht Mitglieder anhand ihres Anzeigenamens. Jede Zeile zeigt die Kennung des Mitglieds, seinen
Fingerabdruck, ob dieser verglichen wurde, und seinen Namen.

```text
hirzla serveur chercher TEXTE
```

```sh
hirzla serveur chercher camille
```

Ein Name beweist nichts: Vergleichen Sie den Fingerabdruck mit der Person, bevor Sie teilen.

### `serveur verifier` { #serveur-verifier }

Vermerkt, dass Sie den Fingerabdruck eines Mitglieds außerhalb des Kanals verglichen haben.

```text
hirzla serveur verifier MEMBRE EMPREINTE
```

```sh
hirzla serveur verifier 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e ABCDE-FGHIJ-KLMNO-PQRST
```

## Geteilte Schließfächer { #casiers-partages }

### `casier creer`, `casier membres`, `casier ajouter`, `casier retirer` { #casier-creer-casier-membres-casier-ajouter-casier-retirer }

```text
hirzla casier creer NOM
hirzla casier membres CASIER
hirzla casier ajouter CASIER MEMBRE ROLE [--empreinte E]
hirzla casier retirer CASIER MEMBRE
```

| Befehl | Wirkung |
| --- | --- |
| `casier creer` | Legt ein geteiltes Schließfach an. |
| `casier membres` | Listet die Mitglieder des Schließfachs, ihre Rolle und ihre Arbeitsplätze auf. |
| `casier ajouter` | Gibt einem Mitglied eine Rolle oder ändert seine Rolle. |
| `casier retirer` | Entfernt ein Mitglied aus dem Schließfach. |

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--empreinte` | Fingerabdruck | keiner | Nur `casier ajouter`: erwarteter Fingerabdruck des Mitgliedsschlüssels. |

```sh
hirzla casier creer "Exploitation"
hirzla casier ajouter Exploitation 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e editeur
```

Rollen und Rechte: [Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md). Ein
geteiltes Schließfach lässt sich nicht exportieren: Nur das persönliche Schließfach und lokale
(importierte) Schließfächer lassen sich exportieren
([`casier exporter`](secrets.md#casier-exporter)).

### `quarantaine` { #quarantaine }

Listet die Operationen eines Schließfachs in Quarantäne auf (während des Entzugs ihres Urhebers
geschrieben oder abweichender Zweig) oder nimmt sie an bzw. lehnt sie ab. Nur für Eigentümer.

```text
hirzla quarantaine CASIER
hirzla quarantaine CASIER accepter OP…
hirzla quarantaine CASIER rejeter OP…
```

```sh
hirzla quarantaine Exploitation rejeter 9a1b2c3d
```

## Zustimmungen zwischen Eigentümern { #accords-entre-proprietaires }

Manche Aktionen an einem geteilten Schließfach verlangen die Zustimmung anderer Eigentümer
(Quorum): einen Eigentümer mit höherem Dienstalter entfernen, seine Rolle ändern, das Quorum
ändern. Siehe [Zustimmungen und Quorum](../equipe/accords.md).

### `accord preparer` { #accord-preparer }

Bereitet die Anfrage vor und schreibt sie auf die Standardausgabe (`hirzla-demande:…`).

```text
hirzla accord preparer CASIER retrait MEMBRE
hirzla accord preparer CASIER role MEMBRE ROLE
hirzla accord preparer CASIER quorum N
```

```sh
hirzla accord preparer Exploitation quorum 3 > demande.txt
```

### `accord envoyer`, `accord recues`, `accord repondre` { #accord-envoyer-accord-recues-accord-repondre }

Tauscht Anfragen über den Server aus, der sie versiegelt transportiert und sie weder lesen noch
signieren kann.

```text
hirzla accord envoyer ID
hirzla accord recues
hirzla accord repondre ID accepter|refuser
```

| Befehl | Wirkung |
| --- | --- |
| `accord envoyer` | Sendet die Anfrage an die anderen Eigentümer. |
| `accord recues` | Listet die empfangenen, zu prüfenden Anfragen auf. |
| `accord repondre` | Signiert (`accepter`, nach Eingabe von `oui`) oder lehnt eine empfangene Anfrage ab und sendet die Antwort zurück. |

Die Schreibweisen mit Akzent `reçues` und `répondre` werden akzeptiert.

```sh
hirzla accord recues
hirzla accord repondre 7c41 accepter
```

Prüfen Sie vor dem Annehmen mündlich, dass die Anfrage wirklich von ihrem Urheber stammt. Nach
`accord envoyer` empfiehlt die CLI 2.2.0 „hirzla sync“: Der korrekte Befehl ist
`hirzla serveur sync` (in der nächsten Version behoben).

### `accord voir`, `accord signer`, `accord ajouter` { #accord-voir-accord-signer-accord-ajouter }

Austausch per Kopie, ohne Umweg über den Server.

```text
hirzla accord voir DEMANDE
hirzla accord signer DEMANDE
hirzla accord ajouter ACCORD
```

| Befehl | Wirkung |
| --- | --- |
| `accord voir` | Zeigt, was die Anfrage bewirken würde (Schließfach, Aktion, Antragsteller) und ob Sie sie signieren können, ohne sie zu signieren. |
| `accord signer` | Signiert die Anfrage und schreibt die Zustimmung (`hirzla-accord:…`), die an den Antragsteller zurückgeht. Verlangt **keine Bestätigung**: Führen Sie zuerst `accord voir` aus. |
| `accord ajouter` | Fügt Ihrer Anfrage eine empfangene Zustimmung hinzu. |

```sh
hirzla accord voir @demande.txt
hirzla accord signer @demande.txt > accord.txt
```

### `accord liste`, `accord appliquer`, `accord annuler` { #accord-liste-accord-appliquer-accord-annuler }

```text
hirzla accord liste [CASIER]
hirzla accord appliquer ID
hirzla accord annuler ID
```

| Befehl | Wirkung |
| --- | --- |
| `accord liste` | Laufende Anfragen und gesammelte Zustimmungen, für alle Schließfächer oder ein einzelnes. |
| `accord appliquer` | Veröffentlicht die Aktion, wenn das Quorum erreicht ist. |
| `accord annuler` | Verwirft eine Anfrage. |

```sh
hirzla accord appliquer 7c41
```

## Ihre Geräte { #vos-appareils }

Siehe [Ihre Geräte](../equipe/appareils.md).

### `appareil liste` { #appareil-liste }

Seit 2.1.0. Listet Ihre Geräte auf: Kennung, Zustand (widerrufen oder nicht), beim Beitritt zum
Konto angezeigter Code, Datum der Registrierung und Anzahl der Schließfächer. Nützlich, um ein
verlorenes oder gestohlenes Telefon wiederzufinden.

```text
hirzla appareil liste
```

```sh
hirzla appareil liste
```

### `appareil ajouter` { #appareil-ajouter }

Seit 2.1.0. Bestätigt ein neues Gerät in Ihrem Konto, von einem an den Server angebundenen
Bestätigungsgerät aus. Verlangt ein Terminal.

```text
hirzla appareil ajouter CODE
```

CODE: 20-stelliger Code, den das neue Gerät anzeigt (`hirzla coffres enroler`). Vergleichen Sie
den auf beiden Geräten angezeigten Fingerabdruck Ihres Mitgliedsschlüssels, tippen Sie `oui`;
dann wartet die CLI höchstens 10 Minuten, bis das neue Gerät fertig ist. Ihr Arbeitsplatz muss
mindestens ein geteiltes Schließfach haben; das neue Gerät erhält die geteilten Schließfächer,
nicht Ihr persönliches Schließfach.

```sh
hirzla appareil ajouter ABCD2EFGH3IJKL4MNOP5
```

### `appareil revoquer` { #appareil-revoquer }

Widerruft ein anderes auf Ihren Namen registriertes Gerät (verloren, gestohlen oder unbekannt),
von einem Bestätigungsgerät aus. Die Schlüssel der betroffenen Schließfächer werden erneuert. Der
Widerruf ist endgültig.

```text
hirzla appareil revoquer APPAREIL [--oui]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--oui` | keiner | nicht gesetzt | Ohne Bestätigungsabfrage. Ohne Terminal Pflicht. |

```sh
hirzla appareil revoquer 5e0d1f2a3b4c5d6e7f8091a2b3c4d5e6
```

## Organisation { #organisation }

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch in keiner veröffentlichten Version (2.2.0).

Die `organisation`-Befehle verwalten die Kontotypen (intern, externer Dienstleister, Maschine) und die
Organisationsrichtlinie eines Servers. Sie sind in keiner veröffentlichten Version enthalten;
ihre Form kann sich noch ändern. Siehe
[Kontotypen und Organisationsrichtlinie](../equipe/organisation.md).

```text
hirzla organisation politique
hirzla organisation creer-politique
hirzla organisation confirmer EMPREINTE
hirzla organisation comptes
hirzla organisation type MEMBRE interne|prestataire|machine [--echeance DATE]
hirzla organisation proposer FICHIER
```

| Befehl | Vorgesehene Wirkung |
| --- | --- |
| `organisation politique` | Auf den Tresor angewandte Richtlinie: Kontotyp, Ablaufdatum, Richtlinien-Schließfach, Regeln und übernommene Einstellungen. |
| `organisation creer-politique` | Legt das Richtlinien-Schließfach an (einmalig) und schreibt seine Kennung und seinen Fingerabdruck, die dem Serveradministrator zu übermitteln sind. |
| `organisation confirmer` | Bestätigt den außerhalb des Kanals verglichenen Fingerabdruck des Richtlinien-Schließfachs. |
| `organisation comptes` | Konten und Typen (Eigentümer des Richtlinien-Schließfachs). |
| `organisation type` | Gibt einem Konto seinen Typ. `--echeance`: `AAAA-MM-JJ` (Tagesende, UTC) oder `AAAA-MM-JJTHH:MMZ`, nur für `prestataire` oder `machine`. |
| `organisation proposer` | Liest eine Regeldatei (Abschnitte `[interne]`, `[prestataire]`, `[machine]`, Zeilen `clé = valeur`) und bereitet eine Zustimmungsanfrage vor, die andere Eigentümer signieren. |
