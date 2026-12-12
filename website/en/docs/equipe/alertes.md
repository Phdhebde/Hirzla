---
title: Server mode alerts
description: "Understand Hirzla alerts in Server mode: quarantine, frozen writes, suspicious key log, lost access, unreachable server, and what to do."
---

# Server mode alerts

In Server mode, each workstation verifies what the server sends it: signatures, permissions,
key transparency log. When something does not add up, Hirzla does not apply it silently: it
puts a change in quarantine, freezes writes to a locker or suspends sharing, and tells you so.
This page explains each alert and what to do. These protections have existed since version
1.0.0 (ADR 0045, 0059).

Alerts are displayed in a banner at the top of the application (**Voir le détail** (*View
details*) button), in the status badge in the top bar, and in the **Serveur** (*Server*) view.

## Overview { #vue-densemble }

| Alert | What happens | What you do |
| --- | --- | --- |
| Change in quarantine | A suspicious change is awaiting an owner's decision | Owner: accept or reject it (otherwise automatic rejection after 7 days) |
| “Écritures gelées” (*Writes frozen*) | An announced removal has not been received for more than an hour | Synchronise; if the freeze persists, inform the security administrator |
| “Registre suspect : partage suspendu” (*Suspicious log: sharing suspended*) | The key log is inconsistent | Inform the security administrator |
| “Accès perdu” (*Access lost*) | The server no longer serves you a locker | Ask its owner for access |
| “Serveur injoignable” (*Server unreachable*) | No secure connection to the server | Check the network; work offline in the meantime |
| “Empreinte à confirmer” (*Fingerprint to confirm*) | The server fingerprint has not been confirmed yet | Compare it with the administrator ([Join a server](index.md)) |
| Log alerts (usurped key, unknown device, unknown display name…) | An entry in your name did not come from you | See below |

## Quarantine { #quarantaine }

A change goes into quarantine when it was written **while its author was being removed** (for
example by a device that had not yet received the removal), or when it belongs to a **divergent
branch** of the locker's history. It is neither applied nor shown to members who are not
owners.

1. In **Serveur › Casiers partagés** (*Server › Shared lockers*), click **Quarantaine**
   (*Quarantine*) on the locker's line.
2. The **Quarantaine de « … »** (*Quarantine of “…”*) box lists each change: **Modification**
   (*Change*), **Auteur** (*Author*), **Cause** (*Cause*) (“Écrite pendant le retrait de son
   auteur” (*Written while its author was being removed*) or “Branche divergente” (*Divergent
   branch*)) and the **Rejet automatique** (*Automatic rejection*) date.
3. Tick the changes, then click **Accepter** (*Accept*) or **Rejeter** (*Reject*). The decision
   is signed by your workstation and sent to the server.
4. If the author should no longer write, click **Retirer ce membre du casier** (*Remove this
   member from the locker*): all their devices are removed from the locker, whose key is
   rotated. To remove only the device in question, ask them to revoke it (see
   [Your devices](appareils.md)).

![Quarantine box for a locker: change, author, cause and automatic rejection date](/assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Quarantine box for a locker: change, author, cause and automatic rejection date](/assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Only an **owner** of the locker accepts or rejects; others see “Seul un propriétaire du
  casier peut accepter ou rejeter ces modifications.” (*Only an owner of the locker can accept
  or reject these changes.*).
- Only data changes can be accepted. A control operation (role, member) placed in quarantine
  cannot be accepted: it has to be redone.
- Without a decision, the change is **automatically rejected after 7 days**, by the first owner
  workstation that synchronises after the deadline. This delay cannot be configured in any
  client.

On the command line: `hirzla quarantaine CASIER`, then `hirzla quarantaine CASIER accepter OP…`
or `rejeter OP…`.

## Frozen writes { #ecritures-gelees }

The key log announces the removal of a member from a locker, but the server has not sent you the
corresponding operation for **more than an hour**. To avoid writing secrets that a removed member
could still read, the workstation **freezes writes** to that locker: the locker's state becomes
“Écritures gelées” and the banner displays “Écritures gelées dans un casier partagé.” (*Writes
frozen in a shared locker.*).

- Reading and synchronisation continue; writes and administration of the locker are refused.
- The freeze lifts by itself as soon as the operation arrives.
- Click **Synchroniser** (*Synchronise*). If the freeze persists, inform your security
  administrator: the server may be withholding the operation.

![Shared locker with frozen writes, with the alert banner](/assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Shared locker with frozen writes, with the alert banner](/assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Suspicious log { #registre-suspect }

The **Registre de transparence des clés** (*Key transparency log*) card displays “Registre
suspect : partage suspendu” when the server presents an inconsistent log: recalculated root
different from the signed one, log shorter than a log already verified (old backup or rewritten
history), entry that breaks the rules, head different from the one seen by another workstation,
or contradictory proof.

- Your lockers remain readable and editable.
- The core refuses any new role grant and any new shared locker.
- The state does not return to healthy by itself. Inform your security administrator.

## Key log alerts { #alertes-du-registre-des-cles }

The **Registre de transparence des clés** card also lists these alerts:

| Alert | Meaning | What to do |
| --- | --- | --- |
| “Clé de membre usurpée” (*Member key usurped*) | A key that is not yours is registered in your name | Inform the security administrator |
| “Appareil inconnu inscrit à votre nom” (*Unknown device enrolled in your name*) | A device you did not enrol is registered in your name | **Révoquer cet appareil** (*Revoke this device*) button if you do not recognise it, then inform the security administrator |
| “Révocation inconnue” (*Unknown revocation*) | A revocation you did not make is registered in your name | Check your devices, inform the security administrator |
| “Nom affiché inconnu inscrit à votre nom” (*Unknown display name registered in your name*) | A display name you did not choose is registered in your name | Check your name in **Serveur › Votre identité** (*Server › Your identity*), inform the security administrator |
| “Retrait annoncé, non reçu” (*Removal announced, not received*) | See “Frozen writes” above | Synchronise |
| “Retrait non inscrit au registre” (*Removal not recorded in the log*) | A removal you published has not been recorded in the log for more than an hour | Synchronise; if this persists, inform the administrator |
| “Poste non inscrit au registre” (*Workstation not recorded in the log*) | This workstation's certificate has not been recorded in the log for more than an hour | Synchronise; if this persists, inform the administrator |
| “Opérations retenues” (*Operations withheld*) | Operations have been waiting for more than an hour for a dependency that the server does not send | Synchronise; if this persists, inform the administrator |

To revoke an unknown device, see also [Your devices](appareils.md).

## Lost access { #acces-perdu }

“Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire.”
(*Access lost: the server no longer serves you this locker. Ask its owner for access.*) You have
been removed from the locker, or the server no longer sends it to you. Ask an owner of the
locker to add you again.

## Unreachable server { #serveur-injoignable }

“Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis
réessayez. Vos secrets restent disponibles sur ce poste.” (*Server unreachable, or secure
connection impossible. Check the address and the network, then try again. Your secrets remain
available on this workstation.*)

Nothing is lost: your lockers remain readable and editable, and changes are sent at the next
synchronisation. If the connection fails on a network that works, inform the server
administrator.

## The server refuses this workstation { #le-serveur-refuse-ce-poste }

“Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à
son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos
appareils, c'est définitif : il ne recevra plus rien.” (*The server refuses this workstation. If
your account does not exist yet, send your identity to its administrator, then synchronise. If
this workstation has been revoked from another of your devices, this is permanent: it will no
longer receive anything.*)

The server deliberately does not say which of the two causes applies. If your account has just
been requested, wait for it to be created; if the device has been revoked, add it to your
account again (see [Your devices](appareils.md)).

## Other synchronisation states { #autres-etats-de-la-synchronisation }

The badge in the top bar can also display “Refusé par le serveur” (*Refused by the server*) or
“Synchronisation impossible” (*Synchronisation impossible*); the details appear in the
**Connexion** (*Connection*) card of the Server view. An exceeded quota appears there as “Quota
du serveur dépassé. Prévenez son administrateur.” (*Server quota exceeded. Inform its
administrator.*).
