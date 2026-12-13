---
title: Geteilte Schließfächer und Rollen
description: "Passwörter im Team mit Hirzla teilen: verschlüsseltes geteiltes Schließfach anlegen, Mitglieder hinzufügen, Rollen wählen, Fingerabdrücke vergleichen."
---

# Geteilte Schließfächer und Rollen

Ein geteiltes Schließfach ist eine Sammlung von Geheimnissen, die mehrere Mitglieder desselben
Servers lesen oder ändern, jedes gemäß seiner Rolle. Es wird auf den Arbeitsplätzen der
Mitglieder versiegelt; der `hirzlad`-Server transportiert es, ohne es lesen zu können. Geteilte
Schließfächer gibt es nur im Server-Modus (siehe [Einem Server beitreten](index.md)). Verfügbar
seit Version 1.0.0.

## Ein geteiltes Schließfach anlegen { #creer-un-casier-partage }

1. Klicken Sie auf **Neues geteiltes Schließfach…**, in der
   Seitenleiste (Abschnitt **Schließfächer**) oder unter **Server › Geteilte Schließfächer**.
2. Geben Sie den **Name des Schließfachs** ein und klicken Sie auf **Schließfach erstellen**.
3. Die Anwendung meldet „Casier partagé « … » créé. Vous en êtes le propriétaire.“ (*Geteiltes
   Schließfach „…“ angelegt. Sie sind sein Eigentümer.*)

Das Schließfach wird auf diesem Arbeitsplatz angelegt, nur für Ihre eigenen Geräte versiegelt und
dann an den Server gesendet. Um ein Geheimnis darin abzulegen, wählen Sie es im Feld **Schließfach** des Formulars **Neues Geheimnis**.

**Server › Geteilte Schließfächer** listet Ihre Schließfächer, Ihre Rolle in jedem und ihren Zustand
auf, mit den Schaltflächen **Mitglieder** und bei Bedarf **Quarantäne**.

![Ansicht „Serveur“: Tabelle der geteilten Schließfächer mit Rolle und Zustand](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Ansicht „Serveur“: Tabelle der geteilten Schließfächer mit Rolle und Zustand](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

## Ihr Anzeigename { #votre-nom-affiche }

Andere Mitglieder finden Sie über Ihren **Anzeigenamen**. Solange Sie keinen haben, erscheinen
Sie nicht in deren Suchergebnissen.

1. Öffnen Sie **Server › Ihre Identität**.
2. Geben Sie Ihren **Anzeigename** ein („Vorname Nachname“, höchstens 64 Byte)
   und klicken Sie auf **Namen speichern**. Lassen Sie das Feld leer, um
   ihn zu entfernen.

Der Name wird mit Ihrem Schlüssel signiert und in das Schlüsselprotokoll eingetragen; der Server
kann ihn lesen. Ein Name allein beweist nichts: Maßgeblich ist der Fingerabdruck des Schlüssels.

![Karte „Votre identité“: Mitglied, Fingerabdruck des Schlüssels und Anzeigename](/assets/captures/nom-affiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Karte „Votre identité“: Mitglied, Fingerabdruck des Schlüssels und Anzeigename](/assets/captures/nom-affiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Ein Mitglied hinzufügen { #ajouter-un-membre }

Eigentümer und Verwalter fügen Mitglieder hinzu.

1. Öffnen Sie das Schließfach und klicken Sie auf **Mitglieder und Rollen**
   (oder auf **Mitglieder** in seiner Zeile in der Ansicht „Serveur“). Der Bereich **Mitglieder von „…“** listet jedes Mitglied, seine Rolle und den **Fingerabdruck des Schlüssels** auf.
2. Tippen Sie unter **Mitglied hinzufügen** mindestens zwei Zeichen seines
   Namens in **Name eines Servermitglieds** und klicken Sie
   auf **Suchen**. Wählen Sie die Person in den Ergebnissen aus.
3. Wählen Sie die **Rolle** und klicken Sie dann auf **Hinzufügen**. Die
   Anwendung meldet die vergebene Rolle und den Fingerabdruck des Mitgliedsschlüssels.

Ohne Anzeigenamen taucht ein Mitglied in der Suche nicht auf: Klappen Sie **Über die Mitgliedskennung hinzufügen** auf und geben Sie seine
**Mitgliedskennung** (32 Hexadezimalzeichen, abzulesen auf seiner
Karte „Votre identité“) und den **Fingerabdruck seines Schlüssels (empfohlen)** ein.

![Bereich „Mitglieder“ eines Schließfachs aus Sicht eines Eigentümers](/assets/captures/membres-proprietaire-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bereich „Mitglieder“ eines Schließfachs aus Sicht eines Eigentümers](/assets/captures/membres-proprietaire-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Den Fingerabdruck eines Mitglieds vergleichen { #comparer-lempreinte-dun-membre }

Prüfen Sie vor dem Teilen, dass der Schlüssel wirklich der Person gehört. Ein nicht verglichener
Schlüssel ist mit „Schlüssel zu prüfen“ markiert.

1. Klicken Sie neben dem Mitglied auf **Fingerabdruck vergleichen…**.
2. Rufen Sie die Person an oder treffen Sie sie und bitten Sie sie, den Fingerabdruck ihres
   Schlüssels vorzulesen, der bei ihr unter **Server › Ihre Identität** angezeigt wird.
3. Sind sie Zeichen für Zeichen identisch, klicken Sie auf **Sie sind identisch**. Andernfalls auf **Sie weichen ab, oder ich konnte nicht vergleichen**, und teilen Sie nichts mit diesem
   Schlüssel.

Der Schlüssel ist dann auf diesem Arbeitsplatz mit „Schlüssel geprüft“
markiert. Der Hinweis „Kein Aufnahmenachweis im Protokoll“ kennzeichnet einen Schlüssel, den das Transparenzprotokoll noch nicht belegt; der
Kern weigert sich, ein Schließfach mit einem dort nicht eingetragenen Schlüssel zu teilen.

## Die Rollen { #les-roles }

| Rolle | Lesen | Schreiben | Mitglieder hinzufügen | Rollen ändern oder entziehen | Quorum |
| --- | --- | --- | --- | --- | --- |
| **Eigentümer** | Ja | Ja | Alle Rollen | Ja | Legt das Quorum fest |
| **Verwalter** | Ja | Ja | Éditeur, Lecteur, Utilisateur sans divulgation, Auditeur | Nein | Nein |
| **Bearbeiter** | Ja | Ja | Nein | Nein | Nein |
| **Leser** | Ja | Nein | Nein | Nein | Nein |
| **Nutzer ohne Einsicht** | Nein | Nein | Nein | Nein | Nein |
| **Prüfer** | Nein | Nein | Nein | Nein | Nein |

- Nur ein Eigentümer ernennt einen Eigentümer oder Verwalter, ändert eine Rolle oder entfernt ein
  anderes Mitglied. Ein Verwalter entfernt niemanden.
- Jedes Mitglied kann ein Schließfach verlassen, außer dem letzten Eigentümer. Der letzte
  Eigentümer kann auch nicht herabgestuft werden: Ernennen Sie zuerst einen anderen Eigentümer.
- Einen Eigentümer mit höherem Dienstalter als Sie zu entfernen, seine Rolle zu ändern oder das
  Quorum zu ändern, verlangt die Zustimmung anderer Eigentümer. Siehe
  [Zustimmungen und Quorum](accords.md).

!!! warning "Einschränkung"
    - **Nutzer ohne Einsicht**: vorgesehen, um Geheimnisse über den Bastion Hornn zu
      verwenden, ohne je ihren Wert zu sehen. Die Rolle lässt sich vergeben, aber die
      Hornn-Integration ist nicht ausgeliefert: Sie gewährt derzeit keinen Zugriff auf irgendetwas.
    - **Prüfer**: vorgesehen, um das Protokoll des Schließfachs einzusehen, ohne jeden Wert.
      Die Rolle lässt sich vergeben, aber noch kein Bildschirm zeigt dieses Protokoll an.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0020), aber weder in der Anwendung noch in der Kommandozeile programmiert:
    Mitgliedergruppen und Rechte pro Geheimnis. Die Autorisierungs-Engine kennt sie, aber kein
    Client ermöglicht es, sie anzulegen.

## Eine Rolle ändern { #changer-un-role }

Wählen Sie im Mitgliederbereich die neue Rolle in der Liste der Zeile und bestätigen Sie dann
**Rolle … geben?** mit **Rolle ändern**. Die
Zuweisung wird von diesem Arbeitsplatz signiert und sofort an den Server gesendet.

Eine Rollenänderung entzieht das Leserecht nicht: Um jemandem das Leserecht zu entziehen,
entfernen Sie ihn und fügen Sie ihn dann mit einer anderen Rolle erneut hinzu.

## Ein Mitglied entfernen oder ein Schließfach verlassen { #retirer-un-membre-ou-quitter-un-casier }

- Für ein anderes Mitglied (nur Eigentümer): **Entfernen** in seiner Zeile, dann
  bestätigen. Die Anwendung meldet „Mitglied entfernt. Der Schlüssel des Schließfachs wurde erneuert.“
- Für Sie selbst: **Schließfach verlassen**. Ein Eigentümer muss Sie
  erneut hinzufügen.

Nach dem Entfernen wird der Schlüssel des Schließfachs gewechselt: Das entfernte Mitglied liest
die neuen Versionen nicht mehr.

!!! warning "Einschränkung"
    Ein entferntes Mitglied **behält seine Kopie** des Schließfachs in dem Stand, in dem es sie
    gelesen hatte: Seine Geräte löschen sie nicht (ADR 0089, offener Punkt). Was es gelesen hat,
    kann es kopiert haben: Ändern Sie die sensiblen Passwörter auf den jeweiligen Websites und
    Rechnern. Wenn jemand die Organisation verlässt, entfernen Sie die Person aus jedem
    Schließfach; `hirzlad` hat keinen Befehl zum Löschen eines Kontos.

## Offline und Synchronisierung { #hors-ligne-et-synchronisation }

- Offline bleibt ein geteiltes Schließfach auf Ihrem Arbeitsplatz lesbar und änderbar; die
  Änderungen gehen bei der nächsten Synchronisierung hinaus.
- Zwei gleichzeitige Änderungen desselben Geheimnisses werden ohne Eingriff zusammengeführt: Der
  verworfene Wert bleibt im Verlauf des Geheimnisses.
- Ihr **persönliches Schließfach** wird nie an den Server gesendet; nur die geteilten
  Schließfächer.

## Weitere Einschränkungen { #autres-limites }

!!! warning "Einschränkung"
    - Ein geteiltes Schließfach lässt sich noch nicht als
      [verschlüsselter Export](../utiliser/exporter-un-casier.md) ausgeben.
    - Ist das Schlüsselprotokoll verdächtig, sind weder neue geteilte Schließfächer noch neue
      Zuweisungen möglich. Siehe [Warnungen im Server-Modus](alertes.md).

Seit Version 2.2.0 schlägt die Browsererweiterung auch die Anmeldedaten der geteilten
Schließfächer vor, die Sie lesen. Siehe
[Im Browser ausfüllen und speichern](../utiliser/navigateur.md).

## Per Kommandozeile { #en-ligne-de-commande }

```sh
hirzla casier creer Atelier
hirzla serveur chercher "Durand"
hirzla serveur verifier MEMBRE EMPREINTE
hirzla casier ajouter Atelier MEMBRE editeur --empreinte EMPREINTE
hirzla casier membres Atelier
hirzla casier retirer Atelier MEMBRE
hirzla serveur nom "Camille Durand"
hirzla set "Routeur de l'atelier" --casier Atelier
```

Rollen auf der Kommandozeile: `proprietaire`, `gestionnaire`, `editeur`, `lecteur`,
`sans-divulgation`, `auditeur`. Siehe [Server, Geräte, Zustimmungen](../cli/serveur.md).
