---
title: Import from a browser or a password manager (CSV)
description: "Import your passwords into Hirzla from Chrome, Firefox, Bitwarden or 1Password via CSV: recognised columns, import, deleting the file."
---

# Import from a browser or a password manager (CSV)

To move to Hirzla from a browser (Chrome, Edge, Firefox…) or another password manager
(Bitwarden, 1Password…), export your credentials to a CSV file, import that file into the
desktop application (Réglages › Données › **Importer un fichier CSV…** (*Settings › Data ›
Import a CSV file…*)), then delete the CSV file, which contains your passwords in plain text.
This page details each step and the columns that Hirzla actually recognises.

Coming from KeePass or KeePassXC? Import the `.kdbx` database directly instead, with no
plain-text file: see [Move from KeePass to Hirzla](quitter-keepass.md).

## Before you start { #avant-de-commencer }

- Create your Hirzla vault first ([Getting started](../utiliser/index.md)).
- Set aside a local folder for the exported file, outside any folder synchronised to a cloud
  (OneDrive, iCloud Drive, Dropbox…): the CSV file would be copied there in plain text.
- CSV import is done in the **desktop application** only: the `hirzla` command line has no
  CSV import command.

## 1. Export your credentials { #1-exporter-vos-identifiants }

The menus below are those of the software concerned: they may change from one version to the
next. Always choose the unencrypted **CSV** format.

=== "Chrome, Edge, Brave"

    Open the browser's password manager (in Chrome: `chrome://password-manager/settings`),
    then the action that exports passwords. The browser asks for your session password and
    saves a `.csv` file.

=== "Firefox"

    Open `about:logins`, then the page menu and the action that exports logins. Firefox
    writes a `.csv` file.

=== "Bitwarden"

    In the web vault or the desktop app, use the vault export and choose the `.csv` format
    (not `.json`, not the encrypted format).

=== "Other password manager or spreadsheet"

    Export in CSV format. Then open the file in a text editor to check that the **first
    line** names the columns (see the table below). A spreadsheet can also be used to rename
    a column before importing; in that case, save as UTF-8 CSV.

## 2. Import into Hirzla { #2-importer-dans-hirzla }

1. Unlock your vault in the desktop application.
2. Go to Réglages › Données (*Settings › Data*). In the **Importer** (*Import*) card, click
   **Importer un fichier CSV…**.
3. Choose the exported file.
4. Read the report: number of secrets imported, lines skipped or refused, TOTP codes not
   imported, and the reminder “Pensez à supprimer le fichier CSV : il contient vos mots de
   passe en clair.” (*Remember to delete the CSV file: it contains your passwords in plain
   text.*).

![Import card in the settings, with the report of a CSV import](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Import card in the settings, with the report of a CSV import](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Each line becomes a secret, created by the core in your **personal locker**. The file is read
on your workstation and nothing is sent anywhere else.

## Recognised columns { #colonnes-reconnues }

Hirzla recognises a column by its **header**, on the first line of the file. Case and accents
are ignored, and `_`, `-` or an apostrophe count as a space: `login_uri`, `Login URI` and
`login uri` are equivalent. A column whose header is not in this table is ignored.

| What the column becomes | Recognised headers |
| --- | --- |
| Title | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Username | `username`, `user name`, `user`, `login`, `login username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Password | `password`, `login password`, `mot de passe`, `pass`, `passwd` |
| Web address | `url`, `uri`, `login uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Notes | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Tag (from a group) | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Favourite | `favorite`, `favourite`, `favori`, `fav` |
| Type | `type` |
| TOTP code (not imported) | `totp`, `login totp`, `otp`, `otpauth` |

Interpretation rules:

- **Required columns.** The first line must name at least one password or notes column,
  **and** at least one title, address or username column. Otherwise the file is refused.
- **No title.** Hirzla uses the host name from the address, then the username, then “Sans
  titre” (*Untitled*). This is the case for Firefox exports, which have no title column.
- **Several addresses** in one cell, one per line, give several web addresses.
- **Group or folder.** The value becomes a **tag**, not a Hirzla folder. A first level named
  “Root”, “Racine”, “KeePass”, “Database” or “Base de données” is removed
  (`Root/Internet/Forums` gives the tag `Internet/Forums`).
- **Favourite.** `1`, `true`, `yes`, `oui`, `vrai` or `x` mark the secret as a favourite.
- **Type.** `note`, `securenote` or `secure note` create a **Note**. A line with no username
  or password but with notes also becomes a note. A note keeps only its title and notes.
- **Empty line.** A line with no password and no note is skipped and counted.
- **First column wins.** If two columns have the same role, only the first one is read.

!!! warning "Limitation"
    TOTP codes in a CSV file **are not imported**: the report shows “N code(s) TOTP non
    importé(s)” (*N TOTP code(s) not imported*). Add them by hand afterwards by editing the
    secret (**Double authentification (TOTP)** (*Two-factor authentication (TOTP)*) field).
    Custom fields, attachments, original tags (`tags` column) and history are not carried
    over by CSV either.

### Example exports { #exemples-dexports }

| Source | Typical headers | What Hirzla reads |
| --- | --- | --- |
| Chrome and derivatives | `name`, `url`, `username`, `password`, and `note` depending on the version | everything |
| Firefox | `url`, `username`, `password`, then technical columns | address, username, password; title taken from the address |
| Bitwarden | `folder`, `favorite`, `type`, `name`, `notes`, `fields`, `reprompt`, `login_uri`, `login_username`, `login_password`, `login_totp` | everything except `fields`, `reprompt` and the TOTP |
| KeePassXC | `Group`, `Title`, `Username`, `Password`, `URL`, `Notes`, `TOTP`, … | everything except the TOTP; the group becomes a tag |

For another password manager, compare the first line of your file with the table of recognised
columns. If a header differs (for example `Web Address`), rename it in a text editor before
importing.

### File format { #format-du-fichier }

| Point | Requirement |
| --- | --- |
| Encoding | UTF-8 (with or without a byte order mark) |
| Separator | comma, semicolon or tab, guessed from the first line |
| Quotes | quoted cells allowed, with `""` for a quotation mark |
| Size | 32 MiB, 100,000 lines, 64 columns, 1 MiB per cell at most |

Possible refusal messages: “Fichier refusé : il n'est pas encodé en UTF-8.” (*File refused:
it is not UTF-8 encoded.*), “Fichier refusé : un guillemet ouvert n'est jamais fermé.” (*File
refused: an opening quotation mark is never closed.*), “Colonnes non reconnues : la première
ligne doit nommer au moins une colonne « mot de passe » (password) ou « notes ».” (*Columns not
recognised: the first line must name at least one “password” or “notes” column.*). Lines that
the core refuses (value too long or not allowed) are listed by number; the others are
imported.

## 3. Delete the CSV file { #3-supprimer-le-fichier-csv }

The CSV file contains all your passwords **in plain text**. Delete it as soon as you have
checked the import:

1. Delete the file, then empty the system's recycle bin (Trash on macOS).
2. Also delete every copy: browser downloads, email attachment, USB stick, synchronised
   folder.
3. If the file went through a synchronised folder, also delete it from the online service's
   bin.

!!! warning "Limitation"
    On an SSD or a journalling file system, deleting a file does not guarantee that its
    contents are physically erased. If the CSV file stayed on an unencrypted disk or in a
    cloud, consider the passwords concerned exposed and change the most important ones.

## 4. After the import { #4-apres-limport }

1. Check a few secrets: username, password, address.
2. Add the TOTP codes that were not imported.
3. Organise your secrets into [folders](../utiliser/casiers-et-dossiers.md) if needed.
4. Install the [browser extension](../installer/extension.md). Then disable the browser's
   built-in password manager, to avoid two filling suggestions, and delete the passwords it
   kept if you no longer need them.
5. Create your [recovery kit](../utiliser/recouvrement.md) if you have not done so yet.

## See also { #voir-aussi }

- [Import secrets](../utiliser/importer.md)
- [Choose a master password](mot-de-passe-maitre.md)
