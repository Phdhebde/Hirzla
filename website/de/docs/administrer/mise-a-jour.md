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

## In welcher Reihenfolge { #dans-quel-ordre }

Das Synchronisierungsprotokoll hat sich seit Version 1.0.0 nicht geändert: Ein Arbeitsplatz und ein
Server unterschiedlicher Versionen verstehen sich weiterhin. Einige Funktionen erfordern jedoch
einen aktuellen Server. **Wenn die Versionshinweise verlangen, den Server zu aktualisieren, tun Sie
das vor den Arbeitsplätzen.**

| Version | Anweisung für den Server |
| --- | --- |
| 2.1.0 | **Aktualisieren Sie den Server.** Er benachrichtigt ein widerrufenes Gerät, das dann bei seiner nächsten Verbindung seinen Tresor löscht. Ein älterer Server lehnt das Gerät weiterhin ab, ohne es etwas löschen zu lassen. |
| 2.2.0 | **Aktualisieren Sie den Server.** Korrekturen an Ressourcengrenzen aus einer internen Prüfung (Kontingent für Teilstücke angehängter Dateien, Frame-Größe vor der Authentifizierung, Sperre des Datenverzeichnisses, begrenzte Warteschlange der Verwaltungsereignisse). |

Lesen Sie vor der Aktualisierung die Hinweise zu jeder Version auf der
[Seite der Versionen](https://github.com/Phdhebde/Hirzla/releases/latest).

## `hirzla-audit-verify` gleichzeitig aktualisieren { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

Das Archiv des Servers enthält auch `hirzla-audit-verify`. Installieren Sie beide immer zusammen,
auf dem Server und auf dem Arbeitsplatz, der das Audit-Protokoll prüft: Eine ältere Version des
Werkzeugs lehnt ein Protokoll ab, das einen ihr unbekannten Ereignistyp enthält
(`version ou type d'événement inconnu`).

- Version 2.2.0 fügt das Ereignis 45 (`admin_events_dropped`) hinzu: Ein älteres Werkzeug lehnt
  das Protokoll ab, sobald dieses Ereignis darin vorkommt.
- Die nächste Version fügt die Ereignisse 26 und 27 hinzu.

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
   ([Aktualisierung der Arbeitsplätze](../installer/mise-a-jour.md)).

## Zur vorherigen Version zurückkehren { #revenir-a-la-version-precedente }

Bis Version 2.2.0 bleibt das Datenverzeichnis in Version 5: Es genügt, die vorherige ausführbare
Datei wieder einzusetzen. Die in Schritt 5 erstellte Sicherung bleibt die Rettung, falls das
Verzeichnis die Version gewechselt hat, aber eine Wiederherstellung hat Folgen für die
Arbeitsplätze ([Sicherung und Wiederherstellung](sauvegarde.md)).

## Nächste Version: Datenverzeichnis in Version 6 { #prochaine-version-repertoire-de-donnees-en-version-6 }

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).

!!! danger "Unumkehrbare Änderung"
    Die nächste Version hebt das Datenverzeichnis bei der ersten Registrierung, die das erfordert,
    auf **Version 6**: der Registrierung des Richtlinien-Schließfachs der Organisation
    (`hirzlad admin casier-de-politique`). Ein mit dieser Version per `init` angelegtes
    Verzeichnis ist von Anfang an in Version 6. Ein `hirzlad` 2.2.0 oder älter **lehnt** dieses
    Verzeichnis danach **ab**, und kein Befehl bringt es auf Version 5 zurück.

    Erstellen Sie vor der Registrierung des Richtlinien-Schließfachs eine Kaltsicherung und
    vergewissern Sie sich, dass Sie nicht zu einer älteren Version zurückkehren werden.
    Arbeitsplätze mit Version 2.2.0 oder älter lehnen außerdem Einladungslinks in Version 2 ab;
    `hirzlad invitation --v1` erzeugt weiterhin einen Link in Version 1
    ([Konten und Einladungen](comptes.md)).
