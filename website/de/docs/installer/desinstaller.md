---
title: Hirzla deinstallieren
description: "Den Passwort-Manager Hirzla unter Windows, macOS und Linux deinstallieren und wissen, was zurückbleibt: Tresor, Einstellungen, nativer Host."
---

# Hirzla deinstallieren

Die Deinstallation von Hirzla entfernt die ausführbaren Dateien, aber **niemals Ihren Tresor**:
Die verschlüsselte Datei bleibt zusammen mit Ihren Einstellungen auf dem Rechner. Diese Seite
erklärt, wie Sie auf jedem System deinstallieren und was danach wo zurückbleibt.

## Vor der Deinstallation { #avant-de-desinstaller }

- **Sie möchten Ihre Geheimnisse behalten?** Sichern Sie die Tresordatei (siehe Tabelle weiter
  unten) und bewahren Sie Ihr Master-Passwort oder Ihr Wiederherstellungskit auf. Diese Datei
  lässt sich mit einer neuen Installation von Hirzla wieder öffnen.
- **Sie möchten den Tresor von diesem Rechner löschen?** Löschen Sie ihn zuerst in der Anwendung,
  **Réglages › Données › Supprimer ce coffre…** (*Einstellungen › Daten › Diesen Tresor
  löschen…*) (oder `hirzla coffres supprimer ALIAS`). Dieses Löschen entfernt auch die
  Hardwareschlüssel seiner Entsperrmethoden (Windows Hello, Touch ID), was das bloße Löschen
  der Datei nicht tut. Siehe [Einen Tresor löschen](../utiliser/supprimer-un-coffre.md).
- **Ihr Tresor ist mit einem Server verbunden?** Das Gerät bleibt beim Server und in den
  geteilten Schließfächern registriert. Widerrufen Sie es von einem Ihrer anderen Geräte aus
  (**Serveur › Vos appareils** (*Server › Ihre Geräte*)), damit die Schließfächer einen neuen
  Schlüssel erhalten. Siehe [Ihre Geräte](../equipe/appareils.md).

!!! warning "Einschränkung"
    Das Löschen eines Tresors überschreibt die Datei nicht: Es garantiert nicht das physische
    Löschen auf einer SSD oder einem Journaling-Dateisystem.

## Deinstallieren { #desinstaller }

=== "Windows"

    1. Beenden Sie Hirzla (Infobereich › **Quitter** (*Beenden*)).
    2. Öffnen Sie **Einstellungen › Apps › Installierte Apps**, wählen Sie **Hirzla** und dann
       **Deinstallieren**.

    Der Ordner `C:\Program Files\Hirzla\` wird entfernt.

=== "macOS"

    Mit Homebrew:

    ```sh
    brew uninstall --cask hirzla
    ```

    Ohne Homebrew wird kein Deinstallationsprogramm mitgeliefert. Entfernen Sie die Anwendung,
    das Manifest und die Paketbelege:

    ```sh
    sudo rm -rf /Applications/Hirzla.app
    sudo rm "/Library/Application Support/Hirzla/hirzla-clients.manifest"
    sudo rmdir "/Library/Application Support/Hirzla"
    sudo pkgutil --forget app.hirzla.desktop.app
    sudo pkgutil --forget app.hirzla.desktop.manifest
    ```

    Wenn Sie einen Link `/usr/local/bin/hirzla` angelegt haben, löschen Sie ihn ebenfalls.

=== "Linux"

    ```sh
    sudo apt remove hirzla      # Debian, Ubuntu
    sudo dnf remove hirzla      # Fedora und rpm-Distributionen
    ```

    Beim Archiv der Kommandozeile löschen Sie den Ordner, in den Sie es entpackt hatten.

## Was auf dem Rechner zurückbleibt { #ce-qui-reste-sur-le-poste }

Diese Dateien gehören Ihrem Konto. Kein Installationsprogramm entfernt sie.

| Element | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Standardtresor | `%APPDATA%\Hirzla\coffre.hirzla` | `~/Library/Application Support/Hirzla/coffre.hirzla` | `~/.local/share/hirzla/coffre.hirzla` |
| Zusätzlich angelegte Tresore (`coffre-….hirzla`) | Derselbe Ordner wie der Standardtresor, sofern kein anderer Speicherort gewählt wurde | Ebenso | Ebenso |
| Begleitdatei des Server-Modus (`….hirzla.serveur`) | Neben jedem mit einem Server verbundenen Tresor | Ebenso | Ebenso |
| Tresorverzeichnis (Datei `coffres`, ohne Geheimnisse) | `%APPDATA%\Hirzla\coffres` | `~/Library/Application Support/Hirzla/coffres` | `~/.config/hirzla/coffres` |
| Einstellungen der Anwendung (`preferences.json`) | `%APPDATA%\app.hirzla.desktop\` | `~/Library/Application Support/app.hirzla.desktop/` | `~/.config/app.hirzla.desktop/` |
| Manifest des nativen Hosts, falls abgelegt | Gewählte Datei und Registrierungsschlüssel `…\NativeMessagingHosts\hirzla.native_host` | Ordner `NativeMessagingHosts` des Browsers | Ordner `NativeMessagingHosts` oder `native-messaging-hosts` des Browsers |

Unter Linux ersetzen `$XDG_DATA_HOME` und `$XDG_CONFIG_HOME` die Ordner `~/.local/share` und
`~/.config`, wenn diese Variablen gesetzt sind. Die Darstellungs-Engine der Anwendung speichert
außerdem eigene Daten (Design, Anzeigedauer eines aufgedeckten Geheimnisses) in einem nach
`app.hirzla.desktop` benannten Ordner, ohne Geheimnisse.

Die Anteile eines Wiederherstellungskits und die Exportdateien von Schließfächern
(`.hirzla-export`) liegen dort, wo Sie sie gespeichert haben.

## Alles löschen { #tout-effacer }

Um nichts zurückzulassen, nach der Deinstallation:

1. Falls noch nicht geschehen, löschen Sie den Tresor in der Anwendung, **bevor** Sie
   deinstallieren (siehe oben), um die Schlüssel von Windows Hello oder Touch ID zu entfernen.
2. Löschen Sie die Ordner aus der Tabelle: `%APPDATA%\Hirzla` und `%APPDATA%\app.hirzla.desktop`
   unter Windows; `~/Library/Application Support/Hirzla` und
   `~/Library/Application Support/app.hirzla.desktop` unter macOS; `~/.local/share/hirzla`,
   `~/.config/hirzla` und `~/.config/app.hirzla.desktop` unter Linux.
3. Entfernen Sie das Manifest des nativen Hosts und unter Windows dessen Registrierungsschlüssel.
4. Entfernen Sie die Erweiterung über die Erweiterungsseite des Browsers.
