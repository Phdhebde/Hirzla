---
title: Self-hosted server
description: "hirzlad, the blind self-hosted server of the Hirzla password manager: what it does, Linux requirements, quick start, backups, updates and known limits."
---

# Self-hosted server: `hirzlad`

`hirzlad` is the server for Hirzla's Server mode. It relays and orders operations already
encrypted by the devices, keeps the register of public keys and a signed audit log. It is
**blind**: it never receives, stores or logs any plaintext secret or any key able to decrypt one.
This page describes the published version 2.2.0. The full administration guide is in French:
[Administrer `hirzlad`](https://docs.hirzla.fr/administrer/).

## What `hirzlad` does

| Function | Detail |
| --- | --- |
| Synchronisation | Receives, orders and redistributes the encrypted, signed operations of shared lockers. The personal locker of each device is never synchronised |
| Directory and transparency log | Keeps the public keys of members and their devices in an append-only log, whose every signed head the devices verify |
| Mail between devices | Carries approval requests between owners and enrolment packets for a new device, sealed end to end |
| Audit log | Writes a chained, signed log of connections, accepted operations and administration actions |
| Quorum seal | Protects its own root key by splitting it between trustees; it always starts sealed |
| Bounds and quotas | Limits connections, frame size and volume stored per locker |

## What `hirzlad` does not do

| It does not | Consequence for you |
| --- | --- |
| Read a secret | No locker key reaches it. A fully compromised server unseals nothing |
| Open an outgoing connection | No telemetry, no online check, no name resolution. It works on an isolated network |
| Read a configuration file | Everything goes through command-line options. No environment variable is read |
| Choose a default port | `--listen` and `--admin-listen` are mandatory |
| Produce TLS certificates | You provide the certificates and authorities in PEM format |
| Create its system user or a systemd unit | No script or unit is shipped |
| Disable or delete an account | No command allows it |
| Stream the log to a SIEM | Export is done offline with `hirzla-audit-verify` |
| Replicate itself | A single node, no high availability |
| Update itself | You replace the binary yourself |

`hirzlad` listens on two separate TCP ports, both TLS 1.3 with a hybrid key exchange
(`X25519MLKEM768`): the **devices port** (`--listen`) for members' computers, and the
**administration port** (`--admin-listen`) for administrators and trustees (`hirzlad admin`),
which also requires a **client certificate** issued by `--admin-client-ca`. Devices use port 7443
when the `hirzla://HOST` link does not specify one.

## Requirements

| Item | Requirement |
| --- | --- |
| System | Linux x86-64 with glibc. The binary is built on Ubuntu 22.04 and dynamically linked to glibc: use a distribution at least as recent. The exact minimum version is not documented |
| File | `hirzlad-<version>-linux-x86_64.tar.gz`, from the [releases page](https://github.com/Phdhebde/Hirzla/releases/latest), [verified](verify.md) |
| RAM | Size it to the stored volume: when unsealed, `hirzlad` reloads its whole state into memory. The quota is 4 GiB of operations and 4 GiB of attachment chunks per locker |
| Disk | The data volume, plus as much again for the periodic log rewrite: about twice the size of `records.log` |
| Network | An IP address reachable by the devices, another (or a dedicated interface) for administration. Listen options only accept **literal IP addresses** |
| Certificates | A certificate authority for the devices port, one for administration, in PEM format |
| Trustees | Several trusted people to keep the seal shares |
| Outbound access | None |

## Quick start

The paths (`/opt/hirzlad`, `/var/lib/hirzlad`, `/etc/hirzlad`) and addresses are examples. Each
step is detailed in French on [Installer et initialiser `hirzlad`](https://docs.hirzla.fr/administrer/installer/).

1. Download the archive and `SHA256SUMS`, verify (`sha256sum -c --ignore-missing SHA256SUMS`),
   then install the two executables. `hirzlad` is not in the client manifest: `SHA256SUMS` is the
   reference.

    ```sh
    tar xzf hirzlad-2.2.0-linux-x86_64.tar.gz
    sudo install -d -m 0755 /opt/hirzlad
    sudo install -m 0755 hirzlad-2.2.0-linux-x86_64/hirzlad \
        hirzlad-2.2.0-linux-x86_64/hirzla-audit-verify /opt/hirzlad/
    /opt/hirzlad/hirzlad --version
    ```

2. Create the user and the data directory:

    ```sh
    sudo useradd --system --home-dir /var/lib/hirzlad --shell /usr/sbin/nologin hirzlad
    sudo install -d -m 0700 -o hirzlad -g hirzlad /var/lib/hirzlad
    ```

3. Initialise the server and produce the shares (once only). `--threshold` of `--shares` trustees
   will be needed to unseal the server:

    ```sh
    sudo install -d -m 0700 -o hirzlad -g hirzlad /run/hirzlad-parts
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad init \
        --data /var/lib/hirzlad --threshold 3 --shares 5 \
        --shares-out /run/hirzlad-parts'
    ```

    Note the `fingerprint` line (20 characters): it is the **server fingerprint** that members
    compare when joining. Copy each `share-N.bin` file to a separate medium, hand it to a
    different trustee, then delete the folder: `sudo rm -r /run/hirzlad-parts`.

4. Prepare the TLS certificates (PEM; `hirzlad` produces none) and install them readable by
   `hirzlad` only:

    ```sh
    sudo install -d -m 0750 -o root -g hirzlad /etc/hirzlad/tls
    sudo install -m 0640 -o root -g hirzlad serveur.pem serveur.key admin.pem admin.key \
        ac-admin.pem /etc/hirzlad/tls/
    ```

5. Start the server, with two distinct listen addresses given as literal IP addresses:

    ```sh
    sudo -u hirzlad sh -c 'umask 077; /opt/hirzlad/hirzlad serve \
        --data /var/lib/hirzlad \
        --listen 192.0.2.10:7443 \
        --cert /etc/hirzlad/tls/serveur.pem --key /etc/hirzlad/tls/serveur.key \
        --admin-listen 10.0.0.10:7444 \
        --admin-cert /etc/hirzlad/tls/admin.pem --admin-key /etc/hirzlad/tls/admin.key \
        --admin-client-ca /etc/hirzlad/tls/ac-admin.pem'
    ```

    The server is now **sealed**: it refuses everything from devices until the trustees unseal
    it. A systemd unit example (not shipped) is given on the French page.

6. Unseal: each trustee hands in their share over the administration port.

    ```sh
    ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac ac-admin.pem \
         --certificat administrateur.pem --cle administrateur.key"
    hirzlad admin etat $ADM
    hirzlad admin desceller $ADM --part share-2.bin
    ```

    At the threshold share, the server unseals. After every restart, including an automatic one,
    the server is sealed again and waits for the trustees.

7. Create accounts from each member's public key and produce the invitation link:

    ```sh
    hirzlad admin creer-compte $ADM --membre membre.pub --empreinte "ABCDE FGHIJ KLMNO PQRS2"
    /opt/hirzlad/hirzlad invitation --data /var/lib/hirzlad \
        --address hirzla://coffre.exemple.fr --ca ac-site.pem > invitation.txt
    ```

!!! warning "The shares are in plaintext"
    A `share-N.bin` file is not protected by a password. Anyone who gathers the threshold of
    shares and a copy of the data directory can unseal the server. The shares open no user secret,
    but they expose the metadata the server keeps sealed.

## Backups: read this before restoring

Back up the whole data directory (`hirzlad.seal`, `records.log`, `audit/`), the TLS certificates
and keys, and keep the seal shares **apart**, with the trustees. The safe method is a **cold**
copy: stop the server (`hirzlad admin arreter $ADM`), copy the directory, restart and unseal.

!!! warning "Limitation"
    Devices replicate the key transparency log. Restoring a backup presents a shorter log than the
    one devices that synchronised after the backup have already seen: they mark it **suspect** and
    suspend new sharing. This is **permanent**: no command or screen currently gets out of this
    state. If it blocks team work, the only way out today is to install a new server, have each
    member create a new vault attached to it, and recreate the shared lockers. Prefer redundant
    storage (RAID, replicated volume) so that you never need to restore.

Details: [Sauvegarde et restauration](https://docs.hirzla.fr/administrer/sauvegarde/).

## Updates

`hirzlad` does not update itself. **When the release notes ask you to update the server, do it
before the devices** (as for 2.1.0 and 2.2.0). Always install `hirzla-audit-verify` together with
`hirzlad`: an older version of the tool refuses a log containing an event type it does not know.

1. Read the release notes, download and verify the new archive.
2. Warn the trustees: the server will need to be unsealed after the restart.
3. Stop the server, make a cold backup, replace both executables.
4. Restart, unseal, check with `hirzlad admin etat` and verify the audit log.
5. Then update the devices.

Up to 2.2.0, the data directory stays at version 5: putting back the previous executable is
enough to roll back.

!!! info "Next version"
    Available on the development branch, not yet in a published release (2.2.0). The next version
    moves the data directory to version 6 when the organisation's policy locker is registered; a
    `hirzlad` 2.2.0 or earlier then refuses that directory, irreversibly.

Details: [Mettre à jour `hirzlad`](https://docs.hirzla.fr/administrer/mise-a-jour/).

## Known limits

!!! warning "Limitation"
    - **Stop on `SIGTERM` with no event**: `hirzlad` stops immediately, without losing
      acknowledged writes, but no stop event is written to the audit log. `hirzlad admin arreter`
      stops cleanly.
    - **Attachment chunks never erased**: chunks of an attachment removed from a secret stay on the
      server; only the 4 GiB per locker quota bounds them.
    - **No replication or high availability**: one node. Three-node replication is specified
      (ADR 0029) but not coded. Devices keep working on their local copy during an outage.
    - **HSM or TPM seal not coded**: only the trustee quorum seal exists (ADR 0028).
    - **No audit log rotation**: `audit/server.log` grows without end. Do not truncate it by hand.
    - **No account management after creation**: no command lists, disables or deletes an account.
    - **No monitoring or continuous export**: no metrics, no health probe, no syslog over TLS.
    - **IP addresses only**: `--listen`, `--admin-listen` and `hirzlad admin --serveur` accept no
      host name.

Details: [Limites, quotas et rétention](https://docs.hirzla.fr/administrer/limites/).
