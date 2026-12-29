---
title: Keyboard shortcuts
description: "All Hirzla password manager keyboard shortcuts: search, copy, folders, vaults, settings, browser extension, and how to change them."
---

# Keyboard shortcuts

Hirzla can be driven entirely from the keyboard. This page gives the original shortcuts of the
2.6.1 desktop application and the one for the browser extension. On macOS, ++cmd++ replaces
++ctrl++ and ++option++ replaces ++alt++.

The current list, with your own keys, is in **Settings › Keyboard shortcuts** (++ctrl+shift+k++).
All these shortcuts can be changed: see [Changing a shortcut](#changer-un-raccourci).

![Keyboard shortcuts page of the settings: search, personal shortcuts and shortcuts by group](/assets/captures/raccourcis-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Keyboard shortcuts page of the settings: search, personal shortcuts and shortcuts by group](/assets/captures/raccourcis-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## The essentials { #les-essentiels }

| Shortcut | Effect |
| --- | --- |
| Typing text | Searches all secrets |
| ++enter++ | Copies the password of the chosen secret; pressed again, its TOTP code if it has one |
| ++ctrl+k++ | Shows everything you can do with the chosen secret or folder |
| ++escape++ | Clears the search, closes the window shown or goes up one level |
| ++ctrl+l++ | Locks the vault |

## Moving around the list { #se-deplacer-dans-la-liste }

| Shortcut | Effect |
| --- | --- |
| ++arrow-down++ | Next line |
| ++arrow-up++ | Previous line |
| ++arrow-right++ | Open the folder |
| ++arrow-left++ | Go up one level |
| ++ctrl+arrow-up++ | First line |
| ++ctrl+arrow-down++ | Last line |
| ++alt+arrow-left++ | Previous location |
| ++alt+arrow-right++ | Next location |

These keys also work from the search field. ++arrow-right++ enters a folder, ++arrow-left++ leaves
it.

## Going to a page { #aller-a-une-page }

| Shortcut | Effect |
| --- | --- |
| ++ctrl+f++ | Search |
| ++alt+c++ | Lockers |
| ++alt+f++ | Favorites |
| ++alt+t++ | All secrets |
| ++alt+b++ | Trash |
| ++ctrl+g++ | Generator |
| ++alt+s++ | Server |
| ++alt+o++ | Organization |
| ++alt+i++ | Import secrets |
| ++ctrl+comma++ | Settings |
| ++ctrl+shift+k++ | Keyboard shortcuts |

## Vaults { #coffres }

| Shortcut | Effect |
| --- | --- |
| ++alt+1++ to ++alt+9++ | Shows the first vault, the second one and so on, when the workstation has several |
| ++ctrl+l++ | Lock the vault |

## Acting on the chosen secret { #agir-sur-le-secret-choisi }

| Shortcut | Effect |
| --- | --- |
| ++ctrl+c++ | Copy the password |
| ++ctrl+i++ | Copy the username |
| ++ctrl+shift+o++ | Copy the TOTP code |
| ++ctrl+shift+v++ | Reveal or hide |
| ++ctrl+o++ | Open the website |
| ++ctrl+shift+h++ | Version history |

## Organising { #ranger }

| Shortcut | Effect |
| --- | --- |
| ++ctrl+e++ | Edit or rename |
| ++ctrl+shift+m++ | Move… |
| ++ctrl+d++ | Add to or remove from favorites |
| ++ctrl+shift+a++ | Select several secrets |
| ++ctrl+z++ | Undo moving to the trash |
| None by default | Restore |
| ++ctrl+backspace++, ++ctrl+delete++ | Move to trash, delete |

## Creating { #creer }

| Shortcut | Effect |
| --- | --- |
| ++ctrl+n++ | New secret |
| ++ctrl+shift+n++, ++alt+d++ | New folder |
| None by default | New shared locker… |

## Interface { #interface }

| Shortcut | Effect |
| --- | --- |
| ++ctrl+k++ | Actions on the secret or folder |
| ++alt+v++ | Show or hide the preview |
| ++ctrl+shift+s++ | Sync |
| None by default | Light or dark theme |

In the settings, the history and the other pages with sections, ++arrow-up++ and ++arrow-down++
change section and ++escape++ leaves the page.

## Changing a shortcut { #changer-un-raccourci }

1. Open **Settings › Keyboard shortcuts**.
2. Click the keys shown to the right of a command, or **Add** if it has none.
3. Press the keys you want. If they are already in use, Hirzla says what for and offers **Replace**.

**Restore defaults** brings back the original shortcuts.

A secret, a locker or a folder can also have its own shortcut: choose it in the list, press
++ctrl+k++, then choose **Assign a shortcut…**. It then appears under “Your shortcuts”. These
choices are kept on this workstation.

## Browser extension { #extension-de-navigateur }

| Shortcut | Effect |
| --- | --- |
| ++alt+shift+h++ | “Open Hirzla on this page”: opens the extension window |
| ++alt+shift+f++ | “Fill the login of this page”: fills it in if only one login is saved for this site, otherwise opens the window so you can choose |
| ++alt+shift+g++ | “Generate a password”: opens the window on the generator |

The last two have been available since version 2.6.1.

The browser lets you change these shortcuts: in Firefox, in `about:addons`, from the gear menu; in
Chrome, Edge and Brave, in `chrome://extensions/shortcuts`.

## From another application { #depuis-une-autre-application }

!!! info "Since version 2.6.0"

    **Quick search** opens a small search window from any application, with ++alt+shift+space++
    (++option+shift+space++ on macOS). ++enter++ copies the password, the window goes away and you
    are back to your work; ++escape++ hides it.

    Buttons below the results open the website, or copy the username or the TOTP code.

    **Fill in** (++ctrl+enter++, ++cmd+enter++ on macOS) types the username, Tab and the password
    into the window you were in, and never presses Enter. Put the cursor in the username field
    first. See [Auto-type](saisie-automatique.md).

    If the main Hirzla window is open elsewhere, it closes; if you are writing something there, the
    shortcut takes you back to it.

    It is off by default. Turn it on or change its keys in **Settings › General › Quick search
    with a system shortcut**, then press them: “It works” appears once Hirzla receives them.
    Hirzla must be running, with its window open or closed. Wayland does not let an application
    listen to such a shortcut.

## What has no shortcut { #ce-qui-na-pas-de-raccourci }

Apart from quick search, no system-wide shortcut opens Hirzla or types a secret from another
application: use the system tray icon, or **Type into an application…** in the **More** menu of the
details (see [Auto-type](saisie-automatique.md)).
