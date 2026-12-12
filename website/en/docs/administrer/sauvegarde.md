---
title: Backup and restore
description: Back up the hirzlad server of the Hirzla password manager and understand what a restore means for the key transparency log.
---

# Backup and restore

This page explains what to back up on the `hirzlad` server, how to obtain a consistent copy,
and above all what a restore causes: workstations detect it, and this detection has lasting
consequences.

## What to back up { #quoi-sauvegarder }

| Item | Where | Note |
| --- | --- | --- |
| Entire data directory | `--data`: `hirzlad.seal`, `records.log`, `audit/` | Essential. `hirzlad.seal` and `audit/` are in clear (metadata), `records.log` is sealed. |
| Server TLS certificates and keys | For example `/etc/hirzlad/tls/` | The private keys are sensitive: encrypt the backup. |
| Authority certificates | Site CA, administration CA | Their private keys are kept separately, off the server. |
| Audit checkpoints and verification key | Administration workstation | They are used to verify the restored log ([Audit log](audit.md)). |
| `fingerprint` line from `hirzlad init` | Your operations documentation | To send it to members ([Accounts](comptes.md)). |

`hirzlad.lock` is an empty lock file: there is no need to back it up, as `hirzlad` recreates
it. `records.log.tmp`, if it exists, is a rewrite in progress: `hirzlad` deletes it at startup.

**The seal shares are not part of the backup.** They stay with the trustees. Without the
quorum of shares, a backup cannot be unsealed; with the shares and the backup together, anyone
can unseal the server. Never store them together.

## Obtaining a consistent copy { #obtenir-une-copie-coherente }

`hirzlad` rewrites `records.log` in full at unsealing and as soon as 64 MiB are waiting to be
purged (temporary file, then renaming), and writes `hirzlad.seal` the same way. A hot copy can
therefore capture an intermediate state.

The safe method is a **cold** copy:

1. Stop the server: `hirzlad admin arreter $ADM` (or `systemctl stop hirzlad`).
2. Copy the entire data directory, for example with `tar` or `rsync -a`.
3. Restart the server and have the trustees unseal it ([Seal](sceau.md)).

Every shutdown therefore requires an unsealing. A file system snapshot (LVM, ZFS, Btrfs) taken
in one go of the whole data directory gives an image equivalent to an abrupt shutdown, from
which `hirzlad` can recover (an incomplete record is truncated at startup); this method is not
described by the project, so test it before relying on it.

## What a restore implies { #ce-quimplique-une-restauration }

Workstations do not take the server at its word. Each one replicates the **key transparency
log** and keeps the last signed head it has verified. Restoring a backup means presenting a
log that is shorter than the one these workstations have already seen.

| What happens | Detail |
| --- | --- |
| Detection | Any workstation that synchronised after the date of the backup notices that the log has become shorter and flags it as **suspect**. |
| Effect on these workstations | “Registre suspect : partage suspendu” (*Suspect log: sharing suspended*). No more new shared lockers, no more new role grants or new key envelopes. Reading and writing in existing lockers continue. |
| Duration | **Permanent.** A suspect log does not become healthy again on its own, and no command or screen currently provides a way out. |
| Workstations not affected | A workstation that has not synchronised since the backup, or a new workstation that joins afterwards, detects nothing. |
| Lost data | Operations received after the backup are missing on the server. According to the protocol, each workstation resends its own published operations that the server has lost: recovery depends on the workstations still in service, and the project does not describe it as a proven restore procedure. |

Even the most recent backup triggers the alert as soon as a workstation has synchronised after
it. Moreover, the server does not itself detect that its `records.log` has been truncated or
replaced with an older version: only the workstations see it.

!!! warning "Limitation"
    Leaving the “suspect log” state is not coded. The specification provides for an explicit
    decision by the administrator (change of server, or a new pinned server key) but no tool
    implements it. After a restore, the affected workstations remain with sharing suspended.

## Recommendations { #recommandations }

- **Avoid having to restore.** Put the data directory on redundant storage (RAID, replicated
  volume) and monitor disk space: this is the main protection, because `hirzlad` does not
  replicate itself.
- **Back up all the same**, cold, at regular intervals and before each update: a backup
  remains the only fallback if the disk is lost entirely.
- **Before restoring**, weigh the consequence: workstations that have synchronised since then
  will flag the log as suspect, with no way back. If the original server is merely
  unavailable, prefer repairing it.
- **After a restore**, warn all members: explain the “Registre suspect” alert, ask them to
  synchronise, and list the affected workstations. Record the restore (date of the backup,
  date back in service) so that the alert can be matched to a known action rather than an
  attack.
- **Verify the restored audit log** with the checkpoints you kept: it is shorter too, and a
  `--known-checkpoint` later than the backup will be refused, which is expected.
- If the suspect state blocks teamwork, the only way out today is to install a new server.
  A vault already connected to one server cannot join another: each member creates a new vault
  connected to the new server ([Several vaults](../utiliser/plusieurs-coffres.md)), then the
  shared lockers are recreated and shared again, and their secrets re-entered. Encrypted export
  does not yet apply to shared lockers. This migration is heavy: it alone is reason enough to
  avoid restores.

See also [Quarantine, freezing, suspect log](../equipe/alertes.md) for what members see, and
[Threat model and limitations](../securite/modele-de-menace.md).
