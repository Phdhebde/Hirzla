---
title: Deploy on an air-gapped network
description: "Deploy Hirzla on an air-gapped network with no Internet: no outbound calls, offline installation, WebView2, verification, updates, internal hirzlad."
---

# Deploy on an air-gapped network

Hirzla works without Internet access: it sends no telemetry, loads nothing from a CDN, and the
application's check for new versions is turned off by default. The only possible network
exchange is from a workstation in Server mode to the `hirzlad` server you have connected it to, and `hirzlad` itself opens no
outbound connection. This guide describes a complete deployment on an air-gapped network:
preparing the files, installing the workstations, the internal server, updates, and the
current limitations.

## What connects, and to what { #ce-qui-se-connecte-et-a-quoi }

| Component | Network connections |
| --- | --- |
| `hirzla-core` core in Self mode | None. |
| Core in Server mode | Only to the connected server, during a synchronisation or a sharing action, and nothing before its fingerprint has been confirmed. |
| Desktop application, CLI, native host | None: they talk to the core over a local channel (Unix socket or named pipe), never over TCP. |
| Browser extension | None: it talks to the workstation's native host. |
| `hirzlad` server | It listens on two ports (devices and administration) and opens no outbound connection. A project test checks this under `strace`. |

There is no online licence check, certificate revocation check or version check.

## 1. Prepare the files on a connected workstation { #1-preparer-les-fichiers-sur-un-poste-connecte }

1. On a workstation with Internet access, download the files you need from the
   [latest release page](https://github.com/Phdhebde/Hirzla/releases/latest), and always
   `SHA256SUMS`:

    | File | For |
    | --- | --- |
    | `Hirzla_2.3.0_x64_fr-FR.msi` | Windows 10 and 11 workstations, x64 |
    | `Hirzla_2.3.0_aarch64.pkg` | macOS 11 and later workstations, Apple Silicon |
    | `Hirzla_2.3.0_amd64.deb`, `Hirzla-2.3.0-1.x86_64.rpm` | Linux x86-64 workstations |
    | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | CLI, core and native host for another Linux distribution, and native host manifest templates |
    | `hirzla-extension-2.3.0.zip` | browser extension |
    | `hirzlad-2.3.0-linux-x86_64.tar.gz` | `hirzlad` server and `hirzla-audit-verify` |

2. Verify the checksums, then, while you still have network access, the provenance (see
   [Verify a download](../securite/verifier.md)):

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    gh attestation verify Hirzla_2.3.0_amd64.deb --repo Phdhebde/Hirzla
    ```

    `sha256sum` works offline; `gh attestation verify` requires network access.

3. Also fetch what Hirzla does not bundle:
    - for Windows, Microsoft's **standalone** installer for the “WebView2 Runtime Evergreen”,
      if your workstations do not already have it;
    - for Linux, the packages Hirzla depends on, from your internal mirror:
      `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libayatana-appindicator3-1`, `libudev1` (Debian
      and Ubuntu names).

4. Transfer everything to the air-gapped network through your usual channel (controlled
   removable media, transfer airlock), then verify `SHA256SUMS` again on arrival.

!!! warning "Limitation"
    `SHA256SUMS` is GPG-signed only for version 1.0.0, and the GPG public key has not yet been
    published. For proof of origin that can be verified offline, check the clients manifest
    against the publisher key with `hirzla-signer`, which you compile yourself from the
    release tag: see [Verify a download](../securite/verifier.md).

## 2. Install the workstations { #2-installer-les-postes }

=== "Windows"

    1. If needed, first deploy the WebView2 Runtime offline, using your usual tools. The
       Hirzla installer does not bundle it and does not download it.
    2. Deploy the MSI. It installs Hirzla in `C:\Program Files\Hirzla\`.
    3. The MSI is not Authenticode-signed: Windows may display a SmartScreen warning. See
       [Install on Windows](../installer/windows.md).

=== "macOS"

    1. Install the package from the command line:
       `sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /`.
    2. The package is not signed by Apple: Gatekeeper may block it if it is opened from the
       Finder. See [Install on macOS](../installer/macos.md).
    3. Homebrew requires network access: it is not suitable for an air-gapped network.

=== "Linux"

    1. Make the dependencies available through your internal mirror.
    2. Install the local package: `sudo apt install ./Hirzla_2.3.0_amd64.deb` or
       `sudo dnf install ./Hirzla-2.3.0-1.x86_64.rpm`.
    3. You need glibc 2.34 or later (Ubuntu 22.04, Debian 12 or later) and WebKitGTK 4.1.

For the extension, load the unzipped folder of `hirzla-extension-2.3.0.zip` and put the native
host manifest in place by hand: no installer does it. See
[Install the extension](../installer/extension.md).

!!! warning "Limitation"
    The extension is not published in any store and no Mozilla-signed package exists. In
    Firefox, it is loaded as a temporary add-on and disappears when the browser restarts; in
    Chromium, it requires developer mode.

## 3. Check that no calls go out { #3-verifier-quaucun-appel-ne-sort }

- Block all outbound traffic from the workstations, except to the `hirzlad` server if you use
  one, and check that Hirzla works: vault creation, unlocking, filling in the browser,
  synchronisation.
- Observe a workstation's connections with your usual tools (firewall log, `ss -tnp` on
  Linux): only the core in Server mode should appear, connecting to the server's address.
- The code is public: the rule “no unconfigured outbound network calls” is one of the
  project's non-negotiable rules ([Contribute](../contribuer/index.md#regles-non-negociables)).

## 4. Install an internal `hirzlad` server { #4-installer-un-serveur-hirzlad-interne }

The server is a Linux x86-64 archive with no network dependency. It suits an air-gapped
network as it is:

- `hirzlad` listens on two literal IP addresses, one for devices and one for administration,
  with certificates issued by **your site's certificate authority**. It does not generate a
  certificate.
- Workstations connect to it with a `hirzla-invitation:…` invitation link or with the address
  `hirzla://HÔTE[:PORT]` (port 7443 by default on the workstation side), the authority's
  certificate and the server's fingerprint. The host name is resolved by the workstation's
  internal DNS.
- The audit log is verified and exported offline with `hirzla-audit-verify`.

The full procedure is in [Install and initialise hirzlad](../administrer/installer.md).

!!! warning "Limitation"
    `hirzlad` does not send its log to a SIEM itself: the syslog TLS transport has not been
    written. `hirzla-audit-verify --export syslog` produces the messages on its standard
    output, for you to route with your own tools. There is no multi-node replication and no
    HSM seal: a single node, sealed by a quorum of trustees.

## 5. Update offline { #5-mettre-a-jour-hors-ligne }

Nothing changes on an air-gapped network: the desktop application's check for new versions
stays off as long as nobody turns it on. To forbid it across the fleet, place the
`mise-a-jour.conf` file with `source = aucune` on each workstation, or set the matching rule of
the organisation policy ([For an administrator](../installer/mise-a-jour.md#pour-un-administrateur)). The actual route today:

1. Read the notes for the new version. When they say “Update the server”, update `hirzlad`
   (and `hirzla-audit-verify`) before the workstations.
2. Prepare and verify the new files as in step 1.
3. Install the new installer over the old one: MSI, `.pkg`, or `apt`/`dnf` with the new local
   package.
4. On each workstation, the application, the CLI, the native host and the core must be the
   same version. If the old core is still running, the application displays “Accès refusé :
   cette application n'est pas autorisée à parler au noyau…” (*Access denied: this application
   is not allowed to talk to the core…*): log out or restart the workstation. The macOS
   package stops the old core itself.

!!! warning "Limitation"
    Hirzla can apply an offline update package signed with the publisher key
    (`.hirzla-maj`, from the command line: `hirzla mise-a-jour verifier` then `appliquer`),
    but **no package of this kind has been published yet**. The MSI, deb, rpm and `.pkg`
    installers do not prevent rolling back to an earlier version. See
    [Offline update](../cli/mise-a-jour.md).

Since version 2.3.0, the desktop application can also check for new versions on a configured
source (ADR 0094), for example an internal `https://` mirror. This check is off by default;
without a mirror reachable from the isolated network, the options above remain the intended
ones. See [Update](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## See also { #voir-aussi }

- [Supported systems](../decouvrir/plateformes.md)
- [Update](../installer/mise-a-jour.md)
- [Administration overview](../administrer/index.md)
