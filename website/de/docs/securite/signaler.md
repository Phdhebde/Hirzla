---
title: Eine Sicherheitslücke melden
description: "Eine Sicherheitslücke im Passwort-Manager Hirzla melden: private Meldung über GitHub oder contact@hirzla.fr, Antwortfrist, unterstützte Versionen."
---

# Eine Sicherheitslücke melden

Diese Seite erklärt, wie Sie eine Sicherheitslücke in Hirzla melden. Kurz gesagt: Veröffentlichen
Sie nichts, nutzen Sie die private Meldung von GitHub oder schreiben Sie an **contact@hirzla.fr**
mit „Sécurité“ im Betreff. Das Projekt bestätigt den Eingang innerhalb von 3 Werktagen. Die
maßgebliche Richtlinie ist
[`SECURITY.md`](https://github.com/Phdhebde/Hirzla/blob/main/SECURITY.md).

## Wie Sie melden { #comment-signaler }

1. **Eröffnen Sie kein öffentliches Ticket** und veröffentlichen Sie die Sicherheitslücke nicht vor
   ihrer Behebung.
2. Nutzen Sie vorzugsweise die
   [private Meldung von GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
   (Reiter **Security** › **Report a vulnerability** des Repositorys).
3. Ohne GitHub-Konto schreiben Sie an **contact@hirzla.fr**, mit „Sécurité“ im Betreff.
4. Geben Sie an:
    - die Version von Hirzla (`hirzla --version` oder den Namen der installierten Datei);
    - das Betriebssystem und seine Version;
    - die Schritte, um das Problem nachzustellen;
    - die Auswirkung, die Sie annehmen.

Das Projekt bestätigt den Eingang innerhalb von **3 Werktagen**.

!!! warning "Einschränkung"
    Eine verschlüsselte Nachricht kann noch nicht gesendet werden: Der dafür vorgesehene
    GPG-Schlüssel ist nicht veröffentlicht (nur sein Fingerabdruck steht in `SECURITY.md`). Ist
    Ihre Meldung sensibel, nutzen Sie lieber die private Meldung von GitHub und fügen Sie kein
    echtes Geheimnis bei.

## Was in den Geltungsbereich fällt { #ce-qui-entre-dans-le-perimetre }

Alles, was es ermöglicht:

- ein Geheimnis ohne Berechtigung zu lesen;
- sich eine Rolle anzumaßen;
- das Audit-Protokoll zu fälschen;
- einen nicht legitimen öffentlichen Schlüssel akzeptieren zu lassen;
- einen Schlüssel aus dem Kern herauszuholen.

Bereits erklärte Grenzen (siehe [Bedrohungsmodell und Grenzen](modele-de-menace.md)), etwa ein
kompromittierter Rechner bei geöffnetem Tresor, sind an sich keine Sicherheitslücken. Ein Weg, sie
zu verschärfen oder zu umgehen, ist es schon.

## Unterstützte Versionen { #versions-prises-en-charge }

Nur die **zuletzt veröffentlichte Version** erhält Sicherheitskorrekturen: derzeit 2.2.0.
Aktualisieren Sie, bevor Sie ein Problem melden, und prüfen Sie, ob es weiterhin besteht (siehe
[Aktualisieren](../installer/mise-a-jour.md)).

Die Anwendungen für Android und iOS gehören nicht zu den veröffentlichten Dateien: Sie werden in
diesem Rahmen nicht unterstützt.

## Bei einem Problem, das keine Sicherheitslücke ist { #pour-un-probleme-qui-nest-pas-une-faille }

Für eine Frage, einen Fehler ohne Sicherheitsauswirkung oder einen Vorschlag schreiben Sie an
contact@hirzla.fr. Siehe auch [Das Projekt](../aide/projet.md).
