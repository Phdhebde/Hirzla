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

Der Bereich „Casiers“ (*Schließfächer*) in der linken Leiste listet die Schließfächer des Tresors
auf:

- das **persönliche Schließfach**, das mit dem Tresor erstellt wird. CSV- und KeePass-Importe
  landen dort;
- ein über einen verschlüsselten Export **importiertes Schließfach**: Jeder Import eines
  Schließfach-Exports erstellt ein neues Schließfach (siehe
  [Schließfach exportieren](exporter-un-casier.md));
- im Server-Modus die **geteilten Schließfächer**, deren Mitglied Sie sind.

Ein Klick auf ein Schließfach zeigt die Geheimnisse, die **in seiner obersten Ebene** liegen; die
Geheimnisse in Ordnern erscheinen, wenn Sie den Ordner öffnen. **Tous les secrets** (*Alle
Geheimnisse*) zeigt alles, unabhängig von der Ablage.

### Geteilte Schließfächer { #casiers-partages }

Im Server-Modus erstellt **Nouveau casier partagé…** (*Neues geteiltes Schließfach …*; unter der
Liste der Schließfächer) ein Schließfach, das Sie für andere Mitglieder öffnen können. Die
Kopfzeile eines geteilten Schließfachs nennt Ihre Rolle („Casier partagé · votre rôle : …“,
*Geteiltes Schließfach · Ihre Rolle: …*) und bietet **Membres et rôles** (*Mitglieder und Rollen*)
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
2. Klicken Sie auf **Nouveau dossier** (*Neuer Ordner*).
3. Geben Sie den „Nom du dossier“ (*Ordnername*; höchstens 255 Byte) ein und klicken Sie auf
   **Créer le dossier** (*Ordner erstellen*).

Der Ordner erscheint in der linken Leiste unter seinem übergeordneten Element; die Schaltflächen
**Déplier** (*Aufklappen*) und **Replier** (*Zuklappen*) öffnen oder schließen die Baumstruktur.
Zwei benachbarte Ordner dürfen denselben Namen tragen.

### Ordner umbenennen { #renommer-un-dossier }

Wählen Sie den Ordner, klicken Sie auf **Renommer** (*Umbenennen*), geben Sie den neuen Namen ein
und klicken Sie dann auf **Renommer**.

### Ordner verschieben { #deplacer-un-dossier }

1. Wählen Sie den Ordner und dann **Déplacer…** (*Verschieben …*).
2. Wählen Sie unter „Destination“ (*Ziel*) einen anderen Ordner desselben Schließfachs oder
   **Racine du casier** (*Oberste Ebene des Schließfachs*).
3. Klicken Sie auf **Déplacer** (*Verschieben*).

Der Ordner wird mit seinen Unterordnern und Geheimnissen verschoben. Er kann weder unter sich
selbst noch unter einen seiner Nachkommen noch in ein anderes Schließfach verschoben werden.

![Dialog „Déplacer « Finances »“ mit dem Ziel Racine du casier](/assets/captures/deplacer-un-dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog „Déplacer « Finances »“ mit dem Ziel Racine du casier](/assets/captures/deplacer-un-dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Ordner löschen { #supprimer-un-dossier }

Wählen Sie den Ordner und dann **Supprimer…** (*Löschen …*). Die Bestätigung „Supprimer le
dossier ?“ (*Ordner löschen?*) nennt die Unterordner, die mitgelöscht werden, und ob Geheimnisse
in den Papierkorb wandern. Nach der Bestätigung meldet die Anwendung zum Beispiel „Dossier
supprimé ; 3 secrets mis à la corbeille.“ (*Ordner gelöscht; 3 Geheimnisse in den Papierkorb
verschoben.*).

Die Geheimnisse werden nicht gelöscht: Sie liegen im **Corbeille** (*Papierkorb*), aus dem Sie sie
wiederherstellen können. Ein wiederhergestelltes Geheimnis, dessen Ordner nicht mehr existiert,
erscheint im nächstgelegenen übergeordneten Ordner oder in der obersten Ebene.

## Geheimnis einordnen { #ranger-un-secret }

- **Beim Erstellen**: Ein Geheimnis, das erstellt wird, während ein Ordner angezeigt wird, landet
  in diesem Ordner.
- **Danach**: Wählen Sie in der Detailansicht Menü **⋯** › **Déplacer…**, wählen Sie das Ziel und
  klicken Sie auf **Déplacer**. „Le secret reste dans son casier : seul son rangement change.“
  (*Das Geheimnis bleibt in seinem Schließfach: Nur seine Ablage ändert sich.*) Dieses Menü
  erscheint nur, wenn das Schließfach mindestens einen Ordner hat.

## Ordner im Server-Modus { #dossiers-en-mode-serveur }

Die Ordner eines geteilten Schließfachs werden mit ihm synchronisiert. Einen Ordner zu erstellen,
umzubenennen, zu verschieben oder zu löschen erfordert Schreibrechte im Schließfach (Rolle
Bearbeiter oder höher). Verschieben zwei Mitglieder gleichzeitig Ordner und entsteht dadurch eine
Schleife (A unter B, B unter A), hängt jeder Rechner den zuletzt verschobenen Ordner an die
oberste Ebene: Nichts geht verloren, und Sie können ihn wieder an seinen Platz bringen.

Ein Schließfach hat höchstens 2 048 Ordner, gelöschte eingeschlossen.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla dossier liste                          # Baum des persönlichen Schließfachs
hirzla dossier creer "Finances/Comptes"       # erstellt auch fehlende übergeordnete Ordner
hirzla dossier renommer Finances Banque
hirzla dossier deplacer "Banque/Comptes" /    # / steht für die oberste Ebene
hirzla dossier supprimer Banque               # fragt nach „oui“; --oui außerhalb eines Terminals
hirzla mv "Impots.gouv.fr" Banque             # ordnet ein Geheimnis ein
```

Die Option `--casier CASIER` wählt ein anderes Schließfach als das persönliche. Siehe
[Geheimnisse, TOTP, Verbindungen, Generator](../cli/secrets.md). Die Konzeption der Ordner
beschreibt
[ADR 0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md)
(auf Französisch).
