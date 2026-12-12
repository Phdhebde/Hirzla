---
title: Geheimnisse verwalten
description: "Passwörter in Hirzla erstellen, kopieren, anzeigen und wiederfinden: Arten von Geheimnissen, Suche, Palette Strg+K, Favoriten, Verlauf und Papierkorb."
---

# Geheimnisse verwalten

Ein Geheimnis ist ein Eintrag im Tresor: Passwort, Notiz, TOTP-Code, Verbindung, SSH-Schlüssel,
Passkey. Es bleibt **versiegelt** (verschlüsselt), solange Sie es nicht anzeigen oder kopieren,
und jede Änderung bewahrt die vorherige Version auf. Diese Seite beschreibt die
Desktop-Anwendung in Version 2.2.0.

![Liste der Geheimnisse links und Detailansicht eines Passworts rechts](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Liste der Geheimnisse links und Detailansicht eines Passworts rechts](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Arten von Geheimnissen { #les-types-de-secrets }

| Typ | Inhalt | In der Anwendung erstellen | Bearbeiten |
| --- | --- | --- | --- |
| Passwort | Benutzername, Passwort, optional TOTP, Webadressen, Notizen | Ja | Ja |
| Notiz | Ein versiegelter Text | Ja | Ja |
| TOTP-Code | Nur ein Code für die Zwei-Faktor-Authentifizierung. Siehe [TOTP-Codes](totp.md) | Ja | Ja |
| SSH-Verbindung, RDP-Verbindung | Host, Port, Benutzername, Passwort, Sprung-Host. Siehe [SSH und RDP](connexions.md) | Ja | Ja |
| SSH-Schlüssel | Ein privater OpenSSH-Schlüssel, sein öffentlicher Schlüssel und seine Passphrase | Ja, aus einer Datei | Nein |
| Passkey | Ein von der Erweiterung erstellter Passkey. Siehe [Passkeys](cles-d-acces.md) | Nein, nur über die Erweiterung | Nein |

Jedes Geheimnis lässt sich in seiner Detailansicht als **Favorit** markieren. **Schlagwörter**
geben Sie im Formular zum Erstellen oder Bearbeiten ein.

## Geheimnis erstellen { #creer-un-secret }

1. Klicken Sie auf **Nouveau secret** (*Neues Geheimnis*) oder drücken Sie ++ctrl+n++.
2. Wählen Sie den **Type** (*Typ*): **Mot de passe** (*Passwort*), **Note** (*Notiz*),
   **Connexion SSH** (*SSH-Verbindung*), **Connexion RDP** (*RDP-Verbindung*), **Clé SSH**
   (*SSH-Schlüssel*) oder **Code TOTP** (*TOTP-Code*). Die Felder passen sich dem Typ an.
3. Füllen Sie die Felder aus und klicken Sie auf **Enregistrer** (*Speichern*).

![Formular Nouveau secret: Benutzername, Passwort mit geöffnetem Generator, TOTP, Webadressen und Schlagwörter](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formular Nouveau secret: Benutzername, Passwort mit geöffnetem Generator, TOTP, Webadressen und Schlagwörter](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Die Felder eines **Passworts**:

| Feld | Zweck |
| --- | --- |
| Titre (*Titel*) | Pflichtfeld. Das ist der in der Liste angezeigte Name. |
| Casier (*Schließfach*) | Erscheint nur, wenn Sie in mehrere Schließfächer schreiben dürfen. |
| Identifiant (*Benutzername*) | Der Benutzername oder die E-Mail-Adresse des Kontos. |
| Mot de passe (*Passwort*) | **Afficher** (*Anzeigen*) zeigt die Eingabe; **Générer** (*Generieren*) öffnet den Generator unter dem Feld. |
| Double authentification (TOTP) (*Zwei-Faktor-Authentifizierung*) | Die Adresse `otpauth://totp/…` oder der Base32-Schlüssel, den die Website angibt. |
| Adresses web (une par ligne) (*Webadressen, eine pro Zeile*) | Die Websites, auf denen die Erweiterung diesen Benutzernamen vorschlägt. |
| Étiquettes (séparées par des virgules) (*Schlagwörter, durch Kommas getrennt*) | Wörter, um das Geheimnis einzuordnen und wiederzufinden. |
| Notes (*Notizen*) | Freier Text, versiegelt wie das Passwort. |
| Favori (*Favorit*) | Fügt das Geheimnis den Favoriten hinzu. |

Unter dem Passwortfeld schlägt **Générer** einen Wert vor, der nach einem Profil erzeugt wird
(„Par défaut“, *Standard*; „Longue durée, 256 bits“, *Langfristig, 256 Bit* …), zusammen mit
seiner Entropie: **Autre valeur** (*Anderer Wert*) erzeugt einen neuen, **Utiliser**
(*Verwenden*) setzt ihn in das Feld ein. Siehe [Generator](generateur.md).

Ein Geheimnis, das erstellt wird, während ein Ordner angezeigt wird, landet in diesem Ordner.
Andernfalls kommt es in die oberste Ebene des persönlichen Schließfachs (oder des gewählten
Schließfachs).

### Webadressen { #adresses-web }

Die Browsererweiterung schlägt einen Benutzernamen nur auf einer `https`-Seite vor, deren Host
**genau** einer der Adressen des Geheimnisses entspricht: weder Subdomain noch übergeordnete
Domain. Geben Sie daher jeden benötigten Host an, einen pro Zeile (zum Beispiel
`https://compte.exemple.fr` und `https://www.exemple.fr`). Adressen lassen sich den Typen
Passwort und TOTP-Code hinzufügen. Siehe
[Im Browser ausfüllen und speichern](navigateur.md).

### Schlagwörter { #etiquettes }

Trennen Sie Schlagwörter durch Kommas: `banque, famille`. Sie erscheinen in der Detailansicht,
und die Suche berücksichtigt sie. Adressen und Schlagwörter lassen sich seit Version 1.2.0
bearbeiten.

## Die Detailansicht eines Geheimnisses { #la-fiche-dun-secret }

Klicken Sie in der Liste auf ein Geheimnis, um seine Detailansicht zu öffnen. Oben stehen Typ,
Schließfach und Ordner, dann der Titel. Rechts:

- der Stern **Ajouter aux favoris** / **Retirer des favoris** (*Zu Favoriten hinzufügen* / *Aus
  Favoriten entfernen*);
- **Modifier** (*Bearbeiten*);
- das Menü **⋯** („Autres actions“, *Weitere Aktionen*): **Déplacer…** (*Verschieben …*; wenn
  das Schließfach Ordner hat), **Historique** (*Verlauf*), **Mettre à la corbeille** (*In den
  Papierkorb verschieben*).

Unter dem Titel stehen die häufigsten Aktionen des Typs: **Copier le mot de passe** (*Passwort
kopieren*), **Copier l'identifiant** (*Benutzernamen kopieren*), **Copier le code TOTP**
(*TOTP-Code kopieren*), **Copier le contenu** (*Inhalt kopieren*; Notiz) oder **Copier la clé
publique** (*Öffentlichen Schlüssel kopieren*; SSH-Schlüssel), sowie **Saisir dans une
application…** (*In eine Anwendung eingeben …*), wenn das System es erlaubt (siehe
[Automatisches Ausfüllen](saisie-automatique.md)).

### Ein Feld anzeigen { #reveler-un-champ }

Ein geheimes Feld zeigt Punkte und den Zustand „Scellé“ (*Versiegelt*). Die Schaltfläche mit dem
Auge („Révéler : mot de passe“, *Anzeigen: Passwort*) entsiegelt es: Der Zustand wechselt zu
„Descellé“ (*Entsiegelt*), und ein Countdown „Masqué dans 15 s“ (*Ausgeblendet in 15 s*)
erscheint. Am Ende der Frist wird das Feld von selbst ausgeblendet; die Frist lässt sich unter
**Réglages › Général › Affichage** (*Einstellungen › Allgemein › Anzeige*) einstellen (5, 10, 15
oder 30 Sekunden). Dieselbe Schaltfläche („Masquer : mot de passe“, *Ausblenden: Passwort*)
blendet es sofort wieder aus.

![Detailansicht eines entsiegelten Passworts mit dem Countdown „Masqué dans 15 s“](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht eines entsiegelten Passworts mit dem Countdown „Masqué dans 15 s“](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Kopieren und die Zwischenablage { #copier-et-le-presse-papiers }

Jedes Feld hat seine eigene Kopierschaltfläche („Copier : mot de passe“, *Kopieren: Passwort*).
Die Anwendung meldet zum Beispiel: „Mot de passe copié. Le presse-papiers sera effacé dans 30 s.“
(*Passwort kopiert. Die Zwischenablage wird in 30 s geleert.*).

- Der Wert gelangt vom Kern in die Zwischenablage, ohne die Seite der Anwendung zu durchlaufen.
- Er wird so markiert, dass er nicht in den Zwischenablageverlauf und nicht in dessen
  Cloud-Synchronisierung gelangt (Windows) bzw. als verborgener Inhalt gilt (macOS).
- Er wird nach Ablauf der Frist gelöscht, **aber nur, wenn** die Zwischenablage ihn noch enthält:
  Was Sie in der Zwischenzeit kopiert haben, bleibt unberührt. Er wird auch beim Sperren und
  beim Beenden von Hirzla gelöscht.

Die Frist stellen Sie unter **Réglages › Sécurité › Coffre** (*Einstellungen › Sicherheit ›
Tresor*) ein: 10, 20, 30, 60, 120 oder 300 Sekunden, standardmäßig 30.

## Geheimnis bearbeiten { #modifier-un-secret }

Klicken Sie auf **Modifier**. Das Formular „Modifier le secret“ (*Geheimnis bearbeiten*)
übernimmt Titel, Benutzername, Adressen und Schlagwörter. Versiegelte Werte (Passwort, TOTP,
Notizen) werden nicht erneut angezeigt:

- Lassen Sie das Feld leer, um den aktuellen Wert zu behalten;
- geben Sie einen neuen Wert ein, um ihn zu ersetzen;
- aktivieren Sie **Effacer le mot de passe actuel** (*Aktuelles Passwort löschen*), **Retirer le
  TOTP actuel** (*Aktuelles TOTP entfernen*) oder **Effacer les notes actuelles** (*Aktuelle
  Notizen löschen*), um ihn zu entfernen.

SSH-Schlüssel und Passkey lassen sich nicht bearbeiten: Die Schaltfläche **Modifier** erscheint
nicht.

## Geheimnis wiederfinden { #retrouver-un-secret }

### Liste und Filter { #liste-et-filtres }

**Tous les secrets** (*Alle Geheimnisse*) listet die aktiven Geheimnisse des Tresors auf. Über
der Liste filtern Schaltflächen nach Typ: **Tout** (*Alle*), **Mots de passe** (*Passwörter*,
einschließlich TOTP-Codes), **Clés SSH** (*SSH-Schlüssel*), **Connexions** (*Verbindungen*),
**Notes** (*Notizen*). Passkeys erscheinen nur unter **Tout**.

Mit der Tastatur: ++arrow-up++ und ++arrow-down++ blättern durch die Liste, ++home++ und ++end++
springen zum ersten und letzten Eintrag, ++enter++ wechselt zur Detailansicht.

### Suche { #recherche }

Tippen Sie in „Filtrer la liste“ (*Liste filtern*) oben im Fenster oder drücken Sie ++ctrl+f++.
Der Kern durchsucht Titel, Benutzername, Adressen und Schlagwörter im gesamten Tresor,
einschließlich der lesbaren geteilten Schließfächer. Der Inhalt von Notizen und Passwörtern wird
nicht durchsucht.

++escape++ leert die Suche; ++arrow-down++ wechselt zur Liste. Wenn Sie in einer anderen Ansicht
tippen, erscheint die gefilterte Liste.

![Suche „routeur“: ein einziges Geheimnis gefunden, seine Detailansicht rechts](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Suche „routeur“: ein einziges Geheimnis gefunden, seine Detailansicht rechts](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Palette Strg+K { #palette-ctrlk }

Die Palette „Rechercher un secret ou une action“ (*Geheimnis oder Aktion suchen*) führt direkt zu
einem Geheimnis oder einem Befehl:

1. Drücken Sie ++ctrl+k++ (++cmd+k++ unter macOS) oder klicken Sie in der Suchleiste auf die
   Taste **Ctrl K**.
2. Tippen Sie einige Buchstaben. Die Ergebnisse sind gruppiert: „Favoris“ (*Favoriten*; vor jeder
   Eingabe), „Secrets“ (*Geheimnisse*), die Geheimnisse der **anderen entsperrten Tresore**
   („Coffre « alias »“, *Tresor „Alias“*), dann „Actions“ (*Aktionen*).
3. ++enter++ öffnet das Geheimnis; ++ctrl+enter++ kopiert sein Passwort; ++arrow-up++ und
   ++arrow-down++ wählen aus; ++escape++ schließt.

Wählen Sie ein Geheimnis aus einem anderen Tresor, wechselt die Anwendung zur Registerkarte
dieses Tresors. Angebotene Aktionen: „Nouveau secret“ (*Neues Geheimnis*), „Accueil“
(*Startseite*), „Importer des secrets“ (*Geheimnisse importieren*), „Générateur de mots de passe“
(*Passwort-Generator*), „Serveur“ (*Server*), „Réglages“ (*Einstellungen*), „Verrouiller le
coffre“ (*Tresor sperren*).

![Palette Strg+K geöffnet mit der Eingabe „ma“ und der Liste der Geheimnisse](/assets/captures/palette-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Palette Strg+K geöffnet mit der Eingabe „ma“ und der Liste der Geheimnisse](/assets/captures/palette-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Favoriten { #favoris }

Klicken Sie auf den Stern in der Detailansicht oder aktivieren Sie **Favori** im Formular. Die
Favoriten sind unter **Favoris** (*Favoriten*) links, auf der Startseite und oben in der Palette
versammelt.

## Verlauf und Wiederherstellen { #historique-et-restauration }

Jede Änderung bewahrt die vorherige Version auf.

1. Öffnen Sie in der Detailansicht das Menü **⋯** und dann **Historique**.
2. Der Dialog „Historique de « … »“ (*Verlauf von „…“*) listet die Versionen auf, die neueste
   zuerst, mit Datum und geänderten Feldern („Modifié : mot de passe“, *Geändert: Passwort*).
3. Für jede Version geben **Révéler** (*Anzeigen*) und **Copier** (*Kopieren*) Zugriff auf ihre
   alten Werte.
4. **Rétablir cette version** (*Diese Version wiederherstellen*) macht sie nach einer Bestätigung
   zum aktuellen Stand des Geheimnisses.

Das Wiederherstellen einer Version erzeugt eine neue Version: Nichts wird gelöscht, und die
vorherige Version bleibt im Verlauf.

![Dialog Historique eines Geheimnisses mit seinen Versionen und der Schaltfläche Rétablir cette version](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog Historique eines Geheimnisses mit seinen Versionen und der Schaltfläche Rétablir cette version](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Papierkorb { #corbeille }

- **Mettre à la corbeille**: Menü **⋯** der Detailansicht. Das Geheimnis verschwindet aus der
  Liste und kommt in den **Corbeille** (*Papierkorb*) links.
- **Restaurer** (*Wiederherstellen*): Öffnen Sie das Geheimnis im Papierkorb und klicken Sie auf
  **Restaurer**. Es kehrt in die Liste zurück.
- **Supprimer définitivement** (*Endgültig löschen*): im Papierkorb, Menü **⋯**. Diese Aktion
  lässt sich nicht rückgängig machen.

Wird ein Ordner gelöscht, kommen auch die darin enthaltenen Geheimnisse in den Papierkorb. Der
Papierkorb leert sich nicht von selbst.

![Papierkorb mit einem Geheimnis und seiner Schaltfläche Restaurer](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Papierkorb mit einem Geheimnis und seiner Schaltfläche Restaurer](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Dateianhänge { #fichiers-joints }

Ein KeePass-Import (KDBX) oder der Import eines Schließfach-Exports übernimmt die Anhänge: Sie
werden versiegelt im Tresor aufbewahrt, zusammen mit dem Geheimnis, zu dem sie gehören, und der
Importbericht zählt sie. Ein Schließfach-Export nimmt sie ebenfalls mit.

!!! warning "Einschränkung"
    Anwendung und Befehlszeile bieten keine Oberfläche für Dateianhänge: In Version 2.2.0 lassen
    sie sich weder hinzufügen noch anzeigen noch auf der Festplatte speichern. Ein Geheimnis vom
    Typ „Fichier“ (*Datei*) zeigt „Ce type de secret s'affichera dans une prochaine version de
    l'application.“ (*Diese Art von Geheimnis wird in einer künftigen Version der Anwendung
    angezeigt.*).

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla ls banque                     # Liste, mit Suche
hirzla get "Messagerie Proton"       # kopiert das Passwort (Löschen nach Ablauf der Frist)
hirzla set "Wi-Fi maison" --generer  # erstellt oder ändert, mit erzeugtem Wert
hirzla history "Messagerie Proton"   # Versionen
hirzla restore "Messagerie Proton" --version 2
hirzla rm "Ancien forum"             # Papierkorb; --purger zum endgültigen Löschen
```

Siehe [Geheimnisse, TOTP, Verbindungen, Generator](../cli/secrets.md).
