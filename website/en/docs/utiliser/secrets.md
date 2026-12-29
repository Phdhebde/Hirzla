---
title: Managing your secrets
description: "Create, copy, reveal, organise and find your passwords in Hirzla: types of secret, search, Ctrl+K actions, history and trash."
---

# Managing your secrets

A secret is an entry in the vault: password, note, TOTP code, connection, SSH key, passkey,
profile. It stays **sealed** (encrypted) until you reveal or copy it, and each change keeps the
previous version. This page describes the desktop application in version 2.6.0.

![Personal locker: sidebar, folders and secrets in the middle, details of a password on the right](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Personal locker: sidebar, folders and secrets in the middle, details of a password on the right](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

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

Click **Add**, at the top right, then choose:

| Choice | What it creates |
| --- | --- |
| Password (++ctrl+n++) | A password. It is also the way to a note or a TOTP code on its own. |
| SSH, SFTP or RDP connection | A connection. See [SSH and RDP](connexions.md). |
| SSH key | An SSH key, from its file. |
| Profile | A person's contact details. See [Profiles](#profils). |
| Shared locker | A shared locker, if the vault is connected to a server. See [Lockers and folders](casiers-et-dossiers.md). |
| Import (++alt+i++) | The secrets of a file. See [Importing](importer.md). |

![Add menu open: password, connection, SSH key, profile, import](/assets/captures/ajouter-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Add menu open: password, connection, SSH key, profile, import](/assets/captures/ajouter-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

For a password, the essentials are enough: title, username, password and web addresses. Hirzla
offers a password it has already generated (“Generated for you. Type your own to replace it.”). The
**Add a note, an SSH key, a connection…** link shows the choice of type and the other fields.
Finish with **Save**.

![New secret form: title, username, generated password and web addresses](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![New secret form: title, username, generated password and web addresses](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

The fields of a **password**:

| Field | Purpose |
| --- | --- |
| Title | Required. This is the name shown in the list. A web address pasted here also fills in the addresses. |
| Locker | Appears only if you can write to several lockers. |
| Username | The account's user name or email address. |
| Password | **Show** displays what you type; **Generate** opens the generator below the field. |
| Web addresses (one per line) | The sites where the extension will offer this login. |
| Two-factor authentication (TOTP) | The `otpauth://totp/…` address or the base32 key given by the site. |
| Tags (separated by commas) | Words to classify and find the secret. |
| Notes | Free text, sealed like the password. |
| Favorite | Adds the secret to the favourites. |

**Generate** offers a value drawn according to a profile (“Default”, “Long term, 256 bits”…) with
its entropy: **Another value** draws a new one, **Use** puts it in the field. See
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

Choose a secret in the list: its details appear on the right. Below the title, the secret's
location can be clicked, then come the buttons:

- the main button copies what you came for: **Copy the password** for a password, **Copy the TOTP
  code**, **Copy the content** for a note, **Copy the public key** for an SSH key. When a password
  also has a TOTP code, the button offers that code right after the password has been copied;
- **Open the website** opens the secret's first address in the system browser;
- **Edit**;
- **More** opens the menu of other actions: copy another field, **Add to favorites**, **Move…**,
  **Version history**, **Type into an application…** when the system allows it (see
  [Auto-type](saisie-automatique.md)), **Move to trash**. Right-clicking the secret in the list
  opens the same menu.

![More menu of a secret's details, with each action and its shortcut](/assets/captures/menu-de-la-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![More menu of a secret's details, with each action and its shortcut](/assets/captures/menu-de-la-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Revealing a field { #reveler-un-champ }

A secret field shows dots and the status “Sealed”. Click **Reveal**: the status changes to
“Unsealed” and a “Hidden in 15 s” countdown appears. The field hides itself at the end of the
delay, which can be set in **Settings › General** (5, 10, 15 or 30 seconds). **Hide** closes it
immediately.

![Details of an unsealed password, with the “Hidden in 15 s” countdown](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Details of an unsealed password, with the “Hidden in 15 s” countdown](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Copying, and the clipboard { #copier-et-le-presse-papiers }

Each row of the details has its own **Copy** button. Double-clicking a secret in the list, or
pressing ++enter++, does the same as the main button.

- The value goes from the core to the clipboard without passing through the application page.
- It is marked to stay out of the clipboard history and its cloud synchronisation (Windows), or as
  concealed content (macOS).
- It is cleared after the delay, **only if** the clipboard still contains it: anything you copied
  in the meantime is left alone. It is also cleared when the vault locks and when you quit Hirzla.

The delay is set in **Settings › Security**: 10, 15, 20 or 30 seconds, 1, 2 or 5 minutes, 30
seconds by default.

## Editing a secret { #modifier-un-secret }

Click **Edit**. The “Edit the secret” form shows the title, username,
addresses and tags. Sealed values (password, TOTP, notes) are not displayed again:

- leave the field empty to keep the current value;
- enter a new value to replace it;
- tick **Clear the current password**, **Remove the current TOTP** or **Clear the current notes**
  to delete it.

SSH keys and passkeys cannot be edited: the **Edit** button does not appear.

## Finding a secret { #retrouver-un-secret }

### Search { #recherche }

Just type: wherever you are in the list, the text goes into the search at the top of the window.
++ctrl+f++ also puts the cursor there. The core searches the title, username, addresses and tags,
across the whole vault, readable shared lockers included. The content of notes and passwords is not
searched.

Lockers and folders whose name matches appear too, as do the secrets of the other unlocked vaults.
In the trash, the search covers the trash only. ++escape++ clears it.

![Search for “routeur”: a single secret found, its details on the right](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Search for “routeur”: a single secret found, its details on the right](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### List and filters { #liste-et-filtres }

**All secrets** lists the vault's active secrets. A locker first shows its folders, then the
secrets stored directly in that place. The “All types” menu above the list keeps a single type.

++arrow-up++ and ++arrow-down++ move through the list, ++arrow-right++ enters a folder,
++arrow-left++ leaves it.

### Favourites { #favoris }

**Add to favorites**, in the **More** menu (++ctrl+d++), marks the secret with a star. Favourites
are gathered under **Favorites**, in the sidebar.

### All actions: Ctrl+K { #toutes-les-actions-ctrlk }

++ctrl+k++ shows everything you can do with the chosen secret or folder, with the shortcuts, then
the general actions. Type to filter, ++enter++ to run. **Assign a shortcut…** gives that secret or
folder a shortcut of its own. See [Keyboard shortcuts](raccourcis.md).

## Moving a secret { #deplacer-un-secret }

1. In the **More** menu, choose **Move…** (++ctrl+shift+m++).
2. Search for a locker or a folder by name, or choose it in the list. **New folder** creates one
   without leaving the window.
3. Check the destination shown, then click **Move**.

If the destination changes who can read the secret, the window names the people who gain or lose
access, and the button becomes **Share and move** when other people gain access. A secret with an
attached file cannot change locker. See [Lockers and folders](casiers-et-dossiers.md).

![Move window: search for “infra”, folder found and destination shown](/assets/captures/deplacer-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Move window: search for “infra”, folder found and destination shown](/assets/captures/deplacer-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

To act on several secrets, open a locker and click **Select**, tick them, then **Move…** or **Move
to trash**. **Finish** leaves this mode.

## History and restoring { #historique-et-restauration }

Each change keeps the previous version.

1. In the **More** menu, choose **Version history** (++ctrl+shift+h++).
2. The page lists the versions on the left, most recent first, with their date. Choose one: its
   changed fields are marked.
3. Reveal or copy its old values with the buttons of each field.
4. **Restore this version** makes it the current state of the secret, after confirmation.

Restoring a version creates a new version: nothing is deleted, and the version before it stays in
the history.

![History page of a secret: versions on the left, chosen version on the right and the Restore this version button](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![History page of a secret: versions on the left, chosen version on the right and the Restore this version button](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Trash { #corbeille }

- **Move to trash**: last choice of the **More** menu, or ++ctrl+backspace++. The secret leaves the
  list. **Undo**, in the message shown, or ++ctrl+z++ puts it back.
- **Put back in the vault**: open **Trash** in the sidebar, choose the secret and click this button.
- **Delete permanently**: in the trash, **More** menu. This action cannot be undone.

Deleting a folder also sends the secrets it contains to the trash. The trash does not empty itself.

![Trash with a secret and its Put back in the vault button](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Trash with a secret and its Put back in the vault button](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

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
