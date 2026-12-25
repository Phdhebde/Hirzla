---
title: Supported systems
description: "Systems and browsers supported by the Hirzla 2.3.0 password manager: Windows x64, macOS on Apple Silicon, Linux x86-64, Firefox and Chromium."
---

# Supported systems

Hirzla 2.3.0 installs on **Windows 10 and 11 (x64)**, **macOS 11 and later on Apple
Silicon** and **Linux x86-64** (glibc 2.34 or later). The extension works with **Firefox
128** and **Chromium 121** and later browsers. The `hirzlad` server runs on Linux x86-64.

## Workstations { #postes }

| System | Minimum version | Architecture | Published file |
| --- | --- | --- | --- |
| Windows | Windows 10, Windows 11 | x64 only (no ARM64) | `Hirzla_2.3.0_x64_fr-FR.msi` |
| macOS | macOS 11 Big Sur | Apple Silicon only (no Intel Macs) | `Hirzla_2.3.0_aarch64.pkg` |
| Linux, deb package | glibc 2.34 or later, WebKitGTK 4.1 (in practice Ubuntu 22.04, Debian 12 and later) | x86-64 only | `Hirzla_2.3.0_amd64.deb` |
| Linux, rpm package | glibc 2.34 or later, WebKitGTK 4.1, `libayatana-appindicator3` | x86-64 only | `Hirzla-2.3.0-1.x86_64.rpm` |
| Linux, command line only | glibc 2.34 or later | x86-64 only | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` |

!!! warning "Limitation"
    There is no AppImage, no package for Linux on ARM, no application for Intel Macs, and no
    command-line-only archive for Windows or macOS. On RHEL and openSUSE, the availability of
    WebKitGTK 4.1 and `ayatana-appindicator` has not been checked.

## Browsers { #navigateurs }

| Browser | Minimum version | Note |
| --- | --- | --- |
| Firefox | 128 | Loaded as a temporary add-on: must be reloaded after every restart |
| Chrome, Chromium, Edge, Brave | 121 | Loaded in developer mode |

Browsers installed as a Snap or Flatpak are sandboxed: Chromium cannot launch the native host
from them, and Firefox as a Snap only manages to do so in some versions. Prefer a browser
installed from the system's package manager. See [Browser extension](../installer/extension.md).

## System-dependent features { #fonctions-qui-dependent-du-systeme }

| Feature | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Windows Hello | Yes (must be enabled) | | |
| Touch ID | | Yes (must be enabled) | |
| FIDO2 security key | Yes | Yes | Yes (`libudev` package) |
| Device-bound vault | | Yes, from the command line | |
| TPM chip | No | | No |
| Auto-type in an application | Yes | Next version | Under X11 only, not under pure Wayland |
| System tray | Yes | Yes | Depends on the desktop (GNOME requires an extension) |
| Locked core memory (kept out of the swap file) | No | No | Yes, if the account's `memlock` limit allows it |
| Locking when the computer goes to sleep | Yes | Yes | Only while the application is running |

See [Lock and unlock](../utiliser/deverrouillage.md) and
[Threat model and limitations](../securite/modele-de-menace.md).

## Server { #serveur }

| Item | Support |
| --- | --- |
| `hirzlad` and `hirzla-audit-verify` | Linux x86-64, archive `hirzlad-2.3.0-linux-x86_64.tar.gz` |
| Other systems | No published file |

See [Overview and prerequisites](../administrer/index.md).

## Phones { #telephones }

!!! note "In development"
    Not among the published files: the Android (Android 14 or later, arm64) and iOS (iOS 18
    or later) apps exist in the code, but are neither in the app stores nor in the published
    versions. See [Hirzla on a phone](../installer/telephones.md).

## Network { #reseau }

No system needs the Internet. In Self mode, Hirzla opens no connection. In Server mode, it
connects only to the server you have connected it to (port 7443 by default, from the
workstation's side). The Windows installer downloads nothing, not even WebView2. The desktop application's check for new versions, turned off by default,
only contacts its source (GitHub or an internal mirror) if you turn it on.
