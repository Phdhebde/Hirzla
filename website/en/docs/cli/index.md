---
title: Command line, getting started
description: "Get started with hirzla, the command line of the post-quantum password manager: installation, choosing the vault, scripts, exit codes."
---

# Command line: getting started

`hirzla` is the command line of the Hirzla password vault. It talks to the same core as the
application and opens the same vault: you can read, write and generate secrets from a terminal
or a script, with no network. This page explains where it is installed, how it chooses the vault
and how to use it in a script.

The CLI does not do everything the application does: no CSV import, no passkeys, and it does
not launch SSH or RDP connections (it prints the `ssh` command). Nor does it display attached
files. See [Secrets, TOTP, connections](secrets.md#ce-que-la-cli-ne-fait-pas).

## Where to find `hirzla` { #ou-se-trouve-hirzla }

`hirzla` is installed with the application. It needs its core, `hirzla-core`, placed in the
same folder.

=== "Windows"

    The `.msi` installer places `hirzla.exe` in `C:\Program Files\Hirzla\`. It does not add this
    folder to the `PATH`: call the CLI by its full path, or add the folder to your user
    `PATH`.

    ```powershell
    & "C:\Program Files\Hirzla\hirzla.exe" status
    ```

=== "macOS"

    The CLI is inside the application: `/Applications/Hirzla.app/Contents/MacOS/hirzla`. This
    folder is not in the `PATH`. A symbolic link works, because `hirzla` looks for its core next
    to the real executable, with links resolved:

    ```sh
    sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
    ```

    If you installed Hirzla with Homebrew, check with `which hirzla` whether a link already
    exists.

=== "Linux"

    The `.deb` and `.rpm` packages install `/usr/bin/hirzla`, which is already in the `PATH`.

    For other distributions, the release contains an archive
    `hirzla-cli-<version>-linux-x86_64.tar.gz` (x86_64 only): `hirzla`, `hirzla-core`,
    `hirzla-native-host`, `hirzla-clients.manifest`, the licences and the native host manifest
    templates. Keep `hirzla`, `hirzla-core`, `hirzla-native-host` and
    `hirzla-clients.manifest` together in the same folder.

    ```sh
    tar -xzf hirzla-cli-2.4.0-linux-x86_64.tar.gz
    ```

There is no standalone CLI archive for Windows or macOS. Before installing, verify the
downloaded file: [Verify a download](../securite/verifier.md).

To check the version:

```sh
hirzla --version
```

`hirzla` with no argument, `hirzla -h`, `hirzla --help` or `hirzla help` print the full list of
commands (on standard error). There is no per-subcommand help.

## How the CLI finds the core { #comment-la-cli-trouve-le-noyau }

The vault keys live only in the core, `hirzla-core`. The CLI sends it requests over a local
channel and receives only the secret it asked for.

- By default, `hirzla` launches the `hirzla-core` located next to its own executable (symbolic
  links resolved). The global option `--core EXÉCUTABLE` designates another executable.
- Before sending anything, the CLI checks that the core is running under your account and, in
  a released version, that it is properly signed (client manifest signed by the publisher, or
  system signature). The core checks the CLI in the same way.
- A core serves a single vault. The CLI checks that the listening core does serve the requested
  vault; otherwise it refuses the connection.

Only these commands start the core if it is not running: `init`, `unlock`,
`unlock --materiel`, `gen`, `recovery unlock`, `coffres creer`, `coffres rejoindre`,
`coffres enroler` and `coffres supprimer`. The others reply “The Hirzla core is not running or not responding. Restart Hirzla, then try again. Command: "hirzla unlock".” `lock`, `status` and `stop` reply without error when the core is stopped.

The CLI, the application, the native host and the core on the same workstation must all be the
same version. After an update, an old core that is still running refuses the new clients
(“accès refusé”, *access denied*): stop it with `hirzla stop`, or log out of your session.

## Global options { #options-globales }

Global options go **before** the command; a command's own options go after it.

```sh
hirzla --coffre travail ls
```

| Option | Environment variable | Effect |
| --- | --- | --- |
| `--coffre ALIAS` | `HIRZLA_COFFRE` | Registered vault the command is addressed to. The option takes precedence over the variable; an empty variable selects nothing. Since 2.1.0. |
| `--socket POINT` | `HIRZLA_SOCKET` | Connection point of a core outside the vault list. |
| `--vault FICHIER` | `HIRZLA_VAULT` | Vault file passed to the core when `hirzla` starts it, outside the vault list. |
| `--core EXÉCUTABLE` | none | Expected core executable. Default: `hirzla-core` next to `hirzla`. |
| `-V`, `--version` | none | Prints `hirzla X.Y.Z` without starting the core. |
| `-h`, `--help` | none | Prints the help and exits with code 2. |

## Choosing the vault { #choisir-le-coffre }

Since version 2.1.0, a workstation can hold several vaults, each with its own core (see
[Vaults, unlocking, recovery](coffre.md#plusieurs-coffres)). The command targets:

1. the vault named by `--coffre ALIAS`;
2. otherwise the one in `HIRZLA_COFFRE`;
3. otherwise the default vault, marked `*` in `hirzla coffres`.

If several vaults are registered, there is no default vault and no choice is made, the command
is refused and the list of aliases is displayed. If there is no vault list, the CLI uses the
single vault, at its default location.

`--socket` and `--vault` (option or variable) bypass the vault list. They exclude `--coffre`:
the combination is refused (code 2). `HIRZLA_COFFRE`, on the other hand, simply gives way to
them.

| System | Vault list | Default vault |
| --- | --- | --- |
| Linux | `$XDG_CONFIG_HOME/hirzla/coffres` (or `~/.config/hirzla/coffres`) | `$XDG_DATA_HOME/hirzla/coffre.hirzla` (or `~/.local/share/hirzla/coffre.hirzla`) |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |

The core's connection point is, on Linux, `$XDG_RUNTIME_DIR/hirzla/core.sock` (one
`core-<id>.sock` per registered vault); on macOS, under `$TMPDIR/hirzla/`; on Windows, the
named pipe `\\.\pipe\hirzla-core-<SID>` followed by the vault identifier. You only need
`--socket` for a core launched by hand outside this list.

## Entering passwords and secrets { #mots-de-passe-et-secrets-saisis }

No secret is accepted as an argument: it would appear in the process list.

- If standard input is a terminal, the password or value is entered without echo. A new master
  password and a new `set` value are requested twice.
- Otherwise, `hirzla` reads the **first line** of standard input. Exception: `set --note`
  reads the whole of standard input (1 MiB at most).
- `coffres supprimer`, `coffres enroler` and `appareil ajouter` require a terminal.
  `dossier supprimer` and `appareil revoquer` outside a terminal require `--oui`.

`passwd` and `recovery unlock` require a new master password of at least 12 characters,
as do `init` and `coffres creer`: the core refuses a shorter password, even one read from
standard input. Unlocking an existing vault is not affected. See [Choosing a master password](../guides/mot-de-passe-maitre.md).

## Clipboard { #presse-papiers }

`get`, `totp`, `gen` and `history --version N --champ C` deliver a value:

- if standard output is not a terminal (redirection, `$(…)`, pipe), or with `--stdout`, the
  value is written to standard output, followed by a newline;
- otherwise, it is copied to the clipboard and the message “Copied to the clipboard. Cleared in N s.” is displayed.

The copy is handed to a small detached process that excludes the value from the clipboard
history (and, on Windows, from cloud synchronisation), waits for the delay, then clears the
clipboard **only if it still contains this secret**. Closing the terminal or pressing
++ctrl+c++ does not leave the secret behind.

The delay is the vault setting `settings --presse-papiers` (5 to 600 seconds, 30 by default).
See [`settings`](coffre.md#settings).

!!! warning "Limitation"
    On Linux, the clipboard goes through X11 or XWayland. A Wayland session without XWayland is
    not supported: the CLI replies “presse-papiers indisponible. Utilisez --stdout…”
    (*clipboard unavailable. Use --stdout…*).

## Exit codes { #codes-de-sortie }

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | Failure. The message starts with `hirzla : ` on standard error. |
| `2` | Argument error, help displayed, or no command. |

There are no other codes. Informational messages (“Copié…”, entropy, instructions) go to
standard error; only the requested values go to standard output.

## Script examples { #exemples-de-script }

Read a password into a variable (the vault must be unlocked):

```sh
motdepasse=$(hirzla get "Sauvegarde nocturne")
```

Read another field, or target a specific vault:

```sh
utilisateur=$(hirzla --coffre travail get "Base clients" --champ identifiant)
```

Generate a password and store it directly in a new secret:

```sh
hirzla gen --profil compte-de-service | hirzla set "Compte de service CI" --identifiant ci-runner
```

Unlock the vault without a terminal, from a file only you can read:

```sh
hirzla unlock < "$HOME/.config/hirzla-unlock"   # first line: the master password
```

!!! warning "Limitation"
    A master password written in a file or an environment variable is exposed to anyone who
    can read that file or that process. Reserve this use for service accounts on workstations
    you control, and prefer a dedicated vault holding only the secrets that are needed.

Test the result of a command:

```sh
if ! hirzla get "Jeton API" > /dev/null; then
  echo "Coffre verrouillé ou secret absent" >&2
fi
```
