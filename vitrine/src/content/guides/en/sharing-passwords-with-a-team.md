---
title: "How to share passwords with your team"
h1: "How do you share passwords with a team without exposing them?"
description: "Share passwords with your team without email or spreadsheets: end-to-end encryption, least privilege, roles, revocation, rotation and an audit log."
answer: "To share passwords with a team without exposing them, use a tool that encrypts them end to end for each authorised person, with roles, revocation and an audit log, never an email, a messaging app or a spreadsheet. When someone leaves, change on the services concerned the passwords they were able to read."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 5
translationOf: partager-des-mots-de-passe-en-equipe
productLinks:
  - href: "/en/server/"
    label: "Server mode: a self-hosted blind server"
  - href: "/en/business/"
    label: "Hirzla for teams and businesses"
  - href: "/en/security/"
    label: "Hirzla’s security model"
related:
  - en/choosing-a-password-manager
  - en/anssi-cnil-recommendations
  - en/after-a-password-breach
sources:
  - label: "ANSSI, Recommendations on multi-factor authentication and passwords (2021, in French)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Why and how to manage your passwords properly (in French)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9162, Certificate Transparency Version 2.0 (Merkle tree)"
    href: "https://www.rfc-editor.org/rfc/rfc9162"
  - label: "Hirzla, Roles and rights (docs/roles.md, in French)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md"
  - label: "Hirzla, Key transparency log (docs/transparence.md, in French)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md"
---

## Why sharing is a weak point

Password sharing is often a team’s weakest link, because it happens in a hurry with whatever tool is closest to hand. Access to the router, to a supplier’s account or to an administration console ends up in an email, an instant message or a spreadsheet, and stays there for years.

Yet many accounts cannot be individual: a service’s single account, network equipment, an emergency account. Consumer guides repeat “never share your passwords”; that is right for your personal accounts. For shared accounts, the question is how to share **without exposing**.

## What not to do

Ordinary channels leave plain-text copies, beyond any control. The table sums up the most common ones.

| Channel | Why it is risky |
| --- | --- |
| Email | Copies with the sender, the recipient, the mail servers and the backups; can be forwarded; no revocation |
| Instant messaging | History kept and synced across several devices, sometimes with the vendor; easy to search |
| Shared spreadsheet or document | A single file containing everything, often widely shared, with no record of who read what |
| Sticky note, whiteboard | Readable by every visitor, photographed by accident |
| Password read out over the phone, then written down | Uncontrolled copy with the recipient |

Even when encrypted, a file sent by email with its password in the same message protects nothing. And in all these cases, removing someone’s access is impossible: they keep their copy.

## The principles of safe sharing

Safe sharing rests on five principles, whatever the tool.

### End-to-end encryption

The password must be encrypted on the computer of the person sharing it and decrypted only on the computers of those entitled to it. The server or service that carries the data must never be able to read it. This is called [end-to-end encryption](/en/glossary/#chiffrement-de-bout-en-bout): a compromised host then gives away nothing but unreadable data.

### Least privilege

Each person should only have access to the passwords they need. In practice, secrets are grouped by scope (network, accounts, production) and access is given to the group, rather than putting everything in a single shared vault.

### Distinct roles

Reading a password, changing it, sharing it with others and managing access are four different rights. A person who needs to use an account does not need to be able to give it to someone else. A controller may need to know who accessed what without seeing any secret.

### Revocation and rotation

Removing someone’s access must be possible at any time, and must prevent them from reading **future** secrets. But nothing can erase what they have already read: anyone who could read a password could copy it. The only real protection after someone leaves is **rotation**: changing, on each service, the password that person knew.

### An audit log

An [audit log](/en/glossary/#journal-d-audit) shows who added, changed, shared or removed what, and when. It must be protected against modification after the fact and must not contain any secret value, otherwise it becomes a leak itself.

## How Hirzla does it: Server mode

Hirzla shares passwords through **lockers** in Server mode, with a `hirzlad` server that your organisation hosts itself. A locker is a group of secrets that have the same members. Sharing goes through no service of the publisher.

### A blind server

The `hirzlad` server receives, stores and logs no secret in plain text and no key capable of decrypting one. It stores and redistributes encrypted, signed blocks. Each workstation keeps a full copy of its lockers and works offline; changes are merged on reconnection, with no conflict to resolve by hand. The server opens no outgoing connection. It does, however, see metadata: identifiers, sizes, connection times, the sequence of operations, but no content and no locker name. See [the blind server](/en/glossary/#serveur-aveugle).

### Rights are keys

In Hirzla, giving access to a locker means encrypting that locker’s key for the person’s devices. The right to read is not a row in a database that the server could change: without the key, you cannot read. So the server can neither grant itself a right nor grant one to anyone. The server administrator manages accounts and has access to no locker.

When a member is added, Hirzla has you compare the **fingerprint** of their key out loud, to make sure you are encrypting for the right person and not for a substituted key.

### The roles in a locker

Five roles cover the usual needs:

| Role | Read | Write | Share | Manage roles |
| --- | --- | --- | --- | --- |
| Owner | Yes | Yes | Yes | Yes |
| Manager | Yes | Yes | Yes | No |
| Editor | Yes | Yes | No | No |
| Reader | Yes | No | No | No |
| Auditor | No | No | No | No (sees the locker’s log, with no values) |

Sharing means granting the Editor, Reader or Auditor roles; only an Owner can appoint an Owner or a Manager. To share a single secret, you place it in a dedicated locker: whoever has a locker’s key reads all its secrets.

### Decisions by several people: the quorum

Some decisions cannot be taken by a single person. An Owner can alone remove an Owner appointed after them; removing or demoting a **more senior** Owner, or changing the rule itself, requires the signed approval of several Owners: a [quorum](/en/glossary/#quorum) of 2 by default, adjustable per locker from 2 to 16. With two Owners and the default quorum, the more recent one cannot remove the more senior one: a third must be appointed.

### Quarantine

A change written by a member or a device that has already been removed may be legitimate (written offline before the removal) or not. Hirzla does not decide on its own: the change goes into [quarantine](/en/glossary/#quarantaine), is neither applied nor distributed, and an Owner accepts or rejects it. Without a decision within the locker’s time limit, 7 days by default, it is rejected.

### The key transparency log

In an end-to-end system, the server distributes the public keys; if it substituted one, it could intercept the next share. Hirzla protects against this with an append-only [transparency log](/en/glossary/#registre-de-transparence), built as a Merkle tree following RFC 9162. Each workstation replicates and verifies it itself, only wraps a locker key for a key recorded in the log, and raises an alert if an unknown device is enrolled in its member’s name. A key substitution, or diverging views shown to two workstations, become detectable.

### Revocation and log

Removing a member rotates the locker key: the secrets are resealed under a new key that the removed person does not receive. A lost device can be revoked on its own, without affecting its owner’s other devices. The server keeps a chained, signed audit log, exportable to your monitoring tool, which contains no secret value.

## The limits to be aware of

No sharing tool can take back what has already been read. Here is what Hirzla does not do, or not yet:

- **A removed person keeps what they have already read.** Rotating the locker key protects future values, not those they have seen or copied. After a removal, change on the services concerned the passwords they were able to read.
- **Sharing requires a server.** Without `hirzlad`, you can only hand a colleague an encrypted copy of a locker, one-off and not synced, whose password is passed on through another channel. A copy that has been handed over cannot be taken back.
- **You operate the server.** `hirzlad` runs on Linux x86-64; its installation, its certificates and the custody of the shares of its seal are up to you.
- **No published mobile app and no web interface.** Team members use the desktop application (Windows, macOS on Apple silicon, Linux), the extension or the command line.
- **No independent external audit published to date.** Hirzla is designed according to the recommendations of ANSSI (the French national cybersecurity agency). Neither certified nor qualified to date.

## Where to start

Start by listing your team’s shared accounts and the places where they are lying around (emails, spreadsheets, messaging apps), then group them by scope and decide who must read, change and administer each one. Once the secrets have been moved into a suitable tool, change those that circulated in plain text: they must be considered exposed.

For Hirzla, the [Server mode](/en/server/) page presents the architecture, the [Hirzla for businesses](/en/business/) page covers team use, and the documentation describes [sharing a locker](https://docs.hirzla.fr/en/equipe/casiers-partages/) and [installing the server](https://docs.hirzla.fr/en/administrer/). The guides [ANSSI and CNIL recommendations](/en/guides/anssi-cnil-recommendations/) and [what to do after a password breach](/en/guides/after-a-password-breach/) complement this one.
