---
title: Passkeys
description: "Create and use passkeys kept in your Hirzla password vault through the browser extension: activation, sign-in, phishing protection and limitations."
---

# Passkeys

Hirzla can create and keep your passkeys (WebAuthn standard) in the vault, then use them to sign
you in to sites. Everything goes through the browser extension, and the mode is **disabled by
default**. The private key never leaves the core: it signs for the site, after your click.
Available since version 1.2.0.

You need the Hirzla extension and its native host installed: see
[Installing the extension](../installer/extension.md).

## Enabling Passkeys mode { #activer-le-mode-cles-dacces }

1. Open the extension window (Hirzla icon or ++alt+shift+h++).
2. In the **Clés d'accès** (*Passkeys*) card, which shows “Désactivées : Hirzla ne lit aucune
   page.” (*Disabled: Hirzla reads no page.*), click **Activer** (*Enable*).
3. The browser asks you to allow the extension on all `https` sites: accept.
4. The card shows “Activées : Hirzla propose ses clés d'accès sur les sites en https.” (*Enabled:
   Hirzla offers its passkeys on https sites.*).

To see sites' sign-in requests, the extension has to place a small script in every `https` page
(main frame only). This is why the mode is disabled by default: as long as it is, Hirzla reads no
page. **Désactiver** (*Disable*) removes these scripts and gives the permission back to the
browser.

!!! warning "Limitation"
    In version 2.2.0, the browser's permission request often closes the extension window before
    activation is complete. If the card still shows “Désactivées” when you reopen it, click
    **Activer** again: the permission has already been given, and no question is asked again.
    Then reload any tabs that were already open.

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0). The extension
    enables the mode even when the browser's request closes its window, and extends it to `https`
    tabs that are already open.

## Creating a passkey { #creer-une-cle-dacces }

1. With the vault unlocked, on the site, choose to create a passkey (often in your account's
   security settings).
2. A Hirzla “Nouvelle clé d'accès” (*New passkey*) window opens: “Créer une clé d'accès Hirzla
   pour ce site :” (*Create a Hirzla passkey for this site:*), with the name of the site and the
   account.
3. Check the site shown at the top, then click **Créer la clé d'accès** (*Create passkey*).

The passkey is stored in your vault's personal locker (with several vaults unlocked: the default
vault if it is unlocked, otherwise the first unlocked vault). Like everything in the personal
locker, it stays on this device: it is not sent to the server in Server mode.

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0). The creation
    window offers “Casier” (*Locker*) and “Dossier” (*Folder*) lists to choose where to store the
    passkey.

## Signing in with a passkey { #se-connecter-avec-une-cle-dacces }

1. On the site, choose to sign in with a passkey.
2. The “Connexion par clé d'accès” (*Sign in with a passkey*) window lists your accounts for this
   site: “Se connecter avec :” (*Sign in with:*). With several vaults, each account shows
   “Coffre : alias” (*Vault: alias*).
3. Click **Utiliser** (*Use*) next to the desired account.

Other buttons:

| Button | Effect |
| --- | --- |
| **Utiliser un autre appareil** (*Use another device*) | Hands back to the browser, which offers its own authenticator (phone, security key, system). |
| **Annuler** (*Cancel*) | Declines the request; the site receives a refusal. |
| **Réessayer** (*Try again*) | After an error message, for example once the vault is unlocked. |

Hirzla lets the browser respond on its own, without opening its window, when the mode is disabled,
when the core does not respond, when there is no vault, or when the vault is unlocked but no
Hirzla account exists for this site. If the vault is locked, the window opens and invites you to
unlock it.

### Common messages { #messages-frequents }

| Message | What to do |
| --- | --- |
| “Le coffre est verrouillé. Ouvrez-le dans Hirzla, puis cliquez sur Réessayer.” (*The vault is locked. Unlock it in Hirzla, then click Try again.*) | Unlock the vault in the application, then **Réessayer**. |
| “Ce site demande une vérification récente…” (*This site requires recent verification…*) | The site requires you to have proved your identity recently. Lock and then reopen the vault in Hirzla, then **Réessayer**. |
| “Une clé d'accès Hirzla existe déjà pour ce compte sur ce site.” (*A Hirzla passkey already exists for this account on this site.*) | Use the existing passkey. |
| “Ce site demande un algorithme que Hirzla ne prend pas en charge.” (*This site requires an algorithm that Hirzla does not support.*) | Use another device. |
| “Hirzla ne répond pas. Ouvrez l'application Hirzla, puis cliquez sur Réessayer.” (*Hirzla is not responding. Open the Hirzla application, then click Try again.*) | Launch the application. |

Hirzla only tells the site that the user has been verified if the vault was unlocked less than 5
minutes ago, with the master password or a hardware method.

## Phishing protection { #protection-contre-lhameconnage }

A passkey is bound to a domain. Before any signature, the **core** checks:

- that the page is served over `https`;
- that the passkey's domain is the site itself or a parent domain (`exemple.fr` for
  `compte.exemple.fr`);
- that this domain is not a public suffix (`fr`, `co.uk`, `github.io`…), according to a list fixed
  in each version of Hirzla, with no network call.

The origin is the one given by the browser, never the one claimed by the page. A fake site under
another domain name therefore cannot get a passkey for the real site signed, even if the extension
or the native host were compromised. The Hirzla window shows the site as seen by the browser
(“Site vu par le navigateur, en https”, *Site as seen by the browser, over https*) or the
passkey's domain; the page can neither draw in this window nor click in it.

## In the application { #dans-lapplication }

A passkey appears in the list with the type “Clé d'accès” (*Passkey*) (under the **Tout** (*All*)
filter). Its details show the “Site” (*Site*), the “Identifiant” (*Username*), the “Nom affiché”
(*Display name*), and point out:

- “Clé privée” (*Private key*): kept in the vault, never displayed or copied; it signs for this
  site only, from the Hirzla extension;
- “Protection” (*Protection*): a passkey kept in a vault is less well protected than a hardware
  security key: it is as exposed as a file on your workstation.

You can mark it as a favourite, move it to the trash or delete it like any secret. It cannot be
edited, and the application cannot create one. The command line lists it (`hirzla ls`) but never
signs.

## Limitations { #limites }

!!! warning "Limitation"
    - A passkey in a software vault is less well protected than a hardware security key: malware
      that controls your session while the vault is unlocked can use it.
    - Only the page's main frame is served: a passkey sign-in in an embedded frame goes through
      the browser.
    - Enabling the mode places a script in every `https` page, and a page can tell that the mode
      is enabled.
    - ES256 and Ed25519 algorithms only. No import or export of passkeys to another password
      manager.
    - Hirzla is not registered as a system passkey provider (Windows, macOS): it only works in the
      browser where the extension is installed.
    - Passkeys mode is outside the configuration targeted for the CSPN evaluation.

How it works is described in detail in
[ADR 0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md)
(in French).
