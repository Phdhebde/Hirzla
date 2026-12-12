---
title: Erste Schritte mit Hirzla
description: "Ihren Hirzla-Passwort-Tresor in vier Schritten einrichten: Master-Passwort, Wiederherstellungskit, Startseite und erster Eintrag."
---

# Erste Schritte

Beim ersten Start führt Hirzla Sie in vier Schritten durch die Einrichtung: Willkommen,
Master-Passwort, Wiederherstellungskit, erste Geheimnisse. Sie erhalten einen lokalen Tresor im
Self-Modus, verschlüsselt auf Ihrem Rechner, der ohne Server und offline funktioniert. Dieser
Ablauf entspricht Version 2.2.0.

Hirzla muss zuerst [installiert](../installer/index.md) sein. Beim Start zeigt die Anwendung
„Connexion au noyau…“ (*Verbindung zum Kern …*), solange der Kern startet – der einzige Prozess,
der die Schlüssel hält. Antwortet der Kern nicht, bietet der Bildschirm „Le noyau ne répond pas“
(*Der Kern antwortet nicht*) die Schaltfläche **Réessayer** (*Erneut versuchen*) an.

## Schritt 1: Willkommen { #etape-1-bienvenue }

Der Bildschirm „Bienvenue dans Hirzla“ (*Willkommen bei Hirzla*) erinnert an die drei Grundsätze
des Tresors: verschlüsselt auf diesem Rechner, ein einziger Schlüssel (Ihr Master-Passwort),
nichts verlässt diesen Rechner, solange kein Server eingerichtet ist.

Klicken Sie auf **Créer mon coffre** (*Meinen Tresor erstellen*).

![Bildschirm „Bienvenue dans Hirzla“ mit der Schaltfläche Créer mon coffre](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Bienvenue dans Hirzla“ mit der Schaltfläche Créer mon coffre](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Schritt 2: Master-Passwort wählen { #etape-2-choisir-le-mot-de-passe-maitre }

1. Geben Sie Ihr Master-Passwort in „Mot de passe maître“ (*Master-Passwort*) ein und danach
   erneut in „Confirmation“ (*Bestätigung*).
2. Während der Eingabe werden die beiden Kriterien abgehakt: „Au moins 12 caractères“
   (*Mindestens 12 Zeichen*) und „Les deux saisies sont identiques“ (*Beide Eingaben stimmen
   überein*).
3. Klicken Sie auf **Créer le coffre** (*Tresor erstellen*). Die Schaltfläche zeigt „Création du
   coffre…“ (*Tresor wird erstellt …*): Beim Erstellen wird die Verschlüsselung auf diesen
   Rechner abgestimmt, das dauert einige Sekunden.

Der Link **Retour** (*Zurück*) führt zum vorherigen Bildschirm.

![Bildschirm „Choisissez votre mot de passe maître“ mit seinen beiden Kriterien](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Choisissez votre mot de passe maître“ mit seinen beiden Kriterien](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "Das Master-Passwort lässt sich nicht wiederherstellen"
    Es wird nirgends gespeichert, und niemand kann es zurücksetzen, auch nicht der Herausgeber.
    Ohne das Passwort öffnet nur ein Wiederherstellungskit den Tresor. Eine Passphrase aus
    mehreren Wörtern ist leichter zu merken und schwerer zu erraten: siehe
    [Master-Passwort wählen](../guides/mot-de-passe-maitre.md).

## Schritt 3: Wiederherstellungskit erstellen { #etape-3-creer-le-kit-de-recouvrement }

Der Tresor ist erstellt und entsperrt („Coffre créé. Il est ouvert.“, *Tresor erstellt. Er ist
entsperrt.*). Der Bildschirm „Prévoyez l'oubli du mot de passe maître“ (*Sorgen Sie für den Fall
vor, dass Sie das Master-Passwort vergessen*) bietet Ihnen sofort ein Wiederherstellungskit an.

1. Klicken Sie auf **Créer le kit de recouvrement…** (*Wiederherstellungskit erstellen …*).
2. Wählen Sie den Ordner, in den die Teile geschrieben werden.
3. Hirzla schreibt drei Dateien `.hirzla-part` und zeigt „Kit … créé : 2 parts sur 3 rouvrent le
   coffre.“ (*Kit … erstellt: 2 von 3 Anteilen öffnen den Tresor wieder.*) mit der Liste der
   Dateien.
4. Klicken Sie auf **Continuer** (*Weiter*).

In diesem Schritt besteht das Kit immer aus 3 Anteilen, von denen 2 genügen. Übergeben Sie jeden
Teil einer anderen Vertrauensperson (USB-Stick, Papiertresor …) und löschen Sie die Teile danach
aus dem Ordner: Ein einzelner Teil verrät nichts.

Der Link **Plus tard, depuis les réglages** (*Später, in den Einstellungen*) überspringt den
Schritt. Sie können das Kit später erstellen oder die Anzahl seiner Anteile wählen, unter
**Réglages › Sécurité › Kit de recouvrement** (*Einstellungen › Sicherheit ›
Wiederherstellungskit*): siehe [Wiederherstellungskit und Master-Passwort](recouvrement.md).

![Bildschirm „Prévoyez l'oubli du mot de passe maître“ vor dem Erstellen des Kits](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Prévoyez l'oubli du mot de passe maître“ vor dem Erstellen des Kits](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit erstellt: 2 von 3 Anteilen öffnen den Tresor wieder, mit der Liste der drei Dateien](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit erstellt: 2 von 3 Anteilen öffnen den Tresor wieder, mit der Liste der drei Dateien](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Schritt 4: Erste Geheimnisse hinzufügen { #etape-4-ajouter-vos-premiers-secrets }

Der Bildschirm „Votre coffre est prêt“ (*Ihr Tresor ist bereit*) bietet drei Möglichkeiten:

| Auswahl | Wirkung |
| --- | --- |
| **Importer** (*Importieren*) | Öffnet **Réglages › Données › Importer** (*Einstellungen › Daten › Importieren*): Bitwarden, Chrome, Firefox, KeePass … Siehe [Importieren](importer.md). |
| **Créer un premier secret** (*Ein erstes Geheimnis erstellen*) | Öffnet das Formular „Nouveau secret“ (*Neues Geheimnis*). Siehe [Geheimnisse verwalten](secrets.md). |
| **Ouvrir mon coffre** (*Meinen Tresor öffnen*) | Zeigt die Startseite des Tresors. |

![Bildschirm „Votre coffre est prêt“ mit Importer, Créer un premier secret und Ouvrir mon coffre](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Votre coffre est prêt“ mit Importer, Créer un premier secret und Ouvrir mon coffre](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Die Startseite des Tresors { #laccueil-du-coffre }

Der Tresor öffnet sich auf der Seite **Accueil** (*Startseite*): „Bonjour“ (*Guten Tag*, nach
18 Uhr „Bonsoir“, *Guten Abend*), darunter die Anzahl der Geheimnisse, Schließfächer und
Favoriten.

Der Block **Bien démarrer** (*Gut starten*) zählt Ihren Fortschritt („2 sur 4“, *2 von 4*) auf
höchstens vier Karten:

| Karte | Aktion | Wann sie erscheint |
| --- | --- | --- |
| Kit de recouvrement (*Wiederherstellungskit*) | **Créer le kit** (*Kit erstellen*) | Immer |
| Ouverture rapide (*Schnelles Entsperren*) | **Configurer** (*Einrichten*) | Wenn Windows Hello, Touch ID oder ein FIDO2-Schlüssel auf diesem Rechner möglich ist |
| Vos premiers secrets (*Ihre ersten Geheimnisse*) | **Importer** | Immer |
| Votre organisation (*Ihre Organisation*) | **Rejoindre** (*Beitreten*) | Immer |

Eine erledigte Karte zeigt „Fait“ (*Erledigt*). Der Link **Masquer** (*Ausblenden*) entfernt den
Block; diese Wahl bleibt auf diesem Rechner gespeichert. Danach folgen die Blöcke **Favoris**
(*Favoriten*, mit dem Link **Tout voir**, *Alle anzeigen*) und **Casiers** (*Schließfächer*). Ist
der Tresor leer, zeigt die Startseite „Votre coffre est vide“ (*Ihr Tresor ist leer*) mit
**Nouveau secret** (*Neues Geheimnis*) und **Importer…**.

![Startseite des entsperrten Tresors: Bonjour, Block Bien démarrer und Favoriten](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Startseite des entsperrten Tresors: Bonjour, Block Bien démarrer und Favoriten](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Das Fenster besteht aus drei Bereichen:

- **oben**: die Suche „Filtrer la liste“ (*Liste filtern*; Taste **Ctrl K** für die Palette), die
  Schaltfläche **Nouveau secret**, der Zustand des Tresors und **Verrouiller** (*Sperren*);
- **links**: „Coffre“ (*Tresor*: **Accueil**, **Tous les secrets** (*Alle Geheimnisse*),
  **Favoris**, **Corbeille** (*Papierkorb*)), „Casiers“ mit ihren Ordnern und „Outils“
  (*Werkzeuge*: **Générateur** (*Generator*), **Serveur** (*Server*), **Réglages**
  (*Einstellungen*));
- **in der Mitte**: die gewählte Ansicht, zum Beispiel die Liste der Geheimnisse und die
  Detailansicht des ausgewählten Geheimnisses.

## Ihr erster Eintrag { #votre-premiere-entree }

1. Klicken Sie auf **Nouveau secret** (oder ++ctrl+n++).
2. Behalten Sie den Typ **Mot de passe** (*Passwort*) bei, geben Sie einen **Titre** (*Titel*),
   den **Identifiant** (*Benutzername*) und das **Mot de passe** ein (oder klicken Sie auf
   **Générer**, *Generieren*).
3. Tragen Sie unter „Adresses web (une par ligne)“ (*Webadressen (eine pro Zeile)*) die Adresse
   der Website ein: Die Browsererweiterung schlägt diesen Benutzernamen nur auf genau dieser
   Website vor.
4. Klicken Sie auf **Enregistrer** (*Speichern*).

Das Geheimnis erscheint unter **Tous les secrets**. Seine Detailansicht bietet **Copier le mot de
passe** (*Passwort kopieren*) und **Copier l'identifiant** (*Benutzernamen kopieren*); die
Zwischenablage wird standardmäßig nach 30 Sekunden geleert. Einzelheiten unter
[Geheimnisse verwalten](secrets.md).

## Sperren einstellen { #regler-le-verrouillage }

Der Tresor sperrt sich von selbst nach 5 Minuten Inaktivität, wenn der Rechner in den Ruhezustand
wechselt und wenn Ihre Sitzung gesperrt wird. Die Schaltfläche **Verrouiller** (oder ++ctrl+l++)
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
