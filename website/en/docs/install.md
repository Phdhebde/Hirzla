---
title: Install
description: "Download and install the Hirzla open source password manager 2.2.0 on Windows, macOS (pkg or Homebrew) and Linux (deb, rpm), plus the browser extension."
---

# Install Hirzla

Hirzla is downloaded from the releases page of the GitHub repository, with no account or
registration. The current version is **2.2.0**, released on 3 December 2026. Choose the file for
your system, verify it, then install it. Step-by-step guides in French:
[docs.hirzla.fr/installer](https://docs.hirzla.fr/installer/).

[Open the latest release](https://github.com/Phdhebde/Hirzla/releases/latest){ .md-button .md-button--primary }

## Choose the file

| System | File | Architecture |
| --- | --- | --- |
| Windows 10 and 11 | `Hirzla_2.2.0_x64_fr-FR.msi` | x64 |
| macOS 11 and later | `Hirzla_2.2.0_aarch64.pkg` | Apple Silicon (M1 and later) |
| Debian, Ubuntu | `Hirzla_2.2.0_amd64.deb` | x86-64 |
| Fedora and other rpm distributions | `Hirzla-2.2.0-1.x86_64.rpm` | x86-64 |
| Linux, command line only | `hirzla-cli-2.2.0-linux-x86_64.tar.gz` | x86-64 |
| Firefox and Chromium extension | `hirzla-extension-2.2.0.zip` | all |
| `hirzlad` server | `hirzlad-2.2.0-linux-x86_64.tar.gz` | Linux x86-64 |

!!! warning "Limitation"
    There is no AppImage, no Intel Mac version, no Windows ARM64 version and no Linux ARM
    package. The Android and iOS apps are not part of the published files.

The installers (MSI, `.pkg`, deb, rpm) install four executables and a manifest:
`hirzla-desktop` (the app), `hirzla-core` (the core, the only process that holds the keys),
`hirzla` (the command line), `hirzla-native-host` (the relay between the browser extension and
the core) and `hirzla-clients.manifest` (the signed list of these executables, checked by the
core). Keep these files together: the core only accepts clients located next to it.

## Verify the file

Check at least the checksum before installing. Download `SHA256SUMS` into the same folder as your
file, then:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    The line for your file must end with `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.2.0_aarch64.pkg
    grep Hirzla_2.2.0_aarch64.pkg SHA256SUMS
    ```

    Both checksums must be identical.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.2.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String Hirzla_2.2.0_x64_fr-FR.msi .\SHA256SUMS
    ```

    Both checksums must be identical (PowerShell shows them in upper case).

Since 1.1.0, `SHA256SUMS` has no GPG signature. For stronger checks (Sigstore provenance, signed
client manifest), see [Verify a download](verify.md).

## Windows

1. Double-click `Hirzla_2.2.0_x64_fr-FR.msi`. Administrator rights are required.
2. Windows SmartScreen shows a warning, because the MSI is not signed with an Authenticode
   certificate. Click **Informations complémentaires** (More info), check that the file name is
   the one whose checksum you verified, then click **Exécuter quand même** (Run anyway).
3. Follow the wizard. Hirzla installs in `C:\Program Files\Hirzla\`.
4. Launch **Hirzla** from the Start menu, click **Créer mon coffre** (Create my vault) and choose
   your master password. The vault is created in `%APPDATA%\Hirzla\coffre.hirzla`.

The app uses Microsoft WebView2, which is part of Windows 11 and up-to-date Windows 10. The
installer neither downloads nor embeds it: on an isolated computer without it, deploy the offline
WebView2 Runtime first. `hirzla.exe` is not added to the `PATH`.
Details: [Installer sous Windows](https://docs.hirzla.fr/installer/windows/).

## macOS

Apple Silicon Macs only (M1 and later), macOS 11 or later. There is no `.dmg`.

### With the `.pkg` package

1. Double-click `Hirzla_2.2.0_aarch64.pkg`. macOS says it cannot verify the developer, because
   the package is only signed ad hoc, without an Apple Developer account. Click **OK**.
2. Open **System Settings › Privacy & Security**, and next to the message naming the Hirzla
   package click **Open Anyway**, then confirm with your session password.
3. Run the package again and follow the wizard.
4. Launch **Hirzla** from Applications. If macOS asks for the same permission on first launch,
   repeat step 2.

You can also install from Terminal, which avoids the warning:

```sh
sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /
```

### With Homebrew

The same `.pkg` is offered by a cask, updated with every published version since 1.1.1:

```sh
brew tap hirzla/hirzla
brew install --cask hirzla
```

The cask checks the package's SHA-256 checksum. It does not check Sigstore provenance or the
signed manifest. The cask creates a `hirzla` link in the Homebrew folder.

The manifest is installed outside the app, in `/Library/Application Support/Hirzla/`: a copy of
`Hirzla.app` dragged elsewhere does not start. Auto-type into other applications is not
available on macOS. Details: [Installer sous macOS](https://docs.hirzla.fr/installer/macos/).

## Linux

x86-64 only, glibc 2.34 or later and WebKitGTK 4.1 (in practice Ubuntu 22.04, Debian 12 and their
successors). The packages are not GPG-signed and are not distributed through a package
repository.

=== "Debian, Ubuntu"

    ```sh
    sudo apt install ./Hirzla_2.2.0_amd64.deb
    ```

=== "Fedora and rpm distributions"

    ```sh
    sudo dnf install ./Hirzla-2.2.0-1.x86_64.rpm
    ```

    On openSUSE: `sudo zypper install ./Hirzla-2.2.0-1.x86_64.rpm`. On RHEL and openSUSE, the
    availability of WebKitGTK 4.1 and `ayatana-appindicator` has not been checked.

The package installs the executables in `/usr/bin/`, runs no script, declares no native host for
the extension and installs no service. The vault is created in
`~/.local/share/hirzla/coffre.hirzla`. For a computer without a desktop, the
`hirzla-cli-2.2.0-linux-x86_64.tar.gz` archive contains the command line, the core, the native
host and the manifest. Details: [Installer sous Linux](https://docs.hirzla.fr/installer/linux/).

## Browser extension

The extension fills your logins and offers your passkeys in Firefox (128 and later) and Chromium
browsers (Chrome, Chromium, Edge, Brave, 121 and later). Hirzla must already be installed.

!!! warning "Limitation"
    No installer declares the native host, there is no Firefox package signed by Mozilla, and the
    extension is neither on the Chrome Web Store nor on addons.mozilla.org. In Firefox, the
    extension is a temporary add-on that must be reloaded after every browser restart.

1. **Load the extension.** Unzip `hirzla-extension-2.2.0.zip` into a folder you will keep.
    - Firefox: open `about:debugging`, then **This Firefox**, **Load Temporary Add-on…**, and
      choose `manifest.json`. The extension ID is `extension@hirzla.invalid`.
    - Chromium browsers: open `chrome://extensions`, enable **Developer mode**, click **Load
      unpacked** and choose the folder. Note the 32-letter extension ID: it depends on the folder
      location.
2. **Declare the native host.** Write a file named `hirzla.native_host.json` from the template for
   your browser
   ([`firefox.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/firefox.json),
   [`chromium.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/chromium.json)).
   Set `path` to the absolute path of `hirzla-native-host` and, for Chromium, put your extension
   ID in `allowed_origins`. Do not change the name `hirzla.native_host`. Example for Chrome on
   Linux:

    ```json
    {
      "name": "hirzla.native_host",
      "description": "Hirzla : hôte de messagerie native de l'extension",
      "path": "/usr/bin/hirzla-native-host",
      "type": "stdio",
      "allowed_origins": ["chrome-extension://abcdefghijklmnopabcdefghijklmnop/"]
    }
    ```

    | Installation | Path of `hirzla-native-host` |
    | --- | --- |
    | Windows (MSI) | `C:\\Program Files\\Hirzla\\hirzla-native-host.exe` (doubled backslashes in JSON) |
    | macOS (`.pkg` or Homebrew) | `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host` |
    | Linux (deb, rpm) | `/usr/bin/hirzla-native-host` |

3. **Place the manifest.** On Linux and macOS, copy it into the browser's native messaging folder
   (for example `~/.mozilla/native-messaging-hosts/` for Firefox on Linux). On Windows, save it in
   a folder you own and create a registry key whose default value is its full path, for example
   for Chrome:

    ```bat
    reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "%LOCALAPPDATA%\Hirzla\hirzla.native_host.json" /f
    ```

4. **Check.** Restart the browser, unlock the vault in the app (the extension never unlocks it
   itself), go to an `https` page whose login is stored with its exact address, and click the
   Hirzla icon or press ++alt+shift+h++.

Browsers installed as Snap or Flatpak are sandboxed: Chromium cannot launch the native host
there, and Firefox as a Snap only manages it depending on the version. The folder and registry
key for every browser and system are listed on the French page
[Installer l'extension de navigateur](https://docs.hirzla.fr/installer/extension/).

## Updating

Hirzla never checks for updates online and does not notify you of a new version. To update a
computer, install the new version's file over the old one (or run `brew upgrade --cask hirzla` on
macOS). Your vault is kept.

1. Download and verify the new file.
2. Lock the vault and quit Hirzla (tray menu › **Quitter**).
3. Install the new version, then relaunch Hirzla.

All the executables on a computer (app, command line, native host, core) must be the **same
version**; update the extension with the zip of the same version too. In Server mode, update the
server first when the release notes say so (as for 2.1.0 and 2.2.0). The sync protocol has not
changed from 1.0.0 to 2.2.0.

!!! warning "Limitation"
    The command line can apply an offline update package (`.hirzla-maj`) signed by the publisher
    key, but no such package has been published to date. The installers do not prevent
    installing an older version.

!!! warning "Not yet available"
    Specified (ADR 0094) but not yet coded: updates from a source designated by an organisation.

Details: [Mettre à jour Hirzla](https://docs.hirzla.fr/installer/mise-a-jour/).
