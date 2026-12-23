---
title: hirzlad and hirzla-audit-verify reference
description: Full reference of the commands and options of hirzlad, hirzlad admin and hirzla-audit-verify, the tools of the self-hosted Hirzla password manager server.
---

# `hirzlad` and `hirzla-audit-verify` reference

This page lists every command and option of the `hirzlad` server, its administration tool
`hirzlad admin` and the verification tool `hirzla-audit-verify`, in version 2.3.0.

Rules common to `hirzlad`:

- No configuration file or environment variable: everything goes through the options.
- Each option takes a value (`--option valeur`), except `--v1` of `invitation`.
- An unknown or repeated option is refused.
- Addresses are written as literal IPs (`192.0.2.10:7443`, `[2001:db8::10]:7443`), never as a
  host name.

## `hirzlad` { #hirzlad }

| Command | Role |
| --- | --- |
| `hirzlad init` | Creates the data directory and the seal shares. Once only. |
| `hirzlad invitation` | Writes the invitation link to standard output. |
| `hirzlad serve` | Starts the server, sealed. |
| `hirzlad admin …` | Administration tool, see below. |
| `hirzlad --version` | Displays `hirzlad: X.Y.Z` on standard error. |

Outputs: messages for the operator go to **standard error**, prefixed with `hirzlad:`; only
`invitation` writes to standard output. Exit codes: 0 success, 2 error (configuration, reading,
refusal), followed by the usage reminder.

### `hirzlad init` { #hirzlad-init }

```text
hirzlad init --data DIR --threshold T --shares N --shares-out DIR
```

| Option | Required | Value |
| --- | --- | --- |
| `--data DIR` | yes | Data directory to create. Refused if it already contains a server or is in use by another `hirzlad`. |
| `--threshold T` | yes | Number of shares needed for unsealing, at least 2. |
| `--shares N` | yes | Number of shares, from `T` to 255. |
| `--shares-out DIR` | yes | Folder in which to write `share-1.bin` to `share-N.bin` (permissions `0600`, never overwritten). |

Output: `server_id` (32 hexadecimal characters), `server_key_fingerprint` (SHA-384 of the
server key, 96 hexadecimal characters), `fingerprint` (fingerprint to send to members,
20 base32 characters), threshold reminder.

### `hirzlad invitation` { #hirzlad-invitation }

```text
hirzlad invitation --data DIR --address hirzla://HOST[:PORT] --ca PEM [--v1]
```

| Option | Required | Value |
| --- | --- | --- |
| `--data DIR` | yes | Data directory. Only the clear header is read: no unsealing, no lock; usable while the server is running. |
| `--address hirzla://HOST[:PORT]` | yes | Address given to workstations. DNS name or IP; without `/`, `@`, `?`, `#`. Without a port, the workstation uses 7443. |
| `--ca PEM` | yes | Certificate of the authority that issued the device port certificate, 64 KiB at most. |
| `--v1` | no | Forces a version 1 link, without a policy locker, for workstations running 2.2.0 or earlier. |

Since version 2.3.0, the link is at version 2 as soon as a policy locker is registered.

### `hirzlad serve` { #hirzlad-serve }

```text
hirzlad serve --data DIR --listen IP:PORT --cert PEM --key PEM
              --admin-listen IP:PORT --admin-cert PEM --admin-key PEM --admin-client-ca PEM
              [--max-connections N] [--max-per-source N] [--auth-timeout SECONDES]
              [--admin-max-connections N] [--admin-max-per-source N]
              [--late-retention-days JOURS]
```

| Option | Required | Default | Value |
| --- | --- | --- | --- |
| `--data DIR` | yes | | Data directory created by `init`. |
| `--listen IP:PORT` | yes | none | Listen address of the device port. |
| `--cert PEM` | yes | | Certificate (chain) of the device port. |
| `--key PEM` | yes | | Private key of this certificate. |
| `--admin-listen IP:PORT` | yes | none | Listen address of the administration port, separate from the device port. |
| `--admin-cert PEM` | yes | | Certificate of the administration port. |
| `--admin-key PEM` | yes | | Private key of this certificate. |
| `--admin-client-ca PEM` | yes | | Authority that issues the administrators' client certificates. |
| `--max-connections N` | no | 1,024 | 1 to 65,536. |
| `--max-per-source N` | no | 32 | 1 to 65,536, at most `--max-connections`. |
| `--auth-timeout SECONDES` | no | 60 | 10 to 3,600. |
| `--admin-max-connections N` | no | 16 | 1 to 65,536. |
| `--admin-max-per-source N` | no | 4 | 1 to 65,536, at most `--admin-max-connections`. |
| `--late-retention-days JOURS` | no | 30 | 8 to 365, in digits (1 to 3). |

!!! info "Next version"

    `--audit-file-max-mib N`: size beyond which the audit log moves to a new file, in MiB. From 1
    to 1,024, 64 by default ([Audit log](audit.md)).

The bounds are checked before any key is read and any port is opened. At startup, `hirzlad`
displays the listen addresses, the sealed state, the late operation retention and the bounds
applied. The process runs until `hirzlad admin arreter` or a signal.

## `hirzlad admin` { #hirzlad-admin }

```text
hirzlad admin COMMANDE OPTIONS [options propres]
hirzlad admin aide
```

Client of the administration port (ADR 0053). Its commands and options stay in French; its
messages follow `HIRZLA_LANG`, then the system language variables, in French, English, Spanish,
Italian or German (ADR 0096). Local files are read and checked **before** connecting: invalid
input sends nothing. Output goes to standard error; code 0 on success, 1 on refusal
(`error: …` in English). `aide`, `--help`, `-h` or no command display
the usage.

### Common options, all required { #options-communes-toutes-obligatoires }

| Option | Value |
| --- | --- |
| `--serveur IP:PORT` | Address of the administration port, never a name. |
| `--nom NOM` | Name in the administration port certificate (never resolved). |
| `--ac PEM` | Authority that issued the administration port certificate. |
| `--certificat PEM` | Your administrator certificate, issued by `--admin-client-ca`. |
| `--cle PEM` | Private key of this certificate. |

### Commands { #commandes }

| Command | Own options | Unsealed server required | Effect |
| --- | --- | --- | --- |
| `etat` | none | no | Displays the state (sealed or unsealed), the shares received (“k sur T”, i.e. k of T, after the first), the server identifier and the SHA-384 fingerprint of its key. |
| `desceller` | `--part FICHIER` (64 KiB at most) | no | Hands over a trustee's share. Displays the state after the share. |
| `creer-compte` | `--membre FICHIER` (64 KiB at most), `--empreinte E` (optional, recommended) | yes | Records the member key exported by `hirzla serveur identite --sortie`. With `--empreinte`, first compares the fingerprint (20 base32 characters, spaces and hyphens ignored) and refuses without creating anything if it differs. |
| `point-de-controle` | `--sortie FICHIER` (never overwritten) | yes | Has a checkpoint of the audit log signed, records it in the log and writes it to the file. |
| `arreter` | none | no | Clean shutdown: listening stops, connections finish, the process exits. |
| `casier-de-politique` | `--casier ID` (32 hexadecimal characters), `--empreinte E` | yes | Since version 2.3.0. Registers the organisation's policy locker, once only. |

### Refusal messages { #messages-de-refus }

| Message | Cause |
| --- | --- |
| `option manquante : --…` | Required option missing. |
| `option inconnue pour COMMANDE : --…` | Option not provided for this command. |
| `--serveur attend une adresse IP:PORT, jamais un nom.` | Host name given to `--serveur`. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Network, `--nom`, `--ac` or client certificate. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Command that requires an unsealed server. |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Invalid share or share already received. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum reached but data directory unreadable; the shares must be handed over again. |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | `--empreinte` does not match the file. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Account already exists or key invalid. |
| `écriture impossible (le fichier existe-t-il déjà ?) : …` | `--sortie` points to an existing file or an inaccessible folder. |

## `hirzla-audit-verify` { #hirzla-audit-verify }

```text
hirzla-audit-verify --key FICHIER [options] JOURNAL
```

Verifies a Hirzla audit log offline: full SHA3-256 chain, checkpoints signed (ECDSA P-384 and
ML-DSA-87) by the given key, last event covered by a checkpoint. Opens no connection and writes
only to its standard outputs.

| Option | Required | Value |
| --- | --- | --- |
| `--key FICHIER` | yes | Keeper's verification key: 2,691 raw bytes or in hexadecimal. Its SHA-384 is displayed in the summary ([getting the server key](audit.md)). |
| `--keeper GARDIEN` | no | Expected keeper: `server` (default) or `device`. |
| `--known-checkpoint FICHIER` | no, repeatable | Checkpoint kept outside the log (raw or hexadecimal CBOR, or the `cbor` field of the JSON export). Also accepts as is the file written by `hirzlad admin point-de-controle` (since version 2.3.0; see [Audit log](audit.md)). |
| `--known-head SEQ:HEX` | no, repeatable | Head known from a trusted source (SIEM): sequence number and 32-byte hash in hexadecimal. |
| `--scope-locker HEX` | no, repeatable | Keeps only the events of this locker (16 bytes in hexadecimal); the others are masked, and the chain remains verifiable. |
| `--export FORMAT` | no | `json`, `cef`, `syslog` or `native`. After verification, writes the log to standard output in this format; the summary goes to standard error. |
| `--syslog-host NOM` | no | HOSTNAME field of syslog messages, `-` by default. |
| `-h`, `--help` | no | Displays the help. |

!!! info "Next version"

    Several logs can be given in a row, from oldest to newest:
    `hirzla-audit-verify --key FICHIER [options] JOURNAL...`. `--known-checkpoint` applies to the
    log named by the checkpoint, which must be among the files given. `--known-head` and
    `--export native` accept only one log.

| Exit code | Meaning |
| --- | --- |
| 0 | Valid log (or help displayed). |
| 1 | Invalid log: `Journal invalide : …` on standard error, with the sequence at fault. |
| 2 | Usage or read error: `Erreur : …` followed by the help. |

Main refusal reasons: `chaîne rompue à la séquence N` (chain broken), `point de contrôle non
signé par la clé épinglée` (checkpoint not signed by the pinned key), `événements non couverts
par un point de contrôle à partir de la séquence N` (events not covered by a checkpoint),
`la tête connue de la séquence N est absente : journal tronqué ou réécrit` (known head missing),
`fichier tronqué` (truncated file), `version ou type d'événement inconnu` (tool older than the
server).

## Data directory { #repertoire-de-donnees }

| File | Role |
| --- | --- |
| `hirzlad.seal` | Clear header (identifier, seal, public verification key, sealed keys, directory version). |
| `records.log` | Sealed records. |
| `records.log.tmp` | Rewrite in progress, deleted at startup if it remains. |
| `audit/server.log` | Audit log, in clear. |
| `audit/server-*.log` | Audit logs closed by rotation, in clear (next version). |
| `hirzlad.lock` | Exclusive lock; do not delete while the service is running. |

Directory version: 5 up to version 2.2.0; 6 since 2.3.0, from the registration of the policy
locker (from `init` for a new server), irreversibly ([Updating](mise-a-jour.md)).
