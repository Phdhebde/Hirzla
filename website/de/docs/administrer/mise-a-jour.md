---
title: hirzlad aktualisieren
description: "hirzlad, den Server des Passwort-Managers Hirzla, aktualisieren: Reihenfolge von Server und Arbeitsplätzen, hirzla-audit-verify, Datenverzeichnis."
---

# `hirzlad` aktualisieren

Diese Seite beschreibt die Aktualisierung des Servers `hirzlad` und des Werkzeugs
`hirzla-audit-verify` sowie die einzuhaltende Reihenfolge zwischen Server und Arbeitsplätzen.

`hirzlad` aktualisiert sich nicht selbst: Er baut keine ausgehende Verbindung auf und ist nicht in
den Offline-Aktualisierungspaketen der Arbeitsplätze (`.hirzla-maj`) enthalten. Sie ersetzen die
Binärdatei selbst.

!!! danger "2.3.0: Sichern Sie das Datenverzeichnis vor der Aktualisierung"
    `hirzlad` 2.3.0 hebt das Datenverzeichnis auf **Version 6**, sobald ein
    Richtlinien-Schließfach der Organisation registriert wird
    (`hirzlad admin casier-de-politique`). Ein in 2.3.0 per `init` angelegtes Verzeichnis ist
    von Anfang an in Version 6.

    Dieser Wechsel ist **unumkehrbar**: Ein `hirzlad` 2.2.0 oder älter **lehnt** dieses
    Verzeichnis danach **ab**, und kein Befehl bringt es auf Version 5 zurück. Der einzige Weg
    zurück ist die Wiederherstellung der Sicherung. Erstellen Sie daher eine Kaltsicherung des
    Datenverzeichnisses, **bevor** Sie 2.3.0 installieren ([Sicherung](sauvegarde.md)).

    Bevor Sie Regel 11 (Schlüssel `source_maj`) in eine Organisationsrichtlinie aufnehmen,
    aktualisieren Sie `hirzla-audit-verify` und alle Arbeitsplätze: Ein Arbeitsplatz mit 2.2.0
    oder älter weigert sich, einen Tresor zu öffnen, dessen Richtlinie diese Regel enthält.

## In welcher Reihenfolge { #dans-quel-ordre }

Das Synchronisierungsprotokoll bleibt seit Version 1.0.0 in Version 1 (2.3.0 fügt nur
kompatible Erweiterungen hinzu): Ein Arbeitsplatz und ein Server unterschiedlicher Versionen
verstehen sich weiterhin. Einige Funktionen erfordern jedoch
einen aktuellen Server. **Wenn die Versionshinweise verlangen, den Server zu aktualisieren, tun Sie
das vor den Arbeitsplätzen.**

| Version | Anweisung für den Server |
| --- | --- |
| 2.1.0 | **Aktualisieren Sie den Server.** Er benachrichtigt ein widerrufenes Gerät, das dann bei seiner nächsten Verbindung seinen Tresor löscht. Ein älterer Server lehnt das Gerät weiterhin ab, ohne es etwas löschen zu lassen. |
| 2.2.0 | **Aktualisieren Sie den Server.** Korrekturen an Ressourcengrenzen aus einer internen Prüfung (Kontingent für Teilstücke angehängter Dateien, Frame-Größe vor der Authentifizierung, Sperre des Datenverzeichnisses, begrenzte Warteschlange der Verwaltungsereignisse). |
| 2.3.0 | **Sichern Sie das Datenverzeichnis vor der Aktualisierung** (Wechsel auf Version 6, unumkehrbar, siehe oben). Aktualisieren Sie `hirzla-audit-verify` zusammen mit dem Server. Aktualisieren Sie alle Arbeitsplätze, bevor Sie Regel 11 (Schlüssel `source_maj`) in eine Organisationsrichtlinie aufnehmen: Ein Arbeitsplatz mit 2.2.0 oder älter weigert sich, einen Tresor zu öffnen, dessen Richtlinie sie enthält. |
| 2.4.0 | **Aktualisieren Sie `hirzla-audit-verify` zusammen mit dem Server**: Ein älteres Werkzeug lehnt ein Protokoll mit den Ereignissen 4 oder 46 ab. Das Audit-Protokoll wechselt ab 64 MiB die Datei: Passen Sie Skripte an, die nur `server.log` lesen, und archivieren Sie die geschlossenen Dateien, die der Server nie löscht. Das Kontingent für angehängte Dateien beträgt nun 1 GiB je Schließfach und 4 GiB für den gesamten Server. |

Lesen Sie vor der Aktualisierung die Hinweise zu jeder Version auf der
[Seite der Versionen](https://github.com/Phdhebde/Hirzla/releases/latest).

## `hirzla-audit-verify` gleichzeitig aktualisieren { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

Das Archiv des Servers enthält auch `hirzla-audit-verify`. Installieren Sie beide immer zusammen,
auf dem Server und auf dem Arbeitsplatz, der das Audit-Protokoll prüft: Eine ältere Version des
Werkzeugs lehnt ein Protokoll ab, das einen ihr unbekannten Ereignistyp enthält
(`version ou type d'événement inconnu`).

- Version 2.2.0 fügt das Ereignis 45 (`admin_events_dropped`) hinzu: Ein älteres Werkzeug lehnt
  das Protokoll ab, sobald dieses Ereignis darin vorkommt.
- Version 2.3.0 fügt die Ereignisse 26 (`account_kind_set`) und 27 (`org_policy_changed`)
  hinzu: Aktualisieren Sie das Werkzeug, bevor Sie ein Richtlinien-Schließfach registrieren,
  einem Konto einen Typ geben oder eine Richtlinie veröffentlichen. Es akzeptiert außerdem die
  an `--known-checkpoint` übergebene Datei von `hirzlad admin point-de-controle` unverändert.
- Version 2.4.0 fügt die Ereignisse 4 (`authentication_failures_grouped`) und 46
  (`admin_login_failures_grouped`) hinzu: Ein älteres Werkzeug lehnt ein Protokoll ab, das sie
  enthält.

## Vorgehen { #procedure }

1. Lesen Sie die Versionshinweise.
2. Laden Sie das neue Archiv herunter und prüfen Sie es ([Installieren](installer.md)).
3. Benachrichtigen Sie die Treuhänder: Der Server muss nach dem Neustart entsiegelt werden.
4. Stoppen Sie den Server: `hirzlad admin arreter $ADM` (oder `systemctl stop hirzlad`).
5. Erstellen Sie eine Kaltsicherung des Datenverzeichnisses ([Sicherung](sauvegarde.md)).
6. Ersetzen Sie die beiden ausführbaren Dateien:

    ```sh
    sudo install -m 0755 hirzlad-<version>-linux-x86_64/hirzlad \
        hirzlad-<version>-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

7. Starten Sie den Server neu und lassen Sie ihn dann entsiegeln ([Siegel](sceau.md)).
8. Prüfen Sie den Zustand mit `hirzlad admin etat` und dann das Audit-Protokoll mit der neuen
   Version von `hirzla-audit-verify`.
9. Aktualisieren Sie anschließend die Arbeitsplätze
   ([Aktualisierung der Arbeitsplätze](../installer/mise-a-jour.md)). Nehmen Sie Regel 11
   (Schlüssel `source_maj`) erst in die Organisationsrichtlinie auf, wenn alle Arbeitsplätze
   2.3.0 oder neuer haben.

## Zur vorherigen Version zurückkehren { #revenir-a-la-version-precedente }

Bis Version 2.2.0 bleibt das Datenverzeichnis in Version 5: Es genügt, die vorherige ausführbare
Datei wieder einzusetzen. Mit 2.3.0 gilt das weiterhin, solange kein Richtlinien-Schließfach
registriert ist. Sobald das Verzeichnis in Version 6 ist, lehnt ein `hirzlad` 2.2.0 oder älter
es ab: Nur die vor der Aktualisierung erstellte Sicherung ermöglicht die Rückkehr, und eine
Wiederherstellung hat Folgen für die Arbeitsplätze
([Sicherung und Wiederherstellung](sauvegarde.md)).

Arbeitsplätze mit Version 2.2.0 oder älter lehnen außerdem Einladungslinks in Version 2 ab, die
erzeugt werden, sobald ein Richtlinien-Schließfach registriert ist; `hirzlad invitation --v1`
erzeugt weiterhin einen Link in Version 1 ([Konten und Einladungen](comptes.md)).
