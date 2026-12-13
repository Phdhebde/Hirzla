---
title: Wiederherstellungskit und Master-Passwort
description: Mit einem mehrteiligen Wiederherstellungskit für ein vergessenes Master-Passwort vorsorgen, den Passwort-Tresor damit öffnen und das Passwort ändern.
---

# Wiederherstellungskit und Master-Passwort

Ohne Master-Passwort und ohne Wiederherstellungskit lässt sich ein Hirzla-Tresor nicht wieder
öffnen: Niemand, auch nicht der Herausgeber, besitzt einen Notfallschlüssel. Das
Wiederherstellungskit teilt einen Notfallschlüssel in mehrere Anteile auf; eine festgelegte Anzahl
dieser Anteile öffnet, zusammengeführt, den Tresor wieder und verlangt ein neues Master-Passwort.
Verfügbar seit Version 1.0.0 (ADR 0034).

## Wie das Kit funktioniert { #comment-fonctionne-le-kit }

- Sie wählen **n** zu erstellende Anteile und **t** benötigte Anteile, von 2 bis 16 (standardmäßig
  3 Anteile, von denen 2 benötigt werden). Jede Kombination aus t Anteilen öffnet den Tresor wieder;
  t − 1 Anteile verraten nichts.
- Jeder Anteil ist eine Datei `.hirzla-part`, die zu genau diesem Tresor und diesem Kit gehört. Der
  Tresor bewahrt den Notfallschlüssel selbst nicht auf.
- Ein Tresor hat **höchstens ein Kit**. Wird ein neues erstellt, ersetzt es das alte: Die alten
  Anteile öffnen den Tresor nicht mehr.
- Das Kit bleibt nach der Verwendung gültig, und eine Änderung des Master-Passworts ändert es
  nicht.
- Ob ein Kit existiert und welche Werte t und n es hat, ist im Kopf des Tresors lesbar, ohne ihn
  zu entsperren: Deshalb kann „Ouvrir avec le kit“ (*Mit dem Kit öffnen*) bei einem gesperrten
  Tresor angezeigt werden.

!!! warning "t Anteile sind so viel wert wie das Master-Passwort"
    Zusammengeführt öffnen t Anteile den Tresor genau wie das Passwort. Übergeben Sie jeden Anteil
    einer anderen Vertrauensperson oder bewahren Sie die Anteile an getrennten Orten auf (USB-Stick
    in einem Safe, versiegelter Umschlag). Bewahren Sie nie t Anteile am selben Ort oder auf dem
    Rechner auf.

## Kit erstellen { #creer-le-kit }

Der Ablauf zum Erstellen des Tresors bietet das Kit im Schritt „Sorgen Sie für ein vergessenes Master-Passwort vor“ an, mit **Wiederherstellungskit erstellen…**: 3 Anteile, von denen 2 benötigt
werden.

![Schritt Prévoyez l'oubli du mot de passe maître beim ersten Start](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schritt Prévoyez l'oubli du mot de passe maître beim ersten Start](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Um die Anzahl selbst zu wählen, oder wenn Sie auf „Später, in den Einstellungen“ geklickt haben:

1. Öffnen Sie **Einstellungen › Sicherheit › Wiederherstellungskit**.
2. Stellen Sie **Parts à créer** (*Zu erstellende Anteile*; n) und **Parts nécessaires**
   (*Benötigte Anteile*; t) ein.
3. Klicken Sie auf **Créer le kit…** (*Kit erstellen …*; oder **Remplacer le kit…**, *Kit
   ersetzen …*, wenn bereits ein Kit existiert, nach einer Bestätigung) und wählen Sie einen
   Ordner.
4. Die Anwendung zeigt „Kit N erstellt: t von n Anteilen öffnen den Tresor wieder.“ und die Liste der geschriebenen Dateien, die nur Ihr Konto
   lesen kann.
5. Übergeben Sie jeden Anteil einer anderen Person und löschen Sie dann die Dateien aus diesem
   Ordner.

![Karte Kit de recouvrement der Einstellungen mit einem eingerichteten Kit](/assets/captures/kit-de-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte Kit de recouvrement der Einstellungen mit einem eingerichteten Kit](/assets/captures/kit-de-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Die Karte zeigt „Kit N eingerichtet: t von n Anteilen öffnen den Tresor wieder.“ oder, ohne Kit, „Kein Wiederherstellungskit: Ohne das Master-Passwort kann der Tresor nicht wieder geöffnet werden.“ **Kit entfernen**
löscht es: Seine Anteile öffnen den Tresor nicht mehr.

## Tresor mit dem Kit öffnen { #ouvrir-le-coffre-avec-le-kit }

1. Bringen Sie mindestens t Anteile zusammen und kopieren Sie sie auf den Rechner.
2. Klicken Sie auf dem Bildschirm „Tresor öffnen“ auf **Mot de passe perdu ?
   Ouvrir avec le kit de recouvrement** (*Passwort verloren? Mit dem Wiederherstellungskit
   öffnen*; der Link erscheint nur, wenn ein Kit existiert).
3. Klicken Sie auf **Anteile auswählen…** und wählen Sie die Dateien
   `.hirzla-part`.
4. Geben Sie ein **Nouveau mot de passe maître** (*Neues Master-Passwort*; mindestens 12 Zeichen)
   und seine **Bestätigung** ein.
5. Klicken Sie auf **Tresor öffnen**. Die Anwendung meldet „Tresor mit dem Wiederherstellungskit geöffnet. Ihr neues Master-Passwort ist eingerichtet.“

![Dialog Ouvrir avec le kit de recouvrement: ausgewählte Anteile und neues Passwort](/assets/captures/ouvrir-avec-le-kit-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog Ouvrir avec le kit de recouvrement: ausgewählte Anteile und neues Passwort](/assets/captures/ouvrir-avec-le-kit-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Der Kern prüft jeden Anteil, bevor er ihn verwendet: Ein Anteil eines anderen Tresors, eines alten
Kits oder ein veränderter Anteil wird abgelehnt. Ein Fehlschlag zählt wie ein fehlgeschlagenes
Entsperren, mit derselben Wartezeit nach mehreren Versuchen. Löschen Sie die Anteile danach vom
Rechner.

## Master-Passwort ändern { #changer-le-mot-de-passe-maitre }

1. Öffnen Sie **Einstellungen › Sicherheit › Master-Passwort**.
2. Geben Sie das **Aktuelles Passwort**, das **Nouveau mot de passe**
   (*Neues Passwort*; mindestens 12 Zeichen) und seine **Bestätigung** ein.
3. Klicken Sie auf **Passwort ändern**. Die Anwendung meldet „Master-Passwort geändert.“

Der Kern versiegelt den Tresorschlüssel neu unter dem neuen Passwort; Ihre Geheimnisse werden
nicht neu verschlüsselt. Das alte Passwort öffnet den Tresor nicht mehr. Das
Wiederherstellungskit bleibt gültig: Wenn Sie das Passwort ändern, weil ein Anteil kompromittiert
sein könnte, erstellen Sie auch ein neues Kit. Wie Sie ein gutes Passwort wählen, lesen Sie in der
Anleitung [Master-Passwort wählen](../guides/mot-de-passe-maitre.md).

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla recovery status                         # eingerichtetes Kit, t und n
hirzla recovery create 2 3 ~/parts-hirzla      # t = 2, n = 3, Ausgabeordner
hirzla recovery unlock part1.hirzla-part part2.hirzla-part
hirzla recovery remove
hirzla passwd                                  # Master-Passwort ändern
```

Siehe [Tresore, Entsperren, Wiederherstellung](../cli/coffre.md).

## Server-Modus und an den Rechner gebundener Tresor { #mode-serveur-et-coffre-lie-au-poste }

- Das Kit öffnet den **lokalen Tresor** dieses Rechners wieder. Die geteilten Schließfächer eines
  Servers folgen ihren eigenen Regeln (Rollen, Quorum): Das Kit gewährt keine zusätzlichen Rechte
  daran.
- Ein an einen Rechner gebundener Tresor (`hirzla methods bind`, macOS) öffnet sich auf einem
  anderen Gerät nur mit dem Kit. Siehe [Sperren und entsperren](deverrouillage.md).
