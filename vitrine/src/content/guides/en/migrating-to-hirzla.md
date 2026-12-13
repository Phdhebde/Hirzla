---
title: Migrate to Hirzla from KeePass or Bitwarden
h1: How do you migrate to Hirzla from KeePass, Bitwarden or your browser?
description: Import a KeePass KDBX 3.1 or 4 database, or a CSV export from KeePassXC, Bitwarden, Firefox or Chrome, into Hirzla. What is carried over and what is not.
answer: Hirzla directly imports a KeePass or KeePassXC database in KDBX 3.1 or 4 format, decrypted in the core, as well as CSV exports from KeePass, KeePassXC, Bitwarden, Firefox and Chrome. The KDBX database is the preferred route; a CSV export contains your passwords in plain text and must be deleted as soon as the import is complete.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 6
translationOf: migrer-vers-hirzla
productLinks:
  - href: /en/keepass-alternative/
    label: Hirzla, an alternative to KeePass
  - href: /en/download/
    label: Download Hirzla for Windows, macOS or Linux
  - href: /en/offline-password-manager/
    label: A password manager that works offline
related:
  - en/choosing-a-password-manager
  - en/creating-a-master-password
  - en/totp-and-passkeys
sources:
  - label: Hirzla documentation, Import from KeePass or a CSV file
    href: https://docs.hirzla.fr/en/utiliser/importer/
  - label: ADR 0025, import of KeePass databases (KDBX) (in French)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md
  - label: ADR 0078, TOTP codes (in French)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ANSSI, Recommendations on multi-factor authentication and passwords (ANSSI-PG-078, 2021, in French)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
---

Switching password managers can be done in one go, provided you know which format to export. Hirzla accepts two formats, and only two: the **KeePass database in KDBX format** (versions 3.1 and 4) and the **CSV file**. This guide helps you choose the right route, know what will be carried over and clean up after yourself. The step-by-step, screen-by-screen procedure is in the [Hirzla import documentation](https://docs.hirzla.fr/en/utiliser/importer/).

## Which formats can Hirzla import?

Hirzla imports a KDBX 3.1 or 4 database and a CSV file whose first line names the columns. No other format is read today: not Bitwarden’s encrypted JSON export, not the 1Password format, not the FIDO CXF exchange format.

| You are coming from… | Format to use | Note |
| --- | --- | --- |
| KeePass 2 | The `.kdbx` database directly | KDBX 3.1 or 4, AES-256 or ChaCha20 |
| KeePassXC | The `.kdbx` database directly | KeePassXC default settings accepted |
| Bitwarden | CSV export | Bitwarden’s “.csv” format is recognised |
| Firefox | CSV export of logins | Columns recognised by their name |
| Chrome (and Chromium browsers) | CSV export of passwords | Columns recognised by their name |
| A spreadsheet | CSV with a header row | Title, username, password, URL, notes, group; in French or in English |

If your current password manager is not on the list, check whether it can produce a CSV: it almost always can. Columns are recognised by their name, not by their position.

## Why prefer the KDBX import when possible?

The KDBX import never creates a plain-text file on your disk. The KeePass database stays encrypted all the way to the Hirzla core, the only process that holds keys: the core reads the file, derives the key from the database password (and from the key file, if there is one), checks integrity and then decrypts. The application and the command line pass it only the path of the file and the password. This choice is explained in [ADR 0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) (in French).

Accepted databases:

- KDBX 3.1 and KDBX 4 (KeePass 2, KeePassXC);
- protected by a password, a key file, or both;
- encrypted with AES-256 or ChaCha20;
- AES-KDF or Argon2 key derivation.

A database encrypted with **Twofish** is rejected. If that is your case, first change the encryption algorithm in KeePass (database settings), save, then import.

The KDBX import is also available on the command line, with `hirzla import-kdbx` (see the [command line documentation](https://docs.hirzla.fr/en/utiliser/ligne-de-commande/)).

## What is carried over from a KeePass database?

From a KDBX database, Hirzla carries over almost everything an entry contains, and counts what it cannot keep. Nothing is lost without being reported in the summary shown at the end of the import.

| KeePass item | In Hirzla |
| --- | --- |
| Title, username, password, address, notes | Carried over (an entry with no password but with a username is kept) |
| Tags | Tags |
| Groups | Folders of the locker, in the same place |
| Custom fields | Carried over, sensitive if they were protected |
| Attachments | Attached files, encrypted in the locker |
| References between entries (`{REF:…@I:…}`) | Replaced by the referenced value |
| TOTP (KeePassXC `otp`, KeePass 2 `TimeOtp-*`, KeeTrayTOTP) | TOTP codes usable in Hirzla |
| Expiry, auto-type, HOTP, Steam TOTP | Kept as they are in custom fields |
| Entry history, KeePass recycle bin | Not imported, counted in the summary |

Two limits to be aware of: Hirzla computes neither **HOTP** (counter-based) codes nor **Steam** codes. These values stay in the entry, in a sensitive field, but do not produce a code.

## What is carried over from a CSV file?

A CSV only carries simple columns: title, username, password, address, notes, group or folder, and sometimes favourite and type. Hirzla carries over these columns, with three differences compared with the KDBX import:

- **Folders or groups become tags**, not folders. You can organise the secrets into folders afterwards.
- **TOTP codes in a CSV are not imported.** If your export contains a TOTP column (Bitwarden’s does, with `login_totp`), the summary tells you how many rows had one. You will have to add these TOTP codes by hand, by pasting the key or the `otpauth://` address into the secret’s details (see our guide to [TOTP codes and passkeys](/en/guides/totp-and-passkeys/)).
- **Attachments, history and passkeys do not go through a CSV**, whatever the original password manager. This is a limit of the format itself.

The file is rejected if it exceeds 32 MiB, 100,000 rows or 64 columns, or if it is not UTF-8 encoded. CSV import is done from the application; the command line only imports KDBX databases.

## A CSV export is a plain-text file: how do you get rid of it?

A CSV export contains all your passwords, readable by any program or person with access to the file. So you must keep the time it exists to a minimum, and never leave it lying around.

1. **Export at the last moment**, just before the import, and into a local folder (not a folder synced by an online service, not a USB stick you lend to others).
2. **Import straight away**, then check the summary.
3. **Delete the file** and **empty the system’s recycle bin or bin**. Also check the “Downloads” folder if the browser saved the export there.
4. If the file was placed in a folder that is synced or backed up automatically, also delete it from the previous versions and from the bin of the service concerned.

On an SSD, “secure” erasure of a single file is not guaranteed: full-disk encryption (BitLocker, FileVault, LUKS) remains the best protection against reading deleted data. That is one more reason to prefer the KDBX import if you are coming from KeePass.

## What should you do after the import?

A migration is only complete when the old tool is no longer the reference. A few simple steps avoid unpleasant surprises:

- **Check a few entries** at random: username, password, address, TOTP.
- **Create a recovery kit** split into shares, so as not to depend on a single master password (see the [recovery documentation](https://docs.hirzla.fr/en/utiliser/recouvrement/)).
- **Keep the old database for a few days**, while you validate the migration, then delete it. For an online service such as Bitwarden, decide whether to close the account or empty it.
- **Turn off password saving in the browser**, otherwise it will keep suggesting old values. Filling is then done by the [Hirzla extension](https://docs.hirzla.fr/en/installer/extension/), which only fills on demand and only on the exact address saved.
- **Take the opportunity to replace weak or reused passwords.** ANSSI (the French national cybersecurity agency) recommends a different password for each service (recommendation R33 of its guide on authentication); the [password generator](/en/password-generator/) helps you with this.

## What to know before switching tools

Hirzla does some things differently from KeePass or Bitwarden, and it is better to know this before migrating:

- **Desktop applications only.** Hirzla runs on Windows 10 and 11, macOS 11 and later (Apple silicon only) and Linux x86-64. The Android and iOS apps are in development, not yet published.
- **Extension installed by hand.** The extension for Firefox and Chromium browsers is not on the stores: it is loaded manually, with the registration of a native host.
- **No online service.** In Self mode, your vault stays on your workstation. To sync several devices or share within a team, you need a `hirzlad` server that you host yourself (see the page [Hirzla in Server mode](/en/server/)).
- **Installers not signed by Microsoft or Apple.** SmartScreen and Gatekeeper show a warning during installation; the [Download](/en/download/) page says more.

If you are still hesitating between several tools, our guide to [choosing a password manager](/en/guides/choosing-a-password-manager/) details the criteria that matter.
