---
title: Geheimnisse verwalten
description: "Passwörter in Hirzla erstellen, kopieren, anzeigen, ordnen und wiederfinden: Arten von Geheimnissen, Suche, Aktionen mit Strg+K, Verlauf, Papierkorb."
---

# Geheimnisse verwalten

Ein Geheimnis ist ein Eintrag im Tresor: Passwort, Notiz, TOTP-Code, Verbindung, SSH-Schlüssel,
Passkey, Profil. Es bleibt **versiegelt** (verschlüsselt), solange Sie es nicht anzeigen oder
kopieren, und jede Änderung bewahrt die vorherige Version auf. Diese Seite beschreibt die
Desktop-Anwendung in Version 2.6.1.

![Persönliches Schließfach: Seitenleiste, Ordner und Geheimnisse in der Mitte, Detailansicht eines Passworts rechts](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Persönliches Schließfach: Seitenleiste, Ordner und Geheimnisse in der Mitte, Detailansicht eines Passworts rechts](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Arten von Geheimnissen { #les-types-de-secrets }

| Typ | Inhalt | In der Anwendung erstellen | Bearbeiten |
| --- | --- | --- | --- |
| Passwort | Benutzername, Passwort, optional TOTP, Webadressen, Notizen | Ja | Ja |
| Notiz | Ein versiegelter Text | Ja | Ja |
| TOTP-Code | Nur ein Code für die Zwei-Faktor-Authentifizierung. Siehe [TOTP-Codes](totp.md) | Ja | Ja |
| SSH-Verbindung, RDP-Verbindung | Host, Port, Benutzername, Passwort, Sprunghost. Siehe [SSH und RDP](connexions.md) | Ja | Ja |
| SSH-Schlüssel | Ein privater OpenSSH-Schlüssel, sein öffentlicher Schlüssel und seine Passphrase | Ja, aus einer Datei | Nein |
| Passkey | Ein von der Erweiterung erstellter Passkey. Siehe [Passkeys](cles-d-acces.md) | Nein, nur über die Erweiterung | Nein |

Jedes Geheimnis lässt sich in seiner Detailansicht als **Favorit** markieren. **Schlagwörter**
geben Sie im Formular zum Erstellen oder Bearbeiten ein.

## Geheimnis erstellen { #creer-un-secret }

Klicken Sie oben rechts auf **Hinzufügen** und wählen Sie:

| Auswahl | Was erstellt wird |
| --- | --- |
| Passwort (++ctrl+n++) | Ein Passwort. Auch eine Notiz oder ein einzelner TOTP-Code entsteht auf diesem Weg. |
| SSH, SFTP oder RDP | Eine Verbindung. Siehe [SSH und RDP](connexions.md). |
| SSH-Schlüssel | Ein SSH-Schlüssel aus seiner Datei. |
| Profil | Die Kontaktdaten einer Person. Siehe [Profile](#profils). |
| Geteiltes Schließfach | Ein geteiltes Schließfach, wenn der Tresor mit einem Server verbunden ist. Siehe [Schließfächer und Ordner](casiers-et-dossiers.md). |
| Importieren (++alt+i++) | Die Geheimnisse einer Datei. Siehe [Importieren](importer.md). |

![Geöffnetes Menü Hinzufügen: Passwort, Verbindung, SSH-Schlüssel, Profil, Importieren](/assets/captures/ajouter-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Geöffnetes Menü Hinzufügen: Passwort, Verbindung, SSH-Schlüssel, Profil, Importieren](/assets/captures/ajouter-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Für ein Passwort genügt das Wesentliche: Titel, Benutzername, Passwort und Webadressen. Hirzla
schlägt ein bereits erzeugtes Passwort vor („Für Sie erzeugt. Tippen Sie Ihr eigenes, um es zu
ersetzen.“). Der Link **Notiz, SSH-Schlüssel, Verbindung hinzufügen…** zeigt die Auswahl der Art
und die übrigen Felder. Schließen Sie mit **Speichern** ab.

![Formular Neues Geheimnis: Titel, Benutzername, erzeugtes Passwort und Webadressen](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Formular Neues Geheimnis: Titel, Benutzername, erzeugtes Passwort und Webadressen](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Die Felder eines **Passworts**:

| Feld | Zweck |
| --- | --- |
| Titel | Pflichtfeld. Das ist der in der Liste angezeigte Name. Eine hier eingefügte Webadresse füllt auch die Adressen aus. |
| Schließfach | Erscheint nur, wenn Sie in mehrere Schließfächer schreiben dürfen. |
| Benutzername | Der Benutzername oder die E-Mail-Adresse des Kontos. |
| Passwort | **Anzeigen** zeigt die Eingabe; **Generieren** öffnet den Generator unter dem Feld. |
| Webadressen (eine pro Zeile) | Die Websites, auf denen die Erweiterung diesen Benutzernamen vorschlägt. |
| Zwei-Faktor-Authentifizierung (TOTP) | Die Adresse `otpauth://totp/…` oder der Base32-Schlüssel, den die Website angibt. |
| Schlagwörter (durch Kommas getrennt) | Wörter, um das Geheimnis einzuordnen und wiederzufinden. |
| Notizen | Freier Text, versiegelt wie das Passwort. |
| Favorit | Fügt das Geheimnis den Favoriten hinzu. |

**Generieren** schlägt einen Wert vor, der nach einem Profil erzeugt wird („Standard“,
„Langfristig, 256 Bit“ …), zusammen mit seiner Entropie: **Anderer Wert** erzeugt einen neuen,
**Verwenden** setzt ihn in das Feld ein. Siehe [Generator](generateur.md).

### Mehrere Benutzernamen für ein Konto { #plusieurs-identifiants }

Manche Websites akzeptieren eine E-Mail-Adresse, eine Telefonnummer oder eine Kundennummer mit
demselben Passwort. Klicken Sie unter **Benutzername** auf **Benutzernamen hinzufügen**: Jeder kann
eine Bezeichnung tragen, und der Pfeil **Als Hauptname verwenden** tauscht ihn mit dem ersten. Ein
Geheimnis
behält acht zusätzlich zum Hauptnamen.

Der Eintrag zeigt alle mit ihrer Schaltfläche **Kopieren**, und die Suche findet sie.

!!! warning "Aktualisieren Sie zuerst alle Geräte"
    Ein Gerät mit einer älteren Version von Hirzla sieht die Änderungen an einem Geheimnis mit
    mehreren Benutzernamen, Passwort inbegriffen, erst nach der Aktualisierung wieder. Eine ältere
    Version kann auch die Tresordatei, in der Sie es angelegt haben, nicht öffnen.

Ein Geheimnis, das erstellt wird, während ein Ordner angezeigt wird, landet in diesem Ordner.
Andernfalls kommt es in die oberste Ebene des persönlichen Schließfachs (oder des gewählten
Schließfachs).

### Profile { #profils }

Ein Profil bewahrt die Kontaktdaten einer Person auf: Vorname, Nachname, E-Mail, Telefon, Adresse
und bei Bedarf Anrede, weitere Vornamen, Geburtsdatum, Firma und Region. **Hinzufügen › Profil**
legt eines an; außer dem Titel ist alles freiwillig.

In der Detailansicht hat jede Zeile ihre Schaltfläche **Kopieren**, und **Postanschrift kopieren**
kopiert Straße, Postleitzahl und Ort auf einmal. Auf Android wird ein Profil angezeigt und kopiert;
erstellt und bearbeitet wird es am Computer. Hirzla füllt Anmeldeformulare noch nicht mit einem
Profil aus.

!!! warning "Aktualisieren Sie zuerst alle Ihre Geräte"
    Eine ältere Version von Hirzla kann die Datei eines Tresors, in dem Sie ein Profil erstellt
    haben, nicht öffnen.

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

Wählen Sie ein Geheimnis in der Liste: Seine Detailansicht erscheint rechts. Unter dem Titel steht
der anklickbare Speicherort des Geheimnisses, dann folgen die Schaltflächen:

- Die Hauptschaltfläche kopiert das, was Sie brauchen: **Passwort kopieren** bei einem Passwort,
  **TOTP-Code kopieren**, **Inhalt kopieren** bei einer Notiz, **Öffentlichen Schlüssel kopieren**
  bei einem SSH-Schlüssel. Hat ein Passwort auch einen TOTP-Code, bietet die Schaltfläche diesen
  Code direkt nach dem Kopieren des Passworts an;
- **Website öffnen** öffnet die erste Adresse des Geheimnisses im Browser des Systems;
- **Bearbeiten**;
- **Mehr** öffnet das Menü der übrigen Aktionen: ein anderes Feld kopieren, **Zu Favoriten
  hinzufügen**, **Verschieben…**, **Versionsverlauf**, **In eine Anwendung eingeben…**, wenn das
  System es erlaubt (siehe [Auto-Type](saisie-automatique.md)), **In den Papierkorb verschieben**.
  Ein Rechtsklick auf das Geheimnis in der Liste öffnet dasselbe Menü.

![Menü Mehr einer Detailansicht mit jeder Aktion und ihrer Tastenkombination](/assets/captures/menu-de-la-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menü Mehr einer Detailansicht mit jeder Aktion und ihrer Tastenkombination](/assets/captures/menu-de-la-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Ein Feld anzeigen { #reveler-un-champ }

Ein geheimes Feld zeigt Punkte und den Zustand „Versiegelt“. Klicken Sie auf **Anzeigen**: Der
Zustand wechselt zu „Entsiegelt“, und ein Countdown „Ausgeblendet in 15 s“ erscheint. Am Ende der
Frist wird das Feld von selbst ausgeblendet; die Frist lässt sich unter **Einstellungen ›
Allgemein** einstellen (5, 10, 15 oder 30 Sekunden). **Ausblenden** blendet es sofort wieder aus.

![Detailansicht eines entsiegelten Passworts mit dem Countdown „Ausgeblendet in 15 s“](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Detailansicht eines entsiegelten Passworts mit dem Countdown „Ausgeblendet in 15 s“](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Kopieren und die Zwischenablage { #copier-et-le-presse-papiers }

Jede Zeile der Detailansicht hat ihre eigene Schaltfläche **Kopieren**. Ein Doppelklick auf ein
Geheimnis in der Liste oder ++enter++ bewirkt dasselbe wie die Hauptschaltfläche.

- Der Wert gelangt vom Kern in die Zwischenablage, ohne die Seite der Anwendung zu durchlaufen.
- Er wird so markiert, dass er nicht in den Zwischenablageverlauf und nicht in dessen
  Cloud-Synchronisierung gelangt (Windows) bzw. als verborgener Inhalt gilt (macOS).
- Er wird nach Ablauf der Frist gelöscht, **aber nur, wenn** die Zwischenablage ihn noch enthält:
  Was Sie in der Zwischenzeit kopiert haben, bleibt unberührt. Er wird auch beim Sperren und beim
  Beenden von Hirzla gelöscht.

Die Frist stellen Sie unter **Einstellungen › Sicherheit** ein: 10, 15, 20 oder 30 Sekunden, 1, 2
oder 5 Minuten, standardmäßig 30 Sekunden.

## Geheimnis bearbeiten { #modifier-un-secret }

Klicken Sie auf **Bearbeiten**. Das Formular „Geheimnis bearbeiten“
übernimmt Titel, Benutzername, Adressen und Schlagwörter. Versiegelte Werte (Passwort, TOTP,
Notizen) werden nicht erneut angezeigt:

- Lassen Sie das Feld leer, um den aktuellen Wert zu behalten;
- geben Sie einen neuen Wert ein, um ihn zu ersetzen;
- aktivieren Sie **Aktuelles Passwort löschen**, **Aktuelles TOTP entfernen** oder **Aktuelle
  Notizen löschen**, um ihn zu entfernen.

SSH-Schlüssel und Passkey lassen sich nicht bearbeiten: Die Schaltfläche **Bearbeiten** erscheint
nicht.

## Geheimnis wiederfinden { #retrouver-un-secret }

### Suche { #recherche }

Tippen Sie einfach: Wo immer Sie in der Liste sind, der Text landet in der Suche oben im Fenster.
Auch ++ctrl+f++ setzt den Cursor dorthin. Der Kern durchsucht Titel, Benutzername, Adressen und
Schlagwörter im gesamten Tresor, einschließlich der lesbaren geteilten Schließfächer. Der Inhalt
von Notizen und Passwörtern wird nicht durchsucht.

Auch Schließfächer und Ordner mit passendem Namen erscheinen, ebenso die Geheimnisse der anderen
entsperrten Tresore. Im Papierkorb erfasst die Suche nur den Papierkorb. ++escape++ leert sie.

![Suche „routeur“: ein einziges Geheimnis gefunden, seine Detailansicht rechts](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Suche „routeur“: ein einziges Geheimnis gefunden, seine Detailansicht rechts](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Liste und Filter { #liste-et-filtres }

**Alle Geheimnisse** listet die aktiven Geheimnisse des Tresors auf. Ein Schließfach zeigt zuerst
seine Ordner, dann die Geheimnisse, die direkt an dieser Stelle liegen. Das Menü „Alle Typen“ über
der Liste beschränkt sie auf eine Art.

++arrow-up++ und ++arrow-down++ bewegen sich durch die Liste, ++arrow-right++ öffnet einen Ordner,
++arrow-left++ verlässt ihn.

### Favoriten { #favoris }

**Zu Favoriten hinzufügen** im Menü **Mehr** (++ctrl+d++) markiert das Geheimnis mit einem Stern.
Die Favoriten sind in der Seitenleiste unter **Favoriten** versammelt.

### Alle Aktionen: Strg+K { #toutes-les-actions-ctrlk }

++ctrl+k++ zeigt alles, was mit dem gewählten Geheimnis oder Ordner möglich ist, mit den
Tastenkombinationen, danach die allgemeinen Aktionen. Tippen Sie, um zu filtern, und drücken Sie
++enter++, um eine Aktion auszuführen. **Tastenkürzel zuweisen…** gibt diesem Geheimnis oder Ordner
eine eigene Tastenkombination. Siehe [Tastenkombinationen](raccourcis.md).

## Geheimnis verschieben { #deplacer-un-secret }

1. Wählen Sie im Menü **Mehr** den Eintrag **Verschieben…** (++ctrl+shift+m++).
2. Suchen Sie ein Schließfach oder einen Ordner nach Namen oder wählen Sie es in der Liste. **Neuer
   Ordner** erstellt einen, ohne das Fenster zu verlassen.
3. Prüfen Sie das angezeigte Ziel und klicken Sie auf **Verschieben**.

Ändert das Ziel, wer das Geheimnis lesen kann, nennt das Fenster die Personen, die Zugriff erhalten
oder verlieren, und die Schaltfläche heißt **Teilen und verschieben**, wenn andere Personen Zugriff
erhalten. Ein Geheimnis mit Dateianhang kann das Schließfach nicht wechseln. Siehe [Schließfächer
und Ordner](casiers-et-dossiers.md).

![Fenster Verschieben: Suche „infra“, gefundener Ordner und angezeigtes Ziel](/assets/captures/deplacer-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Fenster Verschieben: Suche „infra“, gefundener Ordner und angezeigtes Ziel](/assets/captures/deplacer-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Um mehrere Geheimnisse zu bearbeiten, öffnen Sie ein Schließfach, klicken Sie auf **Auswählen**,
haken Sie sie an und wählen Sie **Verschieben…** oder **In den Papierkorb verschieben**.
**Beenden** verlässt diesen Modus.

## Verlauf und Wiederherstellen { #historique-et-restauration }

Jede Änderung bewahrt die vorherige Version auf.

1. Wählen Sie im Menü **Mehr** den Eintrag **Versionsverlauf** (++ctrl+shift+h++).
2. Die Seite listet links die Versionen mit Datum auf, die neueste zuerst. Wählen Sie eine: Ihre
   geänderten Felder sind gekennzeichnet.
3. Zeigen oder kopieren Sie die alten Werte mit den Schaltflächen der einzelnen Felder.
4. **Diese Version wiederherstellen** macht sie nach einer Bestätigung zum aktuellen Stand des
   Geheimnisses.

Das Wiederherstellen erzeugt eine neue Version: Nichts wird gelöscht, und die vorherige Version
bleibt im Verlauf.

![Seite Verlauf eines Geheimnisses: Versionen links, gewählte Version rechts und Schaltfläche Diese Version wiederherstellen](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Seite Verlauf eines Geheimnisses: Versionen links, gewählte Version rechts und Schaltfläche Diese Version wiederherstellen](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Papierkorb { #corbeille }

- **In den Papierkorb verschieben**: letzter Eintrag im Menü **Mehr** oder ++ctrl+backspace++. Das
  Geheimnis verschwindet aus der Liste. **Rückgängig** in der angezeigten Meldung oder ++ctrl+z++
  legt es zurück.
- **In den Tresor zurücklegen**: Öffnen Sie **Papierkorb** in der Seitenleiste, wählen Sie das
  Geheimnis und klicken Sie auf diese Schaltfläche.
- **Endgültig löschen**: im Papierkorb, Menü **Mehr**. Diese Aktion lässt sich nicht rückgängig
  machen.

Wird ein Ordner gelöscht, kommen auch die darin enthaltenen Geheimnisse in den Papierkorb. Der
Papierkorb leert sich nicht von selbst.

![Papierkorb mit einem Geheimnis und seiner Schaltfläche In den Tresor zurücklegen](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Papierkorb mit einem Geheimnis und seiner Schaltfläche In den Tresor zurücklegen](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Dateianhänge { #fichiers-joints }

Ein KeePass-Import (KDBX) oder der Import eines Schließfach-Exports übernimmt die Anhänge: Sie
werden versiegelt im Tresor aufbewahrt, zusammen mit dem Geheimnis, zu dem sie gehören, und der
Importbericht zählt sie. Ein Schließfach-Export nimmt sie ebenfalls mit.

!!! warning "Einschränkung"
    Anwendung und Befehlszeile bieten keine Oberfläche für Dateianhänge: In Version 2.6.1 lassen
    sie sich weder hinzufügen noch anzeigen noch auf der Festplatte speichern. Ein Geheimnis vom
    Typ „Datei“ zeigt „Diese Art von Geheimnis wird in einer künftigen Version der Anwendung
    angezeigt.“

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
