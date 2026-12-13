---
title: Move from KeePass to Hirzla
description: "Switch from KeePass or KeePassXC to the Hirzla password manager: direct import of a KDBX 3.1 or 4 database, folders, attachments, TOTP, what is left out."
---

# Move from KeePass to Hirzla

Hirzla imports a KeePass or KeePassXC database directly (`.kdbx` file, KDBX 3.1 and 4
formats): the core reads and decrypts the database itself, creates one secret per entry in
your personal locker, recreates your groups as folders and keeps the attachments. You do not
need to go through a plain-text CSV export. This page explains how to do it and what is
carried over.

## What Hirzla offers compared with KeePass { #ce-que-hirzla-apporte-par-rapport-a-keepass }

Both keep your passwords in a local encrypted file, with no account and no cloud. Hirzla
adds:

- hybrid classical and post-quantum encryption for sharing (see
  [Why post-quantum](post-quantique.md));
- an isolated core: the interface, the extension and the command line never see the keys;
- a self-hosted, blind `hirzlad` server for sharing lockers within a team
  ([Server mode](../decouvrir/modes.md));
- a browser extension that fills only on the exact origin, over https.

## Accepted databases { #bases-acceptees }

Hirzla accepts KDBX 3.1 (and 3.0), 4.0 and 4.1 databases, encrypted with AES-256 or ChaCha20,
protected by a password, a key file or both, up to 64 MiB and 100,000 entries. KeePass 1
databases (`.kdb`, KDBX 2) and Twofish encryption are refused. The details, and the outdated
error message that a refused database displays, are in
[Import from KeePass or a CSV file](../utiliser/importer.md#bases-acceptees).

## Importing { #importer }

1. In KeePass or KeePassXC, make a backup of your database and note its password and, if
   applicable, the location of its key file.
2. Install Hirzla and create your vault ([Getting started](../utiliser/index.md)).
3. Open Réglages › Données › Importer (*Settings › Data › Import*), then click **Importer
   depuis KeePass (KDBX)…** (*Import from KeePass (KDBX)…*). At the end of vault creation,
   the **Importer** (*Import*) card on the “Votre coffre est prêt” (*Your vault is ready*)
   screen leads to the same place.
4. Click **Choisir la base…** (*Choose the database…*) and select the `.kdbx` file.
5. Enter the **Mot de passe de la base KeePass** (*KeePass database password*). If the
   database uses a key file, click **Fichier clé…** (*Key file…*) and choose it; leave the
   password empty if the database has none.
6. Click **Importer**. The report shows the number of secrets created and what could not be
   carried over.

![KeePass KDBX database import dialogue](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![KeePass KDBX database import dialogue](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

From the command line, with the vault unlocked: `hirzla import-kdbx BASE.kdbx`, with
`--fichier-cle FICHIER` if needed. The database password is requested without echo.

The database file is not modified and is not sent anywhere. Hirzla does not keep a copy of
it: once you have checked the import, keep or delete your old database as you see fit.

## What is carried over { #ce-qui-est-repris }

| In KeePass | In Hirzla |
| --- | --- |
| An entry | A secret of type **Mot de passe** (*Password*); an entry with no username, password, address or one-time code becomes a **Note** (*Note*) |
| Title | Title; failing that, the host name from the address, then the username, then “Sans titre” (*Untitled*) |
| User name, password | Username, password |
| URL | Web address, used by the extension for filling |
| Notes | Notes |
| Group | **Folder** in the personal locker, with the same tree structure |
| Tags | Tags |
| Custom fields | Custom fields, protected if they were protected in KeePass |
| Attachments | Attachments of the secret (64 at most per secret) |
| TOTP code (KeePass 2, KeePassXC, KeeTrayTOTP plugin) | TOTP code calculated by Hirzla, when the configuration can be converted |
| References between entries (`{REF:…@I:…}`) | Replaced by the referenced value |
| Expiry date | “Expiration” custom field |
| Non-standard auto-type settings | “Saisie automatique KeePass” (*KeePass auto-type*) custom field |

## What is not carried over { #ce-qui-nest-pas-repris }

- **Entry history**: only the current version is imported; the report counts the versions
  left behind.
- **The KeePass recycle bin**: its entries are skipped and counted.
- **TOTP codes that cannot be converted**: they are kept as they are in custom fields, and
  counted.
- **Values outside the vault's limits** (custom field too long, more than 64 fields,
  attachment too large or beyond 64): counted in the report.
- **References by title or by user name** (`@T:`, `@U:`…): they remain written as they are.
- **KeePass icons, colours and auto-type sequences**.

Everything is imported into the **personal locker**. Entries from the same group end up in the
same folder, which you can rename or move afterwards.

!!! warning "Limitation"
    Imported attachments are indeed kept in the vault, encrypted, but the 2.2.0 application
    cannot yet display or download them, and neither can the command line. They are carried
    over if you export the locker. Keep your KeePass database for as long as you might need an
    attachment.

## After the import { #apres-limport }

1. Browse a few secrets and check usernames, passwords and addresses.
2. Install the [browser extension](../installer/extension.md) to fill in your credentials on
   websites.
3. Create your [recovery kit](../utiliser/recouvrement.md) if you have not done so yet.
4. Put away or delete the old database. If you keep it, it remains protected by its own
   KeePass password.

!!! warning "Limitation"
    Deleting the old `.kdbx` database does not guarantee that it is physically erased on an
    SSD. It remains encrypted with its KeePass password: if that password was weak, also change
    your most important passwords.

## See also { #voir-aussi }

- [Import secrets](../utiliser/importer.md)
- [Import via CSV](migrer-csv.md), if you are coming from another password manager
- [Lockers and folders](../utiliser/casiers-et-dossiers.md)
