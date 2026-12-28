---
title: Managing your secrets
description: "Create, copy, reveal and find your passwords in the Hirzla password manager: secret types, search, Ctrl+K palette, favourites, history and trash."
---

# Managing your secrets

!!! info "Since version 2.6.0"

    The desktop application has a new layout: a sidebar shows the lockers, their folders, the trash
    and the settings, and the details have a single main button. The screenshots and some of the
    labels and shortcuts on this page still show the previous one.

A secret is an entry in the vault: password, note, TOTP code, connection, SSH key, passkey. It
stays **sealed** (encrypted) until you reveal or copy it, and each change keeps the previous
version. This page describes the desktop application in version 2.3.0.

![List of secrets on the left and details of a password on the right](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![List of secrets on the left and details of a password on the right](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Types of secret { #les-types-de-secrets }

| Type | What it contains | Create in the application | Edit |
| --- | --- | --- | --- |
| Password | Username, password, optional TOTP, web addresses, notes | Yes | Yes |
| Note | A sealed text | Yes | Yes |
| TOTP code | A two-factor authentication code on its own. See [TOTP codes](totp.md) | Yes | Yes |
| SSH connection, RDP connection | Host, port, username, password, jump host. See [SSH and RDP](connexions.md) | Yes | Yes |
| SSH key | An OpenSSH private key, its public key and its passphrase | Yes, from a file | No |
| Passkey | A passkey created by the extension. See [Passkeys](cles-d-acces.md) | No, by the extension only | No |

Any secret can be marked as a **favorite** from its details. **Tags**
are entered in the creation or edit form.

## Creating a secret { #creer-un-secret }

1. Click **New secret**, or ++ctrl+n++.
2. Choose the **Type**: **Password**, **Note**, **SSH connection**, **RDP connection**, **SSH key** or
   **TOTP code**. The fields adapt to the type.
3. Fill in the fields, then click **Save**.

![New secret form: username, password with the generator open, TOTP, web addresses and tags](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![New secret form: username, password with the generator open, TOTP, web addresses and tags](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The fields of a **password**:

| Field | Purpose |
| --- | --- |
| Title | Required. This is the name shown in the list. |
| Locker | Appears only if you can write to several lockers. |
| Username | The account's user name or email address. |
| Password | **Show** displays what you type; **Generate** opens the generator below the field. |
| Double authentification (TOTP) (*Two-factor authentication (TOTP)*) | The `otpauth://totp/…` address or the base32 key given by the site. |
| Adresses web (une par ligne) (*Web addresses (one per line)*) | The sites where the extension will offer this login. |
| Étiquettes (séparées par des virgules) (*Tags (comma-separated)*) | Words to classify and find the secret. |
| Notes | Free text, sealed like the password. |
| Favori | Adds the secret to the favourites. |

Below the password field, **Generate** offers a value drawn according to a profile (“Default”, “Long term, 256 bits”…) with its entropy: **Another value** draws a new one, **Use** puts it in the field. See
[Generator](generateur.md).

### Several usernames for one account { #plusieurs-identifiants }

A site sometimes accepts an email address, a phone number or a customer number with the same
password. Under **Username**, click **Add a username**: each one can have a label, and the **Use as
main** arrow swaps it with the first one. A secret keeps eight of them besides the main one.

The record shows them all with their **Copy** button, and the search finds them.

!!! warning "Update all your devices first"
    A device with an older version of Hirzla no longer sees the changes to a secret with several
    usernames, password included, until it is updated. An older version cannot open the vault file
    in which you created it either.

A secret created while a folder is displayed is stored in that folder. Otherwise, it goes to the
root of the personal locker (or of the chosen locker).

### Profiles { #profils }

A profile keeps the contact details of a person: first name, last name, email, phone, address and,
if needed, title, middle names, date of birth, company and region. **Add › Profile** creates one;
everything is optional except the title.

In the details, each row has its **Copy** button, and **Copy the postal address** copies the street,
postal code and city at once. On Android, a profile is shown and copied; it is created and edited
from a computer. Hirzla does not fill sign-up forms with a profile yet.

!!! warning "Update all your devices first"
    An older version of Hirzla cannot open the file of a vault in which you created a profile.

### Web addresses { #adresses-web }

The browser extension only offers a login on an `https` page whose host is **exactly** one of the
secret's addresses: neither a subdomain nor a parent domain. So enter each relevant host, one per
line (for example `https://compte.exemple.fr` and `https://www.exemple.fr`). Addresses can be added
to the Password and TOTP code types. See [Filling in and saving in the browser](navigateur.md).

### Tags { #etiquettes }

Separate tags with commas: `banque, famille`. They are shown on the details and the search takes
them into account. Addresses and tags can be edited since version 1.2.0.

## Secret details { #la-fiche-dun-secret }

Click a secret in the list to open its details. At the top are the type, locker and folder, then
the title. On the right:

- the **Add to favorites** / **Remove from favorites** star;
- **Edit**;
- the **⋯** menu (“More actions”): **Move…** (if the locker has
  folders), **History**, **Move to trash**.

Below the title are the type's most frequent actions: **Copy the password**, **Copy the username**, **Copy the TOTP code**, **Copy the content** (note) or **Copy the public key** (SSH key), and **Type into an application…** when the system
allows it (see [Auto-type](saisie-automatique.md)).

### Revealing a field { #reveler-un-champ }

A secret field shows dots and the status “Sealed”. The eye-shaped button (“Reveal: password”) unseals it: the status changes to “Unsealed” and a
“Hidden in 15 s” countdown appears. The field hides itself at the end of the
delay, which can be set in **Settings › General › Display** (5,
10, 15 or 30 seconds). The same button (“Hide: password”) closes it
immediately.

![Details of an unsealed password, with the “Hidden in 15 s” countdown](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Details of an unsealed password, with the “Hidden in 15 s” countdown](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Copying, and the clipboard { #copier-et-le-presse-papiers }

Each field has its own copy button (“Copy: password”). The application
announces, for example: “Mot de passe copié. Le presse-papiers sera effacé dans 30 s.” (*Password
copied. The clipboard will be cleared in 30 s.*).

- The value goes from the core to the clipboard without passing through the application page.
- It is marked to stay out of the clipboard history and its cloud synchronisation (Windows), or
  as concealed content (macOS).
- It is cleared after the delay, **only if** the clipboard still contains it: anything you copied
  in the meantime is left alone. It is also cleared when the vault locks and when you quit
  Hirzla.

The delay is set in **Settings › Security › Vault**: 10, 20, 30,
60, 120 or 300 seconds, 30 by default.

## Editing a secret { #modifier-un-secret }

Click **Edit**. The “Edit the secret” form shows the title, username,
addresses and tags. Sealed values (password, TOTP, notes) are not displayed again:

- leave the field empty to keep the current value;
- enter a new value to replace it;
- tick **Clear the current password**, **Remove the current TOTP** or **Clear the current notes** to delete it.

SSH keys and passkeys cannot be edited: the **Edit** button does not appear.

## Finding a secret { #retrouver-un-secret }

### List and filters { #liste-et-filtres }

**All secrets** lists the vault's active secrets. Above the list, the chips
filter by type: **All**, **Passwords** (TOTP codes included), **SSH keys**, **Connections**, **Notes**. Passkeys only appear under
**All**.

With the keyboard: ++arrow-up++ and ++arrow-down++ move through the list, ++home++ and ++end++ go
to the first and last, ++enter++ moves to the details.

Double-clicking a secret in the list opens its site in the system browser: the secret's first
`http` or `https` address. Without an address, the application says so (“This secret has no web
address to open.”).

In the details, each site under **Sites** is a link: a click opens, in the same browser, the
secret's first address on that site.

### Search { #recherche }

Type in “Filter the list”, at the top of the window, or press ++ctrl+f++. The
core searches the title, username, addresses and tags, across the whole vault, readable shared
lockers included. The content of notes and passwords is not searched.

++escape++ clears the search; ++arrow-down++ moves to the list. Typing from another view shows the
filtered list.

![Search for “routeur”: a single secret found, its details on the right](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Search for “routeur”: a single secret found, its details on the right](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Ctrl+K palette { #palette-ctrlk }

The “Search for a secret or an action” palette takes you
straight to a secret or a command:

1. Press ++ctrl+k++ (++cmd+k++ on macOS), or click the **Ctrl K** key in the search bar.
2. Type a few letters. The results are grouped: “Favorites” (before you type
   anything), “Secrets”, the secrets of the **other unlocked vaults** (“Vault ‘alias’”), then “Actions”.
3. ++enter++ opens the secret; ++ctrl+enter++ copies its password; ++arrow-up++ and
   ++arrow-down++ select; ++escape++ closes.

Choosing a secret from another vault switches to that vault's tab. The actions offered: “Nouveau
secret”, “Home”, “Import secrets”, “Password generator”, “Server”, “Settings”, “Lock the vault”.

![Ctrl+K palette open with “ma” typed, showing the list of secrets](/assets/captures/palette-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ctrl+K palette open with “ma” typed, showing the list of secrets](/assets/captures/palette-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Favourites { #favoris }

Click the star on the details, or tick **Favori** in the form. Favourites are gathered under
**Favorites**, on the left, on the home screen and at the top of the palette.

## History and restoring { #historique-et-restauration }

Each change keeps the previous version.

1. On the details, open the **⋯** menu, then **History**.
2. The “History of ‘…’” dialog lists the versions, most recent first, with
   their date and the fields changed (“Changed: password”).
3. For each version, **Révéler** (*Reveal*) and **Copy** give access to its old values.
4. **Restore this version** makes it the current state of the secret,
   after confirmation.

Restoring a version creates a new version: nothing is deleted, and the previous version stays in
the history.

![History dialog of a secret, with its versions and the Restore this version button](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![History dialog of a secret, with its versions and the Restore this version button](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Bin { #corbeille }

- **Move to trash**: **⋯** menu on the details. The secret leaves the list and goes to
  **Trash**, on the left.
- **Restore**: in the trash, open the secret and click **Restore**. It returns to the
  list.
- **Delete permanently**: in the trash, **⋯** menu. This action cannot
  be undone.

Deleting a folder also sends the secrets it contains to the trash. The trash does not empty itself.

![Bin with a secret and its Restore button](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bin with a secret and its Restore button](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Attached files { #fichiers-joints }

A KeePass (KDBX) import, or importing a locker export, brings in attachments: they are kept
sealed in the vault, with the secret they belong to, and the import report counts them. A locker
export also includes them.

!!! warning "Limitation"
    Neither the application nor the command line has any interface for attached files: in
    version 2.6.0 you cannot add them, view them or save them to disk. A secret of the “Fichier”
    (*File*) type shows “This type of secret will be shown in a future version of the application.”

## From the command line { #en-ligne-de-commande }

```sh
hirzla ls banque                     # list, with a search
hirzla get "Messagerie Proton"       # copies the password (cleared after the delay)
hirzla set "Wi-Fi maison" --generer  # creates or edits, with a drawn value
hirzla history "Messagerie Proton"   # versions
hirzla restore "Messagerie Proton" --version 2
hirzla rm "Ancien forum"             # trash; --purger to delete permanently
```

See [Secrets, TOTP, connections, generator](../cli/secrets.md).
