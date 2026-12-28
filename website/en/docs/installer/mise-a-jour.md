---
title: Update Hirzla
description: "Update the Hirzla password manager without Internet access: new installer, brew upgrade, server then workstations, signed offline package."
---

# Update Hirzla

By default, Hirzla does not check for updates online and does not notify you of a new
version. To update a workstation, install the new version's file over the old one, or run
`brew upgrade` on macOS. On Windows and macOS, you can also turn on
[updating from the application](#mise-a-jour-depuis-une-source-configuree). Your vault is kept.

New versions are announced on the repository's
[releases page](https://github.com/Phdhebde/Hirzla/releases). Read their notes: they say
whether the server must be updated first.

## Update a workstation { #mettre-a-jour-un-poste }

1. Download the new version's file and verify it
   ([Download](index.md#verifier-le-fichier-telecharge)).
2. Lock the vault and quit Hirzla (system tray menu › **Quit**).
3. Install the new version:

    | System | Command or action |
    | --- | --- |
    | Windows | Double-click the new MSI (same SmartScreen warning as during installation) |
    | macOS, package | Open the new `.pkg` (same Gatekeeper procedure as during installation) |
    | macOS, Homebrew | `brew upgrade --cask hirzla` |
    | Debian, Ubuntu | `sudo apt install ./Hirzla_<version>_amd64.deb` |
    | Fedora and rpm-based distributions | `sudo dnf install ./Hirzla-<version>-1.x86_64.rpm` |
    | Command-line archive | Replace the four files together, in the same folder |

4. Start Hirzla again.

On macOS, the package itself stops the old version's core, application and native host before
replacing them (since 1.1.2).

### All of a workstation's executables go together { #tous-les-executables-dun-poste-vont-ensemble }

The application, the command line, the native host and the core on the same workstation must
be the **same version**: they are delivered in the same installer, and the core only accepts
the executables in its manifest. Also update the browser extension with the zip file of the
same version ([Extension](extension.md#mettre-a-jour-lextension)).

If, just after an update, the application or `hirzla` displays “Access denied: this program is not allowed to talk to the core”, the old version's core is still running. Log out or restart
the workstation.

!!! warning "Limitation"
    The installers (MSI, `.pkg`, deb, rpm) do not prevent you from installing an older
    version. The core only checks that the executables are those of its own version.

!!! danger "2.6.0: update all your devices"
    The vault format moves to **version 7** when the first additional login is added to a secret, or
    when the first profile is created. This move is **irreversible**: version 2.5.0 or earlier can
    no longer open that vault. In a synchronised locker, it no longer receives the changes to those
    secrets, password included. With neither, nothing changes.

    Make a backup, then update the workstations, the phone and the extension before using them.

!!! danger "2.5.0: update every workstation that uses a shared locker"
    The vault format moves to **version 6** when the first attached file is imported, and to
    version 5 when the first application is saved for a secret (Android application, not among the
    published files). This move is **irreversible**: version 2.3.0 or earlier can no longer open
    that vault. A vault with neither keeps its version.

    In a shared locker, an older workstation does not see the changes to a secret that carries
    such an attached file or application. Update every workstation before importing attached files
    into it.

## Server mode: in which order? { #mode-serveur-dans-quel-ordre }

1. **The server first**, when the release notes ask for it. This was the case for 2.1.0
   (without an up-to-date server, a revoked device erases nothing) and for 2.2.0 (server
   resource limits). For 2.3.0, back up the server's data directory before updating it: it may
   move to version 6, with no way back. Update `hirzla-audit-verify` at the same time as
   `hirzlad`. See
   [Update the server](../administrer/mise-a-jour.md).
2. **The workstations next**, each at its own pace. Before setting rule 11 (key `source_maj`)
   in an organisation policy, update all workstations: a workstation running 2.2.0 or earlier
   refuses to unlock a vault whose policy carries this rule.

The synchronisation protocol stays at version 1 from 1.0.0 to 2.3.0 (2.3.0 only makes
compatible additions to it): a workstation and a server
on different versions keep synchronising. In a shared locker that uses folders, all
workstations must have at least 1.1.0.

## Offline update with a signed package { #mise-a-jour-hors-ligne-par-paquet-signe }

The command line can apply an offline update package (`.hirzla-maj`), signed with the Hirzla
publisher key and carried, for example, on a USB stick (ADR 0043).

!!! warning "Limitation"
    No `.hirzla-maj` package has been published to date: no published version includes one.
    Use the installers above.

For reference, when you are given such a package:

1. Stop the application and the core: `hirzla stop`.
2. Verify the package:

    ```sh
    hirzla mise-a-jour verifier FICHIER.hirzla-maj
    ```

3. Apply it, with write permission on the installation folder (`sudo` on Linux, an
   administrator terminal on Windows):

    ```sh
    sudo hirzla mise-a-jour appliquer FICHIER.hirzla-maj
    ```

A package that has been tampered with, is signed with another key, is for another system, or
is for a version equal to or older than the installed one is refused, and nothing is changed.
There is no option to force a rollback. On macOS, the package is refused inside `Hirzla.app`:
use the `.pkg` instead. With deb or rpm, prefer the new package, so that the package manager
stays up to date. Details: [Offline update](../cli/mise-a-jour.md).

## Update from a configured source { #mise-a-jour-depuis-une-source-configuree }

In **Settings › General › Update**, tick **Check for new versions**. The address offered is
that of the versions published on GitHub. You can replace it with a mirror of your
organisation: an `https://` address that ends with `/`.

- While the box is unticked, Hirzla contacts no server.
- Ticked, Hirzla reads the source's **release notice** at start-up, then once a day. It sends
  neither a workstation identifier nor a vault identifier.
- The notice is signed by the publisher key of Hirzla, with a hybrid classical and
  post-quantum signature. A notice that is unsigned, modified, expired or older than one
  already received is ignored.
- When a newer version exists, **Settings** shows it. **Install Hirzla … and restart**
  downloads the installer, compares its size and fingerprint with the signed notice, locks
  your vaults, then launches the system installer: `msiexec` on Windows (with the usual
  administrator prompt), Installer on macOS.
- On Linux, the application reports the version: install it with your package manager.

A source that has not answered for 30 days, or whose notice has expired, is reported as
"silent": check it, it may have been cut off or hijacked.

### For an administrator { #pour-un-administrateur }

The source can be imposed or forbidden, above the user's setting:

- **by the organisation policy**, in Server mode: key `source_maj` of the file given to
  `hirzla organisation proposer` (`aucune` or an address). Update every workstation first:
  an older version cannot read this rule and refuses to open the vault;
- **by the workstation's `mise-a-jour.conf` file**, a single line `source = <address>` or
  `source = aucune`:

    | System | Location |
    | --- | --- |
    | Windows | installation folder of Hirzla (Program Files) |
    | macOS | `/Library/Application Support/Hirzla/` (file owned by root) |
    | Linux | `/etc/hirzla/` (file owned by root) |

    A malformed file counts as `aucune`.
