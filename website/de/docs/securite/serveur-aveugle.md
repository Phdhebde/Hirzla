---
title: Blinder Server und Schlüsseltransparenz
description: "Was der Server hirzlad von Hirzla sieht und was nicht: Ende-zu-Ende-Verschlüsselung, durch Schlüssel getragene Rollen, Transparenzprotokoll der Schlüssel."
---

# Blinder Server und Schlüsseltransparenz

Diese Seite erklärt, was der Server `hirzlad` sieht, was er nicht sieht und wie die Arbeitsplätze
einen betrügenden Server erkennen. Zusammengefasst: `hirzlad` leitet Operationen weiter, die auf
den Arbeitsplätzen verschlüsselt und signiert wurden; er besitzt keinen Schließfachschlüssel, kann
weder ein Geheimnis lesen noch sich ein Recht zuweisen, und ein Transparenzprotokoll erlaubt den
Arbeitsplätzen, einen untergeschobenen Schlüssel zu entdecken.

## Was `hirzlad` sieht und was nicht { #ce-que-voit-hirzlad-et-ce-quil-ne-voit-pas }

| Der Server sieht | Der Server sieht nicht |
| --- | --- |
| Die (zufälligen) Kennungen der Mitglieder, Geräte und Schließfächer | Den Inhalt der Geheimnisse, ihren Verlauf |
| Die Größen der Operationen, aufgefüllt | Titel, Benutzernamen, Adressen, Notizen |
| Die Verbindungszeiten, das Datum der letzten Authentifizierung (auf den Tag) | Die Namen der Schließfächer |
| Den Graph der Operationen (was wovon abhängt), die Kompaktierungsbestätigungen | Die Schließfach- und Datenschlüssel |
| Den Anzeigenamen, den sich jedes Mitglied gewählt hat (optional) | Das Master-Passwort, das Wiederherstellungskit |
| Die **öffentlichen** Schlüssel der Mitglieder und Geräte | Die privaten Schlüssel |

Jeder Datensatz wird zusätzlich ein zweites Mal mit einem Speicherschlüssel des Servers versiegelt,
der seinerseits durch das Siegel geschützt ist (Shamir-Teilung auf Treuhänder, siehe
[Siegel und Entsiegelung](../administrer/sceau.md)). Ein verschobener, umsortierter oder von einem
anderen Server kopierter Datensatz lässt sich nicht öffnen. Diese zweite Versiegelung ist nicht
das, was die Geheimnisse schützt: Sie sind bereits auf dem Arbeitsplatz verschlüsselt. Das
Audit-Protokoll des Servers dagegen liegt bauartbedingt im Klartext vor (ohne Schlüssel prüfbar)
und enthält kein Geheimnis.

Ein Test im Repository simuliert eine **vollständige Kompromittierung** des Servers (Zugriff auf
alles, was er speichert, und auf seine Schlüssel) und prüft, dass er kein Geheimnis entsiegelt und
keine Zuweisung fälscht. Ein weiterer Test prüft unter `strace`, dass `hirzlad` keine ausgehende
Verbindung öffnet.

## Durch Schlüssel getragene Rollen { #des-roles-portes-par-des-cles }

Ein Recht ist keine Zeile in einer Datenbank des Servers: Es ist ein Schlüssel oder eine Signatur.

- Ein Schließfach zu **lesen** setzt voraus, eine Hülle seines Schlüssels zu besitzen, hybrid
  (ML-KEM-1024 + P-384) für eines Ihrer Geräte verschlüsselt.
- **Schreiben** setzt eine Gerätesignatur voraus, die die anderen Arbeitsplätze anhand der bereits
  erhaltenen Zuweisungen akzeptieren.
- Die **Zuweisungen** werden von einem Eigentümer des Schließfachs signiert. Der Server kann keine
  erzeugen.
- Es gibt sechs Rollen: `Owner` (Eigentümer), `Manager` (Verwalter), `Editor`, `Reader`,
  `BlindUser` (Benutzer ohne Offenlegung, für den Bastion-Host Hornn) und `Auditor`, Schließfach
  für Schließfach zugewiesen. Die Ebenen Organisation und Geheimnis sowie die Gruppen sind
  spezifiziert (ADR 0020) und werden von der Rechte-Engine verstanden, aber noch kein Client weist
  sie zu.

Der Kern prüft die Rechte, bevor er eine Operation ausgibt; der Server filtert zusätzlich, aber
seine Entscheidung ist nicht die, die schützt. Siehe
[Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md).

!!! warning "Einschränkung"
    Die Organisationsrichtlinie (Kontotypen, Regeln) ist signiert, wird aber vom Kern des
    Arbeitsplatzes angewendet: Ein veränderter Client kann sie ignorieren.

## Das Transparenzprotokoll der Schlüssel { #le-registre-de-transparence-des-cles }

In einem Ende-zu-Ende-verschlüsselten System verteilt der Server die öffentlichen Schlüssel. Würde
er einen unterschieben, erhielte er das nächste Teilen. Das Protokoll macht ein solches
Unterschieben erkennbar.

### Wie es funktioniert { #comment-il-fonctionne }

- `hirzlad` führt ein Protokoll, an das **nur angefügt** wird: Schlüssel jedes Mitglieds,
  Zertifikat jedes Geräts, jeder Gerätewiderruf, jedes Entfernen eines Mitglieds aus einem
  Schließfach, Profil (Anzeigename) jedes Mitglieds.
- Die Einträge bilden einen Merkle-Baum (RFC 9162) mit SHA-384. Nach jedem Anfügen signiert der
  Server einen **Kopf** (Größe und Wurzel) mit seinem hybriden Schlüssel, den die Arbeitsplätze
  gepinnt haben.
- Jeder Arbeitsplatz im Server-Modus **repliziert alle Einträge**, berechnet die Wurzel selbst neu
  und bewahrt den letzten Kopf auf. Er prüft, dass ein Empfänger mit dem richtigen Schlüssel
  eingetragen ist, bevor er ihm einen Schließfachschlüssel umhüllt.

### Was es erkennt { #ce-quil-detecte }

| Situation | Was der Arbeitsplatz tut |
| --- | --- |
| Ein gefälschter Mitgliedsschlüssel oder ein Gerät, ein Widerruf oder ein Anzeigename, der ohne Ihr Wissen in Ihrem Namen eingetragen wurde | Warnung; die Anwendung bietet an, das unbekannte Gerät zu widerrufen |
| Eine abweichend neu berechnete Wurzel, eine schrumpfende Größe, ein veränderter Eintrag, eine verletzte Regel des Protokolls, ein unvereinbarer Kopf eines anderen Arbeitsplatzes | Protokoll als **verdächtig** markiert: kein neues Teilen und keine neue Zuweisung mehr bis zu einer Entscheidung der Administration. Lesen und Schreiben gehen weiter |
| Ein Zurücksetzen des Servers (Wiederherstellung aus einer Sicherung) nach einem Neustart | Verdächtiges Protokoll |
| Ein empfangener Schlüssel, der vom eingetragenen abweicht | Hülle abgelehnt, Warnung |
| Ein angekündigter, aber länger als eine Stunde zurückgehaltener Widerruf | Das Schließfach wird schreibgeschützt (eingefroren) |
| Ihr eigenes Gerät ist nach einer Stunde nicht eingetragen | Warnung „inscription retenue“ (*Eintragung zurückgehalten*) |

Ein verdächtiges Protokoll wird nie von selbst wieder gesund. Siehe
[Quarantäne, Einfrieren, verdächtiges Protokoll](../equipe/alertes.md).

### Was es nicht erkennt { #ce-quil-ne-detecte-pas }

- **Vor dem ersten empfangenen Kopf** beruht die Prüfung auf dem Vertrauen beim ersten Kontakt:
  Vergleichen Sie über einen separaten Kanal den Fingerabdruck des Servers beim Verbinden und den
  eines Mitglieds vor dem ersten sensiblen Teilen.
- Ein neuer Arbeitsplatz erkennt keinen aus einer Sicherung wiederhergestellten Server.
- Das Protokoll sagt nicht, dass die Inhaberin oder der Inhaber eines Schlüssels die Person ist,
  für die Sie sie halten: Nur der über einen separaten Kanal verglichene Fingerabdruck beweist das.
- Das Protokoll dient der Erkennung, nicht der Verhinderung: Ein gestohlenes und entsperrtes
  Zertifizierungsgerät kann ein fremdes Gerät eintragen; Sie werden davor gewarnt.

!!! warning "Einschränkung"
    **Austausch von Köpfen zwischen Arbeitsplätzen: teilweise.** Die Spezifikation sieht vor, dass
    jeder Arbeitsplatz regelmäßig seinen Kopf des Protokolls in einer Operation `Checkpoint`
    veröffentlicht, damit eine Gabelung (zwei verschiedene Protokolle, die zwei Arbeitsplätzen
    gezeigt werden) beweisbar wird. In 2.2.0 **prüft** der Kern die empfangenen
    `Checkpoint`-Köpfe, **gibt aber selbst keine aus**. Eine abweichende Sicht, die zwei
    Arbeitsplätzen, die nicht miteinander kommunizieren, dauerhaft gezeigt wird, wird auf diesem
    Weg also nicht erkannt. Kein externer Zeuge zeichnet die Köpfe mit.

Vollständige Spezifikation:
[`docs/transparence.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) (auf Französisch).

## Quorum, Quarantäne und Einfrieren { #quorum-quarantaine-et-gel }

| Mechanismus | Zusammengefasst |
| --- | --- |
| **Quorum** | Ein Eigentümer kann allein nur einen jüngeren Eigentümer entfernen. Einen dienstälteren Eigentümer zu entfernen erfordert die Zustimmung anderer Eigentümer (standardmäßig 2, von 2 bis 16). Die Zustimmungsanfragen laufen versiegelt über den Server; die betroffene Person erhält ein gleich großes Köderpaket, damit der Server nicht erkennen kann, wer betroffen ist |
| **Quarantäne** | Ein mit einem Entfernen konkurrierender Schreibvorgang („gleichzeitig“ geschrieben) wird beiseitegelegt. Ein Eigentümer kann ihn annehmen; andernfalls wird er nach 7 Tagen automatisch verworfen |
| **Einfrieren** | Trifft ein vom Protokoll angekündigter Widerruf nicht innerhalb einer Stunde ein, setzt der Arbeitsplatz seine Schreibvorgänge im Schließfach aus und umhüllt keinen Schlüssel mehr für das betroffene Mitglied |

Einzelheiten: [Zustimmungen und Quorum](../equipe/accords.md) und
[Quarantäne, Einfrieren, verdächtiges Protokoll](../equipe/alertes.md).

## Widerruf { #revocation }

- **Ein Gerät widerrufen**: Der Mitgliedsschlüssel signiert den Widerruf, der Schlüssel jedes
  betroffenen Schließfachs wird gewechselt, und die Liste **Vos appareils** (*Ihre Geräte*) zeigt
  die Geheimnisse an, die das Gerät lesen konnte und die geändert werden müssen. Bei seiner
  nächsten Verbindung prüft das widerrufene Gerät den Widerruf und löscht seine geteilten
  Schließfächer und seine Serververbindung. Dieses Löschen ist kooperativ: Ein offline
  gebliebenes oder verändertes Gerät wendet es nicht an. Der Server kann es ohne einen mit dem
  Mitgliedsschlüssel signierten Widerruf nicht auslösen.
- **Ein Mitglied aus einem Schließfach entfernen**: Der Schlüssel des Schließfachs wird gewechselt,
  und die Geheimnisse werden nach und nach bei den Schreibvorgängen neu versiegelt. Was das Mitglied
  bereits gelesen hat, bleibt in seinem Besitz.

Siehe [Ihre Geräte: hinzufügen, widerrufen, verlorenes Gerät](../equipe/appareils.md).
