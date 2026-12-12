---
title: Seal, trustees and unsealing
description: "How the quorum seal protects the root key of hirzlad, the self-hosted Hirzla server: choosing trustees, keeping shares, unsealing at startup."
---

# Seal, trustees and unsealing

This page explains the `hirzlad` seal and the unsealing procedure that the trustees follow each
time the server starts.

The **seal** protects the server's root key. This key is split using Shamir's scheme among `N`
**trustees**: `T` shares out of `N` are enough to reconstruct it. Each share is signed, and the
server checks the signature against a key pinned at initialisation. The seal has been in place
since version 1.0.0.

## What the seal protects, and what it does not { #ce-que-le-sceau-protege-et-ce-quil-ne-protege-pas }

| The server's root key opens | It does not open |
| --- | --- |
| The storage key, which seals each record of `records.log` a second time | Members' secrets: they are end-to-end encrypted under locker keys the server never holds |
| The server's signing key (transparency log heads, audit log checkpoints) | The keys of members and their devices |

Without a quorum, a copy of the data directory shows only the `hirzlad.seal` header and the
audit log, both in clear, and sealed records.

## Choosing the trustees and the threshold { #choisir-les-depositaires-et-le-seuil }

- The threshold `T` is at least 2; the number of shares `N` ranges from `T` to 255.
- Choose `N` larger than `T` to tolerate trustees being absent or shares being lost: with
  3 out of 5, two shares can be missing.
- Pick people who can be reached quickly: `T` of them are needed at **every** restart,
  including after an outage or an update.
- A trustee does not need to be an administrator, but must be able to hand over their share
  through the administration port, which requires an administrator certificate
  (see below).

The threshold and the number of shares are fixed at initialisation. No command can regenerate
the shares of an existing server.

!!! warning "Limitation"
    A lost share cannot be replaced, and a compromised share cannot be revoked. If fewer than
    `T` shares remain available, the server can no longer be unsealed: a new one must be
    installed, and every member will have to join it.

## Keeping the shares { #garder-les-parts }

- A `share-N.bin` file is a share **in clear**, without a password. Keep it offline, under
  the responsibility of its trustee (physical safe, encrypted medium).
- Never gather `T` shares in the same place outside an unsealing.
- Do not store the shares with the backups of the data directory.
- After initialisation, delete the `--shares-out` folder from the server.

## Unsealing the server { #desceller-le-serveur }

`hirzlad serve` always starts **sealed**. While it is sealed:

- the device port answers “unavailable” to every request;
- the administration port usefully accepts only `etat`, `desceller` and `arreter`.

Each trustee hands over their share from a workstation that holds an administrator certificate
issued by the `--admin-client-ca` authority. Prepare the common options once:

```sh
ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac ac-admin.pem \
     --certificat administrateur.pem --cle administrateur.key"
```

- `--serveur`: IP address and administration port, never a name.
- `--nom`: name in the administration port certificate (it is never resolved).
- `--ac`: authority that issued the administration port certificate.

1. Check the state:

    ```sh
    hirzlad admin etat $ADM
    ```

    ```text
    État : scellé
    Parts reçues : 0
    Serveur : c5ef0db49dc1d6c92d0c09314c1c3577
    Empreinte de la clé du serveur : 82d19af0…8410e9c
    ```

    The fingerprint displayed is the full SHA-384 in hexadecimal (`server_key_fingerprint` at
    initialisation). Compare it with the one you noted down.

2. Each trustee hands over their share:

    ```sh
    hirzlad admin desceller $ADM --part share-2.bin
    ```

    ```text
    Part acceptée.
    État : scellé
    Parts reçues : 1 sur 3
    ```

    The threshold is displayed after the first share is accepted.

3. At the `T`-th share, the server unseals:

    ```text
    Part acceptée.
    État : descellé
    Parts reçues : 0
    ```

    It then reads its entire state back into memory, opens the audit log (creating it at the
    first unsealing), records in it the administration connections seen while it was sealed,
    then serves the workstations. The reload time depends on the volume stored.

4. The trustee deletes their share from the administration workstation if it was not on a
   removable medium.

### Possible refusals { #refus-possibles }

| Message | Cause |
| --- | --- |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Share from another server, modified file, or share already received since startup. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum reached, but the data directory could not be opened. The shares received are forgotten: they must be handed over again. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Incorrect address, `--nom`, `--ac` or client certificate, or network filtering. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Command that requires an unsealed server (`creer-compte`, `point-de-controle`…). |

A share handed over during a startup counts only for that startup. After a shutdown, the count
starts again from zero.

## Administration connections while sealed { #connexions-dadministration-pendant-le-scellement }

The audit log is only opened at unsealing. Connections to the administration port seen before
then (successful and failed) are queued, up to 256 failures and 256 successes, then recorded at
unsealing. Beyond that, the log receives the `admin_events_dropped` event with the number of
events lost (version 2.2.0). Take note of it: it is a sign of repeated attempts on the
administration port.

## Stopping the server { #arreter-le-serveur }

| Means | Effect |
| --- | --- |
| `hirzlad admin arreter $ADM` | Clean shutdown: listening stops, connections finish their request, the process exits. Also works while the server is sealed. |
| `SIGTERM` or `SIGINT` (`systemctl stop`, ++ctrl+c++) | Immediate shutdown. Every acknowledged write is already on disk; an incomplete record is truncated at the next startup. |

No shutdown event is recorded in the audit log; the next startup records `log_resumed`. In both
cases, the server restarts sealed.

!!! warning "Not yet available"
    Specified (ADR 0028) but not yet coded: sealing by hardware module (PKCS#11 HSM) or by
    TPM. Only the quorum seal exists; `init` always chooses it.

## See also { #voir-aussi }

- [Installing and initialising `hirzlad`](installer.md)
- [`hirzlad admin` reference](reference.md)
- [ADR 0028, the `hirzlad` server](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) (in French)
