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

Alerts are displayed in a banner at the top of the application (**View details** button), in the status badge in the top bar, and in the **Server** view.

## Overview { #vue-densemble }

| Alert | What happens | What you do |
| --- | --- | --- |
| Change in quarantine | A suspicious change is awaiting an owner's decision | Owner: accept or reject it (otherwise automatic rejection after 7 days) |
| “Writing frozen” | An announced removal has not been received for more than an hour | Synchronise; if the freeze persists, inform the security administrator |
| “Suspect log: sharing suspended” | The key log is inconsistent | Inform the security administrator |
| “Access lost” | The server no longer serves you a locker | Ask its owner for access |
| “Server unreachable” | No secure connection to the server | Check the network; work offline in the meantime |
| “Fingerprint to confirm” | The server fingerprint has not been confirmed yet | Compare it with the administrator ([Join a server](index.md)) |
| Log alerts (usurped key, unknown device, unknown display name…) | An entry in your name did not come from you | See below |

## Quarantine { #quarantaine }

A change goes into quarantine when it was written **while its author was being removed** (for
example by a device that had not yet received the removal), or when it belongs to a **divergent
branch** of the locker's history. It is neither applied nor shown to members who are not
owners.

1. In **Server › Shared lockers**, click **Quarantaine**
   (*Quarantine*) on the locker's line.
2. The **Quarantine of “…”** box lists each change: **Modification**
   (*Change*), **Author**, **Cause** (“Written during its author's removal” or “Diverging branch”) and the **Automatic rejection** date.
3. Tick the changes, then click **Accept** or **Reject**. The decision
   is signed by your workstation and sent to the server.
4. If the author should no longer write, click **Remove the member**: all their devices are removed from the locker, whose key is
   rotated. To remove only the device in question, ask them to revoke it (see
   [Your devices](appareils.md)).

![Quarantine box for a locker: change, author, cause and automatic rejection date](/assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Quarantine box for a locker: change, author, cause and automatic rejection date](/assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Only an **owner** of the locker accepts or rejects; others see “Only an owner of the locker can accept or reject these changes.”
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
“Writing frozen” and the banner displays “Writing frozen in a shared locker.”

- Reading and synchronisation continue; writes and administration of the locker are refused.
- The freeze lifts by itself as soon as the operation arrives.
- Click **Sync**. If the freeze persists, inform your security
  administrator: the server may be withholding the operation.

![Shared locker with frozen writes, with the alert banner](/assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Shared locker with frozen writes, with the alert banner](/assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Suspicious log { #registre-suspect }

The **Key transparency log** card displays “Registre
suspect : partage suspendu” when the server presents an inconsistent log: recalculated root
different from the signed one, log shorter than a log already verified (old backup or rewritten
history), entry that breaks the rules, head different from the one seen by another workstation,
or contradictory proof.

- Your lockers remain readable and editable.
- The core refuses any new role grant and any new shared locker.
- The state does not return to healthy by itself. Inform your security administrator.

## Key log alerts { #alertes-du-registre-des-cles }

The **Key transparency log** card also lists these alerts:

| Alert | Meaning | What to do |
| --- | --- | --- |
| “Member key impersonated” | A key that is not yours is registered in your name | Inform the security administrator |
| “Unknown device registered in your name” | A device you did not enrol is registered in your name | **Revoke this device** button if you do not recognise it, then inform the security administrator |
| “Unknown revocation” | A revocation you did not make is registered in your name | Check your devices, inform the security administrator |
| “Unknown display name registered in your name” | A display name you did not choose is registered in your name | Check your name in **Server › Your identity**, inform the security administrator |
| “Removal announced, not received” | See “Frozen writes” above | Synchronise |
| “Removal not in the log” | A removal you published has not been recorded in the log for more than an hour | Synchronise; if this persists, inform the administrator |
| “Computer not in the log” | This workstation's certificate has not been recorded in the log for more than an hour | Synchronise; if this persists, inform the administrator |
| “Operations withheld” | Operations have been waiting for more than an hour for a dependency that the server does not send | Synchronise; if this persists, inform the administrator |

To revoke an unknown device, see also [Your devices](appareils.md).

## Lost access { #acces-perdu }

“Access lost: the server no longer serves you this locker. Ask its owner for access.” You have
been removed from the locker, or the server no longer sends it to you. Ask an owner of the
locker to add you again.

## Unreachable server { #serveur-injoignable }

“Server unreachable, or a secure connection is not possible. Check the address and the network, then try again. Your secrets remain available on this computer.”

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

The badge in the top bar can also display “Refused by the server” or
“Sync failed”; the details appear in the
**Connection** card of the Server view. An exceeded quota appears there as “Server quota exceeded. Notify its administrator.”
