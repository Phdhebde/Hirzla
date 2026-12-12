---
title: Hirzla unter Linux installieren
description: "Den Passwort-Manager Hirzla unter Linux x86-64 installieren: deb- oder rpm-Paket, WebKitGTK 4.1, glibc 2.34, Archiv der Kommandozeile."
---

# Hirzla unter Linux installieren

Hirzla lässt sich unter Linux **x86-64** mit einem deb-Paket (Debian, Ubuntu) oder einem
rpm-Paket (Fedora und rpm-Distributionen) installieren. Die ausführbaren Dateien benötigen
**glibc 2.34** oder neuer und **WebKitGTK 4.1**: in der Praxis Ubuntu 22.04, Debian 12 und deren
Nachfolger. Für einen Rechner ohne grafische Oberfläche enthält ein Archiv nur die Kommandozeile.

!!! warning "Einschränkung"
    Es wird kein AppImage veröffentlicht, und es gibt kein Paket für ARM-Prozessoren. Die Pakete
    sind nicht mit GPG signiert und werden nicht über ein Paket-Repository verteilt: Überprüfen
    Sie die heruntergeladene Datei ([Herunterladen](index.md#verifier-le-fichier-telecharge)).

## Abhängigkeiten { #dependances }

Die Pakete deklarieren diese Abhängigkeiten, die der Paketmanager aus den Repositorys der
Distribution (oder ihrem internen Spiegel) installiert:

| deb-Paket | rpm-Bibliothek | Zweck |
| --- | --- | --- |
| `libwebkit2gtk-4.1-0` | `libwebkit2gtk-4.1.so.0` | Darstellungs-Engine der Anwendung |
| `libgtk-3-0` | `libgtk-3.so.0` | Fenster |
| `libayatana-appindicator3-1` | `libayatana-appindicator3.so.1` | Symbol im Infobereich |
| `libudev1` | `libudev.so.1` | FIDO2-Sicherheitsschlüssel über USB |

Unter RHEL und openSUSE wurde die Verfügbarkeit von WebKitGTK 4.1 und `ayatana-appindicator`
nicht überprüft.

## Das Paket installieren { #installer-le-paquet }

=== "Debian, Ubuntu"

    ```sh
    sudo apt install ./Hirzla_2.2.0_amd64.deb
    ```

    Das `./` ist notwendig: Es zeigt `apt` an, dass es sich um eine lokale Datei handelt.

=== "Fedora und rpm-Distributionen"

    ```sh
    sudo dnf install ./Hirzla-2.2.0-1.x86_64.rpm
    ```

    Unter openSUSE: `sudo zypper install ./Hirzla-2.2.0-1.x86_64.rpm`. Das Paket ist nicht mit
    GPG signiert: `rpm -K` meldet nur Prüfsummen, keine Signatur.

Das Paket heißt `hirzla`. Es legt Folgendes ab:

| Element | Speicherort |
| --- | --- |
| Ausführbare Dateien `hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host` | `/usr/bin/` |
| Manifest der ausführbaren Dateien | `/usr/bin/hirzla-clients.manifest` |
| Starter der Anwendung | `/usr/share/applications/Hirzla.desktop` |

Das Paket führt bei der Installation kein Skript aus, registriert den nativen Host der
Erweiterung nicht und installiert keinen Dienst.

Starten Sie **Hirzla** aus dem Anwendungsmenü oder `hirzla-desktop` in einem Terminal. Der
Bildschirm **Bienvenue dans Hirzla** (*Willkommen bei Hirzla*) erscheint: Klicken Sie auf
**Créer mon coffre** (*Meinen Tresor anlegen*) und folgen Sie [Erste Schritte](../utiliser/index.md).

![Bildschirm „Bienvenue dans Hirzla“ beim ersten Start, mit der Schaltfläche „Créer mon coffre“](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Bienvenue dans Hirzla“ beim ersten Start, mit der Schaltfläche „Créer mon coffre“](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Der Tresor wird unter `~/.local/share/hirzla/coffre.hirzla` angelegt (oder unter
`$XDG_DATA_HOME/hirzla/coffre.hirzla`, wenn diese Variable gesetzt ist).

## Archiv der Kommandozeile { #archive-de-la-ligne-de-commande }

Für einen Server, einen Rechner ohne grafische Oberfläche oder eine Distribution ohne passendes
Paket enthält `hirzla-cli-2.2.0-linux-x86_64.tar.gz`:

| Datei | Zweck |
| --- | --- |
| `hirzla` | Die Kommandozeile |
| `hirzla-core` | Der Kern |
| `hirzla-native-host` | Der native Host der Erweiterung |
| `hirzla-clients.manifest` | Das signierte Manifest der ausführbaren Dateien |
| `native-host-manifests/chromium.json`, `firefox.json` | Vorlagen für die Registrierung des nativen Hosts |
| `LICENSE`, `NOTICE` | Lizenz und Hinweise |

1. Entpacken Sie das Archiv in einen Ordner, den nur Sie (oder root) ändern können, zum
   Beispiel:

    ```sh
    sudo mkdir -p /opt/hirzla
    sudo tar -xzf hirzla-cli-2.2.0-linux-x86_64.tar.gz -C /opt/hirzla --strip-components=1
    ```

2. Halten Sie `hirzla`, `hirzla-core`, `hirzla-native-host` und `hirzla-clients.manifest`
   **im selben Ordner**: Der Kern startet nur, wenn sein Manifest neben ihm liegt, und
   akzeptiert nur Clients, die neben ihm liegen.
3. Legen Sie den Tresor an: `/opt/hirzla/hirzla init`. Siehe [Kommandozeile](../cli/index.md).

Das Archiv enthält die Desktop-Anwendung nicht. glibc 2.34 bleibt erforderlich.

## Infobereich { #zone-de-notification }

Das Hirzla-Symbol erscheint im Infobereich, sofern der Desktop einen hat. GNOME hat ohne
Erweiterung (zum Beispiel „AppIndicator“) keinen: In diesem Fall sperrt das Schließen des
Fensters den Tresor und beendet die Anwendung, worauf Hirzla Sie hinweist.

## Den Speicher des Kerns sperren { #verrouiller-la-memoire-du-noyau }

Damit kein Geheimnis in die Auslagerungsdatei geschrieben werden kann, sperrt der Kern seinen
Speicher, wenn das `memlock`-Limit Ihres Kontos es erlaubt. Erhöhen Sie dieses Limit (zum
Beispiel `DefaultLimitMEMLOCK=infinity` in `/etc/systemd/user.conf` oder eine `memlock`-Zeile in
`/etc/security/limits.conf`), melden Sie sich neu an, entsperren Sie dann den Tresor und
prüfen Sie:

```sh
hirzla status
```

Erwartet: „Mémoire verrouillée : appliqué“ (*Speicher gesperrt: angewendet*). Unter Windows und
macOS wird der Speicher des Kerns nicht gesperrt (siehe
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md)).

## FIDO2-Sicherheitsschlüssel { #cle-de-securite-fido2 }

Ein FIDO2-Sicherheitsschlüssel, der die Erweiterung `hmac-secret` unterstützt, kann den Tresor
entsperren (**Réglages › Sécurité › Déverrouillage** (*Einstellungen › Sicherheit ›
Entsperren*)). Je nach Distribution kann der Zugriff auf einen USB-Schlüssel eine udev-Regel der
Distribution oder des Herstellers erfordern. Der TPM-Chip wird nicht verwendet. Siehe
[Sperren und entsperren](../utiliser/deverrouillage.md).

## Automatisches Ausfüllen { #saisie-automatique }

Das automatische Ausfüllen in einer anderen Anwendung funktioniert unter X11. Unter Wayland ohne
erreichbaren X-Server erscheint die Schaltfläche **Saisir dans une application…** (*In eine
Anwendung eingeben…*) nicht.

## Deinstallieren { #desinstaller }

`sudo apt remove hirzla` oder `sudo dnf remove hirzla`. Ihr Tresor wird nicht gelöscht: siehe
[Hirzla deinstallieren](desinstaller.md).
