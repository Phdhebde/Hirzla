---
title: Vaults, unlocking and recovery from the command line
description: "Create, unlock and lock a password vault with hirzla: multiple vaults, Windows Hello, Touch ID, FIDO2, recovery kit."
---

# Vaults, unlocking and recovery

This page describes the `hirzla` commands that create, unlock and lock a vault, manage several
vaults on one workstation, add hardware unlock methods, create a recovery kit, change the
master password and delete a vault. For where the CLI is installed and how the vault is chosen
(`--coffre`), see [Getting started](index.md).

## Creating and unlocking a vault { #creer-et-ouvrir-un-coffre }

### `init` { #init }

Creates the vault and unlocks it. The new master password is requested twice.

```text
hirzla init [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--kdf-memory` | KiB | calibrated by the core | Argon2id memory (65,536 to 4,194,304 KiB). Goes with `--kdf-passes`. |
| `--kdf-passes` | number | calibrated by the core | Argon2id passes (3 to 64). Goes with `--kdf-memory`. |
| `--kdf-lanes` | number | 1 | Argon2id parallelism (1 to 16). Not shown in the CLI help. |

`init` creates the vault at the default location, or at the one given by `--vault`. If the
target vault is already registered in the vault list, `init` points you to
`hirzla coffres creer`.

```sh
hirzla init
```

`init` does not impose a minimum length on the master password: choose it with care
([Choosing a master password](../guides/mot-de-passe-maitre.md)).

### `unlock` { #unlock }

Unlocks the vault with the master password. Starts the core if needed.

```text
hirzla unlock
hirzla unlock --materiel [RANG]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--materiel` | optional `RANG` (rank) | first usable method | Unlocks with Windows Hello, Touch ID or a FIDO2 security key instead of the password. Since 1.1.0. |

With `--materiel`, the FIDO2 key's PIN is requested if the key requires one, then the CLI
displays the gesture instruction (“Touchez votre clé…”, *Touch your key…*). If this fails, the
master password still unlocks the vault.

Response: “Coffre ouvert. Verrouillage automatique après N s d'inactivité.” (*Vault unlocked.
Automatic lock after N s of inactivity.*)

```sh
hirzla unlock --materiel
```

A vault bound to another workstation (see [`methods bind`](#methods-bind-et-methods-unbind))
cannot be unlocked here with the password alone: the CLI points you to `hirzla recovery unlock`.

### `lock`, `stop`, `status` { #lock-stop-status }

```text
hirzla lock
hirzla stop
hirzla status
```

| Command | Effect |
| --- | --- |
| `lock` | Locks the vault. Response: “Coffre verrouillé.” (*Vault locked.*) |
| `stop` | Locks the vault and stops the core. |
| `status` | Displays the target vault (alias and path if it is registered), the core version, the state, the automatic lock, clipboard clearing, and the memory protections (locked memory, dumps forbidden, tracing forbidden). |

These three commands take no options and reply without error if the core is stopped.

On Linux, `status` warns if the core's memory could not be locked (the system's
`LimitMEMLOCK` limit).

### `settings` { #settings }

Displays the vault settings; with an option, changes them and then displays them.

```text
hirzla settings [--verrouillage S] [--presse-papiers S] [--veille oui|non] [--session oui|non]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--verrouillage` | seconds, 30 to 86,400 | 300 | Delay before automatic lock after inactivity. `0` restores the default delay. |
| `--presse-papiers` | seconds, 5 to 600 | 30 | Delay before the clipboard is cleared. |
| `--veille` | `oui` or `non` | `oui` | Locks when the system goes to sleep. |
| `--session` | `oui` or `non` | `oui` | Locks when the session is locked. |

`yes`, `no`, `1` and `0` are also accepted.

```sh
hirzla settings --verrouillage 600 --presse-papiers 15
```

## Master password { #mot-de-passe-maitre }

### `passwd` { #passwd }

Changes the master password. The current password is requested, then the new one twice (at
least 12 characters when it is entered at the terminal).

```text
hirzla passwd
```

No options. Response: “Mot de passe maître changé.” (*Master password changed.*)

```sh
hirzla passwd
```

See also [Recovery kit and master password](../utiliser/recouvrement.md).

## Unlock methods { #methodes-de-deverrouillage }

Since version 1.1.0, a vault can also be unlocked with Windows Hello, Touch ID or a FIDO2
security key (which must support the `hmac-secret` extension). The master password always
remains valid. A vault accepts at most 8 methods. See
[Lock and unlock](../utiliser/deverrouillage.md).

### `methods` { #methods }

Lists the vault's methods, with their rank, and those that can be added on this workstation.

```text
hirzla methods
```

```sh
hirzla methods
```

### `methods add` { #methods-add }

Adds a hardware method. The vault must be unlocked; the master password is requested again,
then the gesture (and the PIN of a FIDO2 key if it asks for one).

```text
hirzla methods add hello|touchid|fido2 [--accepter-risque-classique]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--accepter-risque-classique` | none | absent | Required for `hello` and `touchid`. Without it, the CLI displays the warning and refuses. |

Windows Hello and Touch ID rely on classical cryptography: someone who had read the method's
public key in your session and later had access to a quantum computer could recover that
method's secret and unlock a copy of the vault taken that day without the master password. FIDO2
keys do not carry this risk.

Response: “X ajouté au rang N. Le mot de passe maître reste valable.” (*X added at rank N. The
master password remains valid.*)

```sh
hirzla methods add fido2
```

The CLI does not add a TPM method: it is not shipped.

### `methods remove` { #methods-remove }

Removes a hardware method. Only the most recently added method can be removed.

```text
hirzla methods remove RANG
```

```sh
hirzla methods remove 2
```

### `methods bind` and `methods unbind` { #methods-bind-et-methods-unbind }

Since 2.1.0. Binds the vault to this workstation: the master password alone no longer unlocks it
on another device. On this workstation, nothing changes when unlocking. Among computers, only
the Mac (Secure Enclave) supports this. These commands exist only on the command line.

```text
hirzla methods bind [--sans-kit]
hirzla methods unbind
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--sans-kit` | none | absent | Agrees to bind a vault that has no recovery kit. Without a kit, the vault is lost with the workstation (Mac erased, motherboard replaced). |

The master password is requested in both cases. `unbind` gives the master password back the
ability to unlock the vault on any workstation.

```sh
hirzla recovery create 2 3 /Volumes/USB
hirzla methods bind
```

## Recovery kit { #kit-de-recouvrement }

A kit splits the ability to unlock the vault into N shares, of which T are enough (threshold
secret sharing). It is used if you forget the master password or lose the workstation of a
bound vault. See [Recovery kit and master password](../utiliser/recouvrement.md).

```text
hirzla recovery status
hirzla recovery create T N DOSSIER
hirzla recovery unlock PART…
hirzla recovery remove
```

| Command | Effect |
| --- | --- |
| `recovery status` | “Kit id : T parts sur N rouvrent le coffre.” (*Kit id: T shares out of N unlock the vault.*), or that there is no kit. |
| `recovery create T N DOSSIER` | Creates a kit of N shares (16 at most) of which T are enough (at least 2). Writes the files `hirzla-part-<kit>-<i>.hirzla-part` to DOSSIER, readable only by you, never overwriting a file. Any previous kit stops working. |
| `recovery unlock PART…` | Unlocks the vault with T shares, then asks twice for a new master password (at least 12 characters at the terminal). Starts the core if needed. |
| `recovery remove` | Removes the kit: its shares no longer unlock the vault. |

```sh
hirzla recovery create 2 3 ./kit
hirzla recovery unlock /media/cle1/hirzla-part-1a2b-1.hirzla-part /media/cle2/hirzla-part-1a2b-2.hirzla-part
```

Give each share to a different person or place, never all of them in the same location.

## Several vaults { #plusieurs-coffres }

Since version 2.1.0, a workstation can hold up to 16 vaults. Each has its own core, master
password and methods, and is unlocked independently. The `coffres` commands ignore `--coffre`
and do not unlock any vault (except `coffres supprimer`). See
[Several vaults](../utiliser/plusieurs-coffres.md).

A vault's alias (1 to 64 bytes) can be read without unlocking the vault: do not put anything
confidential in it.

### `coffres` { #coffres }

Lists the registered vaults and their state. Queries each running core, starts none.

```text
hirzla coffres
```

Each line shows `*` for the default vault, the alias, the identifier, the state (unlocked,
locked, core stopped, file missing, another vault listening, core unreachable), the mode (Self,
or Server with its address) and the file path.

```sh
hirzla coffres
```

### `coffres ajouter` { #coffres-ajouter }

Registers an existing vault under an alias.

```text
hirzla coffres ajouter ALIAS FICHIER [--defaut]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--defaut` | none | absent | Makes it the default vault. |

```sh
hirzla coffres ajouter perso ~/coffres/perso.hirzla --defaut
```

### `coffres creer` { #coffres-creer }

Creates an additional vault and registers it. The new master password is requested twice. The
vault stays locked: unlock it with `hirzla --coffre ALIAS unlock`.

```text
hirzla coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `FICHIER` | path | next to the default vault | Location of the new vault. |
| `--defaut` | none | absent | Makes it the default vault. |
| `--kdf-memory`, `--kdf-passes`, `--kdf-lanes` | see [`init`](#init) | calibrated by the core | Argon2id cost. |

```sh
hirzla coffres creer travail
hirzla --coffre travail unlock
```

### `coffres rejoindre` { #coffres-rejoindre }

Creates a vault and attaches it to the `hirzlad` server of an invitation link, with a new
account. If attaching fails, the vault is kept and registered.

```text
hirzla coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `LIEN` | text `hirzla-invitation:…` or `@FICHIER` | none | Link supplied by the server administrator. |
| `FICHIER` | path | next to the default vault | Location of the new vault. |
| `--defaut` | none | absent | Makes it the default vault. |

```sh
hirzla coffres rejoindre equipe @invitation.txt
```

See [Join a server](../equipe/index.md).

### `coffres enroler` { #coffres-enroler }

Adds this device to **your existing account** on the link's server. Requires a terminal.

```text
hirzla coffres enroler ALIAS LIEN [FICHIER] [--defaut]
```

Options: as for `coffres rejoindre`.

Steps:

1. The CLI displays a check code.
2. From a device that is already enrolled, certify this device with
   `hirzla appareil ajouter CODE` (see [Server and devices](serveur.md#appareil-ajouter)).
   The CLI waits 10 minutes at most.
3. Compare the fingerprint displayed, type `oui`, then choose the master password for this
   vault twice.

```sh
hirzla coffres enroler portable "hirzla-invitation:…"
```

### `coffres renommer`, `coffres defaut`, `coffres retirer` { #coffres-renommer-coffres-defaut-coffres-retirer }

```text
hirzla coffres renommer ALIAS NOUVEL_ALIAS
hirzla coffres defaut ALIAS
hirzla coffres retirer ALIAS
```

| Command | Effect |
| --- | --- |
| `coffres renommer` | Changes the alias of a registered vault. |
| `coffres defaut` | Chooses the vault used by commands run without `--coffre`. |
| `coffres retirer` | Stops the vault's core and removes it from the list. The file is not deleted; its path is displayed as a reminder. |

```sh
hirzla coffres defaut travail
```

## Deleting a vault { #supprimer-un-coffre }

### `coffres supprimer` { #coffres-supprimer }

Since 2.2.0. Erases the vault from this device: its file, its Server mode annex and the keys of
its hardware methods. Requires a terminal (input and standard error).

```text
hirzla coffres supprimer ALIAS
```

No options. Steps:

1. The CLI displays a warning and makes you wait 5 seconds.
2. Type the vault's alias again.
3. The vault is locked, then the master password is requested.

Response: “Coffre « ALIAS » supprimé de cet appareil.” (*Vault “ALIAS” deleted from this
device.*)

```sh
hirzla coffres supprimer ancien
```

!!! warning "Limitation"
    Deletion does not guarantee physical erasure of the data (SSDs, journaling file systems,
    backups). In Server mode, the device remains enrolled on the server: revoke it from another
    device (`hirzla appareil revoquer`). See
    [Delete a vault](../utiliser/supprimer-un-coffre.md).
