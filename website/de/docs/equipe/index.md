---
title: Einem Server beitreten
description: Ihren Hirzla-Passwort-Tresor per Einladungslink an den selbst gehosteten hirzlad-Server Ihrer Organisation anbinden und seinen Fingerabdruck prüfen.
---

# Einem Server beitreten

Im Server-Modus synchronisiert Ihr Tresor **geteilte Schließfächer** mit dem `hirzlad`-Server
Ihrer Organisation. Der Server ist blind: Er transportiert Operationen, die auf Ihrem
Arbeitsplatz versiegelt wurden, und erhält nie ein Geheimnis im Klartext oder einen Schlüssel,
der eines entsiegeln könnte. Ihr **persönliches Schließfach** verlässt den Arbeitsplatz nie, und
der Tresor bleibt offline nutzbar.

Sie benötigen einen bereits angelegten und entsperrten Tresor ([Erste Schritte](../utiliser/index.md))
und einen Administrator des Servers. Zum Unterschied zwischen beiden Modi siehe
[Self-Modus und Server-Modus](../decouvrir/modes.md).

!!! warning "Keine Rückkehr in den Self-Modus"
    Ein an einen Server angebundener Tresor bleibt es: Weder die Anwendung noch die
    Kommandozeile bieten an, „den Server zu verlassen“. Nur ein Widerruf des Geräts löst ihn
    (siehe [Ihre Geräte](appareils.md)). Wenn Sie daneben einen eigenständigen Tresor behalten
    möchten, führen Sie [mehrere Tresore](../utiliser/plusieurs-coffres.md).

## 1. Ihre Identität übermitteln { #1-transmettre-votre-identite }

Der Administrator legt Ihr Konto anhand Ihres öffentlichen Mitgliedsschlüssels an. Mit ihm lässt
sich kein Geheimnis entsiegeln.

1. Öffnen Sie **Serveur › Votre identité** (*Server › Ihre Identität*) und klicken Sie auf
   **Enregistrer votre clé publique…** (*Ihren öffentlichen Schlüssel speichern…*). Übergeben
   Sie die Datei dem Administrator.
2. Lesen Sie ihm den **Empreinte de votre clé** (*Fingerabdruck Ihres Schlüssels*), der auf
   derselben Karte angezeigt wird, über einen anderen Kanal vor: persönlich, per Telefon. Er
   vergleicht ihn, bevor er Ihr Konto anlegt.

Der Fingerabdruck beweist, dass die empfangene Datei wirklich Ihre ist. Reiste er mit ihr, könnte
jeder, der die Datei austauscht, auch den Fingerabdruck austauschen.

## 2. Die Einladung erhalten { #2-recevoir-linvitation }

Der Administrator übergibt Ihnen einen **Einladungslink**: einen Text, der mit
`hirzla-invitation:` beginnt. Er enthält die Adresse des Servers, das Zertifikat der
Zertifizierungsstelle des Standorts und den Fingerabdruck des Servers. Er ist für alle Mitglieder
gleich und enthält kein Geheimnis.

Der Administrator übermittelt Ihnen außerdem, vorzugsweise über einen anderen Kanal, den
**Fingerabdruck des Servers**: 20 Zeichen aus Großbuchstaben und Ziffern, in Fünfergruppen
angezeigt, zum Beispiel `M7QKX R4PZD 2VNBT L6WEA`. Das ist die Zeile `fingerprint`, die
`hirzlad init` angezeigt hat. Die lange Hexadezimalfolge aus 96 Zeichen
(`server_key_fingerprint`, ebenfalls von `hirzlad admin etat` angezeigt) ist **nicht** die, die
die Anwendung erwartet. Siehe [hirzlad installieren und initialisieren](../administrer/installer.md).

## 3. Mit dem Link beitreten { #3-rejoindre-avec-le-lien }

1. Öffnen Sie **Serveur › Rejoindre un serveur** (*Server › Einem Server beitreten*) (oder auf
   der Startseite die Karte **Votre organisation › Rejoindre** (*Ihre Organisation › Beitreten*)).
2. Fügen Sie den Link in **Lien d'invitation** (*Einladungslink*) ein und klicken Sie auf
   **Rejoindre avec le lien** (*Mit dem Link beitreten*).

![Karte „Rejoindre un serveur“ mit dem Feld „Lien d'invitation“](/assets/captures/rejoindre-un-serveur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte „Rejoindre un serveur“ mit dem Feld „Lien d'invitation“](/assets/captures/rejoindre-un-serveur-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

Der Kern vergleicht den im Link enthaltenen Fingerabdruck mit dem Schlüssel, den der Server
vorlegt, **bevor er ihm irgendetwas sendet**. Stimmen sie überein, meldet die Anwendung:

- „Serveur rattaché par le lien d'invitation, empreinte vérifiée. Le serveur reconnaît votre
  compte.“ (*Server über den Einladungslink angebunden, Fingerabdruck geprüft. Der Server kennt
  Ihr Konto.*): Damit sind Sie fertig;
- oder „… Le serveur ne connaît pas encore votre compte : transmettez votre identité à
  l'administrateur.“ (*… Der Server kennt Ihr Konto noch nicht: Übermitteln Sie Ihre Identität
  dem Administrator.*): Führen Sie Schritt 1 aus und klicken Sie dann auf **Synchroniser**
  (*Synchronisieren*), sobald das Konto angelegt ist.

![Server über den Einladungslink angebunden, Fingerabdruck geprüft](/assets/captures/rejoindre-par-lien-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Server über den Einladungslink angebunden, Fingerabdruck geprüft](/assets/captures/rejoindre-par-lien-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Ein abgeschnittener, veränderter oder in einer unbekannten Version vorliegender Link wird
abgelehnt: „Lien d'invitation non valide ou altéré. Demandez-le à nouveau à l'administrateur du
serveur, ou saisissez l'adresse, l'autorité et l'empreinte séparément.“ (*Einladungslink
ungültig oder verändert. Fordern Sie ihn erneut beim Serveradministrator an oder geben Sie
Adresse, Zertifizierungsstelle und Fingerabdruck getrennt ein.*)

![Abgelehnter, veränderter Einladungslink](/assets/captures/lien-d-invitation-altere-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Abgelehnter, veränderter Einladungslink](/assets/captures/lien-d-invitation-altere-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Ohne Link: die drei Angaben { #sans-lien-les-trois-elements }

Unter „ou, sans lien, saisissez les trois éléments“ (*oder ohne Link die drei Angaben eingeben*):

1. **Adresse du serveur** (*Adresse des Servers*), wie in der Einladung angegeben, zum Beispiel
   `hirzla://coffre.exemple.fr` (standardmäßig Port 7443).
2. **Certificat de l'autorité du site** (*Zertifikat der Zertifizierungsstelle des Standorts*):
   **Choisir le fichier…** (*Datei auswählen…*), dann die mit der Einladung übergebene PEM-Datei.
   Sie dient dazu, die verschlüsselte Verbindung aufzubauen, nicht dazu, dem Server zu vertrauen.
3. **Empreinte du serveur (facultative)** (*Fingerabdruck des Servers (optional)*): Wenn Sie
   ihn haben, geben Sie ihn ein. Der Kern vergleicht ihn vor jeder Übertragung, wie bei einem
   Link.
4. Klicken Sie auf **Rejoindre le serveur** (*Dem Server beitreten*).

Ohne eingegebenen Fingerabdruck erscheint die Karte **Confirmer l'empreinte du serveur**
(*Fingerabdruck des Servers bestätigen*) mit dem Zustand „Empreinte non vérifiée“
(*Fingerabdruck nicht geprüft*) und dem Fingerabdruck, den der Server vorgelegt hat. Vor Ihrer
Bestätigung wird dem Server nichts gesendet.

1. Vergleichen Sie ihn Zeichen für Zeichen mit dem, den Ihnen der Administrator über einen
   anderen Kanal übermittelt hat.
2. Übertragen Sie den Fingerabdruck des Administrators in **Recopiez l'empreinte transmise par
   l'administrateur** (*Vom Administrator übermittelten Fingerabdruck abschreiben*)
   (Leerzeichen und Bindestriche werden ignoriert).
3. Klicken Sie auf **Confirmer l'empreinte** (*Fingerabdruck bestätigen*).

![Karte „Confirmer l'empreinte du serveur“, Fingerabdruck nicht geprüft](/assets/captures/confirmer-l-empreinte-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

## Wenn der Fingerabdruck abweicht { #si-lempreinte-differe }

Mit einem Link oder einem eingegebenen Fingerabdruck lehnt der Kern ab: „Empreinte inattendue :
elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez
l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un
s'interpose peut-être entre vous et le serveur.“ (*Unerwarteter Fingerabdruck: Er passt nicht
zum vorgelegten Schlüssel. Nichts wurde gespeichert oder gesendet. Prüfen Sie den Fingerabdruck
über einen anderen Kanal bei seinem Inhaber; ist er korrekt, schaltet sich möglicherweise jemand
zwischen Sie und den Server.*)

![Ablehnung „Empreinte inattendue“: Nichts wurde gespeichert oder gesendet](/assets/captures/empreinte-inattendue-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

Was tun:

1. Bestätigen Sie nichts und versuchen Sie es nicht mit einem anderen Fingerabdruck erneut.
2. Rufen Sie den Administrator an und lesen Sie den Fingerabdruck gemeinsam noch einmal, über
   einen Kanal, den Sie kennen (Telefon, persönlich), nicht über die Nachricht, die Ihnen den
   Link gebracht hat.
3. Ist der Fingerabdruck des Administrators tatsächlich der, den Sie eingegeben haben, verbinden
   Sie sich nicht aus diesem Netzwerk: Möglicherweise legt ein Zwischenglied einen anderen
   Schlüssel vor. Der Administrator prüft Server und Netzwerk.

Ein einfacher Abschreibfehler lässt sich durch erneutes Lesen des Fingerabdrucks beheben: Er
enthält nur die Buchstaben A bis Z und die Ziffern 2 bis 7 (nie 0 oder 1).

## Nach der Anbindung { #apres-le-rattachement }

Die Karte **Connexion** (*Verbindung*) zeigt **Adresse** (*Adresse*), **Empreinte**
(*Fingerabdruck*) („vérifiée“, *geprüft*) und **Dernière synchronisation** (*Letzte
Synchronisierung*). Die obere Leiste zeigt den Zustand an („Synchronisé à 10:05“,
*Synchronisiert um 10:05*) und eine Schaltfläche **Synchroniser**.

![Ansicht „Serveur“ nach der Anbindung: Verbindung synchronisiert und Protokoll konsistent](/assets/captures/serveur-synchronise-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

- **Synchronisation automatique** (*Automatische Synchronisierung*): Désactivée
  (*Deaktiviert*), Toutes les minutes (*Jede Minute*), **Toutes les 5 minutes** (*Alle 5
  Minuten*) (Standard), Toutes les 15 minutes (*Alle 15 Minuten*), Toutes les heures (*Stündlich*).
  Einstellung dieses Arbeitsplatzes.
- Der Kern verbindet sich nur während einer Synchronisierung oder einer Freigabeaktion, und nur
  mit dem angebundenen Server.
- Offline bleiben Ihre Schließfächer lesbar und änderbar; die Änderungen gehen bei der nächsten
  Synchronisierung hinaus. Zwei gleichzeitige Änderungen werden ohne Eingriff zusammengeführt;
  der verworfene Wert bleibt im Verlauf des Geheimnisses.
- Tragen Sie anschließend Ihren **Nom affiché** (*Anzeigename*) ein (Serveur › Votre identité):
  Andere Mitglieder finden Sie nur über diesen Namen. Siehe
  [Geteilte Schließfächer und Rollen](casiers-partages.md).

## Per Kommandozeile { #en-ligne-de-commande }

```sh
hirzla serveur identite --sortie ma-cle-de-membre       # Datei für den Administrator
hirzla serveur rejoindre 'hirzla-invitation:…'          # oder @Datei-mit-dem-Link
hirzla serveur rejoindre hirzla://coffre.exemple.fr --ac autorite.pem --empreinte M7QKXR4PZD2VNBTL6WEA
hirzla serveur confirmer M7QKXR4PZD2VNBTL6WEA           # falls ohne --empreinte beigetreten
hirzla serveur etat
hirzla serveur sync
```

Um neben einem vorhandenen Tresor gleich einen neuen, an den Server angebundenen Tresor
anzulegen: `hirzla coffres rejoindre ALIAS LIEN`. Siehe
[Server, Geräte, Zustimmungen](../cli/serveur.md).

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch in keiner veröffentlichten Version (2.2.0).

Im Entwicklungszweig erzeugt `hirzlad` einen Einladungslink der **Version 2**, sobald die
Organisation ein Richtlinien-Schließfach registriert hat (siehe
[Kontotypen und Organisationsrichtlinie](organisation.md)). Hirzla 2.2.0 lehnt diesen Link als
ungültig ab; der Administrator kann mit `hirzlad invitation --v1` einen Link der alten Version
erzeugen.
