---
title: Sicherung und Wiederherstellung
description: Den Server hirzlad des Passwort-Managers Hirzla sichern und verstehen, was eine Wiederherstellung für das Transparenzprotokoll der Schlüssel bedeutet.
---

# Sicherung und Wiederherstellung

Diese Seite erklärt, was auf dem Server `hirzlad` zu sichern ist, wie Sie eine konsistente Kopie
erhalten, und vor allem, was eine Wiederherstellung auslöst: Die Arbeitsplätze erkennen sie, und
diese Erkennung hat dauerhafte Folgen.

## Was zu sichern ist { #quoi-sauvegarder }

| Element | Wo | Hinweis |
| --- | --- | --- |
| Gesamtes Datenverzeichnis | `--data`: `hirzlad.seal`, `records.log`, `audit/` | Unverzichtbar. `hirzlad.seal` und `audit/` liegen im Klartext vor (Metadaten), `records.log` ist versiegelt. |
| TLS-Zertifikate und -Schlüssel des Servers | Zum Beispiel `/etc/hirzlad/tls/` | Die privaten Schlüssel sind sensibel: Verschlüsseln Sie die Sicherung. |
| Zertifikate der Zertifizierungsstellen | CA des Standorts, Verwaltungs-CA | Ihre privaten Schlüssel werden getrennt aufbewahrt, außerhalb des Servers. |
| Audit-Kontrollpunkte und Prüfschlüssel | Verwaltungsarbeitsplatz | Sie dienen dazu, das wiederhergestellte Protokoll zu prüfen ([Audit-Protokoll](audit.md)). |
| Zeile `fingerprint` von `hirzlad init` | Ihre Betriebsdokumentation | Um sie an die Mitglieder weiterzugeben ([Konten](comptes.md)). |

`hirzlad.lock` ist eine leere Sperrdatei: Sie müssen sie nicht sichern, `hirzlad` legt sie neu an.
`records.log.tmp` ist, falls vorhanden, ein laufendes Neuschreiben: `hirzlad` löscht die Datei beim
Start.

**Die Anteile des Siegels gehören nicht zur Sicherung.** Sie bleiben bei den Treuhändern. Ohne
das Quorum an Anteilen kann eine Sicherung nicht entsiegelt werden; mit Anteilen und Sicherung
zusammen kann jeder den Server entsiegeln. Bewahren Sie sie nie zusammen auf.

## Eine konsistente Kopie erhalten { #obtenir-une-copie-coherente }

`hirzlad` schreibt `records.log` bei der Entsiegelung vollständig neu und immer dann, wenn 64 MiB
zu bereinigen sind (temporäre Datei, dann Umbenennung), und schreibt `hirzlad.seal` auf dieselbe
Weise. Eine Kopie im laufenden Betrieb kann daher einen Zwischenzustand erfassen.

Die sichere Methode ist die **Kaltkopie**:

1. Stoppen Sie den Server: `hirzlad admin arreter $ADM` (oder `systemctl stop hirzlad`).
2. Kopieren Sie das gesamte Datenverzeichnis, zum Beispiel mit `tar` oder `rsync -a`.
3. Starten Sie den Server neu und lassen Sie ihn von den Treuhändern entsiegeln
   ([Siegel](sceau.md)).

Jeder Stopp erzwingt also eine Entsiegelung. Ein Dateisystem-Snapshot (LVM, ZFS, Btrfs), der in
einem Zug über das gesamte Datenverzeichnis gezogen wird, ergibt ein Abbild, das einem harten
Stopp entspricht, von dem `hirzlad` wieder anlaufen kann (ein unvollständiger Datensatz wird beim
Start abgeschnitten); diese Methode beschreibt das Projekt nicht, testen Sie sie, bevor Sie sich
darauf verlassen.

## Was eine Wiederherstellung bedeutet { #ce-quimplique-une-restauration }

Die Arbeitsplätze vertrauen dem Server nicht blind. Jeder repliziert das **Transparenzprotokoll
der Schlüssel** und bewahrt den letzten signierten Kopf auf, den er geprüft hat. Eine Sicherung
wiederherzustellen bedeutet, ein kürzeres Protokoll vorzulegen als das, das diese Arbeitsplätze
bereits gesehen haben.

| Was geschieht | Einzelheiten |
| --- | --- |
| Erkennung | Jeder Arbeitsplatz, der nach dem Datum der Sicherung synchronisiert hat, stellt fest, dass das Protokoll kürzer geworden ist, und markiert es als **verdächtig**. |
| Wirkung auf diese Arbeitsplätze | „Registre suspect : partage suspendu“ (*Verdächtiges Protokoll: Teilen ausgesetzt*). Kein neues geteiltes Schließfach mehr, keine neue Rollenzuweisung und keine neue Schlüsselhülle. Lesen und Schreiben in den bestehenden Schließfächern gehen weiter. |
| Dauer | **Endgültig.** Ein verdächtiges Protokoll wird nicht von selbst wieder als gesund eingestuft, und derzeit erlaubt kein Befehl und kein Bildschirm, diesen Zustand zu verlassen. |
| Nicht betroffene Arbeitsplätze | Ein Arbeitsplatz, der seit der Sicherung nicht synchronisiert hat, oder ein neuer Arbeitsplatz, der danach beitritt, erkennt nichts. |
| Verlorene Daten | Die nach der Sicherung empfangenen Operationen fehlen auf dem Server. Laut Protokoll sendet jeder Arbeitsplatz seine eigenen veröffentlichten Operationen erneut, die der Server verloren hat: Die Wiederaufnahme hängt von den noch betriebenen Arbeitsplätzen ab, und das Projekt beschreibt sie nicht als erprobtes Wiederherstellungsverfahren. |

Selbst die jüngste Sicherung löst die Warnung aus, sobald ein Arbeitsplatz nach ihr synchronisiert
hat. Außerdem erkennt der Server selbst nicht, dass sein `records.log` gekürzt oder durch eine
ältere Fassung ersetzt wurde: Nur die Arbeitsplätze bemerken es.

!!! warning "Einschränkung"
    Das Verlassen des Zustands „verdächtiges Protokoll“ ist nicht programmiert. Die Spezifikation
    sieht eine ausdrückliche Entscheidung der Administration vor (Serverwechsel oder neuer
    gepinnter Serverschlüssel), aber kein Werkzeug setzt sie um. Nach einer Wiederherstellung
    bleibt das Teilen auf den betroffenen Arbeitsplätzen ausgesetzt.

## Empfehlungen { #recommandations }

- **Vermeiden Sie es, wiederherstellen zu müssen.** Legen Sie das Datenverzeichnis auf einen
  redundanten Speicher (RAID, replizierter Datenträger) und überwachen Sie den Speicherplatz: Das
  ist der wichtigste Schutz, denn `hirzlad` repliziert sich nicht.
- **Sichern Sie trotzdem**, kalt, in regelmäßigen Abständen und vor jeder Aktualisierung: Eine
  Sicherung bleibt die einzige Rettung bei einem Totalverlust der Festplatte.
- **Bevor Sie wiederherstellen**, wägen Sie die Folge ab: Die Arbeitsplätze, die seitdem
  synchronisiert haben, markieren das Protokoll als verdächtig, ohne Rückweg. Ist der
  ursprüngliche Server nur nicht verfügbar, reparieren Sie ihn lieber.
- **Nach einer Wiederherstellung** informieren Sie alle Mitglieder: Erklären Sie die Warnung
  „Registre suspect“, bitten Sie sie zu synchronisieren und erfassen Sie die betroffenen
  Arbeitsplätze. Dokumentieren Sie die Wiederherstellung (Datum der Sicherung, Datum der
  Wiederinbetriebnahme), damit die Warnung einem bekannten Vorgang zugeordnet werden kann und
  nicht einem Angriff.
- **Prüfen Sie das wiederhergestellte Audit-Protokoll** mit Ihren aufbewahrten Kontrollpunkten:
  Auch es ist kürzer, und ein `--known-checkpoint`, der nach der Sicherung liegt, wird abgelehnt,
  was zu erwarten ist.
- Blockiert der verdächtige Zustand die Teamarbeit, besteht der einzige Ausweg derzeit darin,
  einen neuen Server zu installieren. Ein bereits mit einem Server verbundener Tresor kann keinem
  anderen beitreten: Jedes Mitglied legt einen neuen Tresor an, der mit dem neuen Server verbunden
  ist ([Mehrere Tresore](../utiliser/plusieurs-coffres.md)), danach werden die geteilten
  Schließfächer neu angelegt, erneut geteilt und ihre Geheimnisse neu eingegeben. Der
  verschlüsselte Export gilt noch nicht für geteilte Schließfächer. Diese Migration ist aufwendig:
  Sie allein rechtfertigt es, Wiederherstellungen zu vermeiden.

Siehe auch [Quarantäne, Einfrieren, verdächtiges Protokoll](../equipe/alertes.md) für das, was die
Mitglieder sehen, und [Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).
