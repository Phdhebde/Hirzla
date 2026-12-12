---
title: TOTP two-factor authentication codes
description: "Replace your authenticator app with the Hirzla password manager: add a TOTP two-factor authentication code, display it and copy it."
---

# TOTP codes (two-factor authentication)

Hirzla calculates the 6- to 8-digit one-time codes required by sites protected by TOTP two-factor
authentication, in place of an authenticator app. The TOTP key stays sealed in the vault: only the
code is displayed. Available since version 1.1.0.

## Adding a TOTP to a password { #ajouter-un-totp-a-un-mot-de-passe }

1. On the site, enable two-factor authentication. Below the QR code, choose manual entry: the site
   gives a secret key (in base32), or an address starting with `otpauth://totp/`.
2. In Hirzla, open the site's password and click **Modifier** (*Edit*).
3. Paste the key or address into **Double authentification (TOTP)** (*Two-factor authentication
   (TOTP)*), then click **Enregistrer** (*Save*).
4. Give the site the code shown on the details to complete activation.

Hirzla does not read QR codes: always use manual entry.

## Creating a standalone TOTP code { #creer-un-code-totp-seul }

For an account whose password is not in Hirzla, create a secret of the **Code TOTP** (*TOTP code*)
type: **Nouveau secret** (*New secret*), type **Code TOTP**, then “Titre” (*Title*),
“Identifiant” (*Username*), **Double authentification (TOTP)**, and, if you wish, web addresses,
tags and notes.

## Reading and copying the code { #lire-et-copier-le-code }

The details show the code in groups of digits, a ring that empties until the change, the seconds
remaining, then the issuer, the number of digits and the period (“6 chiffres · toutes les 30 s”,
*6 digits · every 30 s*), and the algorithm if it is not SHA-1. The code changes by itself at each
period.

**Copier le code TOTP** (*Copy TOTP code*) copies it: “Code TOTP copié. Le presse-papiers sera
effacé dans 30 s.” (*TOTP code copied. The clipboard will be cleared in 30 s.*). On a password,
this button follows **Copier le mot de passe** (*Copy password*) and **Copier l'identifiant**
(*Copy username*); on a secret of the TOTP code type, it is the main action.

![Details of a password with its TOTP code, the ring and the seconds remaining](/assets/captures/code-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Details of a password with its TOTP code, the ring and the seconds remaining](/assets/captures/code-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Details of a TOTP code secret: 8-digit code using SHA-256](/assets/captures/secret-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Details of a TOTP code secret: 8-digit code using SHA-256](/assets/captures/secret-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Displaying a code does not delay the vault's auto-lock.

## Replacing or removing a TOTP { #remplacer-ou-retirer-un-totp }

Open the secret, then **Modifier**. The **Double authentification (TOTP)** field is empty: the
current key is never displayed again.

- Leave it empty to keep the current TOTP.
- Paste a new key or address to replace it.
- Tick **Retirer le TOTP actuel** (*Remove the current TOTP*) to delete it.

## What is accepted { #ce-qui-est-accepte }

| Item | Accepted |
| --- | --- |
| Input | `otpauth://totp/…` address, or base32 key of at least 16 characters (spaces and hyphens ignored) |
| Digits | 6 to 8 |
| Period | 15 to 300 seconds |
| Algorithm | HMAC-SHA-1, SHA-256, SHA-512 |
| Refused | HOTP (counter-based) codes, Steam codes |

Input in the wrong form is refused before saving: “Collez l'adresse « otpauth://totp/… » ou la clé
secrète en base32 (au moins 16 caractères) donnée par le site.” (*Paste the “otpauth://totp/…”
address or the base32 secret key (at least 16 characters) given by the site.*).

![Edit form with the refusal message for a malformed TOTP key](/assets/captures/totp-refuse-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Edit form with the refusal message for a malformed TOTP key](/assets/captures/totp-refuse-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

TOTPs imported from a KeePass database are usable as they are; those that Hirzla cannot convert
are reported in the import report. See [Importing](importer.md).

## Good to know { #a-savoir }

- The code is calculated by the core according to RFC 6238. The key never leaves the core; a code
  is never logged.
- Keeping the password and the TOTP in the same vault is convenient, but brings both factors
  together in one place: someone who unlocks the vault has both. For your most sensitive accounts,
  you can keep the TOTP elsewhere, or use a hardware security key.

!!! warning "Limitation"
    The browser extension does not fill in TOTP codes, and auto-type in applications does not type
    them: copy the code, then paste it.

## From the command line { #en-ligne-de-commande }

```sh
hirzla totp "Messagerie Proton"            # copies the current code
hirzla totp "Messagerie Proton" --suivant  # the code for the next period
hirzla totp "Messagerie Proton" --definir  # adds or replaces (key entered without echo)
hirzla totp "Messagerie Proton" --retirer
hirzla totp "Forge logicielle" --creer --identifiant marie
```

See [Secrets, TOTP, connections, generator](../cli/secrets.md) and
[ADR 0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) (in French).
