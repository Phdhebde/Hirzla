---
title: Warnungen im Server-Modus
description: "Warnungen von Hirzla im Server-Modus: Quarantäne, eingefrorene Schreibvorgänge, verdächtiges Protokoll, Zugriff verloren, und was zu tun ist."
---

# Warnungen im Server-Modus

Im Server-Modus prüft jeder Arbeitsplatz, was der Server ihm übermittelt: Signaturen, Rechte,
Transparenzprotokoll der Schlüssel. Wenn etwas nicht übereinstimmt, wendet Hirzla es nicht
stillschweigend an: Es stellt eine Änderung unter Quarantäne, friert die Schreibvorgänge eines
Schließfachs ein oder setzt das Teilen aus, und teilt Ihnen das mit. Diese Seite erklärt jede
Warnung und was zu tun ist. Diese Schutzmaßnahmen gibt es seit Version 1.0.0 (ADR 0045, 0059).

Die Warnungen erscheinen in einem Banner oben in der Anwendung (Schaltfläche **Details anzeigen**), im Statussymbol der oberen Leiste und in der Ansicht **Server**.

## Überblick { #vue-densemble }

| Warnung | Was passiert | Was Sie tun |
| --- | --- | --- |
| Änderung in Quarantäne | Eine verdächtige Änderung wartet auf die Entscheidung eines Eigentümers | Eigentümer: sie annehmen oder ablehnen (sonst automatische Ablehnung nach 7 Tagen) |
| „Schreiben eingefroren“ | Ein angekündigtes Entfernen ist seit mehr als einer Stunde nicht eingetroffen | Synchronisieren; hält das Einfrieren an, den Sicherheitsverantwortlichen benachrichtigen |
| „Protokoll verdächtig: Teilen ausgesetzt“ | Das Schlüsselprotokoll ist inkonsistent | Den Sicherheitsverantwortlichen benachrichtigen |
| „Zugriff verloren“ | Der Server stellt Ihnen ein Schließfach nicht mehr bereit | Den Eigentümer um Zugriff bitten |
| „Server nicht erreichbar“ | Keine sichere Verbindung zum Server | Netzwerk prüfen; in der Zwischenzeit offline arbeiten |
| „Fingerabdruck bestätigen“ | Der Fingerabdruck des Servers ist noch nicht bestätigt | Ihn mit dem Administrator vergleichen ([Einem Server beitreten](index.md)) |
| Protokollwarnungen (missbrauchter Schlüssel, unbekanntes Gerät, unbekannter Anzeigename…) | Ein Eintrag auf Ihren Namen stammt nicht von Ihnen | Siehe weiter unten |

## Quarantäne { #quarantaine }

Eine Änderung kommt in Quarantäne, wenn sie **während des Entzugs ihres Urhebers** geschrieben
wurde (zum Beispiel von einem Gerät, das sein Entfernen noch nicht erhalten hatte) oder wenn sie
zu einem **abweichenden Zweig** der Geschichte des Schließfachs gehört. Sie wird weder angewandt
noch Mitgliedern gezeigt, die keine Eigentümer sind.

1. Klicken Sie unter **Server › Geteilte Schließfächer** in der
   Zeile des Schließfachs auf **Quarantäne**.
2. Das Feld **Quarantäne von „…“** listet jede Änderung auf:
   **Änderung**, **Autor**, **Ursache** („Beim Entfernen des Autors geschrieben“ oder „Abweichender Zweig“) und Datum der **Automatische Ablehnung**.
3. Markieren Sie die Änderungen und klicken Sie dann auf **Annehmen** oder
   **Ablehnen**. Die Entscheidung wird von Ihrem Arbeitsplatz signiert und an den
   Server gesendet.
4. Sollte der Urheber nicht mehr schreiben dürfen, klicken Sie auf **Mitglied entfernen**: Alle seine Geräte werden aus dem
   Schließfach entfernt, dessen Schlüssel gewechselt wird. Um nur das betreffende Gerät zu
   entfernen, bitten Sie das Mitglied, es zu widerrufen (siehe [Ihre Geräte](appareils.md)).

![Feld „Quarantäne“ eines Schließfachs: Änderung, Urheber, Grund und Datum der automatischen Ablehnung](/assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Feld „Quarantäne“ eines Schließfachs: Änderung, Urheber, Grund und Datum der automatischen Ablehnung](/assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Nur ein **Eigentümer** des Schließfachs nimmt an oder lehnt ab; die anderen sehen „Nur ein Eigentümer des Schließfachs kann diese Änderungen annehmen oder ablehnen.“
- Nur Datenänderungen lassen sich annehmen. Eine unter Quarantäne gestellte Kontrolloperation
  (Rolle, Mitglied) lässt sich nicht annehmen: Sie wird erneut ausgeführt.
- Ohne Entscheidung wird die Änderung **nach 7 Tagen automatisch abgelehnt**, und zwar vom
  ersten Eigentümer-Arbeitsplatz, der nach Fristablauf synchronisiert. Diese Frist ist in keinem
  Client einstellbar.

Per Kommandozeile: `hirzla quarantaine CASIER`, dann `hirzla quarantaine CASIER accepter OP…`
oder `rejeter OP…`.

## Eingefrorene Schreibvorgänge { #ecritures-gelees }

Das Schlüsselprotokoll kündigt das Entfernen eines Mitglieds aus einem Schließfach an, aber der
Server hat Ihnen die entsprechende Operation seit **mehr als einer Stunde** nicht übermittelt.
Um keine Geheimnisse zu schreiben, die ein entferntes Mitglied noch lesen könnte, **friert** der
Arbeitsplatz **die Schreibvorgänge** dieses Schließfachs **ein**: Der Zustand des Schließfachs
wird zu „Schreiben eingefroren“, und das Banner zeigt „Schreiben in einem geteilten Schließfach eingefroren.“ an.

- Lesen und Synchronisieren laufen weiter; Schreibvorgänge und die Verwaltung des Schließfachs
  werden abgelehnt.
- Das Einfrieren hebt sich von selbst auf, sobald die Operation eintrifft.
- Klicken Sie auf **Synchronisieren**. Hält das Einfrieren an, benachrichtigen
  Sie Ihren Sicherheitsverantwortlichen: Möglicherweise hält der Server die Operation zurück.

![Geteiltes Schließfach mit eingefrorenen Schreibvorgängen und Warnbanner](/assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Geteiltes Schließfach mit eingefrorenen Schreibvorgängen und Warnbanner](/assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Verdächtiges Protokoll { #registre-suspect }

Die Karte **Transparenzprotokoll der Schlüssel** zeigt
„Protokoll verdächtig: Teilen ausgesetzt“ an, wenn der Server ein inkonsistentes Protokoll vorlegt:
neu berechnete Wurzel, die von der signierten abweicht, ein Protokoll, das kürzer ist als ein
bereits geprüftes (alte Sicherung oder umgeschriebene Geschichte), ein Eintrag, der gegen die
Regeln verstößt, ein Kopf, der von dem abweicht, den ein anderer Arbeitsplatz gesehen hat, oder
ein widersprüchlicher Nachweis.

- Ihre Schließfächer bleiben lesbar und änderbar.
- Der Kern lehnt jede neue Rollenzuweisung und jedes neue geteilte Schließfach ab.
- Der Zustand wird nicht von selbst wieder gesund. Benachrichtigen Sie Ihren
  Sicherheitsverantwortlichen.

## Warnungen des Schlüsselprotokolls { #alertes-du-registre-des-cles }

Die Karte **Transparenzprotokoll der Schlüssel** listet außerdem diese Warnungen auf:

| Warnung | Bedeutung | Was tun |
| --- | --- | --- |
| „Mitgliedsschlüssel missbraucht“ | Ein Schlüssel, der nicht Ihrer ist, ist auf Ihren Namen eingetragen | Den Sicherheitsverantwortlichen benachrichtigen |
| „Unbekanntes Gerät auf Ihren Namen eingetragen“ | Ein Gerät, das Sie nicht registriert haben, ist auf Ihren Namen eingetragen | Schaltfläche **Dieses Gerät widerrufen**, wenn Sie es nicht wiedererkennen, dann den Sicherheitsverantwortlichen benachrichtigen |
| „Unbekannter Widerruf“ | Ein Widerruf, den Sie nicht vorgenommen haben, ist auf Ihren Namen eingetragen | Ihre Geräte prüfen, den Sicherheitsverantwortlichen benachrichtigen |
| „Unbekannter Anzeigename auf Ihren Namen eingetragen“ | Ein Anzeigename, den Sie nicht gewählt haben, ist auf Ihren Namen eingetragen | Ihren Namen unter **Server › Ihre Identität** prüfen, den Sicherheitsverantwortlichen benachrichtigen |
| „Entfernung angekündigt, nicht erhalten“ | Siehe „Schreiben eingefroren“ weiter oben | Synchronisieren |
| „Entfernung nicht im Protokoll“ | Ein von Ihnen veröffentlichtes Entfernen ist seit mehr als einer Stunde nicht im Protokoll eingetragen | Synchronisieren; hält es an, den Administrator benachrichtigen |
| „Computer nicht im Protokoll“ | Das Zertifikat dieses Arbeitsplatzes ist seit mehr als einer Stunde nicht im Protokoll eingetragen | Synchronisieren; hält es an, den Administrator benachrichtigen |
| „Vorgänge zurückgehalten“ | Operationen warten seit mehr als einer Stunde auf eine Abhängigkeit, die der Server nicht übermittelt | Synchronisieren; hält es an, den Administrator benachrichtigen |

Wie Sie ein unbekanntes Gerät widerrufen, steht auch unter [Ihre Geräte](appareils.md).

## Zugriff verloren { #acces-perdu }

„Zugriff verloren: Der Server stellt Ihnen dieses Schließfach nicht mehr bereit. Bitten Sie seinen Eigentümer um Zugriff.“ Sie wurden aus dem Schließfach entfernt, oder der Server
übermittelt es Ihnen nicht mehr. Bitten Sie einen Eigentümer des Schließfachs, Sie erneut
hinzuzufügen.

## Server nicht erreichbar { #serveur-injoignable }

„Server nicht erreichbar, oder keine sichere Verbindung möglich. Prüfen Sie die Adresse und das Netzwerk und versuchen Sie es dann erneut. Ihre Geheimnisse bleiben auf diesem Gerät verfügbar.“

Nichts geht verloren: Ihre Schließfächer bleiben lesbar und änderbar, und die Änderungen gehen
bei der nächsten Synchronisierung hinaus. Schlägt die Verbindung in einem funktionierenden
Netzwerk fehl, benachrichtigen Sie den Serveradministrator.

## Der Server lehnt diesen Arbeitsplatz ab { #le-serveur-refuse-ce-poste }

„Le serveur refuse cet appareil. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si cet appareil a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien.“ (*Der Server lehnt dieses Gerät ab. Wenn Ihr Konto noch nicht existiert, übermitteln Sie Ihre Identität an seinen Administrator und synchronisieren Sie dann. Wenn dieses Gerät von einem Ihrer anderen Geräte aus widerrufen wurde, ist das endgültig: Es erhält nichts mehr.*)

Der Server sagt absichtlich nicht, welcher der beiden Gründe zutrifft. Wurde Ihr Konto gerade
beantragt, warten Sie auf seine Anlage; wurde das Gerät widerrufen, fügen Sie es Ihrem Konto
erneut hinzu (siehe [Ihre Geräte](appareils.md)).

## Weitere Zustände der Synchronisierung { #autres-etats-de-la-synchronisation }

Das Statussymbol der oberen Leiste kann auch „Vom Server abgelehnt“
oder „Synchronisierung fehlgeschlagen“ anzeigen; die Details
erscheinen in der Karte **Verbindung** der Ansicht „Server“. Ein überschrittenes
Kontingent erscheint dort als „Serverkontingent überschritten. Benachrichtigen Sie seinen Administrator.“
