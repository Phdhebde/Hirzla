---
title: Limits, quotas and retention
description: Connection bounds, per-locker quotas, late operation retention and known limitations of hirzlad, the self-hosted Hirzla password manager server.
---

# Limits, quotas and retention

This page gathers the bounds that `hirzlad` enforces, those you can adjust, how long data is
retained and the known limitations of version 2.4.0.

## Adjustable connection bounds { #bornes-de-connexion-reglables }

These `hirzlad serve` options have existed since version 1.0.0 (ADR 0051). A zero, out-of-range
or non-integer value, a per-source bound higher than the total, or an unknown or repeated
option stops startup with code 2, before any key is read.

| Option | Port | Default | Accepted values |
| --- | --- | --- | --- |
| `--max-connections N` | Devices, simultaneous connections | 1,024 | 1 to 65,536 |
| `--max-per-source N` | Devices, per source (IPv4 address or IPv6 /64 prefix) | 32 | 1 to 65,536, at most the total |
| `--auth-timeout SECONDES` | Devices, time allowed to authenticate | 60 | 10 to 3,600 |
| `--admin-max-connections N` | Administration, simultaneous connections | 16 | 1 to 65,536 |
| `--admin-max-per-source N` | Administration, per source | 4 | 1 to 65,536, at most the total |

A site where many workstations go out through the same address (network address translation,
NAT) should raise `--max-per-source`. `hirzlad` creates one thread per connection: also raise
the system's descriptor and task limits (`LimitNOFILE`, `TasksMax` under systemd) if you
increase `--max-connections`. The bounds applied are displayed at startup (`bounds: …`).

## Fixed bounds { #bornes-fixes }

| Bound | Value | Since |
| --- | --- | --- |
| TLS handshake | 10 seconds | 1.0.0 |
| Idle connection | Closed after 15 minutes | 1.0.0 |
| Pause after an accept failure | Progressive, from 50 ms to 1 second | 1.0.0 |
| Frame before authentication (device port) | 64 KiB; beyond that, the connection is cut before reading | 2.2.0 |
| Frame on the administration port | 128 KiB | 2.2.0 |
| Frame after authentication | 16 MiB | 1.0.0 |
| Decoding a frame received from a device | 2^19 CBOR items at most | 2.2.0 |
| Seal share, member key file, link CA certificate | 64 KiB each | 1.0.0 |

## Per-locker quotas { #quotas-par-casier }

Not adjustable. Beyond them, the workstation receives the “quota exceeded” refusal (code 8).

| Quota | Value | Since |
| --- | --- | --- |
| Operations in a locker's log | 1,000,000 | 1.0.0 |
| Bytes of operations in a locker's log | 4 GiB | 1.0.0 |
| Chunks of attached files, counted separately | 1 GiB per locker and 4 GiB for the whole server; beyond that, uploading an attached file is refused, while secret writes continue | 2.4.0 (4 GiB per locker, with no total, in 2.2.0 and 2.3.0) |
| Approval mail between owners | 256 packages per recipient device, kept for 30 days at most | 1.0.0 |

The entire state, including the chunks of attached files, is read back into memory at
unsealing: size the memory according to the volume actually stored, bounded by these quotas.

## Retention and purging { #retention-et-purge }

| Data | Duration | Setting |
| --- | --- | --- |
| Late operations (written by a member or device already removed) | Body kept for 30 days, then no longer served and erased at the next log rewrite | `--late-retention-days`: 8 to 365 days, written in digits only (ADR 0047, ADR 0058) |
| Bodies of operations pruned after a stable compaction | Erased by the full rewrite of the log, at unsealing and as soon as 64 MiB are waiting to be purged | None (ADR 0040) |
| Inactive device | No longer waited for by a compaction after 90 days without connecting | None |
| Enrolment packages for a new device | 10 minutes; 8 KiB per package, 256 in total | None |

Choose `--late-retention-days` **longer than the longest quarantine period** set in your
lockers (7 days by default). The server cannot read this period, which is sealed in the
lockers. The duration applied is displayed at startup (`late operations kept N days`), but not
in `hirzlad admin etat`.

The log rewrite goes through a temporary file: allow about twice the size of `records.log` on
disk.

## Known limitations { #limites-connues }

!!! warning "Limitation"
    **Shutdown on `SIGTERM` without an event.** `hirzlad` does not catch `SIGTERM` or `SIGINT`:
    it stops immediately. Writes already acknowledged are not lost, but no shutdown event is
    recorded in the audit log (ADR 0093, point 5, to be decided).
    `hirzlad admin arreter` stops cleanly.

!!! warning "Limitation"
    **Chunks of attached files are never erased.** The chunks of a file removed from a secret
    stay on the server; only the 1 GiB per-locker quota bounds their growth (ADR 0093, point 4,
    to be decided). Keep an eye on the size of the data directory.

!!! warning "Limitation"
    **No replication or high availability.** `hirzlad` runs on a single node. An outage makes
    synchronisation unavailable until restart and unsealing; workstations keep working on their
    local copy. Three-node replication is specified (ADR 0029) but not coded.

!!! warning "Limitation"
    **HSM or TPM seal not coded.** Only the trustee quorum seal exists. The PKCS#11 and TPM
    variants exist only as an interface, with no option to select them (ADR 0028).

!!! warning "Limitation"
    **Closed audit logs are never purged.** Since version 2.4.0, `audit/server.log` moves to a new
    file beyond 64 MiB, but the server never deletes a closed file. Archive them off the server and
    monitor disk space ([Audit log](audit.md)). Never truncate a log by hand: the chain would be
    broken.

!!! warning "Limitation"
    **No account management after creation.** No command lists, disables or deletes an account
    ([Accounts and invitations](comptes.md)).

!!! warning "Limitation"
    **No monitoring or continuous export.** No metrics, no health probe; the audit log is
    exported in batches with `hirzla-audit-verify`, without syslog forwarding over TLS
    ([Audit log](audit.md)).

!!! warning "Limitation"
    **Restore detected, but no way out coded.** Restoring a backup causes workstations that
    have seen a more recent state to flag the log as suspect, with no exit procedure
    ([Backup and restore](sauvegarde.md)).

!!! warning "Limitation"
    **IP addresses only.** `--listen`, `--admin-listen` and `hirzlad admin --serveur` do not
    accept a host name: `hirzlad` performs no name resolution.

## See also { #voir-aussi }

- [ADR 0051, connection bounds](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) (in French)
- [ADR 0093, quotas, frames, lock and shutdown](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) (in French)
- [ADR 0058, late operation retention](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) (in French)
