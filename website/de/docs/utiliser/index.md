---
title: Erste Schritte mit Hirzla
description: "Ihren Hirzla-Passwort-Tresor in vier Schritten einrichten: Master-Passwort, Wiederherstellungskit, Startseite und erster Eintrag."
---

# Erste Schritte

!!! info "Seit Version 2.6.0"

    Die Desktop-Anwendung hat eine neue Oberfläche: Eine Seitenleiste zeigt die Schließfächer, ihre
    Ordner, den Papierkorb und die Einstellungen, und die Detailansicht hat eine einzige
    Hauptschaltfläche. Die Bildschirmfotos und ein Teil der Beschriftungen und Tastenkombinationen
    auf dieser Seite zeigen noch die vorherige.

Beim ersten Start führt Hirzla Sie in vier Schritten durch die Einrichtung: Willkommen,
Master-Passwort, Wiederherstellungskit, erste Geheimnisse. Sie erhalten einen lokalen Tresor im
Self-Modus, verschlüsselt auf Ihrem Rechner, der ohne Server und offline funktioniert. Dieser
Ablauf entspricht Version 2.3.0.

Hirzla muss zuerst [installiert](../installer/index.md) sein. Beim Start zeigt die Anwendung
„Verbindung zum Kern…“, solange der Kern startet – der einzige Prozess,
der die Schlüssel hält. Antwortet der Kern nicht, bietet der Bildschirm „Der Kern antwortet nicht“ die Schaltfläche **Erneut versuchen** an.

## Schritt 1: Willkommen { #etape-1-bienvenue }

Der Bildschirm „Willkommen bei Hirzla“ erinnert an die drei Grundsätze
des Tresors: verschlüsselt auf diesem Rechner, ein einziger Schlüssel (Ihr Master-Passwort),
nichts verlässt diesen Rechner, solange kein Server eingerichtet ist.

Klicken Sie auf **Meinen Tresor erstellen**.

![Bildschirm „Willkommen bei Hirzla“ mit der Schaltfläche Créer mon coffre](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Willkommen bei Hirzla“ mit der Schaltfläche Créer mon coffre](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Schritt 2: Master-Passwort wählen { #etape-2-choisir-le-mot-de-passe-maitre }

1. Geben Sie Ihr Master-Passwort in „Master-Passwort“ ein und danach
   erneut in „Bestätigung“.
2. Während der Eingabe werden die beiden Kriterien abgehakt: „Mindestens 12 Zeichen“
   (*Mindestens 12 Zeichen*) und „Beide Eingaben stimmen überein“.
3. Klicken Sie auf **Tresor erstellen**. Die Schaltfläche zeigt „Tresor wird erstellt…“: Beim Erstellen wird die Verschlüsselung auf diesen
   Rechner abgestimmt, das dauert einige Sekunden.

Der Link **Zurück** führt zum vorherigen Bildschirm.

![Bildschirm „Wählen Sie Ihr Master-Passwort“ mit seinen beiden Kriterien](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Wählen Sie Ihr Master-Passwort“ mit seinen beiden Kriterien](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "Das Master-Passwort lässt sich nicht wiederherstellen"
    Es wird nirgends gespeichert, und niemand kann es zurücksetzen, auch nicht der Herausgeber.
    Ohne das Passwort öffnet nur ein Wiederherstellungskit den Tresor. Eine Passphrase aus
    mehreren Wörtern ist leichter zu merken und schwerer zu erraten: siehe
    [Master-Passwort wählen](../guides/mot-de-passe-maitre.md).

## Schritt 3: Wiederherstellungskit erstellen { #etape-3-creer-le-kit-de-recouvrement }

Der Tresor ist erstellt und entsperrt („Tresor erstellt. Er ist entsperrt.“). Der Bildschirm „Sorgen Sie für ein vergessenes Master-Passwort vor“ bietet Ihnen sofort ein Wiederherstellungskit an.

1. Klicken Sie auf **Wiederherstellungskit erstellen…**.
2. Wählen Sie den Ordner, in den die Teile geschrieben werden.
3. Hirzla schreibt drei Dateien `.hirzla-part` und zeigt „Kit … erstellt: 2 von 3 Anteilen öffnen den Tresor wieder.“ mit der Liste der
   Dateien.
4. Klicken Sie auf **Weiter**.

In diesem Schritt besteht das Kit immer aus 3 Anteilen, von denen 2 genügen. Übergeben Sie jeden
Teil einer anderen Vertrauensperson (USB-Stick, Papiertresor …) und löschen Sie die Teile danach
aus dem Ordner: Ein einzelner Teil verrät nichts.

Der Link **Später, in den Einstellungen** überspringt den
Schritt. Sie können das Kit später erstellen oder die Anzahl seiner Anteile wählen, unter
**Einstellungen › Sicherheit › Wiederherstellungskit**: siehe [Wiederherstellungskit und Master-Passwort](recouvrement.md).

![Bildschirm „Sorgen Sie für ein vergessenes Master-Passwort vor“ vor dem Erstellen des Kits](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Sorgen Sie für ein vergessenes Master-Passwort vor“ vor dem Erstellen des Kits](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit erstellt: 2 von 3 Anteilen öffnen den Tresor wieder, mit der Liste der drei Dateien](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit erstellt: 2 von 3 Anteilen öffnen den Tresor wieder, mit der Liste der drei Dateien](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Schritt 4: Erste Geheimnisse hinzufügen { #etape-4-ajouter-vos-premiers-secrets }

Der Bildschirm „Ihr Tresor ist bereit“ bietet drei Möglichkeiten:

| Auswahl | Wirkung |
| --- | --- |
| **Importieren** | Öffnet **Einstellungen › Daten › Importieren**: Bitwarden, Chrome, Firefox, KeePass … Siehe [Importieren](importer.md). |
| **Ein erstes Geheimnis erstellen** | Öffnet das Formular „Neues Geheimnis“. Siehe [Geheimnisse verwalten](secrets.md). |
| **Meinen Tresor öffnen** | Zeigt die Startseite des Tresors. |

![Bildschirm „Ihr Tresor ist bereit“ mit Importer, Créer un premier secret und Ouvrir mon coffre](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Ihr Tresor ist bereit“ mit Importer, Créer un premier secret und Ouvrir mon coffre](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Die Startseite des Tresors { #laccueil-du-coffre }

Der Tresor öffnet sich auf der Seite **Start**: „Bonjour“ (*Guten Tag*, nach
18 Uhr „Bonsoir“, *Guten Abend*), darunter die Anzahl der Geheimnisse, Schließfächer und
Favoriten.

Der Block **Erste Schritte** zählt Ihren Fortschritt („2 sur 4“, *2 von 4*) auf
höchstens vier Karten:

| Karte | Aktion | Wann sie erscheint |
| --- | --- | --- |
| Wiederherstellungskit | **Kit erstellen** | Immer |
| Schnelles Öffnen | **Einrichten** | Wenn Windows Hello, Touch ID oder ein FIDO2-Schlüssel auf diesem Rechner möglich ist |
| Ihre ersten Geheimnisse | **Importieren** | Immer |
| Ihre Organisation | **Beitreten** | Immer |

Eine erledigte Karte zeigt „Erledigt“. Der Link **Ausblenden** entfernt den
Block; diese Wahl bleibt auf diesem Rechner gespeichert. Danach folgen die Blöcke **Favoris**
(*Favoriten*, mit dem Link **Tout voir**, *Alle anzeigen*) und **Schließfächer**. Ist
der Tresor leer, zeigt die Startseite „Ihr Tresor ist leer“ mit
**Neues Geheimnis** und **Importer…**.

![Startseite des entsperrten Tresors: Bonjour, Block Bien démarrer und Favoriten](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Startseite des entsperrten Tresors: Bonjour, Block Bien démarrer und Favoriten](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Das Fenster besteht aus drei Bereichen:

- **oben**: die Suche „Filtrer la liste“ (*Liste filtern*; Taste **Ctrl K** für die Palette), die
  Schaltfläche **Neues Geheimnis**, der Zustand des Tresors und **Sperren**;
- **links**: „Coffre“ (*Tresor*: **Start**, **Alle Geheimnisse**,
  **Favoris**, **Papierkorb**), „Schließfächer“ mit ihren Ordnern und „Outils“
  (*Werkzeuge*: **Generator**, **Server**, **Einstellungen**
  (*Einstellungen*));
- **in der Mitte**: die gewählte Ansicht, zum Beispiel die Liste der Geheimnisse und die
  Detailansicht des ausgewählten Geheimnisses.

## Ihr erster Eintrag { #votre-premiere-entree }

1. Klicken Sie auf **Neues Geheimnis** (oder ++ctrl+n++).
2. Behalten Sie den Typ **Passwort** bei, geben Sie einen **Titel**,
   den **Benutzername** und das **Passwort** ein (oder klicken Sie auf
   **Generieren**, *Generieren*).
3. Tragen Sie unter „Webadressen (eine pro Zeile)“ die Adresse
   der Website ein: Die Browsererweiterung schlägt diesen Benutzernamen nur auf genau dieser
   Website vor.
4. Klicken Sie auf **Speichern**.

Das Geheimnis erscheint unter **Alle Geheimnisse**. Seine Detailansicht bietet **Passwort kopieren** und **Benutzernamen kopieren**; die
Zwischenablage wird standardmäßig nach 30 Sekunden geleert. Einzelheiten unter
[Geheimnisse verwalten](secrets.md).

## Sperren einstellen { #regler-le-verrouillage }

Der Tresor sperrt sich von selbst nach 5 Minuten Inaktivität, wenn der Rechner in den Ruhezustand
wechselt und wenn Ihre Sitzung gesperrt wird. Die Schaltfläche **Sperren** (oder ++ctrl+l++)
sperrt ihn jederzeit. Um diese Werte zu ändern oder den Tresor mit Windows Hello, Touch ID oder
einem FIDO2-Schlüssel zu entsperren: siehe [Sperren und entsperren](deverrouillage.md).

## Wo liegt der Tresor? { #ou-est-le-coffre }

Der Tresor ist eine verschlüsselte Datei:

| System | Speicherort des ersten Tresors |
| --- | --- |
| Windows | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.local/share/hirzla/coffre.hirzla` (oder `$XDG_DATA_HOME/hirzla/`) |

Sichern Sie ihn wie jede andere Datei: Ohne das Master-Passwort oder das Wiederherstellungskit
ist er unbrauchbar. Wie Sie mehrere Tresore auf einem Rechner führen, lesen Sie unter
[Mehrere Tresore](plusieurs-coffres.md).

## Wie geht es weiter? { #ensuite }

- [Browsererweiterung installieren](../installer/extension.md), dann
  [im Browser ausfüllen und speichern](navigateur.md)
- [Aus einem anderen Passwort-Manager importieren](importer.md)
- [Dem Server Ihrer Organisation beitreten](../equipe/index.md)
- [Die Befehlszeile verwenden](../cli/index.md)
