---
title: Hirzla aktualisieren
description: "Den Passwort-Manager Hirzla ohne Internet aktualisieren: neues Installationsprogramm, brew upgrade, erst Server, dann Rechner, signiertes Offline-Paket."
---

# Hirzla aktualisieren

Standardmäßig sucht Hirzla nicht online nach Aktualisierungen und weist Sie nicht auf eine
neue Version hin. Um einen Rechner zu aktualisieren, installieren Sie die Datei der neuen Version
über die alte oder führen unter macOS `brew upgrade` aus. Unter Windows und macOS können Sie
auch die [Aktualisierung aus der Anwendung](#mise-a-jour-depuis-une-source-configuree)
aktivieren. Ihr Tresor bleibt erhalten.

Neue Versionen werden auf der [Release-Seite](https://github.com/Phdhebde/Hirzla/releases) des
Repositorys angekündigt. Lesen Sie die Versionshinweise: Sie geben an, ob zuerst der Server
aktualisiert werden muss.

## Einen Rechner aktualisieren { #mettre-a-jour-un-poste }

1. Laden Sie die Datei der neuen Version herunter und überprüfen Sie sie
   ([Herunterladen](index.md#verifier-le-fichier-telecharge)).
2. Sperren Sie den Tresor und beenden Sie Hirzla (Menü im Infobereich › **Quitter**
   (*Beenden*)).
3. Installieren Sie die neue Version:

    | System | Befehl oder Handgriff |
    | --- | --- |
    | Windows | Doppelklicken Sie auf das neue MSI (dieselbe SmartScreen-Warnung wie bei der Installation) |
    | macOS, Paket | Öffnen Sie das neue `.pkg` (dasselbe Gatekeeper-Vorgehen wie bei der Installation) |
    | macOS, Homebrew | `brew upgrade --cask hirzla` |
    | Debian, Ubuntu | `sudo apt install ./Hirzla_<version>_amd64.deb` |
    | Fedora und rpm-Distributionen | `sudo dnf install ./Hirzla-<version>-1.x86_64.rpm` |
    | Archiv der Kommandozeile | Ersetzen Sie die vier Dateien gemeinsam, im selben Ordner |

4. Starten Sie Hirzla erneut.

Unter macOS beendet das Paket selbst den Kern, die Anwendung und den nativen Host der alten
Version, bevor es sie ersetzt (seit 1.1.2).

### Alle ausführbaren Dateien eines Rechners gehören zusammen { #tous-les-executables-dun-poste-vont-ensemble }

Die Anwendung, die Kommandozeile, der native Host und der Kern eines Rechners müssen **dieselbe
Version** haben: Sie werden im selben Installationsprogramm ausgeliefert, und der Kern
akzeptiert nur die ausführbaren Dateien aus seinem Manifest. Aktualisieren Sie auch die
Browsererweiterung mit der ZIP-Datei derselben Version
([Erweiterung](extension.md#mettre-a-jour-lextension)).

Wenn die Anwendung oder `hirzla` direkt nach einem Update „Zugriff verweigert: Dieses Programm darf nicht mit dem Kern kommunizieren“ anzeigt, läuft noch der Kern der alten Version. Melden Sie sich ab oder
starten Sie den Rechner neu.

!!! warning "Einschränkung"
    Die Installationsprogramme (MSI, `.pkg`, deb, rpm) verhindern nicht die Installation einer
    älteren Version. Der Kern prüft nur, dass die ausführbaren Dateien zu seiner eigenen Version
    gehören.

!!! danger "2.6.0: Aktualisieren Sie alle Ihre Geräte"
    Das Tresorformat wechselt zu **Version 7**, sobald ein Geheimnis den ersten zusätzlichen
    Benutzernamen erhält oder das erste Profil angelegt wird. Dieser Wechsel ist **unumkehrbar**:
    Version 2.5.0 oder älter öffnet diesen Tresor nicht mehr. In einem synchronisierten Schließfach
    erhält sie die Änderungen an diesen Geheimnissen nicht mehr, auch nicht das Passwort. Ohne
    beides ändert sich nichts.

    Erstellen Sie eine Sicherung und aktualisieren Sie dann Rechner, Telefon und Erweiterung, bevor
    Sie diese Funktionen nutzen.

!!! danger "2.5.0: Aktualisieren Sie alle Arbeitsplätze eines geteilten Schließfachs"
    Das Tresorformat wechselt mit der ersten importierten angehängten Datei zu **Version 6** und mit
    der ersten für ein Geheimnis gespeicherten Anwendung zu Version 5 (Android-App, nicht Teil der
    veröffentlichten Dateien). Dieser Wechsel ist **unumkehrbar**: Version 2.3.0 oder älter öffnet
    diesen Tresor nicht mehr. Ein Tresor ohne beides behält seine Version.

    In einem geteilten Schließfach sieht ein älterer Arbeitsplatz die Änderungen an einem Geheimnis
    mit einer solchen angehängten Datei oder Anwendung nicht. Aktualisieren Sie alle Arbeitsplätze,
    bevor Sie dort angehängte Dateien importieren.

## Server-Modus: in welcher Reihenfolge? { #mode-serveur-dans-quel-ordre }

1. **Zuerst der Server**, wenn die Versionshinweise es verlangen. Das war bei 2.1.0 der Fall
   (ohne aktuellen Server löscht ein widerrufenes Gerät nichts) und bei 2.2.0
   (Ressourcengrenzen des Servers). Sichern Sie für 2.3.0 das Datenverzeichnis des Servers,
   bevor Sie ihn aktualisieren: Es kann ohne Rückweg auf Version 6 wechseln. Aktualisieren Sie
   `hirzla-audit-verify` zusammen mit `hirzlad`. Siehe [Den Server aktualisieren](../administrer/mise-a-jour.md).
2. **Danach die Rechner**, jeder in seinem eigenen Tempo. Bevor Sie Regel 11 (Schlüssel
   `source_maj`) in eine Organisationsrichtlinie aufnehmen, aktualisieren Sie alle Rechner: Ein
   Rechner mit 2.2.0 oder älter weigert sich, einen Tresor zu öffnen, dessen Richtlinie diese
   Regel enthält.

Das Synchronisierungsprotokoll bleibt von 1.0.0 bis 2.3.0 in Version 1 (2.3.0 fügt nur
kompatible Erweiterungen hinzu): Ein Rechner und ein
Server unterschiedlicher Versionen synchronisieren weiterhin. In einem geteilten Schließfach, das
Ordner verwendet, müssen alle Rechner mindestens 1.1.0 haben.

## Offline-Update per signiertem Paket { #mise-a-jour-hors-ligne-par-paquet-signe }

Die Kommandozeile kann ein Offline-Updatepaket (`.hirzla-maj`) anwenden, das mit dem
Herausgeberschlüssel von Hirzla signiert ist und zum Beispiel auf einem USB-Stick transportiert
wird (ADR 0043).

!!! warning "Einschränkung"
    Bisher wurde kein `.hirzla-maj`-Paket veröffentlicht: Keine veröffentlichte Version enthält
    eines. Verwenden Sie die oben genannten Installationsprogramme.

Zur Erinnerung, falls Ihnen ein solches Paket übergeben wird:

1. Beenden Sie die Anwendung und den Kern: `hirzla stop`.
2. Überprüfen Sie das Paket:

    ```sh
    hirzla mise-a-jour verifier FICHIER.hirzla-maj
    ```

3. Wenden Sie es an, mit Schreibrechten auf den Installationsordner (`sudo` unter Linux,
   Administrator-Terminal unter Windows):

    ```sh
    sudo hirzla mise-a-jour appliquer FICHIER.hirzla-maj
    ```

Ein verändertes Paket, eines mit einem anderen Schlüssel signiert, für ein anderes System oder
mit einer Version, die gleich oder älter als die installierte ist, wird abgewiesen, und nichts
wird verändert. Es gibt keine Option, um ein Zurückstufen zu erzwingen. Unter macOS wird das Paket
in `Hirzla.app` abgewiesen: Verwenden Sie das `.pkg`. Mit deb oder rpm bevorzugen Sie das neue
Paket, damit der Paketmanager auf dem aktuellen Stand bleibt. Einzelheiten:
[Offline-Update](../cli/mise-a-jour.md).

## Aktualisierung aus einer konfigurierten Quelle { #mise-a-jour-depuis-une-source-configuree }

Aktivieren Sie unter **Einstellungen › Allgemein › Aktualisierung** das Kästchen **Nach neuen
Versionen suchen**. Die vorgeschlagene Adresse ist die der auf GitHub veröffentlichten Versionen.
Sie können sie durch einen Spiegel Ihrer Organisation ersetzen: eine `https://`-Adresse, die auf
`/` endet.

- Solange das Kästchen nicht aktiviert ist, kontaktiert Hirzla keinen Server.
- Aktiviert liest Hirzla den **Versionshinweis** der Quelle beim Start und danach einmal
  täglich. Es sendet weder eine Kennung des Rechners noch eine Kennung des Tresors.
- Der Hinweis ist mit dem Herausgeberschlüssel von Hirzla signiert, hybrid klassisch und
  Post-Quanten. Ein unsignierter, veränderter, abgelaufener oder älterer Hinweis als ein bereits
  erhaltener wird ignoriert.
- Gibt es eine neuere Version, zeigt **Einstellungen** dies an. **Hirzla … installieren und neu
  starten** lädt das Installationsprogramm herunter, vergleicht Größe und Fingerabdruck mit dem
  signierten Hinweis, sperrt Ihre Tresore und startet dann das Installationsprogramm des Systems:
  `msiexec` unter Windows (mit der üblichen Administratorabfrage), Installer unter macOS.
- Unter Linux meldet die Anwendung die Version: Installieren Sie sie über Ihre Paketverwaltung.

Eine Quelle, die 30 Tage lang nicht antwortet oder deren Hinweis abgelaufen ist, wird als
„stumm“ gemeldet: Prüfen Sie sie, sie kann abgeschaltet oder umgeleitet worden sein.

### Für Administratoren { #pour-un-administrateur }

Die Quelle kann über der Einstellung des Benutzers vorgegeben oder verboten werden:

- **durch die Richtlinie der Organisation**, im Server-Modus: Schlüssel `source_maj` der Datei
  für `hirzla organisation proposer` (`aucune` oder eine Adresse). Aktualisieren Sie zuerst
  alle Rechner: Eine ältere Version kann diese Regel nicht lesen und verweigert das Öffnen des
  Tresors;
- **durch die Datei `mise-a-jour.conf`** des Rechners, eine einzige Zeile
  `source = <Adresse>` oder `source = aucune`:

    | System | Speicherort |
    | --- | --- |
    | Windows | Installationsordner von Hirzla (Program Files) |
    | macOS | `/Library/Application Support/Hirzla/` (Datei von root) |
    | Linux | `/etc/hirzla/` (Datei von root) |

    Eine fehlerhafte Datei gilt als `aucune`.
