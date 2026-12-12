---
title: Join a server
description: Connect your Hirzla password vault to your organisation's self-hosted hirzlad server with an invitation link, and verify the server fingerprint.
---

# Join a server

In Server mode, your vault synchronises **shared lockers** with your organisation's `hirzlad`
server. The server is blind: it carries operations sealed on your workstation and never receives
a secret in plaintext or a key capable of unsealing one. Your **personal locker** never leaves
the workstation, and the vault remains usable offline.

You need a vault that has already been created and unlocked ([First steps](../utiliser/index.md)),
and a server administrator. For the difference between the two modes, see
[Self mode and Server mode](../decouvrir/modes.md).

!!! warning "No return to Self mode"
    A vault connected to a server stays connected: neither the application nor the command line
    offers a way to “leave the server”. Only revoking the device detaches it (see
    [Your devices](appareils.md)). To keep a standalone vault alongside, use
    [several vaults](../utiliser/plusieurs-coffres.md).

## 1. Send your identity { #1-transmettre-votre-identite }

The administrator creates your account from your member public key. It cannot unseal any
secret.

1. Open **Serveur › Votre identité** (*Server › Your identity*) and click
   **Enregistrer votre clé publique…** (*Save your public key…*). Give the file to the
   administrator.
2. Read out the **Empreinte de votre clé** (*Fingerprint of your key*), shown on the same card,
   to the administrator through another channel: in person, by phone. They compare it before
   creating your account.

The fingerprint proves that the file received really is yours. If it travelled with the file,
anyone who replaced the file would also replace the fingerprint.

## 2. Receive the invitation { #2-recevoir-linvitation }

The administrator gives you an **invitation link**: a text that starts with
`hirzla-invitation:`. It contains the server address, the site authority certificate and the
server fingerprint. It is the same for all members and contains no secret.

The administrator also sends you, preferably through another channel, the **server
fingerprint**: 20 characters in capital letters and digits, displayed in groups of five, for
example `M7QKX R4PZD 2VNBT L6WEA`. It is the `fingerprint` line that `hirzlad init` displayed.
The long 96-character hexadecimal string (`server_key_fingerprint`, also displayed by
`hirzlad admin etat`) is **not** the one the application expects. See
[Install and initialise hirzlad](../administrer/installer.md).

## 3. Join with the link { #3-rejoindre-avec-le-lien }

1. Open **Serveur › Rejoindre un serveur** (*Server › Join a server*) (or, on the home screen,
   the card **Votre organisation › Rejoindre** (*Your organisation › Join*)).
2. Paste the link into **Lien d'invitation** (*Invitation link*) and click
   **Rejoindre avec le lien** (*Join with the link*).

![Join a server card, with the Invitation link field](/assets/captures/rejoindre-un-serveur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Join a server card, with the Invitation link field](/assets/captures/rejoindre-un-serveur-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

The core compares the fingerprint contained in the link with the key presented by the server
**before sending it anything at all**. If they match, the application announces:

- “Serveur rattaché par le lien d'invitation, empreinte vérifiée. Le serveur reconnaît votre
  compte.” (*Server attached via the invitation link, fingerprint verified. The server
  recognises your account.*): you are done;
- or “… Le serveur ne connaît pas encore votre compte : transmettez votre identité à
  l'administrateur.” (*… The server does not know your account yet: send your identity to the
  administrator.*): do step 1, then click **Synchroniser** (*Synchronise*) once the account has
  been created.

![Server attached via the invitation link, fingerprint verified](/assets/captures/rejoindre-par-lien-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Server attached via the invitation link, fingerprint verified](/assets/captures/rejoindre-par-lien-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

A link that is truncated, modified or from an unknown version is refused: “Lien d'invitation
non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez
l'adresse, l'autorité et l'empreinte séparément.” (*Invitation link invalid or altered. Ask the
server administrator for it again, or enter the address, authority and fingerprint
separately.*)

![Altered invitation link refused](/assets/captures/lien-d-invitation-altere-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Altered invitation link refused](/assets/captures/lien-d-invitation-altere-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Without a link: the three elements { #sans-lien-les-trois-elements }

Under “ou, sans lien, saisissez les trois éléments” (*or, without a link, enter the three
elements*):

1. **Adresse du serveur** (*Server address*), as given in the invitation, for example
   `hirzla://coffre.exemple.fr` (port 7443 by default).
2. **Certificat de l'autorité du site** (*Site authority certificate*): **Choisir le fichier…**
   (*Choose file…*), then the PEM file supplied with the invitation. It is used to open the
   encrypted connection, not to trust the server.
3. **Empreinte du serveur (facultative)** (*Server fingerprint (optional)*): if you have it,
   enter it. The core compares it before sending anything, as with a link.
4. Click **Rejoindre le serveur** (*Join the server*).

If no fingerprint is entered, the card **Confirmer l'empreinte du serveur** (*Confirm the server
fingerprint*) appears, with the state “Empreinte non vérifiée” (*Fingerprint not verified*) and
the fingerprint the server presented. Nothing is sent to the server before you confirm.

1. Compare it, character by character, with the one the administrator sent you through another
   channel.
2. Copy the administrator's fingerprint into **Recopiez l'empreinte transmise par
   l'administrateur** (*Copy the fingerprint sent by the administrator*) (spaces and hyphens
   are ignored).
3. Click **Confirmer l'empreinte** (*Confirm the fingerprint*).

![Confirm the server fingerprint card, fingerprint not verified](/assets/captures/confirmer-l-empreinte-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

## If the fingerprint differs { #si-lempreinte-differe }

With a link or an entered fingerprint, the core refuses: “Empreinte inattendue : elle ne
correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte
auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose
peut-être entre vous et le serveur.” (*Unexpected fingerprint: it does not match the key
presented. Nothing has been saved or sent. Check the fingerprint with its holder through another
channel; if it is correct, someone may be intercepting traffic between you and the server.*)

![Unexpected fingerprint refusal: nothing has been saved or sent](/assets/captures/empreinte-inattendue-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

What to do:

1. Do not confirm anything and do not try again with another fingerprint.
2. Call the administrator and read the fingerprint through together, over a channel you know
   (phone, in person), not via the message that brought you the link.
3. If the administrator's fingerprint really is the one you entered, do not connect from this
   network: an intermediary may be presenting another key. The administrator checks the server
   and the network.

A simple copying error is corrected by reading the fingerprint again: it contains only the
letters A to Z and the digits 2 to 7 (never 0 or 1).

## After attaching { #apres-le-rattachement }

The **Connexion** (*Connection*) card shows the **Adresse** (*Address*), the **Empreinte**
(*Fingerprint*) (“vérifiée”, *verified*) and the **Dernière synchronisation** (*Last
synchronisation*). The top bar displays the state (“Synchronisé à 10:05”, *Synchronised at
10:05*) and a **Synchroniser** button.

![Server view after attaching: connection synchronised and log consistent](/assets/captures/serveur-synchronise-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

- **Synchronisation automatique** (*Automatic synchronisation*): Désactivée (*Off*), Toutes
  les minutes (*Every minute*), **Toutes les 5 minutes** (*Every 5 minutes*) (default), Toutes
  les 15 minutes (*Every 15 minutes*), Toutes les heures (*Every hour*). A setting for this
  workstation.
- The core connects only during a synchronisation or a sharing action, and only to the attached
  server.
- Offline, your lockers remain readable and editable; changes are sent at the next
  synchronisation. Two concurrent changes are merged without intervention; the discarded value
  stays in the secret's history.
- Then record your **Nom affiché** (*Display name*) (Serveur › Votre identité): other members
  can only find you by this name. See [Shared lockers and roles](casiers-partages.md).

## On the command line { #en-ligne-de-commande }

```sh
hirzla serveur identite --sortie ma-cle-de-membre       # file for the administrator
hirzla serveur rejoindre 'hirzla-invitation:…'          # or @link-file
hirzla serveur rejoindre hirzla://coffre.exemple.fr --ac autorite.pem --empreinte M7QKXR4PZD2VNBTL6WEA
hirzla serveur confirmer M7QKXR4PZD2VNBTL6WEA           # if joined without --empreinte
hirzla serveur etat
hirzla serveur sync
```

To create a new vault connected to the server straight away, alongside an existing vault:
`hirzla coffres rejoindre ALIAS LIEN`. See [Server, devices, approvals](../cli/serveur.md).

!!! info "Next version"
    Available on the development branch, not yet in a released version (2.2.0).

On the development branch, `hirzlad` produces a **version 2** invitation link as soon as the
organisation has registered a policy locker (see
[Account types and organisation policy](organisation.md)). Hirzla 2.2.0 refuses this link as
invalid; the administrator can produce a link in the old version with `hirzlad invitation --v1`.
