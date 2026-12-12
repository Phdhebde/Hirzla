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

Die Warnungen erscheinen in einem Banner oben in der Anwendung (Schaltfläche **Voir le détail**
(*Details anzeigen*)), im Statussymbol der oberen Leiste und in der Ansicht **Serveur**
(*Server*).

## Überblick { #vue-densemble }

| Warnung | Was passiert | Was Sie tun |
| --- | --- | --- |
| Änderung in Quarantäne | Eine verdächtige Änderung wartet auf die Entscheidung eines Eigentümers | Eigentümer: sie annehmen oder ablehnen (sonst automatische Ablehnung nach 7 Tagen) |
| „Écritures gelées“ (*Schreibvorgänge eingefroren*) | Ein angekündigtes Entfernen ist seit mehr als einer Stunde nicht eingetroffen | Synchronisieren; hält das Einfrieren an, den Sicherheitsverantwortlichen benachrichtigen |
| „Registre suspect : partage suspendu“ (*Protokoll verdächtig: Teilen ausgesetzt*) | Das Schlüsselprotokoll ist inkonsistent | Den Sicherheitsverantwortlichen benachrichtigen |
| „Accès perdu“ (*Zugriff verloren*) | Der Server stellt Ihnen ein Schließfach nicht mehr bereit | Den Eigentümer um Zugriff bitten |
| „Serveur injoignable“ (*Server nicht erreichbar*) | Keine sichere Verbindung zum Server | Netzwerk prüfen; in der Zwischenzeit offline arbeiten |
| „Empreinte à confirmer“ (*Fingerabdruck zu bestätigen*) | Der Fingerabdruck des Servers ist noch nicht bestätigt | Ihn mit dem Administrator vergleichen ([Einem Server beitreten](index.md)) |
| Protokollwarnungen (missbrauchter Schlüssel, unbekanntes Gerät, unbekannter Anzeigename…) | Ein Eintrag auf Ihren Namen stammt nicht von Ihnen | Siehe weiter unten |

## Quarantäne { #quarantaine }

Eine Änderung kommt in Quarantäne, wenn sie **während des Entzugs ihres Urhebers** geschrieben
wurde (zum Beispiel von einem Gerät, das sein Entfernen noch nicht erhalten hatte) oder wenn sie
zu einem **abweichenden Zweig** der Geschichte des Schließfachs gehört. Sie wird weder angewandt
noch Mitgliedern gezeigt, die keine Eigentümer sind.

1. Klicken Sie unter **Serveur › Casiers partagés** (*Server › Geteilte Schließfächer*) in der
   Zeile des Schließfachs auf **Quarantaine** (*Quarantäne*).
2. Das Feld **Quarantaine de « … »** (*Quarantäne von „…“*) listet jede Änderung auf:
   **Modification** (*Änderung*), **Auteur** (*Urheber*), **Cause** (*Grund*) („Écrite pendant
   le retrait de son auteur“ (*Während des Entzugs ihres Urhebers geschrieben*) oder „Branche
   divergente“ (*Abweichender Zweig*)) und Datum der **Rejet automatique** (*Automatische
   Ablehnung*).
3. Markieren Sie die Änderungen und klicken Sie dann auf **Accepter** (*Annehmen*) oder
   **Rejeter** (*Ablehnen*). Die Entscheidung wird von Ihrem Arbeitsplatz signiert und an den
   Server gesendet.
4. Sollte der Urheber nicht mehr schreiben dürfen, klicken Sie auf **Retirer ce membre du
   casier** (*Dieses Mitglied aus dem Schließfach entfernen*): Alle seine Geräte werden aus dem
   Schließfach entfernt, dessen Schlüssel gewechselt wird. Um nur das betreffende Gerät zu
   entfernen, bitten Sie das Mitglied, es zu widerrufen (siehe [Ihre Geräte](appareils.md)).

![Feld „Quarantaine“ eines Schließfachs: Änderung, Urheber, Grund und Datum der automatischen Ablehnung](/assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Feld „Quarantaine“ eines Schließfachs: Änderung, Urheber, Grund und Datum der automatischen Ablehnung](/assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Nur ein **Eigentümer** des Schließfachs nimmt an oder lehnt ab; die anderen sehen „Seul un
  propriétaire du casier peut accepter ou rejeter ces modifications.“ (*Nur ein Eigentümer des
  Schließfachs kann diese Änderungen annehmen oder ablehnen.*)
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
wird zu „Écritures gelées“, und das Banner zeigt „Écritures gelées dans un casier partagé.“
(*Schreibvorgänge in einem geteilten Schließfach eingefroren.*) an.

- Lesen und Synchronisieren laufen weiter; Schreibvorgänge und die Verwaltung des Schließfachs
  werden abgelehnt.
- Das Einfrieren hebt sich von selbst auf, sobald die Operation eintrifft.
- Klicken Sie auf **Synchroniser** (*Synchronisieren*). Hält das Einfrieren an, benachrichtigen
  Sie Ihren Sicherheitsverantwortlichen: Möglicherweise hält der Server die Operation zurück.

![Geteiltes Schließfach mit eingefrorenen Schreibvorgängen und Warnbanner](/assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Geteiltes Schließfach mit eingefrorenen Schreibvorgängen und Warnbanner](/assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Verdächtiges Protokoll { #registre-suspect }

Die Karte **Registre de transparence des clés** (*Transparenzprotokoll der Schlüssel*) zeigt
„Registre suspect : partage suspendu“ an, wenn der Server ein inkonsistentes Protokoll vorlegt:
neu berechnete Wurzel, die von der signierten abweicht, ein Protokoll, das kürzer ist als ein
bereits geprüftes (alte Sicherung oder umgeschriebene Geschichte), ein Eintrag, der gegen die
Regeln verstößt, ein Kopf, der von dem abweicht, den ein anderer Arbeitsplatz gesehen hat, oder
ein widersprüchlicher Nachweis.

- Ihre Schließfächer bleiben lesbar und änderbar.
- Der Kern lehnt jede neue Rollenzuweisung und jedes neue geteilte Schließfach ab.
- Der Zustand wird nicht von selbst wieder gesund. Benachrichtigen Sie Ihren
  Sicherheitsverantwortlichen.

## Warnungen des Schlüsselprotokolls { #alertes-du-registre-des-cles }

Die Karte **Registre de transparence des clés** listet außerdem diese Warnungen auf:

| Warnung | Bedeutung | Was tun |
| --- | --- | --- |
| „Clé de membre usurpée“ (*Mitgliedsschlüssel missbraucht*) | Ein Schlüssel, der nicht Ihrer ist, ist auf Ihren Namen eingetragen | Den Sicherheitsverantwortlichen benachrichtigen |
| „Appareil inconnu inscrit à votre nom“ (*Unbekanntes Gerät auf Ihren Namen registriert*) | Ein Gerät, das Sie nicht registriert haben, ist auf Ihren Namen eingetragen | Schaltfläche **Révoquer cet appareil** (*Dieses Gerät widerrufen*), wenn Sie es nicht wiedererkennen, dann den Sicherheitsverantwortlichen benachrichtigen |
| „Révocation inconnue“ (*Unbekannter Widerruf*) | Ein Widerruf, den Sie nicht vorgenommen haben, ist auf Ihren Namen eingetragen | Ihre Geräte prüfen, den Sicherheitsverantwortlichen benachrichtigen |
| „Nom affiché inconnu inscrit à votre nom“ (*Unbekannter Anzeigename auf Ihren Namen eingetragen*) | Ein Anzeigename, den Sie nicht gewählt haben, ist auf Ihren Namen eingetragen | Ihren Namen unter **Serveur › Votre identité** (*Server › Ihre Identität*) prüfen, den Sicherheitsverantwortlichen benachrichtigen |
| „Retrait annoncé, non reçu“ (*Entfernen angekündigt, nicht erhalten*) | Siehe „Écritures gelées“ weiter oben | Synchronisieren |
| „Retrait non inscrit au registre“ (*Entfernen nicht im Protokoll eingetragen*) | Ein von Ihnen veröffentlichtes Entfernen ist seit mehr als einer Stunde nicht im Protokoll eingetragen | Synchronisieren; hält es an, den Administrator benachrichtigen |
| „Poste non inscrit au registre“ (*Arbeitsplatz nicht im Protokoll eingetragen*) | Das Zertifikat dieses Arbeitsplatzes ist seit mehr als einer Stunde nicht im Protokoll eingetragen | Synchronisieren; hält es an, den Administrator benachrichtigen |
| „Opérations retenues“ (*Operationen zurückgehalten*) | Operationen warten seit mehr als einer Stunde auf eine Abhängigkeit, die der Server nicht übermittelt | Synchronisieren; hält es an, den Administrator benachrichtigen |

Wie Sie ein unbekanntes Gerät widerrufen, steht auch unter [Ihre Geräte](appareils.md).

## Zugriff verloren { #acces-perdu }

„Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire.“
(*Zugriff verloren: Der Server stellt Ihnen dieses Schließfach nicht mehr bereit. Bitten Sie
seinen Eigentümer um Zugriff.*) Sie wurden aus dem Schließfach entfernt, oder der Server
übermittelt es Ihnen nicht mehr. Bitten Sie einen Eigentümer des Schließfachs, Sie erneut
hinzuzufügen.

## Server nicht erreichbar { #serveur-injoignable }

„Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis
réessayez. Vos secrets restent disponibles sur ce poste.“ (*Server nicht erreichbar oder
sichere Verbindung nicht möglich. Prüfen Sie Adresse und Netzwerk und versuchen Sie es erneut.
Ihre Geheimnisse bleiben auf diesem Arbeitsplatz verfügbar.*)

Nichts geht verloren: Ihre Schließfächer bleiben lesbar und änderbar, und die Änderungen gehen
bei der nächsten Synchronisierung hinaus. Schlägt die Verbindung in einem funktionierenden
Netzwerk fehl, benachrichtigen Sie den Serveradministrator.

## Der Server lehnt diesen Arbeitsplatz ab { #le-serveur-refuse-ce-poste }

„Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à
son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos
appareils, c'est définitif : il ne recevra plus rien.“ (*Der Server lehnt diesen Arbeitsplatz
ab. Existiert Ihr Konto noch nicht, übermitteln Sie Ihre Identität seinem Administrator und
synchronisieren Sie dann. Wurde dieser Arbeitsplatz von einem Ihrer anderen Geräte aus
widerrufen, ist das endgültig: Er erhält nichts mehr.*)

Der Server sagt absichtlich nicht, welcher der beiden Gründe zutrifft. Wurde Ihr Konto gerade
beantragt, warten Sie auf seine Anlage; wurde das Gerät widerrufen, fügen Sie es Ihrem Konto
erneut hinzu (siehe [Ihre Geräte](appareils.md)).

## Weitere Zustände der Synchronisierung { #autres-etats-de-la-synchronisation }

Das Statussymbol der oberen Leiste kann auch „Refusé par le serveur“ (*Vom Server abgelehnt*)
oder „Synchronisation impossible“ (*Synchronisierung nicht möglich*) anzeigen; die Details
erscheinen in der Karte **Connexion** (*Verbindung*) der Ansicht „Serveur“. Ein überschrittenes
Kontingent erscheint dort als „Quota du serveur dépassé. Prévenez son administrateur.“
(*Kontingent des Servers überschritten. Benachrichtigen Sie seinen Administrator.*)
