---
title: Schließfächer und Ordner
description: "Passwörter in Hirzla ordnen: das Schließfach als Einheit für Verschlüsselung und Teilen, Ordner als Baumstruktur zum Einordnen der Geheimnisse."
---

# Schließfächer und Ordner

Hirzla ordnet Geheimnisse auf zwei Ebenen. Das **Schließfach** ist die Einheit für Verschlüsselung
und Teilen: Es hat einen eigenen Schlüssel und im Server-Modus eigene Mitglieder mit ihren Rollen.
Der **Ordner** dient nur der Ablage innerhalb eines Schließfachs: Er trägt weder Schlüssel noch
Rechte. Ordner gibt es seit Version 1.1.0.

| | Schließfach | Ordner |
| --- | --- | --- |
| Verschlüsselungsschlüssel | Einer pro Schließfach | Keiner (der des Schließfachs) |
| Rechte, Mitglieder | Ja, im Server-Modus | Nein |
| Verschachtelung | Nein | Bis zu 32 Ebenen |
| Versiegelter Name | Ja | Ja, wie der Rest des Schließfachs |

## Die Schließfächer Ihres Tresors { #les-casiers-de-votre-coffre }

Der Bereich „Schließfächer“ in der linken Leiste listet die Schließfächer des Tresors
auf:

- das **persönliche Schließfach**, das mit dem Tresor erstellt wird. CSV- und KeePass-Importe
  landen dort;
- ein über einen verschlüsselten Export **importiertes Schließfach**: Jeder Import eines
  Schließfach-Exports erstellt ein neues Schließfach (siehe
  [Schließfach exportieren](exporter-un-casier.md));
- im Server-Modus die **geteilten Schließfächer**, deren Mitglied Sie sind.

Ein Klick auf ein Schließfach zeigt die Geheimnisse, die **in seiner obersten Ebene** liegen; die
Geheimnisse in Ordnern erscheinen, wenn Sie den Ordner öffnen. **Alle Geheimnisse** zeigt alles, unabhängig von der Ablage.

### Geteilte Schließfächer { #casiers-partages }

Im Server-Modus erstellt **Nouveau casier partagé…** (*Neues geteiltes Schließfach …*; unter der
Liste der Schließfächer) ein Schließfach, das Sie für andere Mitglieder öffnen können. Die
Kopfzeile eines geteilten Schließfachs nennt Ihre Rolle („Geteiltes Schließfach · Ihre Rolle: …“) und bietet **Mitglieder und Rollen**
an. Siehe [Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md).

!!! warning "Einschränkung"
    Die Anwendung erstellt kein nicht geteiltes Schließfach und benennt kein Schließfach um. Ein
    Geheimnis lässt sich nicht von einem Schließfach in ein anderes verschieben: Es muss im
    gewünschten Schließfach neu erstellt werden.

## Ordner erstellen und verwalten { #creer-et-gerer-des-dossiers }

![Ordner „Finances“ angezeigt, mit den Schaltflächen Nouveau dossier, Renommer, Déplacer… und Supprimer…](/assets/captures/dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ordner „Finances“ angezeigt, mit den Schaltflächen Nouveau dossier, Renommer, Déplacer… und Supprimer…](/assets/captures/dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Wählen Sie in der linken Leiste ein Schließfach oder einen Ordner. Über der Liste erscheinen der
Pfad (zum Beispiel „Personnel / Finances“) und vier Schaltflächen.

### Ordner erstellen { #creer-un-dossier }

1. Wählen Sie das Schließfach (für einen Ordner in der obersten Ebene) oder den übergeordneten
   Ordner.
2. Klicken Sie auf **Neuer Ordner**.
3. Geben Sie den „Nom du dossier“ (*Ordnername*; höchstens 255 Byte) ein und klicken Sie auf
   **Ordner erstellen**.

Der Ordner erscheint in der linken Leiste unter seinem übergeordneten Element; die Schaltflächen
**Ausklappen** und **Einklappen** öffnen oder schließen die Baumstruktur.
Zwei benachbarte Ordner dürfen denselben Namen tragen.

### Ordner umbenennen { #renommer-un-dossier }

Wählen Sie den Ordner, klicken Sie auf **Umbenennen**, geben Sie den neuen Namen ein
und klicken Sie dann auf **Umbenennen**.

### Ordner verschieben { #deplacer-un-dossier }

1. Wählen Sie den Ordner und dann **Verschieben…**.
2. Wählen Sie unter „Ziel“ einen anderen Ordner desselben Schließfachs oder
   **Oberste Ebene des Schließfachs**.
3. Klicken Sie auf **Verschieben**.

Der Ordner wird mit seinen Unterordnern und Geheimnissen verschoben. Er kann weder unter sich
selbst noch unter einen seiner Nachkommen noch in ein anderes Schließfach verschoben werden.

![Dialog „Déplacer « Finances »“ mit dem Ziel Racine du casier](/assets/captures/deplacer-un-dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog „Déplacer « Finances »“ mit dem Ziel Racine du casier](/assets/captures/deplacer-un-dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Ordner löschen { #supprimer-un-dossier }

Wählen Sie den Ordner und dann **Löschen…**. Die Bestätigung „Ordner löschen?“ nennt die Unterordner, die mitgelöscht werden, und ob Geheimnisse
in den Papierkorb wandern. Nach der Bestätigung meldet die Anwendung zum Beispiel „Ordner gelöscht; 3 Geheimnisse in den Papierkorb verschoben.“

Die Geheimnisse werden nicht gelöscht: Sie liegen im **Papierkorb**, aus dem Sie sie
wiederherstellen können. Ein wiederhergestelltes Geheimnis, dessen Ordner nicht mehr existiert,
erscheint im nächstgelegenen übergeordneten Ordner oder in der obersten Ebene.

## Geheimnis einordnen { #ranger-un-secret }

- **Beim Erstellen**: Ein Geheimnis, das erstellt wird, während ein Ordner angezeigt wird, landet
  in diesem Ordner.
- **Danach**: Wählen Sie in der Detailansicht Menü **⋯** › **Verschieben…**, wählen Sie das Ziel und
  klicken Sie auf **Verschieben**. „Das Geheimnis bleibt in seinem Schließfach: Nur seine Ablage ändert sich.“
  (*Das Geheimnis bleibt in seinem Schließfach: Nur seine Ablage ändert sich.*) Dieses Menü
  erscheint nur, wenn das Schließfach mindestens einen Ordner hat.

## Ordner im Server-Modus { #dossiers-en-mode-serveur }

Die Ordner eines geteilten Schließfachs werden mit ihm synchronisiert. Einen Ordner zu erstellen,
umzubenennen, zu verschieben oder zu löschen erfordert Schreibrechte im Schließfach (Rolle
Bearbeiter oder höher). Verschieben zwei Mitglieder gleichzeitig Ordner und entsteht dadurch eine
Schleife (A unter B, B unter A), hängt jeder Rechner den zuletzt verschobenen Ordner an die
oberste Ebene: Nichts geht verloren, und Sie können ihn wieder an seinen Platz bringen.

Ein Schließfach hat höchstens 2 048 Ordner, gelöschte eingeschlossen.

## Ein Geheimnis in ein anderes Schließfach verschieben { #deplacer-vers-un-autre-casier }

Seit 2.6.0. Öffnen Sie auf Android das Geheimnis und dann **Verschieben…**: Die anderen Schließfächer
und ihre Ordner stehen unter denen des aktuellen Schließfachs. In der Befehlszeile:
`hirzla mv NOM --casier CASIER`.

- **Sie müssen in beiden Schließfächern schreiben dürfen** (in einem geteilten mindestens als
  Bearbeiter).
- **Das Teilen wird angekündigt.** Bevor Sie zustimmen, sehen Sie die Mitglieder, die das Geheimnis
  lesen können werden.
- **Das Original kommt in den Papierkorb** seines Schließfachs, mit seinem Verlauf. Mitglieder, die es
  bereits gelesen haben, kennen es weiterhin: Ändern Sie ein Geheimnis, das Sie aus einem geteilten
  Schließfach herausnehmen, danach auf der Website.
- **Eine angehängte Datei** kann weder in ein geteiltes Schließfach gelangen noch es verlassen: Das
  Geheimnis bleibt an seinem Platz.
- **Ihre Organisation** kann verbieten, ein Geheimnis aus einem geteilten Schließfach herauszunehmen
  (Exportregel).
- Für ein geteiltes Schließfach muss der Server erreichbar sein. Wird die Kopie nicht bestätigt,
  bleibt das Original an seinem Platz.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla dossier liste                          # Baum des persönlichen Schließfachs
hirzla dossier creer "Finances/Comptes"       # erstellt auch fehlende übergeordnete Ordner
hirzla dossier renommer Finances Banque
hirzla dossier deplacer "Banque/Comptes" /    # / steht für die oberste Ebene
hirzla dossier supprimer Banque               # fragt nach „oui“; --oui außerhalb eines Terminals
hirzla mv "Impots.gouv.fr" Banque             # ordnet ein Geheimnis ein
hirzla mv "Impots.gouv.fr" --casier Famille
```

Die Option `--casier CASIER` wählt ein anderes Schließfach als das persönliche. Siehe
[Geheimnisse, TOTP, Verbindungen, Generator](../cli/secrets.md). Die Konzeption der Ordner
beschreibt
[ADR 0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md)
(auf Französisch).
