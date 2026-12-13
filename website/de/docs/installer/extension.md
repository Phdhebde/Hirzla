---
title: Die Browsererweiterung installieren
description: Die Erweiterung des Passwort-Managers Hirzla in Firefox, Chrome, Edge oder Brave installieren und den nativen Host zum Tresor manuell registrieren.
---

# Die Browsererweiterung installieren

Die Hirzla-Erweiterung füllt Ihre Zugangsdaten aus und bietet Ihre Passkeys in Firefox (128 und
neuer) und in Chromium-Browsern (Chrome, Chromium, Edge, Brave, Version 121 und neuer) an. Sie
ist in keinem Store veröffentlicht: Sie laden sie aus der Datei `hirzla-extension-2.2.0.zip` und
registrieren dann manuell den **nativen Host**, das kleine Programm `hirzla-native-host`, das sie
mit dem Kern verbindet.

Die Installation erfolgt in drei Schritten: Erweiterung laden, nativen Host registrieren,
überprüfen. Hirzla muss bereits auf dem Rechner installiert sein ([Windows](windows.md),
[macOS](macos.md) oder [Linux](linux.md)).

!!! warning "Einschränkung"
    Kein Installationsprogramm (MSI, `.pkg`, deb, rpm) registriert den nativen Host, es gibt kein
    von Mozilla signiertes Firefox-Paket, und die Erweiterung ist weder im Chrome Web Store noch
    auf addons.mozilla.org. In Firefox ist die Erweiterung ein temporäres Add-on, das nach jedem
    Neustart des Browsers neu geladen werden muss.

## 1. Die Erweiterung laden { #1-charger-lextension }

Entpacken Sie `hirzla-extension-2.2.0.zip` in einen Ordner, den Sie behalten (zum Beispiel
`~/hirzla-extension`). Die Datei `manifest.json` liegt im Stammverzeichnis dieses Ordners.

=== "Firefox"

    1. Öffnen Sie `about:debugging` und dann **Dieser Firefox**.
    2. Klicken Sie auf **Temporäres Add-on laden…** und wählen Sie die Datei `manifest.json` aus
       dem Ordner.

    Die Kennung der Erweiterung ist fest: `extension@hirzla.invalid`. Das Add-on verschwindet beim
    Schließen von Firefox: Wiederholen Sie diese beiden Schritte bei jedem Neustart.

=== "Chrome, Chromium, Edge, Brave"

    1. Öffnen Sie `chrome://extensions` (`edge://extensions` in Edge, `brave://extensions` in
       Brave) und aktivieren Sie den **Entwicklermodus**.
    2. Klicken Sie auf **Entpackte Erweiterung laden** (**Entpackt laden** in Edge) und wählen
       Sie den Ordner aus.
    3. Notieren Sie die **ID**, die unter dem Namen der Erweiterung angezeigt wird (32 Buchstaben):
       Sie wird im nächsten Schritt benötigt.

    Die ID hängt vom Speicherort des Ordners ab. Wenn Sie den Ordner verschieben oder die
    Erweiterung auf einem anderen Rechner installieren, ändert sich die ID: Wiederholen Sie
    Schritt 2 mit der neuen ID. Chrome meldet einen unbekannten Schlüssel
    `browser_specific_settings`: Er ist Firefox-spezifisch und ohne Wirkung.

## 2. Den nativen Host registrieren { #2-declarer-lhote-natif }

Der Browser startet `hirzla-native-host` anhand einer kleinen JSON-Datei, des **Host-Manifests**,
das `hirzla.native_host.json` heißen muss.

### Das Manifest schreiben { #ecrire-le-manifeste }

Gehen Sie von der Vorlage für Ihren Browser aus. Die Vorlagen liegen im Ordner
`native-host-manifests/` des Linux-Kommandozeilenarchivs und im Repository:
[`firefox.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/firefox.json),
[`chromium.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/chromium.json).

1. Ersetzen Sie `path` durch den absoluten Pfad des nativen Hosts:

    | Installation | Pfad von `hirzla-native-host` |
    | --- | --- |
    | Windows (MSI) | `C:\\Program Files\\Hirzla\\hirzla-native-host.exe` (im JSON verdoppelte Backslashes) |
    | macOS (`.pkg` oder Homebrew) | `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host` |
    | Linux (deb, rpm) | `/usr/bin/hirzla-native-host` |
    | Linux (Archiv) | Der Ordner, in den Sie es entpackt haben, zum Beispiel `/opt/hirzla/hirzla-native-host` |

2. Ersetzen Sie bei einem Chromium-Browser `IDENTIFIANT_DE_L_EXTENSION` durch die in Schritt 1
   notierte ID.
3. Ändern Sie den Namen `hirzla.native_host` nicht: Diesen ruft die Erweiterung auf.

Beispiel für Chrome unter Linux:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "/usr/bin/hirzla-native-host",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://abcdefghijklmnopabcdefghijklmnop/"]
}
```

Beispiel für Firefox unter Windows:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "C:\\Program Files\\Hirzla\\hirzla-native-host.exe",
  "type": "stdio",
  "allowed_extensions": ["extension@hirzla.invalid"]
}
```

Der native Host muss im selben Ordner bleiben wie `hirzla-core`: Der Kern akzeptiert ihn nur
neben sich. Kopieren Sie ihn nicht an einen anderen Ort.

### Das Manifest ablegen { #placer-le-manifeste }

=== "Linux"

    Kopieren Sie `hirzla.native_host.json` in den Ordner Ihres Browsers. Der Ordner „für den
    ganzen Rechner“ erfordert Administratorrechte.

    | Browser | Für Ihr Konto | Für den ganzen Rechner |
    | --- | --- | --- |
    | Firefox | `~/.mozilla/native-messaging-hosts/` | `/usr/lib/mozilla/native-messaging-hosts/` oder `/usr/lib64/mozilla/native-messaging-hosts/` |
    | Chrome | `~/.config/google-chrome/NativeMessagingHosts/` | `/etc/opt/chrome/native-messaging-hosts/` |
    | Chromium | `~/.config/chromium/NativeMessagingHosts/` | `/etc/chromium/native-messaging-hosts/` |
    | Edge | `~/.config/microsoft-edge/NativeMessagingHosts/` | `/etc/opt/edge/native-messaging-hosts/` |
    | Brave | `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Zum Beispiel für Firefox:

    ```sh
    mkdir -p ~/.mozilla/native-messaging-hosts
    cp hirzla.native_host.json ~/.mozilla/native-messaging-hosts/
    ```

    Ein als **Snap** oder **Flatpak** installierter Browser ist isoliert: Chromium kann dort den
    nativen Host nicht starten, und Firefox als Snap gelingt es nur je nach Version, über das
    Desktop-Portal. Bevorzugen Sie einen Browser, der über das Paketsystem der Distribution
    installiert ist.

=== "macOS"

    Kopieren Sie `hirzla.native_host.json` in den Ordner Ihres Browsers:

    | Browser | Für Ihr Konto | Für den ganzen Rechner |
    | --- | --- | --- |
    | Firefox | `~/Library/Application Support/Mozilla/NativeMessagingHosts/` | `/Library/Application Support/Mozilla/NativeMessagingHosts/` |
    | Chrome | `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` | `/Library/Google/Chrome/NativeMessagingHosts/` |
    | Chromium | `~/Library/Application Support/Chromium/NativeMessagingHosts/` | `/Library/Application Support/Chromium/NativeMessagingHosts/` |
    | Edge | `~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/` | `/Library/Microsoft/Edge/NativeMessagingHosts/` |
    | Brave | `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Zum Beispiel für Chrome:

    ```sh
    mkdir -p ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts
    cp hirzla.native_host.json ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts/
    ```

=== "Windows"

    Unter Windows findet der Browser das Manifest über einen Registrierungsschlüssel.

    1. Speichern Sie `hirzla.native_host.json` in einem Ordner, der Ihnen gehört, zum Beispiel
       `%LOCALAPPDATA%\Hirzla\`.
    2. Legen Sie den Registrierungsschlüssel Ihres Browsers an. Sein **Standardwert** ist der
       vollständige Pfad des Manifests. Unter `HKEY_CURRENT_USER` (`HKCU`) für Ihr Konto, unter
       `HKEY_LOCAL_MACHINE` (`HKLM`) für den ganzen Rechner.

    | Browser | Schlüssel |
    | --- | --- |
    | Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\hirzla.native_host` |
    | Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host` |
    | Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\hirzla.native_host` |
    | Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\hirzla.native_host` |
    | Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\hirzla.native_host` |

    Zum Beispiel für Chrome, in einer Eingabeaufforderung:

    ```bat
    reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "%LOCALAPPDATA%\Hirzla\hirzla.native_host.json" /f
    ```

    Ein Schlüssel in einer der beiden Registrierungsansichten (64 oder 32 Bit) genügt.

Starten Sie den Browser neu, nachdem Sie das Manifest abgelegt haben. Laden Sie in Firefox
anschließend das temporäre Add-on neu (Schritt 1).

## 3. Überprüfen { #3-verifier }

1. Entsperren Sie den Tresor mit der Anwendung (oder `hirzla unlock`). Die Erweiterung entsperrt
   den Tresor nie selbst.
2. Rufen Sie eine `https`-Seite auf, deren Zugangsdaten mit ihrer exakten Adresse in Hirzla
   gespeichert sind.
3. Klicken Sie auf das Hirzla-Symbol in der Symbolleiste oder drücken Sie ++alt+shift+h++. Das
   Fenster der Erweiterung zeigt „Ouvert“ (*Entsperrt*) an und bietet für jede Zugangsdaten eine
   Schaltfläche **Remplir** (*Ausfüllen*) an.

| Meldung | Ursache und Abhilfe |
| --- | --- |
| „L'hôte Hirzla n'est pas installé pour ce navigateur…“ (*Der Hirzla-Host ist für diesen Browser nicht installiert…*) | Das Manifest wird nicht gefunden, sein Name ist nicht `hirzla.native_host.json`, oder die ID der Erweiterung stimmt nicht überein (Chromium). Wiederholen Sie Schritt 2 |
| „Le noyau Hirzla n'est pas démarré…“ (*Der Hirzla-Kern ist nicht gestartet…*) | Öffnen Sie Hirzla oder führen Sie `hirzla unlock` aus |
| „Le coffre est verrouillé…“ (*Der Tresor ist gesperrt…*) | Entsperren Sie den Tresor in der Anwendung und öffnen Sie dann das Fenster der Erweiterung erneut |
| „Hirzla ne remplit que les pages servies en https.“ (*Hirzla füllt nur über https ausgelieferte Seiten aus.*) | Die Seite verwendet `http`: Hirzla verweigert dort das Ausfüllen |
| „Aucun identifiant enregistré pour ce site exact.“ (*Keine Zugangsdaten für genau diese Website gespeichert.*) | Die gespeicherte Adresse weicht von der Seite ab (Subdomain, `www.`): Korrigieren Sie die Webadressen des Geheimnisses in der Anwendung |

Die Verwendung ist unter [Im Browser ausfüllen und speichern](../utiliser/navigateur.md)
beschrieben, die Passkeys unter [Passkeys](../utiliser/cles-d-acces.md).

## Die Erweiterung aktualisieren { #mettre-a-jour-lextension }

Laden Sie bei jeder neuen Version von Hirzla die neue ZIP-Datei herunter, ersetzen Sie den Inhalt
des Erweiterungsordners und laden Sie die Erweiterung dann neu (Schaltfläche zum Neuladen in
`chrome://extensions` oder erneutes temporäres Laden in Firefox). Behalten Sie denselben Ordner,
damit sich die Chromium-ID nicht ändert. Das Host-Manifest bleibt gültig, solange sich der Pfad
von `hirzla-native-host` nicht ändert.

## Die Erweiterung entfernen { #retirer-lextension }

Entfernen Sie sie über die Erweiterungsseite des Browsers und löschen Sie dann die Datei
`hirzla.native_host.json` (oder unter Windows den Registrierungsschlüssel). Die Deinstallation von
Hirzla entfernt sie nicht.
