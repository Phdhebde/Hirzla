---
title: Audit log and SIEM
description: Verify the chained, signed audit log of hirzlad, the Hirzla password manager server, and export it as CEF, JSON or syslog to your SIEM.
---

# Audit log and SIEM

This page explains what the `hirzlad` audit log contains, how to verify it with
`hirzla-audit-verify` and how to forward its contents to a SIEM.

## The log { #le-journal }

| Property | Value |
| --- | --- |
| File | `DATA/audit/server.log` (under the `--data` directory), created at the first unsealing |
| Chaining | Each entry carries the SHA3-256 hash of the previous one: removing, inserting, moving or modifying an entry breaks the chain |
| Signature | A checkpoint signed with the server key (hybrid ECDSA P-384 and ML-DSA-87 signature) every 64 entries, and on demand (`hirzlad admin point-de-controle`) |
| Writing | Each entry is written to disk before the reply to the workstation |
| Readability | In clear, without a key: it contains no secret, but it does contain metadata (IP addresses, identifiers of members, devices, lockers and operations) |
| Availability | Since version 1.0.0 |

The log can be read even while the server is sealed. Protect it as personal data: it shows who
connected, from where and when.

## Main events { #evenements-principaux }

| Code | Event | When |
| --- | --- | --- |
| 1 | `session_opened` | A device authenticates (member, device, IP address). |
| 2 | `session_closed` | Its session ends. |
| 3 | `authentication_failed` | An authentication fails. Reason: `bad_signature`, `unknown_device`, `revoked`, `bad_certificate` or `protocol`. |
| 10 | `operation_accepted` | The server accepts an operation in a locker. The type of a data operation stays sealed; only the type of a control operation is visible. |
| 12 | `operation_quarantined` | An operation concurrent with a removal goes into quarantine. |
| 14 | `locker_pulled` | A device downloads a locker. |
| 20, 21 | `role_granted`, `role_revoked` | A role is granted or revoked in a locker. |
| 22 | `locker_key_rotated` | A locker's key is rotated. |
| 23, 24 | `device_added`, `device_revoked` | A device is enrolled or revoked. |
| 25 | `quorum_changed` | A locker's quorum changes. |
| 40, 41 | `admin_login`, `admin_login_failed` | Connection to the administration port, successful (identifier derived from the client certificate, address) or refused. |
| 42 | `account_created` | `hirzlad admin creer-compte` creates an account. |
| 45 | `admin_events_dropped` | Administration connections seen while the server was sealed could not be kept (version 2.2.0). |
| 50 | `log_started` | First entry in the log. |
| 51 | `log_resumed` | Resumption after a restart; states whether an incomplete record was truncated. |

Version 2.3.0 adds `account_kind_set` (26), `org_policy_changed` (27) and the failure reason
`expired`. The full catalogue is in
[`docs/evenements.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) (in French).

Watch first for: `admin_login_failed`, `admin_events_dropped`, bursts of
`authentication_failed` and any unexpected `admin_login`.

!!! info "Next version"

    **Rotation** (ADR 0102). Beyond 64 MiB (option `--audit-file-max-mib`), the server closes
    `server.log`, renames it `audit/server-<date>-<identifier>.log` and starts a new
    `server.log`, whose first entry names the previous one and its last head. Sequences start
    again at 0. **The server never deletes a closed file**: copy them off the server, then delete
    them according to your retention period.

    **Grouped failures.** Beyond 8 failures in 10 minutes for the same source or the same
    device, the following ones are counted in a single event:

    | Code | Event | What to do |
    | --- | --- | --- |
    | 4 | `authentication_failures_grouped` | With `ip`: limit or block the source at the firewall, or fix the workstation. With `device`: find that device, revoked or expired. With neither: attack from more than 256 sources, filter upstream. |
    | 46 | `admin_login_failures_grouped` | Always abnormal: the administration port must be reachable only from administration workstations. |

    Also monitor the disk space of the data directory.

!!! warning "Limitation"
    Some types in the catalogue are never emitted by the server: `operation_rejected` (11),
    `quarantine_resolved` (13), `decoy_triggered` (35), `account_disabled` (43),
    `policy_changed` (44), `audit_viewed` (52), `audit_exported` (53), `device_log_ingested` (54).
    No event marks the server shutting down.

## Getting the server verification key { #obtenir-la-cle-de-verification-du-serveur }

`hirzla-audit-verify` checks signatures with the server's public verification key
(2,691 bytes), passed to `--key`. No command exports it: it is stored in clear in the
`hirzlad.seal` header, under key 6 of the CBOR structure. The short Python script below
extracts it; it only copies bytes.

```python
# extraire-cle.py: copies the server verification key out of hirzlad.seal
import sys
entete = open(sys.argv[1], "rb").read()
marque = b"\x06\x59\x0a\x83"  # key 6, byte string of 2,691 bytes
i = entete.find(marque)
if i < 0 or entete.find(marque, i + 1) >= 0:
    sys.exit("clé introuvable ou ambiguë")
open(sys.argv[2], "wb").write(entete[i + 4:i + 4 + 2691])
```

1. Copy `hirzlad.seal` off the server, then extract the key:

    ```sh
    python3 -I extraire-cle.py hirzlad.seal cle-serveur.bin
    sha384sum cle-serveur.bin
    ```

2. Compare the output of `sha384sum` with `server_key_fingerprint`, noted at initialisation,
   or with “Empreinte de la clé du serveur” (*server key fingerprint*) in `hirzlad admin etat`.
   They must be identical. `hirzla-audit-verify` also displays this fingerprint on every check.
3. Keep `cle-serveur.bin` off the server, together with the verification tool.

## Verifying the log { #verifier-le-journal }

```sh
hirzla-audit-verify --key cle-serveur.bin server.log
```

```text
Journal valide.
Journal          : 6142d1285629a806e2e092a066d35754
Gardien          : server
Empreinte de clé : 82d19af0…8410e9c
Séquences        : 0 à 6
Événements       : 7 visibles, 0 masqués
Points de contrôle : 2 (dernier : 6)
…
```

Exit codes: 0 valid log, 1 invalid log, 2 usage or read error. A refusal names the sequence
at fault (`chaîne rompue à la séquence 12…`).

### Verifying a copy taken while the server is running { #verifier-une-copie-prise-serveur-en-marche }

The tool requires the file to end with a signed checkpoint. A copy of the log of a running
server usually ends with entries that are not signed yet, and it is refused
(`événements non couverts par un point de contrôle à partir de la séquence …`).
Proceed as follows, from the administration workstation:

1. Have a checkpoint signed and keep it off the server:

    ```sh
    hirzlad admin point-de-controle $ADM --sortie point-20261212.bin
    ```

2. Copy `audit/server.log` off the server (for example `ssh hote sudo cat …`).
3. Truncate the copy right after this checkpoint:

    ```python
    # couper.py: truncates a copy of the log after a known checkpoint
    import sys
    journal = open(sys.argv[1], "rb").read()
    point = open(sys.argv[2], "rb").read()
    i = journal.rfind(point)
    if i < 0:
        sys.exit("point de contrôle absent de cette copie")
    open(sys.argv[3], "wb").write(journal[:i + len(point)])
    ```

    ```sh
    python3 -I couper.py server.log point-20261212.bin extrait.log
    hirzla-audit-verify --key cle-serveur.bin --known-checkpoint point-20261212.bin extrait.log
    ```

With `--known-checkpoint`, the tool also checks that the checkpoint kept off the server is
indeed in the log: a log truncated or rewritten since then is refused
(`la tête connue de la séquence … est absente`). Keep successive checkpoints: the option can be
repeated, and every past checkpoint must be found in the log.

!!! info "Next version"

    `hirzla-audit-verify` accepts several logs, from oldest to newest, and checks that each one
    continues the previous one. A file missing in the middle of the series is refused.

    ```sh
    hirzla-audit-verify --key cle-serveur.bin server-*.log extrait.log
    ```

!!! note "Tool 2.2.0 or earlier"
    Since version 2.3.0, `--known-checkpoint` accepts as is the file written by
    `hirzlad admin point-de-controle`. A `hirzla-audit-verify` 2.2.0 or earlier refuses its first
    two envelope bytes (`82 02`) with `Journal invalide : fichier mal formé ou non canonique.`:
    update the tool, or strip these two bytes (`tail -c +3`).

## Exporting to a SIEM { #exporter-vers-un-siem }

`hirzla-audit-verify --export` writes the log **to standard output**, only after a successful
verification (the summary then goes to standard error):

| Format | Option | Content |
| --- | --- | --- |
| JSON | `--export json` | One object per line, with `seq`, `time`, `event`, `code`, `severity`, `fields`; checkpoints carry their full encoding (`cbor`), reusable with `--known-checkpoint` |
| CEF | `--export cef` | One CEF line (version 0, vendor `Hirzla`) per entry and per checkpoint |
| syslog | `--export syslog` | RFC 5424 messages, framed according to RFC 5425 (length prefix), facility 13; `--syslog-host` fills the HOSTNAME field (`-` by default) |
| Native | `--export native` | The log itself, re-encoded (useful with `--scope-locker`) |

`--scope-locker ID` (repeatable) keeps only the events of one locker; the others are masked,
and the chain remains verifiable. Useful for handing an auditor the part that concerns them.

`hirzlad` itself sends nothing: export is an offline batch process.

!!! warning "Not yet available"
    Specified (ADR 0022) but not yet coded: continuous forwarding of the log via syslog over TLS.
    Neither `hirzlad` nor `hirzla-audit-verify` opens a connection. The structured data
    identifier of the syslog messages (`hirzla@32473`) is provisional.

??? example "Example: feeding a SIEM through a file (to adapt)"
    This script runs on the administration workstation, for example every hour from a systemd
    timer or `cron`. It verifies the log and appends only the new entries to a JSON Lines file,
    which your SIEM agent (rsyslog `imfile`, Filebeat, Fluent Bit…) reads and forwards over its
    own encrypted channel. It assumes `jq` is installed.

    ```sh
    #!/bin/sh
    set -eu
    D=/srv/hirzla-audit
    A=/var/lib/hirzlad/audit
    T=$(date -u +%Y%m%dT%H%M%SZ)
    ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac $D/ac-admin.pem \
         --certificat $D/administrateur.pem --cle $D/administrateur.key"

    hirzlad admin point-de-controle $ADM --sortie "$D/points/$T.bin"
    ssh hirzlad-hote sudo cat "$A/server.log" > "$D/copies/$T.log"
    python3 -I "$D/couper.py" "$D/copies/$T.log" "$D/points/$T.bin" "$D/copies/$T.extrait"

    # Files closed by rotation: copied only once.
    for F in $(ssh hirzlad-hote sudo ls "$A"); do
        case "$F" in server-*.log) ;; *) continue ;; esac
        [ -e "$D/fermes/$F" ] && continue
        ssh hirzlad-hote sudo cat "$A/$F" > "$D/copies/$F.part"
        mv "$D/copies/$F.part" "$D/fermes/$F"
    done
    set -- "$D"/fermes/server-*.log
    [ -e "$1" ] || shift

    hirzla-audit-verify --key "$D/cle-serveur.bin" --known-checkpoint "$D/points/$T.bin" \
        --export json "$@" "$D/copies/$T.extrait" > "$D/copies/$T.jsonl" 2> "$D/copies/$T.resume"

    # Last sequence already forwarded, per log.
    [ -e "$D/etat.json" ] || echo '{}' > "$D/etat.json"
    jq -c --slurpfile etat "$D/etat.json" \
        'select(.type == "entry" and .seq > ($etat[0][.log] // -1))' \
        "$D/copies/$T.jsonl" >> "$D/siem/hirzlad-audit.jsonl"
    jq -n --slurpfile etat "$D/etat.json" \
        'reduce (inputs | select(.type == "entry")) as $e ($etat[0]; .[$e.log] = $e.seq)' \
        "$D/copies/$T.jsonl" > "$D/etat.json.part"
    mv "$D/etat.json.part" "$D/etat.json"
    ```

    If the log is invalid, `hirzla-audit-verify` exits with code 1, writes nothing and the
    script stops: treat this stop as an alert.

## See also { #voir-aussi }

- [`hirzla-audit-verify` reference](reference.md)
- [Known limitations](limites.md): continuous export not coded
- [ADR 0022, syslog over TLS transport](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) (in French)
