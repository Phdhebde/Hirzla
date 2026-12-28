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
2. In Hirzla, open the site's password and click **Edit**.
3. Paste the key or address into **Two-factor authentication (TOTP)**, then click **Save**.
4. Give the site the code shown on the details to complete activation.

On a computer, Hirzla does not read QR codes: use manual entry.

## Reading the QR code with an Android phone { #lire-le-qr-code-avec-android }

This feature arrives with the version after 2.5.0.

1. Open the phone's camera and point it at the QR code shown on the computer.
2. Tap the link offered, then choose **Hirzla**. If another authenticator application is
   installed, Android asks which one to open.
3. Open your vault, then choose the login the code goes on, or **Create a new secret**.
4. Give the site the code shown to complete activation.

Hirzla forgets the QR code after two minutes if it was not used. If the login already has a code,
Hirzla asks before replacing it. The notification approvals of Microsoft Authenticator are not TOTP
codes: Hirzla does not take them over.

## Bringing codes over from Google Authenticator { #reprendre-google-authenticator }

On Android, with the version after 2.5.0.

1. In Google Authenticator, export your accounts: the application shows one or more QR codes.
2. Scan each QR code with the camera of the phone that has Hirzla, then choose **Hirzla**. A phone
   cannot point at its own screen: show the QR code on another one.
3. Tap each account to choose its secret, or **Create all** for a new secret per account left.

!!! warning "An export QR code holds all your keys"
    If you take a screenshot of it, do not send it through a messaging application or to an online
    photo library, and delete it afterwards, trash included. Keep Google Authenticator until each
    code from Hirzla has been accepted once.

## Creating a standalone TOTP code { #creer-un-code-totp-seul }

For an account whose password is not in Hirzla, create a secret of the **TOTP code**
type: **New secret**, type **TOTP code**, then “Title”,
“Username”, **Two-factor authentication (TOTP)**, and, if you wish, web addresses,
tags and notes.

## Reading and copying the code { #lire-et-copier-le-code }

The details show the code in groups of digits, a ring that empties until the change, the seconds
remaining, then the issuer, the number of digits and the period (“6 chiffres · toutes les 30 s”,
*6 digits · every 30 s*), and the algorithm if it is not SHA-1. The code changes by itself at each
period.

**Copy the TOTP code** copies it: “TOTP code copied. The clipboard will be cleared in 30 s.” On a password,
this button follows **Copy the password** and **Copy the username**; on a secret of the TOTP code type, it is the main action.

![Details of a password with its TOTP code, the ring and the seconds remaining](/assets/captures/code-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Details of a password with its TOTP code, the ring and the seconds remaining](/assets/captures/code-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Details of a TOTP code secret: 8-digit code using SHA-256](/assets/captures/secret-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Details of a TOTP code secret: 8-digit code using SHA-256](/assets/captures/secret-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Displaying a code does not delay the vault's auto-lock.

## Replacing or removing a TOTP { #remplacer-ou-retirer-un-totp }

Open the secret, then **Edit**. The **Two-factor authentication (TOTP)** field is empty: the
current key is never displayed again.

- Leave it empty to keep the current TOTP.
- Paste a new key or address to replace it.
- Tick **Remove the current TOTP** to delete it.

## What is accepted { #ce-qui-est-accepte }

| Item | Accepted |
| --- | --- |
| Input | `otpauth://totp/…` address, or base32 key of at least 16 characters (spaces and hyphens ignored) |
| Digits | 6 to 8 |
| Period | 15 to 300 seconds |
| Algorithm | HMAC-SHA-1, SHA-256, SHA-512 |
| Refused | HOTP (counter-based) codes, Steam codes |

Input in the wrong form is refused before saving: “Paste the ‘otpauth://totp/…’ address or the secret key in base32 (at least 16 characters) given by the site.”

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
