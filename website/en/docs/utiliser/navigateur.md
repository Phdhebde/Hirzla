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
  window shows “Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis
  rouvrez Hirzla.” (*The vault is locked. Unlock it with the application or “hirzla unlock”, then
  reopen Hirzla.*) and an **Ouvrir Hirzla** (*Open Hirzla*) button.
- **Ouvrir Hirzla** brings the application window to the front. It does not launch the
  application: if it is not running, the extension replies “Ouvrez Hirzla sur ce poste.” (*Open
  Hirzla on this workstation.*).
- The padlock button at the top of the window (**Verrouiller le coffre**, *Lock the vault*) locks
  all the vaults unlocked on this workstation.

## Filling in a login { #remplir-un-identifiant }

1. Go to the site's sign-in page.
2. Click the Hirzla icon in the browser toolbar, or press ++alt+shift+h++ (shortcut can be changed
   in the browser settings).
3. The window shows the exact origin of the page and “Site vérifié : domaine exact, en https”
   (*Site verified: exact domain, over https*). Under **Identifiants pour ce site** (*Logins for
   this site*), click **Remplir** (*Fill in*) next to the desired account.

The extension fills in the password, and the username if it is visible in the same form, before
the password field. It does not submit the form: you click the sign-in button yourself. Nothing is
ever filled in without your click.

No login for this address: “Aucun identifiant enregistré pour ce site exact.” (*No login saved for
this exact site.*). List too long: “D'autres identifiants existent : utilisez l'application.”
(*Other logins exist: use the application.*).

### What is offered { #ce-qui-est-propose }

- Secrets of the **Mot de passe** (*Password*) type, not in the trash, that carry a web address.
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
| `https` required | An `http` page is refused: “Hirzla ne remplit que les pages servies en https.” (*Hirzla only fills in pages served over https.*) |
| Exact host | The page's host must be exactly one of the hosts saved with the secret. No subdomain, no parent domain, no `www.` variant: `compte.exemple.fr` does not fill in `exemple.fr`, and vice versa. An internationalised name is compared in its ASCII form. |
| Port | The port is not taken into account: `https://exemple.fr:8443` and `https://exemple.fr` are the same site. |
| Origin re-read | The origin read when the window opened is read again just before filling in. If the page has changed in the meantime: “La page a changé entre-temps. Rouvrez Hirzla sur la page voulue.” (*The page has changed in the meantime. Reopen Hirzla on the desired page.*) |
| Main document | Only the page's main document is filled in, never a frame (`iframe`) or a closed component (shadow DOM): “Remplissage refusé : seul le document principal de la page est rempli.” (*Filling in refused: only the page's main document is filled in.*) |
| Visible field | The password field must be displayed, sufficiently opaque, at least 8 × 8 pixels and not covered: otherwise “Remplissage refusé : le champ de mot de passe est masqué ou recouvert.” (*Filling in refused: the password field is hidden or covered.*) |

For a secret to be offered on a site, add the exact address in the secret's **Adresses web (une
par ligne)** (*Web addresses (one per line)*) field, in the application. See
[Managing your secrets](secrets.md).

## Saving a login { #enregistrer-un-identifiant }

1. Type your username and password into the page, without submitting yet.
2. Open the extension window and click **Enregistrer l'identifiant saisi** (*Save the login
   entered*).
3. The **Nouvel identifiant** (*New login*) form picks up what you typed in the page. Check the
   **Titre** (*Title*) and the **Identifiant** (*Username*). With several vaults unlocked, choose
   the **Coffre** (*Vault*).
4. Click **Enregistrer** (*Save*). The extension announces “Identifiant enregistré.” (*Login
   saved.*).

The form text reminds you that the password will be saved for the displayed origin only. In
version 2.2.0, the login goes into the chosen vault's personal locker, at the root. If no vault is
chosen, it goes into the default vault if it is unlocked, otherwise into the first unlocked vault.

- A login that already exists for this site, with the same username, is never replaced: “Un
  identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application.” (*A login
  with this name already exists for this site. Edit it in the application.*).
- The extension does not detect form submission: it offers nothing on its own; you are the one
  who clicks **Enregistrer l'identifiant saisi**.

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0).

On the development branch, the **Nouvel identifiant** form gains two lists, **Casier** (*Locker*)
and **Dossier** (*Folder*) (with the “Racine du casier” (*Locker root*) option). They offer the
lockers you can write to, including a shared locker where your role is Editor or higher. With an
older core, the lists do not appear and the login goes into the personal locker.

## Generating a password { #generer-un-mot-de-passe }

The window's **Générateur** (*Generator*) card draws a password through the core:

1. Set the **Longueur** (*Length*) (8 to 128, 20 by default) and the **Symboles** (*Symbols*) box
   (ticked by default).
2. Click **Générer** (*Generate*).
3. On a sign-up or password change page, click **Utiliser sur cette page** (*Use on this page*).
   In version 2.2.0, the extension fills in the page's new password fields, then opens the
   **Nouvel identifiant** form to save it.

This generator has neither modes nor profiles. For a passphrase, a PIN or a profile, use the
[application's generator](generateur.md).

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0).

On the development branch, **Utiliser sur cette page** first opens the form (“Le mot de passe
généré sera enregistré, puis rempli dans la page, pour …”, *The generated password will be saved,
then filled into the page, for …*) with the **Enregistrer et remplir** (*Save and fill in*)
button. The password is saved in the vault before it is filled in: it can no longer be lost if the
page is closed. The extension then announces “Identifiant enregistré et rempli dans la page.”
(*Login saved and filled into the page.*).

## Error messages { #messages-derreur }

| Message | What to do |
| --- | --- |
| “L'hôte Hirzla n'est pas installé pour ce navigateur…” (*The Hirzla host is not installed for this browser…*) | The native host manifest is missing: see [Installing the extension](../installer/extension.md). |
| “Le noyau Hirzla n'est pas démarré…” (*The Hirzla core is not running…*) | Unlock the vault with the application or `hirzla unlock`. |
| “Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.” (*The listening process is not the expected Hirzla core: connection refused.*) | Another program is impersonating the core. Stop Hirzla and reinstall it from a verified source. |
| “Aucun champ de mot de passe visible sur cette page.” (*No visible password field on this page.*) | Open the site's sign-in form, then try again. |
| “Saisissez d'abord un mot de passe dans la page.” (*First type a password into the page.*) | For **Enregistrer l'identifiant saisi**, the page must contain the typed password. |
| “Ce coffre n'est plus inscrit sur ce poste. Rouvrez Hirzla.” (*This vault is no longer registered on this workstation. Reopen Hirzla.*) | The vault has been removed or deleted in the meantime: close and reopen the window. |

## Limitations { #limites }

!!! warning "Limitation"
    The extension does not update an existing password: edit it in the application. It does not
    enter TOTP codes, does not fill in frames or `http` pages, and does not remember a new address
    at the time of filling in (ADR 0092). It is not published on any store (Firefox Add-ons,
    Chrome Web Store): it is installed manually.
