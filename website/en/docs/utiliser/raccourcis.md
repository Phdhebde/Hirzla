---
title: Keyboard shortcuts
description: "All Hirzla password manager keyboard shortcuts: Ctrl+K palette, search, new secret, locking, generator, list and browser extension."
---

# Keyboard shortcuts

!!! info "Since version 2.6.0"

    The desktop application has a new layout: a sidebar shows the lockers, their folders, the trash
    and the settings, and the details have a single main button. The screenshots and some of the
    labels and shortcuts on this page still show the previous one.

Hirzla can be driven from the keyboard. This page lists the shortcuts of the 2.3.0 desktop
application and the one for the browser extension. On macOS, ++cmd++ replaces ++ctrl++.

## Vault unlocked { #coffre-ouvert }

These shortcuts apply when the vault is unlocked and no dialog is displayed.

| Shortcut | Effect |
| --- | --- |
| ++ctrl+k++ | Opens the “Search for a secret or an action” palette |
| ++ctrl+f++ | Shows the list and places the cursor in “Filter the list” |
| ++ctrl+n++ | Opens “New secret” |
| ++ctrl+l++ | Locks the vault |
| ++ctrl+g++ | Opens the generator |

## Search { #recherche }

| Shortcut | Effect |
| --- | --- |
| ++escape++ | Clears the search |
| ++arrow-down++ | Moves from the search to the list |

Typing in the search from another view shows the filtered list.

## List of secrets { #liste-des-secrets }

| Shortcut | Effect |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Previous secret, next secret |
| ++home++ | First secret |
| ++end++ | Last secret |
| ++enter++ | Moves to the details of the selected secret |

## Palette { #palette }

| Shortcut | Effect |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Selects a result |
| ++enter++ | Opens the secret, or runs the action |
| ++ctrl+enter++ | Copies the password of the selected secret |
| ++escape++ | Closes the palette |

## Details, dialogs and settings { #fiche-dialogues-et-reglages }

| Shortcut | Effect |
| --- | --- |
| ++escape++ (**⋯** menu open) | Closes the “More actions” menu |
| ++escape++ (dialog open) | Closes the dialog without saving |
| ++arrow-left++, ++arrow-right++ (Settings tabs) | Moves from one tab to another: General, Security, Data |
| ++tab++ | Moves to the next field or button |

## Browser extension { #extension-de-navigateur }

| Shortcut | Effect |
| --- | --- |
| ++alt+shift+h++ | “Open Hirzla on this page”: opens the extension window |

The browser lets you change this shortcut: in Firefox, in `about:addons`, from the gear menu; in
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

Apart from quick search, no system-wide shortcut opens Hirzla or types a secret from another application: use the
system tray icon, or **Type into an application…** on the
details (see [Auto-type](saisie-automatique.md)). Hirzla adds no context menu, except in input
fields.
