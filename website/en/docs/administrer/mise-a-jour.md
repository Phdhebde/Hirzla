---
title: Updating hirzlad
description: "Update hirzlad, the self-hosted Hirzla password manager server: server and workstation order, hirzla-audit-verify, data directory version."
---

# Updating `hirzlad`

This page describes how to update the `hirzlad` server and the `hirzla-audit-verify` tool, and
the order to follow between the server and the workstations.

`hirzlad` does not update itself: it makes no outbound connection and is not included in the
workstations' offline update packages (`.hirzla-maj`). You replace the binary yourself.

!!! danger "2.3.0: back up the data directory before updating"
    `hirzlad` 2.3.0 moves the data directory to **version 6** as soon as an organisation policy
    locker is registered (`hirzlad admin casier-de-politique`). A directory created by `init`
    in 2.3.0 is at version 6 from the start.

    This change is **irreversible**: a `hirzlad` 2.2.0 or earlier then **refuses** this
    directory, and no command brings it back to version 5. The only way back is to restore the
    backup. So make a cold backup of the data directory **before** installing 2.3.0
    ([Backup](sauvegarde.md)).

    Before setting rule 11 (key `source_maj`) in an organisation policy, update
    `hirzla-audit-verify` and all workstations: a workstation running 2.2.0 or earlier refuses
    to unlock a vault whose policy carries this rule.

## In what order { #dans-quel-ordre }

The synchronisation protocol has stayed at version 1 since version 1.0.0 (2.3.0 only makes
compatible additions to it): a workstation and a server running different versions still
understand each other. Some features do, however, require an
up-to-date server. **When the release notes ask you to update the server, do so before the
workstations.**

| Version | Instruction for the server |
| --- | --- |
| 2.1.0 | **Update the server.** It notifies a revoked device, which then erases its vault at its next connection. An earlier server still refuses the device but does not make it erase anything. |
| 2.2.0 | **Update the server.** Resource bound fixes from an internal review (quota for chunks of attached files, frame size before authentication, data directory lock, bounded queue of administration events). |
| 2.3.0 | **Back up the data directory before updating** (move to version 6, irreversible, see above). Update `hirzla-audit-verify` at the same time as the server. Update all workstations before setting rule 11 (key `source_maj`) in an organisation policy: a workstation running 2.2.0 or earlier refuses to unlock a vault whose policy carries it. |
| 2.4.0 | **Update `hirzla-audit-verify` at the same time as the server**: an earlier tool refuses a log that contains events 4 or 46. The audit log moves to a new file beyond 64 MiB: adapt scripts that only read `server.log`, and archive the closed files, which the server never deletes. The attached file quota becomes 1 GiB per locker and 4 GiB for the whole server. |

Read the notes for each version on the
[releases page](https://github.com/Phdhebde/Hirzla/releases/latest) before updating.

## Updating `hirzla-audit-verify` at the same time { #mettre-a-jour-hirzla-audit-verify-en-meme-temps }

The server archive also contains `hirzla-audit-verify`. Always install both together, on the
server and on the workstation that verifies the audit log: an older version of the tool refuses
a log containing an event type it does not know (`version ou type d'événement inconnu`).

- Version 2.2.0 adds event 45 (`admin_events_dropped`): an earlier tool refuses the log as
  soon as this event appears in it.
- Version 2.3.0 adds events 26 (`account_kind_set`) and 27 (`org_policy_changed`): update the
  tool before registering a policy locker, giving an account a type or publishing a policy. It
  also accepts as is the file from `hirzlad admin point-de-controle` passed to
  `--known-checkpoint`.
- Version 2.4.0 adds events 4 (`authentication_failures_grouped`) and 46
  (`admin_login_failures_grouped`): an earlier tool refuses a log that contains them.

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
   Only set rule 11 (key `source_maj`) in the organisation policy once all workstations run
   2.3.0 or later.

## Going back to the previous version { #revenir-a-la-version-precedente }

Up to version 2.2.0, the data directory stays at version 5: putting the previous executable
back is enough. With 2.3.0, this remains true as long as no policy locker is registered. Once
the directory is at version 6, a `hirzlad` 2.2.0 or earlier refuses it: only the backup made
before the update lets you go back, and a restore has consequences for the workstations
([Backup and restore](sauvegarde.md)).

Workstations running version 2.2.0 or earlier also refuse version 2 invitation links, produced
as soon as a policy locker is registered; `hirzlad invitation --v1` still produces a version 1
link ([Accounts and invitations](comptes.md)).
