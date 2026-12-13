---
title: Updating hirzlad
description: "Update hirzlad, the self-hosted Hirzla password manager server: server and workstation order, hirzla-audit-verify, data directory version."
---

# Updating `hirzlad`

This page describes how to update the `hirzlad` server and the `hirzla-audit-verify` tool, and
the order to follow between the server and the workstations.

`hirzlad` does not update itself: it makes no outbound connection and is not included in the
workstations' offline update packages (`.hirzla-maj`). You replace the binary yourself.

## In what order { #dans-quel-ordre }

The synchronisation protocol has not changed since version 1.0.0: a workstation and a server
running different versions still understand each other. Some features do, however, require an
up-to-date server. **When the release notes ask you to update the server, do so before the
workstations.**

| Version | Instruction for the server |
| --- | --- |
| 2.1.0 | **Update the server.** It notifies a revoked device, which then erases its vault at its next connection. An earlier server still refuses the device but does not make it erase anything. |
| 2.2.0 | **Update the server.** Resource bound fixes from an internal review (quota for chunks of attached files, frame size before authentication, data directory lock, bounded queue of administration events). |

Read the notes for each version on the
[releases page](https://github.com/Phdhebde/Hirzla/releases/latest) before updating.

## Updating `hirzla-audit-verify` at the same time { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

The server archive also contains `hirzla-audit-verify`. Always install both together, on the
server and on the workstation that verifies the audit log: an older version of the tool refuses
a log containing an event type it does not know (`version ou type d'événement inconnu`).

- Version 2.2.0 adds event 45 (`admin_events_dropped`): an earlier tool refuses the log as
  soon as this event appears in it.
- The next version adds events 26 and 27.

## Procedure { #procedure }

1. Read the release notes.
2. Download and verify the new archive ([Install](installer.md)).
3. Warn the trustees: the server will have to be unsealed after the restart.
4. Stop the server: `hirzlad admin arreter $ADM` (or `systemctl stop hirzlad`).
5. Make a cold backup of the data directory ([Backup](sauvegarde.md)).
6. Replace the two executables:

    ```sh
    sudo install -m 0755 hirzlad-<version>-linux-x86_64/hirzlad \
        hirzlad-<version>-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

7. Restart the server, then have it unsealed ([Seal](sceau.md)).
8. Check the state with `hirzlad admin etat`, then the audit log with the new version of
   `hirzla-audit-verify`.
9. Then update the workstations ([Updating workstations](../installer/mise-a-jour.md)).

## Going back to the previous version { #revenir-a-la-version-precedente }

Up to version 2.2.0, the data directory stays at version 5: putting the previous executable
back is enough. The backup made in step 5 remains the fallback if the directory has changed
version, but a restore has consequences for the workstations
([Backup and restore](sauvegarde.md)).

## Next version: data directory at version 6 { #prochaine-version-repertoire-de-donnees-en-version-6 }

!!! info "Next version"
    Available on the development branch, not yet in a published release (2.2.0).

!!! danger "Irreversible change"
    The next version moves the data directory to **version 6** at the first record that
    requires it: registering the organisation's policy locker
    (`hirzlad admin casier-de-politique`). A directory created by `init` with this version is
    at version 6 from the start. A `hirzlad` 2.2.0 or earlier then **refuses** this directory,
    and no command brings it back to version 5.

    Before registering the policy locker, make a cold backup and make sure you will not go back
    to an earlier version. Workstations running version 2.2.0 or earlier also refuse version 2
    invitation links; `hirzlad invitation --v1` still produces a version 1 link
    ([Accounts and invitations](comptes.md)).
