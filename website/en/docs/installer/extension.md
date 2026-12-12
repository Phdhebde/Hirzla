---
title: Install the browser extension
description: Install the Hirzla password manager extension in Firefox, Chrome, Edge or Brave, and declare by hand the native host that connects it to the vault.
---

# Install the browser extension

The Hirzla extension fills in your credentials and offers your passkeys in Firefox (128 and
later) and in Chromium-based browsers (Chrome, Chromium, Edge, Brave, version 121 and later).
It is not published in any store: you load it from the `hirzla-extension-2.2.0.zip` file,
then you declare by hand the **native host**, the small `hirzla-native-host` program that
connects it to the core.

Installation takes three steps: load the extension, declare the native host, check. Hirzla
must already be installed on the workstation ([Windows](windows.md), [macOS](macos.md) or
[Linux](linux.md)).

!!! warning "Limitation"
    No installer (MSI, `.pkg`, deb, rpm) declares the native host, there is no
    Mozilla-signed Firefox package, and the extension is neither on the Chrome Web Store nor
    on addons.mozilla.org. In Firefox, the extension is a temporary add-on, which must be
    reloaded after every browser restart.

## 1. Load the extension { #1-charger-lextension }

Unzip `hirzla-extension-2.2.0.zip` into a folder that you will keep (for example
`~/hirzla-extension`). The `manifest.json` file is at the root of this folder.

=== "Firefox"

    1. Open `about:debugging`, then **This Firefox**.
    2. Click **Load Temporary Add-on…** and choose the folder's `manifest.json` file.

    The extension's ID is fixed: `extension@hirzla.invalid`. The add-on disappears when
    Firefox is closed: repeat these two steps after every restart.

=== "Chrome, Chromium, Edge, Brave"

    1. Open `chrome://extensions` (`edge://extensions` in Edge, `brave://extensions` in
       Brave) and turn on **Developer mode**.
    2. Click **Load unpacked** (the same label in Edge) and choose the folder.
    3. Note the **ID** displayed under the extension's name (32 letters): you will need it in
       the next step.

    The ID depends on the folder's location. If you move the folder, or install it on
    another workstation, the ID changes: repeat step 2 with the new ID. Chrome reports an
    unknown `browser_specific_settings` key: it is specific to Firefox and has no effect.

## 2. Declare the native host { #2-declarer-lhote-natif }

The browser launches `hirzla-native-host` according to a small JSON file, the **host
manifest**, which must be named `hirzla.native_host.json`.

### Writing the manifest { #ecrire-le-manifeste }

Start from the template that matches your browser. The templates are in the
`native-host-manifests/` folder of the Linux command-line archive, and in the repository:
[`firefox.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/firefox.json),
[`chromium.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/chromium.json).

1. Replace `path` with the absolute path of the native host:

    | Installation | Path of `hirzla-native-host` |
    | --- | --- |
    | Windows (MSI) | `C:\\Program Files\\Hirzla\\hirzla-native-host.exe` (backslashes doubled in the JSON) |
    | macOS (`.pkg` or Homebrew) | `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host` |
    | Linux (deb, rpm) | `/usr/bin/hirzla-native-host` |
    | Linux (archive) | The folder where you unpacked it, for example `/opt/hirzla/hirzla-native-host` |

2. For a Chromium-based browser, replace `IDENTIFIANT_DE_L_EXTENSION` with the ID noted in
   step 1.
3. Do not change the name `hirzla.native_host`: it is the one the extension calls.

Example for Chrome on Linux:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "/usr/bin/hirzla-native-host",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://abcdefghijklmnopabcdefghijklmnop/"]
}
```

Example for Firefox on Windows:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "C:\\Program Files\\Hirzla\\hirzla-native-host.exe",
  "type": "stdio",
  "allowed_extensions": ["extension@hirzla.invalid"]
}
```

The native host must stay in the same folder as `hirzla-core`: the core only accepts it when
it sits next to it. Do not copy it anywhere else.

### Placing the manifest { #placer-le-manifeste }

=== "Linux"

    Copy `hirzla.native_host.json` into your browser's folder. The “whole workstation”
    folder requires administrator rights.

    | Browser | For your account | For the whole workstation |
    | --- | --- | --- |
    | Firefox | `~/.mozilla/native-messaging-hosts/` | `/usr/lib/mozilla/native-messaging-hosts/` or `/usr/lib64/mozilla/native-messaging-hosts/` |
    | Chrome | `~/.config/google-chrome/NativeMessagingHosts/` | `/etc/opt/chrome/native-messaging-hosts/` |
    | Chromium | `~/.config/chromium/NativeMessagingHosts/` | `/etc/chromium/native-messaging-hosts/` |
    | Edge | `~/.config/microsoft-edge/NativeMessagingHosts/` | `/etc/opt/edge/native-messaging-hosts/` |
    | Brave | `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    For example, for Firefox:

    ```sh
    mkdir -p ~/.mozilla/native-messaging-hosts
    cp hirzla.native_host.json ~/.mozilla/native-messaging-hosts/
    ```

    A browser installed as a **Snap** or **Flatpak** is sandboxed: Chromium cannot launch
    the native host from it, and Firefox as a Snap only manages to do so in some versions,
    through the desktop portal. Prefer a browser installed from the system's package
    manager.

=== "macOS"

    Copy `hirzla.native_host.json` into your browser's folder:

    | Browser | For your account | For the whole workstation |
    | --- | --- | --- |
    | Firefox | `~/Library/Application Support/Mozilla/NativeMessagingHosts/` | `/Library/Application Support/Mozilla/NativeMessagingHosts/` |
    | Chrome | `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` | `/Library/Google/Chrome/NativeMessagingHosts/` |
    | Chromium | `~/Library/Application Support/Chromium/NativeMessagingHosts/` | `/Library/Application Support/Chromium/NativeMessagingHosts/` |
    | Edge | `~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/` | `/Library/Microsoft/Edge/NativeMessagingHosts/` |
    | Brave | `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    For example, for Chrome:

    ```sh
    mkdir -p ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts
    cp hirzla.native_host.json ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts/
    ```

=== "Windows"

    On Windows, the browser finds the manifest through a registry key.

    1. Save `hirzla.native_host.json` in a folder that belongs to you, for example
       `%LOCALAPPDATA%\Hirzla\`.
    2. Create your browser's registry key. Its **default value** is the full path of the
       manifest. Under `HKEY_CURRENT_USER` (`HKCU`) for your account, under
       `HKEY_LOCAL_MACHINE` (`HKLM`) for the whole workstation.

    | Browser | Key |
    | --- | --- |
    | Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\hirzla.native_host` |
    | Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host` |
    | Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\hirzla.native_host` |
    | Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\hirzla.native_host` |
    | Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\hirzla.native_host` |

    For example, for Chrome, in a Command Prompt:

    ```bat
    reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "%LOCALAPPDATA%\Hirzla\hirzla.native_host.json" /f
    ```

    A key in either of the two registry views (64-bit or 32-bit) is enough.

Restart the browser after placing the manifest. In Firefox, then reload the temporary add-on
(step 1).

## 3. Check { #3-verifier }

1. Unlock the vault with the application (or `hirzla unlock`). The extension never unlocks
   the vault itself.
2. Go to an `https` page whose credentials are saved in Hirzla with its exact address.
3. Click the Hirzla icon in the toolbar, or press ++alt+shift+h++. The extension window shows
   “Ouvert” (*Unlocked*) and offers a **Remplir** (*Fill*) button for each set of
   credentials.

| Message | Cause and fix |
| --- | --- |
| “L'hôte Hirzla n'est pas installé pour ce navigateur…” (*The Hirzla host is not installed for this browser…*) | The manifest cannot be found, its name is not `hirzla.native_host.json`, or the extension ID does not match (Chromium). Go back to step 2 |
| “Le noyau Hirzla n'est pas démarré…” (*The Hirzla core is not running…*) | Open Hirzla or run `hirzla unlock` |
| “Le coffre est verrouillé…” (*The vault is locked…*) | Unlock the vault in the application, then reopen the extension window |
| “Hirzla ne remplit que les pages servies en https.” (*Hirzla only fills pages served over https.*) | The page uses `http`: Hirzla refuses to fill it |
| “Aucun identifiant enregistré pour ce site exact.” (*No credentials saved for this exact site.*) | The saved address differs from the page (subdomain, `www.`): correct the secret's web addresses in the application |

Usage is described in [Fill in and save in the browser](../utiliser/navigateur.md), passkeys in
[Passkeys](../utiliser/cles-d-acces.md).

## Updating the extension { #mettre-a-jour-lextension }

With each new version of Hirzla, download the new zip file, replace the contents of the
extension folder, then reload it (reload button in `chrome://extensions`, or a new temporary
load in Firefox). Keep the same folder so that the Chromium ID does not change. The host
manifest remains valid as long as the path of `hirzla-native-host` does not change.

## Removing the extension { #retirer-lextension }

Remove it from the browser's extensions page, then delete the `hirzla.native_host.json` file
(or the registry key on Windows). Uninstalling Hirzla does not remove them.
