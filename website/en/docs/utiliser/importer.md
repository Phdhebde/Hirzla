---
title: Importing from KeePass or a CSV file
description: "Migrate to the Hirzla password manager from KeePass, KeePassXC, Bitwarden, Firefox or Chrome: KDBX or CSV import, recognised columns, items carried over."
---

# Importing from KeePass or a CSV file

Hirzla imports a KeePass database (KDBX 3.1 or 4) or a CSV file exported from another password
manager or a browser. Importing is done in **Réglages › Données › Importer** (*Settings › Data ›
Import*). Each entry is created by the core in your **personal locker**; nothing is sent off your
workstation.

![Import card in the settings and KeePass KDBX database import dialog](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Import card in the settings and KeePass KDBX database import dialog](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Source | Application | Command line |
| --- | --- | --- |
| KeePass KDBX database | Yes | Yes: `hirzla import-kdbx` |
| CSV file | Yes | No |
| Encrypted export of a Hirzla locker | Yes | Yes: `hirzla casier importer` (see [Exporting a locker](exporter-un-casier.md)) |

## From KeePass or KeePassXC (KDBX) { #depuis-keepass-ou-keepassxc-kdbx }

This is the preferred route: the database stays encrypted all the way to the core, which reads and
decrypts it itself. No plaintext file is written to disk.

1. Click **Importer depuis KeePass (KDBX)…** (*Import from KeePass (KDBX)…*).
2. Click **Choisir la base…** (*Choose the database…*) and choose the `.kdbx` file.
3. Enter the **Mot de passe de la base KeePass** (*KeePass database password*). If the database
   is protected by a key file, choose it with **Fichier clé…** (*Key file…*); leave the password
   empty if the database does not have one.
4. Click **Importer** (*Import*). A report states what was created and what was not.

![KeePass import report: secrets imported and items not carried over](/assets/captures/import-kdbx-compte-rendu-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![KeePass import report: secrets imported and items not carried over](/assets/captures/import-kdbx-compte-rendu-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Accepted databases { #bases-acceptees }

| | Supported | Refused |
| --- | --- | --- |
| Format version | KDBX 3.0, 3.1, 4.0 and 4.1 (KeePass 2, KeePassXC) | KDBX 2 and earlier (KeePass 1, `.kdb`) |
| Encryption | AES-256 or ChaCha20 | Twofish |
| Key derivation | Argon2d, Argon2id or AES-KDF | |
| Inner stream | Salsa20 (KDBX 3) or ChaCha20 | ArcFour |
| Protection | Password, key file, or both | |
| Key file | XML version 1.0 and 2.0, 32-byte file, 64 hexadecimal characters, or any other file (taken by its SHA-256 hash), as in KeePass | An unreadable XML key file |
| Size | File of up to 64 MiB | Larger |

!!! warning "Limitation"
    A database refused because of its format still shows an old message, “seules les bases KDBX 4
    (Argon2d ou Argon2id, AES-256 ou ChaCha20) protégées par un mot de passe seul sont importées”
    (*only KDBX 4 databases (Argon2d or Argon2id, AES-256 or ChaCha20) protected by a password
    alone are imported*). This message is inaccurate: KDBX 3.1 databases, AES-KDF and key files
    are accepted. The refusal comes from another point in the table above, most often Twofish or a
    KDBX 2 database. The next version shows an accurate message.

### What is carried over { #ce-qui-est-repris }

| KeePass item | In Hirzla |
| --- | --- |
| Title, username, password, URL, notes | The same fields |
| Groups | A folder in the personal locker, in the same place |
| Tags | Tags |
| Custom fields | Custom fields, hidden if they were |
| Attachments | The secret's attached files (64 per entry, 100 MiB each at most) |
| References between entries (`{REF:…@I:…}`) | Replaced by the referenced value |
| TOTP from KeePassXC (`otp`), KeePass 2 (`TimeOtp-*`) and KeeTrayTOTP | The secret's TOTP |
| Expiry, KeePass auto-type, HOTP, non-convertible TOTP (Steam, out of range) | Kept as they are in fields |
| Entry history, KeePass recycle bin | Not imported, counted in the report |

!!! warning "Limitation"
    Imported attached files are kept in the vault, but the 2.2.0 application cannot yet display
    them or save them to disk. They follow the secret in a [locker export](exporter-un-casier.md).

From the command line:

```sh
hirzla import-kdbx ancienne-base.kdbx
hirzla import-kdbx ancienne-base.kdbx --fichier-cle ancienne-base.keyx
```

## From a CSV file { #depuis-un-fichier-csv }

CSV import is only available in the application.

1. Export your passwords to CSV from your current password manager or your browser.
2. In **Réglages › Données › Importer**, click **Importer un fichier CSV…** (*Import a CSV
   file…*) and choose the file.
3. Read the report, then delete the CSV file.

![CSV import report, with the reminder to delete the file](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![CSV import report, with the reminder to delete the file](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Hirzla does not choose according to the original software: it reads the column names in the first
row. CSV exports from KeePass, KeePassXC, Bitwarden, Firefox and Chrome are recognised this way, as
is any spreadsheet whose first row names the columns. The
[Importing a CSV file](../guides/migrer-csv.md) guide details each program's exports.

### Recognised columns { #colonnes-reconnues }

Case and accents are ignored in column names; `_`, `-` and `'` count as a space (`login_uri`
counts as `login uri`). A column with an unknown name is ignored. If a name appears twice, the
first column counts.

| Role | Recognised column names |
| --- | --- |
| Title | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Username | `username`, `user name`, `user`, `login`, `login_username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Password | `password`, `login_password`, `mot de passe`, `pass`, `passwd` |
| Web address | `url`, `uri`, `login_uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notes | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Group | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favourite | `favorite`, `favourite`, `favori`, `fav` (values `1`, `true`, `yes`, `oui`, `vrai`, `x`) |
| Type | `type` (value `note`, `securenote` or `secure note`: the row becomes a note) |
| TOTP | `totp`, `login_totp`, `otp`, `otpauth` |

The first row must name at least one **password** or **notes** column, and at least one
**title**, **web address** or **username** column. Otherwise the file is refused (“Colonnes non
reconnues…”, *Columns not recognised…*).

### How each row is created { #comment-chaque-ligne-est-creee }

- A row with neither a password nor notes is skipped (counted as “sans mot de passe ni note”,
  *without password or note*).
- A row that has only notes, or whose type is `note`, becomes a **Note**. The others become
  **Passwords**.
- Without a title, the title is the address's host, otherwise the username, otherwise “Sans
  titre” (*Untitled*).
- Several addresses in the same cell, one per line, become several web addresses.
- The **group** becomes a **tag** (without its root level, “Root”, “Racine”…), not a folder. To
  keep the folders of a KeePass database, prefer the KDBX import.
- **TOTP** codes in a CSV are **not** imported: the report counts them. Add them afterwards to
  each secret, or use the KDBX import.

### File format { #format-du-fichier }

| | |
| --- | --- |
| Encoding | UTF-8 only (a Latin-1 file is refused) |
| Separator | Comma, semicolon or tab, detected automatically |
| Quotes | Quoted cells, spanning several lines allowed |
| Limits | 32 MiB, 100,000 rows, 64 columns, 1 MiB per cell |

!!! warning "Delete the CSV file immediately"
    A CSV export contains all your passwords **in plaintext**. Delete it as soon as the import is
    complete, then empty the system's bin. On an SSD, physical erasure is not guaranteed: export
    to a medium you control.

## After importing { #apres-limport }

- Check a few entries, then create a [recovery kit](recouvrement.md) if you have not already done
  so.
- Importing the same file twice creates duplicates: Hirzla does not merge.
- Keep your old database for a few days, while you validate the migration, then delete it.
- To move from KeePass to Hirzla step by step, see the
  [Moving from KeePass to Hirzla](../guides/quitter-keepass.md) guide.
