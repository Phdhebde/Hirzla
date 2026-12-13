---
title: Auto-type in applications
description: Have the Hirzla password manager type a username or password into another application, on Windows or Linux X11, without ever pressing Enter.
---

# Auto-type in applications

Hirzla can type, on your behalf, a secret's username or password into another application: a
desktop client, an administration console, a sign-in window. The value does not go through the
clipboard. Hirzla first tells you which application is going to receive it, and never presses
Enter.

Feature available since version 1.0.0 (ADR 0072), on **Windows** and on **Linux in an X11
session**.

## Supported systems { #systemes-pris-en-charge }

| System | Auto-type |
| --- | --- |
| Windows | Yes |
| Linux, X11 session | Yes, if the X server has the XTEST extension |
| Linux, Wayland session | No, even with XWayland: a Wayland session hides its windows from X programs |
| macOS | No |

On an unsupported system, the **Saisir dans une application…** (*Type into an application…*)
button does not appear on the secret's details.

!!! warning "Not yet available"
    Specified (ADR 0072) but not yet coded: auto-type on macOS.

## Typing into an application { #saisir-dans-une-application }

1. In the other application, place the cursor in the desired field.
2. Go back to Hirzla, open the secret's details and click **Saisir dans une application…**.
3. Under **Que saisir ?** (*What to type?*), choose the value, then click **Continuer**
   (*Continue*).
4. The Hirzla window is minimised. The application that takes back the keyboard within 3 seconds
   is identified, then Hirzla returns and shows “Hirzla va saisir … de « titre » dans :” (*Hirzla
   will type … from “title” into:*) followed by the application's name, its path and its window
   title.
5. Check that it is indeed the expected application, then click **Saisir** (*Type*). Otherwise,
   **Annuler** (*Cancel*).
6. Hirzla types the value and announces “Saisi dans … Validez vous-même dans l'application.”
   (*Typed into … Confirm in the application yourself.*). Confirm in the application.

![Type into an application dialog: choosing the value to type](/assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Type into an application dialog: choosing the value to type](/assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Warning naming the application and window that will receive the typed value](/assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Warning naming the application and window that will receive the typed value](/assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Just before the first keystroke, Hirzla checks once more that the window that has the keyboard is
the same as the one announced. If it has changed, nothing is typed.

## What can be typed { #ce-qui-peut-etre-saisi }

| Type of secret | Choices offered under “Que saisir ?” |
| --- | --- |
| Password | “L'identifiant, Tab, puis le mot de passe” (*The username, Tab, then the password*), “Le mot de passe” (*The password*), “L'identifiant” (*The username*), “Le contenu ou les notes (une seule ligne)” (*The content or notes (single line)*) |
| Note | “Le contenu ou les notes (une seule ligne)” |
| SSH key | “La phrase de passe” (*The passphrase*) |
| TOTP code | “L'identifiant” (the code itself is not offered) |
| SSH connection, RDP connection, Passkey | None: the button does not appear |

Only the choices whose field is filled in are offered. A secret in the trash cannot be typed. The
typed value cannot exceed 4,096 characters or contain control characters: a multi-line note is
refused.

!!! warning "Not yet available"
    Specified (ADR 0072) but not yet coded: typing the one-time TOTP code. Copy the code from the
    details with **Copier le code TOTP** (*Copy TOTP code*).

## The warning and terminals { #lavertissement-et-les-terminaux }

- In the warning, the **Ne plus m'avertir pour cette application** (*Do not warn me again for this
  application*) box skips this step next time: Hirzla types as soon as the application is
  identified. The list of these applications is specific to the workstation. You manage it in
  **Réglages › Général › Sur ce poste › Applications sans avertissement de saisie** (*Settings ›
  General › On this workstation › Applications without typing warning*) (**Avertir de nouveau**
  (*Warn again*), **Avertir de nouveau pour toutes** (*Warn again for all*)). See
  [Settings](reglages.md).
- For a terminal or console (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty…), the warning is
  always shown, with the note “C'est un terminal : ce qui y est saisi peut rester dans
  l'historique des commandes.” (*This is a terminal: what is typed into it may remain in the
  command history.*). The box is not offered there.

## Limitations { #limites }

!!! warning "Limitation"
    Once typed, the value is visible to the application that receives it and to any program that
    monitors the keyboard, just like typing by hand. A program's name is a clue, not proof:
    malware can bear the name of a well-known program. Hirzla never presses Enter: a wrongly
    targeted field does not submit anything by itself.

Auto-type does not exist on the command line: the CLI copies to the clipboard. See
[Secrets on the command line](../cli/secrets.md).
