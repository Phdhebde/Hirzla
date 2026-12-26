---
title: Administering hirzlad, overview
description: What hirzlad, the self-hosted blind server of the Hirzla password manager, does and does not do, and the Linux prerequisites for installing it.
---

# Administering `hirzlad`: overview

`hirzlad` is the server for Hirzla's Server mode, a self-hosted post-quantum password manager.
It relays and orders operations already encrypted by the workstations, keeps the register of
public keys and a signed audit log. It is **blind**: it receives, stores and logs no secret in
clear and no key capable of decrypting one.

This section is for the server administrator. It describes the published version 2.4.0;
anything that only exists on the development branch is flagged.

## What `hirzlad` does { #ce-que-fait-hirzlad }

| Function | Detail |
| --- | --- |
| Synchronisation | Receives, orders and redistributes the encrypted and signed operations of shared lockers. Each workstation's personal locker is never synchronised. |
| Directory and transparency log | Keeps the public keys of members and their devices in an append-only log, each signed head of which the workstations verify. |
| Mail between workstations | Carries approval requests between owners and the enrolment packages of a new device, sealed end to end. |
| Audit log | Writes a chained and signed log of connections, accepted operations and administrative actions ([Audit log](audit.md)). |
| Quorum seal | Protects its own root key by splitting it among trustees; it always starts sealed ([Seal](sceau.md)). |
| Bounds and quotas | Limits connections, frame size and the volume stored per locker ([Limits](limites.md)). |

## What `hirzlad` does not do { #ce-que-hirzlad-ne-fait-pas }

| What it does not do | Consequence for you |
| --- | --- |
| Read a secret | No locker key ever reaches it. A fully compromised server unseals nothing. |
| Open an outbound connection | No telemetry, no online check, no name resolution. It works on an air-gapped network. |
| Read a configuration file | Everything goes through command-line options. No environment variable is read. |
| Choose a default port | `--listen` and `--admin-listen` are mandatory. |
| Produce TLS certificates | You provide the certificates and authorities in PEM format ([Install](installer.md)). |
| Create its system user or a systemd unit | No script or unit is shipped. The [Install](installer.md) page gives an example. |
| Disable or delete an account | No command allows this ([Accounts](comptes.md)). |
| Export the log to a SIEM continuously | Export is done offline by `hirzla-audit-verify` ([Audit log](audit.md)). |
| Replicate itself | A single node, without high availability ([Limits](limites.md)). |
| Update itself | You replace the binary yourself ([Updating](mise-a-jour.md)). |

## Deployment diagram { #schema-de-deploiement }

`hirzlad` listens on two separate TCP ports, both using TLS 1.3 with a hybrid key exchange
(`SecP384r1MLKEM1024`, classical and post-quantum):

| Who connects | Port | Option | Authentication |
| --- | --- | --- | --- |
| Members' workstations (application, command line, extension via the core) | Device port | `--listen IP:PORT` | Server certificate issued by your site's authority; each device then proves its key |
| Administrators and trustees (`hirzlad admin`) | Administration port | `--admin-listen IP:PORT` | Server certificate, plus a mandatory **client certificate** issued by `--admin-client-ca` |

```text
 Members' workstations                      Administration workstation
 (Windows, macOS, Linux)                    (hirzlad admin)
        |                                          |
        | hybrid TLS 1.3                           | hybrid TLS 1.3
        |                                          | + client certificate
        v                                          v
 +--------------------------------------------------------------+
 |  device port                   administration port           |
 |  --listen 192.0.2.10:7443      --admin-listen 10.0.0.10:7444 |
 |                                                              |
 |                          hirzlad                             |
 |                                                              |
 |  data directory (--data):                                    |
 |  hirzlad.seal, records.log, audit/server.log, hirzlad.lock   |
 +--------------------------------------------------------------+
                  no outbound connection
```

The addresses in this diagram are examples. The workstation uses port 7443 when the
`hirzla://HÔTE` link does not specify one; choosing 7443 for `--listen` therefore saves writing
it in the invitation link.

## Prerequisites { #prerequis }

| Item | Requirement |
| --- | --- |
| System | Linux x86-64 with the glibc C library. The binary is built on Ubuntu 22.04 and dynamically linked against glibc: use a distribution at least as recent. The exact minimum version is not documented. |
| File | `hirzlad-<version>-linux-x86_64.tar.gz`, from the [releases page](https://github.com/Phdhebde/Hirzla/releases/latest), [verified](../securite/verifier.md). |
| Memory | Size it according to the volume stored: at unsealing, `hirzlad` reads its entire state back into memory, including the chunks of attached files. The quota is 4 GiB of operations and 1 GiB of chunks per locker ([Limits](limites.md)). |
| Disk | The volume of the data, plus as much again for the periodic rewrite of the log (`records.log.tmp`, then renaming): allow about twice the size of `records.log`. |
| Network | One IP address reachable by the workstations, another (or a dedicated interface) for administration. The listen options only accept **literal IP addresses**. |
| Certificates | One certification authority for the device port, one for administration, in PEM format ([Install](installer.md)). |
| Trustees | Several trusted people to hold the shares of the seal ([Seal](sceau.md)). |
| Outbound access | None. |

!!! warning "Limitation"
    The server has no dedicated monitoring: no metrics, no health probe, no operations log.
    Its only outputs are two lines on standard error at startup, `hirzlad admin etat` and the
    audit log.

## Pages in this section { #pages-de-cette-partie }

1. [Installing and initialising `hirzlad`](installer.md)
2. [Seal, trustees and unsealing](sceau.md)
3. [Accounts and invitations](comptes.md)
4. [Audit log and SIEM](audit.md)
5. [Backup and restore](sauvegarde.md)
6. [Updating `hirzlad`](mise-a-jour.md)
7. [Limits, quotas and retention](limites.md)
8. [Command reference](reference.md)

For how things work on the members' side, see [Joining a server](../equipe/index.md) and
[Blind server and key transparency](../securite/serveur-aveugle.md).
