---
title: Auto-type in applications
description: Have the Hirzla password manager type a username or password into another application, on Windows, macOS or Linux X11, without ever pressing Enter.
---

# Auto-type in applications

Hirzla can type, on your behalf, a secret's username or password into another application: a
desktop client, an administration console, a sign-in window. The value does not go through the
clipboard. Hirzla first tells you which application is going to receive it, and never presses
Enter.

Feature available since version 1.0.0 (ADR 0072), on **Windows** and on **Linux in an X11
session**, and on **macOS** since version 2.6.0.

## Supported systems { #systemes-pris-en-charge }

| System | Auto-type |
| --- | --- |
| Windows | Yes |
| Linux, X11 session | Yes, if the X server has the XTEST extension |
| Linux, Wayland session | No, even with XWayland: a Wayland session hides its windows from X programs |
| macOS | Yes, since version 2.6.0, with your consent, which macOS asks for |

On an unsupported system, the **Type into an application…**
button does not appear on the secret's details.

!!! info "Since version 2.6.0"
    **macOS**: Hirzla writes the value into the field, without going through the keyboard. A
    password only goes into a password field; if there is none, nothing is typed. The first time,
    macOS asks you whether Hirzla may act on the application: from macOS 27.3 for that one only,
    before that for all of them. Accept, then start again. You can withdraw your consent in
    **System Settings › Privacy & Security**. A terminal only takes keys, which macOS may refuse:
    copy the value in that case.

    **Browsers**: the warning is always shown and the “Do not warn me again” box is not offered,
    because Hirzla sees the browser, not the address of the website. Check it before typing. The
    extension does check the address: prefer it for a website.

    **Quick search**: **Fill in** (++ctrl+enter++, ++cmd+enter++ on macOS) types the username
    and the password into the window you were in. For a page in two steps, choose the
    username in the warning, submit it yourself, then start again with the password.

## Typing into an application { #saisir-dans-une-application }

1. In the other application, place the cursor in the desired field.
2. Go back to Hirzla, open the secret's details and click **Type into an application…**.
3. Under **What should be typed?**, choose the value, then click **Continuer**
   (*Continue*).
4. The Hirzla window is minimised. The application that takes back the keyboard within 3 seconds
   is identified, then Hirzla returns and shows “Hirzla will type … of ‘titre’ into:” followed by the application's name, its path and its window
   title.
5. Check that it is indeed the expected application, then click **Type**. Otherwise,
   **Cancel**.
6. Hirzla types the value and announces “Saisi dans … Validez vous-même dans l'application.”
   (*Typed into … Confirm in the application yourself.*). Confirm in the application.

![Type into an application dialog: choosing the value to type](/assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Type into an application dialog: choosing the value to type](/assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Warning naming the application and window that will receive the typed value](/assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Warning naming the application and window that will receive the typed value](/assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Just before the first keystroke, Hirzla checks once more that the window that has the keyboard is
the same as the one announced. If it has changed, nothing is typed.

## What can be typed { #ce-qui-peut-etre-saisi }

| Type of secret | Choices offered under “What should be typed?” |
| --- | --- |
| Password | “The username, Tab, then the password”, “The password”, “The username”, “The content or the notes (a single line)” |
| Note | “The content or the notes (a single line)” |
| SSH key | “The passphrase” |
| TOTP code | “The username” (the code itself is not offered) |
| SSH connection, RDP connection, Passkey | None: the button does not appear |

Only the choices whose field is filled in are offered. A secret in the trash cannot be typed. The
typed value cannot exceed 4,096 characters or contain control characters: a multi-line note is
refused.

!!! warning "Not yet available"
    Specified (ADR 0072) but not yet coded: typing the one-time TOTP code. Copy the code from the
    details with **Copy the TOTP code**.

## The warning and terminals { #lavertissement-et-les-terminaux }

- In the warning, the **Do not warn me again for this application** box skips this step next time: Hirzla types as soon as the application is
  identified. The list of these applications is specific to the workstation. You manage it in
  **Settings › General › On this computer › Applications without an auto-type warning** (**Warn again**
  (*Warn again*), **Warn again for all**). See
  [Settings](reglages.md).
- For a terminal or console (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty…), the warning is
  always shown, with the note “This is a terminal: what is typed there may stay in the command history.” The box is not offered there.

## Limitations { #limites }

!!! warning "Limitation"
    Once typed, the value is visible to the application that receives it and to any program that
    monitors the keyboard, just like typing by hand. A program's name is a clue, not proof:
    malware can bear the name of a well-known program. Hirzla never presses Enter: a wrongly
    targeted field does not submit anything by itself.

Auto-type does not exist on the command line: the CLI copies to the clipboard. See
[Secrets on the command line](../cli/secrets.md).
