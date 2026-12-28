---
title: Secrets, TOTP and generator from the command line
description: "Manage vault passwords with hirzla: read, create, generate, TOTP codes, SSH and RDP connections, folders, KeePass import and encrypted locker export."
---

# Secrets, TOTP, connections, generator, folders and import

This page describes the `hirzla` commands that read and write the secrets in the vault:
passwords, TOTP codes, SSH and RDP connections, SSH keys, generator, folders, KeePass import
and encrypted export of a locker. The vault must be unlocked (`hirzla unlock`), except for
`gen`, which starts the core on its own. For the clipboard and use in scripts, see
[Getting started](index.md).

## Designating a secret { #designer-un-secret }

| Form | Meaning |
| --- | --- |
| `NOM` | Exact title of the secret, case-insensitive, among active secrets (excluding the trash). If several secrets have this title, the CLI lists them on standard error and asks you to be more specific with `--id`. |
| `--id ID` | Beginning of the identifier displayed by `ls` (at least 4 hexadecimal digits). Bin included. |

Fields (`--champ`): `titre`, `identifiant`, `mot-de-passe`, `notes` (also `title`,
`username`, `password`, `note`).

`CASIER` (option `--casier`): name of a locker (`Personnel` for your personal locker) or the
beginning of its identifier, at least 4 hexadecimal digits.

## Reading and writing secrets { #lire-et-ecrire-des-secrets }

### `ls` { #ls }

Lists the secrets, without their values.

```text
hirzla ls [RECHERCHE] [--corbeille] [--casier CASIER]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `RECHERCHE` | text | none | Keeps only the matching secrets. |
| `--corbeille` | none | absent | Includes secrets in the trash. |
| `--casier` | locker | all | Lists this locker only (name or start of the identifier). Since 2.6.0. |

Each line gives the identifier (8 hexadecimal digits), the type, the title and the login
username.

```sh
hirzla ls messagerie
```

### `get` { #get }

Delivers a value: on standard output if it is not a terminal, otherwise to the clipboard, which
is cleared after the configured delay.

```text
hirzla get NOM | --id ID [--champ CHAMP] [--stdout]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--champ` | field | `mot-de-passe` (`notes` for a note) | Field to deliver. |
| `--id` | identifier | none | Designates the secret by its identifier instead of its title. |
| `--stdout` | none | absent | Writes the value to standard output even in a terminal. |

```sh
hirzla get Messagerie --champ identifiant
```

### `set` { #set }

Creates the secret NOM, or modifies the active secret with the same title. The value is
requested twice at the terminal, or read from the first line of standard input.

```text
hirzla set NOM [--identifiant U] [--url URL]… [--tag T]… [--note] [--generer [LONGUEUR]]
               [--casier CASIER] [--retirer-url URL]… [--retirer-tag T]…
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--identifiant` | text | none | Login username. |
| `--url` | address, repeatable | none | Adds an address. |
| `--tag` | text, repeatable | none | Adds a tag. |
| `--note` | none | absent | Creates a secure note. Outside a terminal, the whole of standard input is read (1 MiB at most). |
| `--generer` | optional length | 24 | Generates the value instead of asking for it, with all character families. Does not use the modes or profiles of `gen`. |
| `--casier` | locker | personal locker | Locker in which to create the secret. Also limits the search for an existing secret to this locker. |
| `--retirer-url` | address, repeatable | none | Existing secret: removes an address. Since 1.2.0. |
| `--retirer-tag` | text, repeatable | none | Existing secret: removes a tag. Since 1.2.0. |

On an existing secret, if you only give addresses or tags (without `--identifiant` or
`--generer`), the value is not requested again.

Response: “Secret created.”, “Secret updated.” or “Nothing to change.”

```sh
hirzla set Messagerie --identifiant moi@exemple.fr --url https://mail.exemple.fr --generer 32
```

For a value drawn with a mode or a profile, go through `gen`:

```sh
hirzla gen --mode phrase 7 | hirzla set "Wi-Fi bureau"
```

### `rm` { #rm }

Moves a secret to the trash, or deletes it permanently.

```text
hirzla rm NOM | --id ID [--purger]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--purger` | none | absent | Permanent deletion, without going through the trash. |
| `--id` | identifier | none | Designates the secret by its identifier. |

```sh
hirzla rm "Ancien compte"
```

### `restore` { #restore }

Takes a secret out of the trash, or restores an earlier version (which becomes a new version).

```text
hirzla restore NOM | --id ID [--version N]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--version` | number, from 1 | none | Restores version N as displayed by `history`. |
| `--id` | identifier | none | Designates the secret by its identifier (useful for a secret in the trash). |

```sh
hirzla restore --id 3f9a
```

### `history` { #history }

Displays the versions of a secret, most recent first: number, date (UTC), title, state and
modified fields. With `--version` and `--champ`, delivers one field of a version, like `get`.

```text
hirzla history NOM | --id ID [--version N --champ CHAMP] [--stdout]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--version` | number | none | Version to read. Goes with `--champ`. |
| `--champ` | field | none | Field to deliver. Goes with `--version`. |
| `--stdout` | none | absent | Writes the value to standard output even in a terminal. |

```sh
hirzla history Messagerie --version 2 --champ mot-de-passe --stdout
```

## Generator { #generateur }

### `gen` { #gen }

Generates a password and delivers it like `get`. The entropy is written to standard error:
“Entropie : X bits (Y face à une recherche quantique).” (*Entropy: X bits (Y against a quantum
search).*) `gen` starts the core if needed and stores nothing in the vault. See also
[Password generator](../utiliser/generateur.md).

```text
hirzla gen [TAILLE] [--mode MODE] [options du mode] [--stdout]
hirzla gen --profil PROFIL [--stdout]
```

| Mode (`--mode`) | TAILLE (default; bounds) | Allowed options |
| --- | --- | --- |
| `caracteres` (default) | characters (24; 8 to 256) | `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles`, `--min`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition`, `--lettre-en-tete` |
| `phrase` | words (6; 3 to 32) | `--separateur`, `--majuscule`, `--chiffres` |
| `prononcable` | syllables (9; 4 to 128) | `--majuscule`, `--chiffres`, `--sans-ambigus` |
| `pin` | digits (6; 4 to 12) | `--sans-repetition`, `--sans-suite` |
| `modele` (implied by `--modele`) | no TAILLE | `--modele`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition` |

An option that does not apply to the chosen mode is refused.

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles` | none | all families | Removes a character family (lowercase, uppercase, digits, symbols). |
| `--min` | `MIN,MAJ,CHIFFRES,SYMBOLES` | 1 per chosen family | Minimum number of each family (9 at most each). |
| `--symboles` | list | `!#$%&()*+,-./:;<=>?@[]^_{\|}~` | Allowed symbols. |
| `--exclure` | list | none | Characters never to draw. |
| `--sans-ambigus` | none | absent | Excludes `0 O o 1 l I`. |
| `--memes-touches` | none | absent | Only letters typed with the same keys on AZERTY and QWERTY (digits and symbols excluded). |
| `--sans-repetition` | none | absent | Never the same character twice in a row. |
| `--lettre-en-tete` | none | absent | Starts with a letter. |
| `--sans-suite` | none | absent | `pin` mode: no three consecutive digits ascending or descending (`123`, `987`). |
| `--separateur` | one ASCII character, neither letter nor digit | `-` | `phrase` mode: word separator. |
| `--majuscule` | none | absent | `phrase` mode: capital letter at the start of each word. `prononcable` mode: first letter in capitals. |
| `--chiffres` | 0 to 4 | 0 | `phrase` mode: an N-digit number placed among the words. `prononcable` mode: a final block of N digits. |
| `--modele` | pattern | none | `a` lowercase, `A` uppercase, `9` digit, `#` symbol, `*` any character; `\x` for a literal `x`; punctuation and spaces are copied as is, any other letter or digit is refused. 256 bytes at most. |
| `--profil` | profile | none | Ready-made settings (see below). Excludes TAILLE, `--mode` and any other option except `--stdout`. |
| `--stdout` | none | absent | Writes the value to standard output even in a terminal. |

Profiles, all in character mode:

| Profile | Settings | Target entropy |
| --- | --- | --- |
| `defaut` | 24 characters, 2 from each family, symbols `!#$%&*+-=?@^_`, no ambiguous characters, no repetition, letter first | 128 bits |
| `longue-duree` | 40 characters, 1 from each family | 256 bits |
| `site-capricieux` | 16 characters, 1 from each family, symbols `-_!`, no repetition, letter first | 80 bits |
| `wifi` | 20 characters, no symbols, no ambiguous characters | 80 bits |
| `compte-de-service` | 32 characters, 1 from each family, symbols `-_.+=^~`, no repetition | 128 bits |

```sh
hirzla gen --mode phrase 6 --separateur . --majuscule
hirzla gen --profil longue-duree --stdout
hirzla gen --modele 'Aaaa-9999-####'
```

Impossible settings (out of bounds or contradictory) are refused: “réglages refusés : hors
bornes, contradictoires…” (*settings refused: out of bounds, contradictory…*).

## TOTP codes (two-factor authentication) { #codes-totp-double-authentification }

### `totp` { #totp }

Since 1.1.0. Delivers, adds, removes or creates a TOTP code. One action per command. See also
[TOTP codes](../utiliser/totp.md).

```text
hirzla totp NOM | --id ID [--suivant] [--stdout]
hirzla totp NOM | --id ID --definir
hirzla totp NOM | --id ID --retirer
hirzla totp NOM --creer [--identifiant U] [--casier CASIER] [--tag T]…
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| (no action) | | | Delivers the current code, like `get`. The remaining validity is displayed on standard error. |
| `--suivant` | none | absent | Delivers the code for the next period. |
| `--stdout` | none | absent | Writes the code to standard output even in a terminal. |
| `--definir` | none | absent | Adds or replaces the TOTP of a password or a TOTP code. The `otpauth://` URI or the base32 secret is requested without echo. |
| `--retirer` | none | absent | Removes the TOTP from a secret. |
| `--creer` | none | absent | Creates a TOTP code secret named NOM (no `--id`). The URI or the secret is requested without echo. |
| `--identifiant`, `--casier`, `--tag` | see `set` | | With `--creer` only. |

The following are refused: HOTP URIs, Steam codes, a secret that is too short, codes outside
6 to 8 digits, and a period outside 15 to 300 seconds.

```sh
hirzla totp Messagerie --definir
hirzla totp Messagerie
```

## SSH and RDP connections { #connexions-ssh-et-rdp }

A connection stores the host, the port, the username, the password if any, the SSH key, the
jump hosts and the expected host key fingerprint. The CLI does not launch the connection:
`connexion voir` displays the `ssh` command to use. See [SSH and RDP](../utiliser/connexions.md).

### `connexion ssh` and `connexion rdp` { #connexion-ssh-et-connexion-rdp }

```text
hirzla connexion ssh NOM --hote H [--port P] [--identifiant U] [--cle CLÉ] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
hirzla connexion rdp NOM --hote H [--port P] [--identifiant U] [--domaine D] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--hote` | name or address | required | Destination host. |
| `--port` | 1 to 65535 | 22 (SSH), 3389 (RDP) | Port. |
| `--identifiant` | text | none | Account on the host. |
| `--cle` | title | none | SSH only: title of an SSH key in the vault (see `cle-ssh ajouter`). |
| `--domaine` | text | none | RDP only: Windows domain. |
| `--rebond` | title | none | Title of an SSH connection in the vault used as a jump host. |
| `--empreinte` | text | none | Expected fingerprint of the host key. |
| `--mot-de-passe` | none | absent | Asks for the password twice and stores it. |
| `--casier` | locker | personal locker | Locker for the connection. |
| `--tag` | text, repeatable | none | Tag. |

Response: “Connection created (id).”

```sh
hirzla connexion ssh "Bastion" --hote bastion.exemple.fr --identifiant admin --cle "Clé admin"
hirzla connexion ssh "Base interne" --hote 10.0.4.12 --rebond "Bastion" --identifiant postgres
```

### `connexion voir` { #connexion-voir }

Displays a connection's record, without password or notes: type, title, host and port, domain,
username, whether a password is present, SSH key and its public key, chain of jump hosts (8 at
most), fingerprint, tags, and for SSH the line
`Commande : ssh [-p P] [-J …] identifiant@hôte`.

```text
hirzla connexion voir NOM | --id ID
```

```sh
hirzla connexion voir "Base interne"
```

### `connexion modifier` { #connexion-modifier }

```text
hirzla connexion modifier NOM | --id ID [options de création] [--titre T] [--effacer CHAMP]…
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| creation options | see above | | All except `--casier` and `--tag`. |
| `--titre` | text | none | New title. |
| `--effacer` | field, repeatable | none | Clears a field: `port`, `identifiant`, `domaine`, `mot-de-passe`, `cle`, `rebond`, `empreinte`, `notes`. |

Response: “Connection updated.”

```sh
hirzla connexion modifier "Bastion" --port 2222 --effacer empreinte
```

### `cle-ssh ajouter` { #cle-ssh-ajouter }

Stores an existing SSH private key, in OpenSSH format. The original file is not modified.

```text
hirzla cle-ssh ajouter NOM FICHIER [--publique FICHIER] [--identifiant U] [--phrase]
                       [--casier CASIER] [--tag T]…
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--publique` | file | `FICHIER.pub` if it exists | Associated public key. |
| `--identifiant` | text | none | Associated username. |
| `--phrase` | none | absent | Asks for the key's passphrase and stores it. |
| `--casier` | locker | personal locker | Locker for the key. |
| `--tag` | text, repeatable | none | Tag. |

```sh
hirzla cle-ssh ajouter "Clé admin" ~/.ssh/id_ed25519 --phrase
```

## Profiles { #profils }

A profile keeps the contact details of a person. See [Profiles](../utiliser/secrets.md#profils).

```text
hirzla profil ajouter NOM [--civilite T] [--prenom T] [--autres-prenoms T] [--nom T]
                      [--naissance AAAA-MM-JJ] [--societe T] [--mail M] [--telephone N]
                      [--adresse LIGNE]… [--code-postal C] [--ville V] [--region R] [--pays CODE]
                      [--casier CASIER] [--tag T]…
hirzla profil voir NOM | --id ID
hirzla profil modifier NOM | --id ID [creation options] [--titre T] [--effacer CHAMP]…
```

An address of several lines repeats `--adresse`. `--pays` expects a two-letter code. `modifier` accepts
the creation options except `--casier` and `--tag`; `--effacer` takes the name of an option without its
dashes, or `notes`. `profil voir` does not show the notes. `get --champ` delivers a detail under that
same name.

```sh
hirzla profil ajouter "Personnel" --prenom Marie --nom Durand --mail marie@exemple.fr \
  --adresse "12 rue des Lilas" --adresse "Bâtiment B" --code-postal 01000 --ville Bourg-en-Bresse --pays FR
hirzla get "Personnel" --champ mail
hirzla profil modifier "Personnel" --ville Lyon --effacer telephone
```

## Lockers and folders { #casiers-et-dossiers }

A secret belongs to a locker (your personal locker `Personnel`, or a shared locker in Server
mode), and can be filed in a folder of that locker. To create a shared locker and add members
to it, see [Server, devices, approvals](serveur.md#casiers-partages). See also
[Lockers and folders](../utiliser/casiers-et-dossiers.md).

### `dossier` { #dossier }

Since 1.1.0. `CHEMIN`: names separated by `/` (`Banque/Comptes`), or `#` followed by the
beginning of the folder's identifier (at least 4 hexadecimal digits).

```text
hirzla dossier liste [--casier CASIER]
hirzla dossier creer CHEMIN [--casier CASIER]
hirzla dossier renommer CHEMIN NOM [--casier CASIER]
hirzla dossier deplacer CHEMIN DESTINATION [--casier CASIER]
hirzla dossier supprimer CHEMIN [--oui] [--casier CASIER]
```

| Subcommand | Effect |
| --- | --- |
| `liste` | Folder tree, with the number of secrets and the identifier (`#…`) of each folder. |
| `creer` | Creates the folder and any missing parent folders. Response: “Folder created (#id).” |
| `renommer` | Renames the folder. |
| `deplacer` | Moves the folder under DESTINATION (`/`: the root of the locker). |
| `supprimer` | Deletes the folder and its subfolders; their secrets go to the trash. Without `--oui`, displays a summary and asks you to type `oui` (terminal required). |

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--casier` | locker | personal locker | Locker whose folders are managed. |
| `--oui` | none | absent | `supprimer` only: no confirmation question. Required outside a terminal. |

```sh
hirzla dossier creer Banque/Comptes
hirzla dossier liste
```

### `mv` { #mv }

Since 1.1.0. Files a secret in a folder of its locker.

```text
hirzla mv NOM DESTINATION
hirzla mv --id ID DESTINATION
```

DESTINATION: folder path, or `/` for the root of the locker. Response: “Secret moved to "…".”

```sh
hirzla mv Messagerie Perso/Courriel
```

With `--casier` (since 2.6.0), the secret goes to **another locker** of the same vault:

```text
hirzla mv NOM [DOSSIER] --casier CASIER [--oui]
hirzla mv --id ID [DOSSIER] --casier CASIER [--oui]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `DOSSIER` | path | root | Folder of the destination locker. |
| `--casier` | locker | none | Destination locker (name or start of the identifier). |
| `--oui` | none | absent | Confirms the sharing in advance; required outside a terminal. |

To a shared locker, the command names the members who will be able to read the secret and asks for
confirmation. The original goes to the trash of its locker, with its earlier versions. See
[Moving a secret to another locker](../utiliser/casiers-et-dossiers.md#deplacer-vers-un-autre-casier).

```sh
hirzla mv Messagerie Outils --casier "Équipe"
```

## Import and export { #importer-et-exporter }

### `import-kdbx` { #import-kdbx }

Imports a KeePass or KeePassXC database in KDBX 3.1 or 4 format (AES-KDF, Argon2d or Argon2id;
AES-256 or ChaCha20). The database password is requested. See
[Moving from KeePass to Hirzla](../guides/quitter-keepass.md).

```text
hirzla import-kdbx FICHIER [--fichier-cle FICHIER]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--fichier-cle` | file | none | Key file of the database. An empty password is then allowed. Since 1.1.0. |

The report gives the number of secrets imported and, if there are any, the entries skipped:
empty (title only), in the KeePass recycle bin, refused by the vault, attachments too large,
earlier versions (KeePass history is not imported), TOTP that cannot be converted (kept as a
hidden field), custom fields beyond the limits.

```sh
hirzla import-kdbx ~/Documents/perso.kdbx --fichier-cle ~/Documents/perso.keyx
```

### `casier exporter` { #casier-exporter }

Since 1.1.0. Writes an encrypted copy of a locker in the vault, without a server, to pass on or
keep. There is no plaintext export. See [Export a locker](../utiliser/exporter-un-casier.md).

```text
hirzla casier exporter CASIER FICHIER [--mot-de-passe]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `CASIER` | locker | none | Locker to export, for example `Personnel`. |
| `--mot-de-passe` | none | generated passphrase | Choose the export password (at least 16 characters, requested twice). Without this option, a passphrase is generated and displayed **only once**, on standard error. |

Response: “Export écrit : chemin (N secret(s), M pièce(s) jointe(s)).” (*Export written: path
(N secret(s), M attachment(s)).*) Secrets in the trash are not exported; links to another locker
are removed.

```sh
hirzla casier exporter Personnel ~/sauvegarde/personnel.hirzla-export
```

!!! warning "Limitation"
    Send the password through a different channel from the file. Anyone who has both can read
    the whole locker, and an export cannot be revoked.

### `casier importer` { #casier-importer }

Since 1.1.0. Imports an export into a **new** locker in the vault. The export password is
requested.

```text
hirzla casier importer FICHIER [--nom NOM]
```

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--nom` | text | original name | Name of the new locker. |

Response: “Casier importé (id) : N secret(s), M pièce(s) jointe(s).” (*Locker imported (id): N
secret(s), M attachment(s).*), followed by the number of folders recreated and of items not
carried over.

```sh
hirzla casier importer personnel.hirzla-export --nom "Archive 2025"
```

## What the CLI does not do { #ce-que-la-cli-ne-fait-pas }

| Function | Where to find it |
| --- | --- |
| CSV import (Bitwarden, browsers, 1Password, spreadsheets) | In the application only: [Import](../utiliser/importer.md), [Import a CSV file](../guides/migrer-csv.md). |
| Attached files | Neither the CLI nor the application displays them. They are created only by the KeePass import and by importing a locker export. |
| Passkeys | Application and extension: [Passkeys](../utiliser/cles-d-acces.md). |
| Launch an SSH or RDP connection | `connexion voir` displays the `ssh` command; run it yourself. |
| TPM method | Not yet shipped. |
