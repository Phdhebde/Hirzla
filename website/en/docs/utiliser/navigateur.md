---
title: Filling in and saving in the browser
description: Fill in a password on demand in Firefox, Chrome or Edge with the Hirzla password manager extension, only on the exact https site, and save a login.
---

# Filling in and saving in the browser

The Hirzla extension fills in a login saved in your vault when you ask it to, and only on the
exact `https` site for which it was saved. It also lets you save the login you have just typed
into a page, and generate a password. It keeps nothing and never unlocks the vault: the core does
the reading and writing.

To install the extension and its native host, see
[Installing the extension](../installer/extension.md). Passkeys have their own page:
[Passkeys](cles-d-acces.md).

## Before you start { #avant-de-commencer }

- Unlock the vault with the application or `hirzla unlock`. With the vault locked, the extension
  window shows “The vault is locked. Unlock it with the application or "hirzla unlock", then reopen Hirzla.” and an **Open Hirzla** button.
- **Open Hirzla** brings the application window to the front. It does not launch the
  application: if it is not running, the extension replies “Open Hirzla on this computer.”
- The padlock button at the top of the window (**Verrouiller le coffre**, *Lock the vault*) locks
  all the vaults unlocked on this workstation.

## Filling in a login { #remplir-un-identifiant }

1. Go to the site's sign-in page.
2. Click the Hirzla icon in the browser toolbar, or press ++alt+shift+h++ (shortcut can be changed
   in the browser settings).
3. The window shows the exact origin of the page and “Site vérifié : domaine exact, en https”
   (*Site verified: exact domain, over https*). Under **Logins for this site**, click **Fill** next to the desired account.

The extension fills in the password, and the username if it is visible in the same form, before
the password field. It does not submit the form: you click the sign-in button yourself. Nothing is
ever filled in without your click.

No login for this address: “No login saved for this exact site.” List too long: “There are more logins: use the application.”

### What is offered { #ce-qui-est-propose }

- Secrets of the **Password** type, not in the trash, that carry a web address.
- Since version 2.2.0, those in the **shared lockers** you can read (Server mode). Before that,
  only the personal locker was offered.
- With several vaults unlocked (since 2.1.0), the logins of each unlocked vault, each marked
  “Coffre : alias” (*Vault: alias*). A locked vault is never queried: the extension says so
  (“Coffre verrouillé : …”, *Vault locked: …*) and does not offer its logins. See
  [Several vaults](plusieurs-coffres.md).

## Origin rules { #les-regles-de-lorigine }

These rules protect against phishing: a fake site is never offered a password.

| Rule | Effect |
| --- | --- |
| `https` required | An `http` page is refused: “Hirzla only fills pages served over https.” |
| Exact host | The page's host must be exactly one of the hosts saved with the secret. No subdomain, no parent domain, no `www.` variant: `compte.exemple.fr` does not fill in `exemple.fr`, and vice versa. An internationalised name is compared in its ASCII form. |
| Port | The port is not taken into account: `https://exemple.fr:8443` and `https://exemple.fr` are the same site. |
| Origin re-read | The origin read when the window opened is read again just before filling in. If the page has changed in the meantime: “The page changed in the meantime. Reopen Hirzla on the page you want.” |
| Main document | Only the page's main document is filled in, never a frame (`iframe`) or a closed component (shadow DOM): “Autofill refused: only the main document of the page is filled.” |
| Visible field | The password field must be displayed, sufficiently opaque, at least 8 × 8 pixels and not covered: otherwise “Autofill refused: the password field is hidden or covered.” |

For a secret to be offered on a site, add the exact address in the secret's **Web addresses (one per line)** field, in the application. See
[Managing your secrets](secrets.md).

## Saving a login { #enregistrer-un-identifiant }

1. Type your username and password into the page, without submitting yet.
2. Open the extension window and click **Save the login typed**.
3. The **New login** form picks up what you typed in the page. Check the
   **Title** and the **Username**. With several vaults unlocked, choose
   the **Vault**.
4. Click **Save**. The extension announces “Login saved.”

The form text reminds you that the password will be saved for the displayed origin only. In
version 2.2.0, the login goes into the chosen vault's personal locker, at the root. If no vault is
chosen, it goes into the default vault if it is unlocked, otherwise into the first unlocked vault.

- A login that already exists for this site, with the same username, is never replaced: “A login with this username already exists for this site. Edit it in the application.”
- The extension does not detect form submission: it offers nothing on its own; you are the one
  who clicks **Save the login typed**.

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0).

On the development branch, the **New login** form gains two lists, **Locker**
and **Folder** (with the “Root of the locker” option). They offer the
lockers you can write to, including a shared locker where your role is Editor or higher. With an
older core, the lists do not appear and the login goes into the personal locker.

## Generating a password { #generer-un-mot-de-passe }

The window's **Generator** card draws a password through the core:

1. Set the **Length** (8 to 128, 20 by default) and the **Symbols** box
   (ticked by default).
2. Click **Generate**.
3. On a sign-up or password change page, click **Use on this page**.
   In version 2.2.0, the extension fills in the page's new password fields, then opens the
   **New login** form to save it.

This generator has neither modes nor profiles. For a passphrase, a PIN or a profile, use the
[application's generator](generateur.md).

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0).

On the development branch, **Use on this page** first opens the form (“Le mot de passe
généré sera enregistré, puis rempli dans la page, pour …”, *The generated password will be saved,
then filled into the page, for …*) with the **Save and fill**
button. The password is saved in the vault before it is filled in: it can no longer be lost if the
page is closed. The extension then announces “Login saved and filled into the page.”

## Error messages { #messages-derreur }

| Message | What to do |
| --- | --- |
| “The Hirzla host is not installed for this browser…” | The native host manifest is missing: see [Installing the extension](../installer/extension.md). |
| “The Hirzla core is not running…” | Unlock the vault with the application or `hirzla unlock`. |
| “The listening process is not the expected Hirzla core: connection refused.” | Another program is impersonating the core. Stop Hirzla and reinstall it from a verified source. |
| “No visible password field on this page.” | Open the site's sign-in form, then try again. |
| “Type a password in the page first.” | For **Save the login typed**, the page must contain the typed password. |
| “This vault is no longer registered on this computer. Reopen Hirzla.” | The vault has been removed or deleted in the meantime: close and reopen the window. |

## Limitations { #limites }

!!! warning "Limitation"
    The extension does not update an existing password: edit it in the application. It does not
    enter TOTP codes, does not fill in frames or `http` pages, and does not remember a new address
    at the time of filling in (ADR 0092). It is not published on any store (Firefox Add-ons,
    Chrome Web Store): it is installed manually.
