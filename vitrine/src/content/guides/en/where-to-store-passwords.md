---
title: "Where to store your passwords safely"
h1: "Where should you store your passwords safely?"
description: "Browser, notebook, file, online or local password manager: the risks of each way of storing your passwords, plus backups and recovery."
answer: "The safest option is a password manager that encrypts your secrets on your device with a key derived from a strong master password, backed up by a copy of the vault and a means of recovery. A notebook kept at home is better than reuse; a text file or an email is not suitable."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 2
translationOf: ou-stocker-ses-mots-de-passe
productLinks:
  - href: "/en/offline-password-manager/"
    label: "A local vault that works offline"
  - href: "/en/security/"
    label: "How Hirzla protects your secrets"
  - href: "/en/open-source-password-manager/"
    label: "Hirzla, an open source password manager"
related:
  - en/choosing-a-password-manager
  - en/creating-a-master-password
  - en/after-a-password-breach
sources:
  - label: "CNIL, The CNIL’s advice for a good password (in French)"
    href: "https://www.cnil.fr/fr/les-conseils-de-la-cnil-pour-un-bon-mot-de-passe"
  - label: "ANSSI, Recommendations on multi-factor authentication and passwords (2021, in French)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Why and how to manage your passwords properly (in French)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
---

## What good storage must guarantee

Good password storage protects against two opposite risks: **leakage** (someone else reads your passwords) and **loss** (you can no longer read them). A method that guards against only one of the two is not enough.

In practice, a good method:

- encrypts the passwords so that a stolen copy is useless;
- does not depend on a single device or a single file without a backup;
- lets you have a different password for each service, which means not having to remember them;
- remains practical day to day, otherwise you will end up working around it.

## The usual options and their risks

Each way of storing passwords has a different risk profile. The table below compares them; the following sections go into detail.

| Method | Leak if the device or medium is stolen | Remote leak (malware, hacking) | Loss | Unique passwords possible |
| --- | --- | --- | --- | --- |
| Memory alone | None | Low | Frequent forgetting | No, in practice |
| Paper notebook | High if the notebook is found | None | Loss, fire | Yes |
| Text file or spreadsheet | High | High | Depends on backups | Yes |
| Email or phone notes | High | High (online account) | Low | Yes |
| Browser | Depends on encryption and session | Medium | Low if synced | Yes |
| Online password manager | Low (encrypted) | Depends on the vendor and your master password | Low | Yes |
| Local password manager | Low (encrypted) | Depends on your computer and your master password | Depends on your backups | Yes |

No row scores zero everywhere. The difference lies in what you add around it: a strong master password, backups, a means of recovery.

## Keeping them in your head

Memory alone does not leak, but it cannot handle the volume. Nobody remembers fifty long, different passwords; you end up reusing the same one with variations, and a single breach then exposes every account. Keep your memory for one or two secrets: the master password of your password manager and, perhaps, the one for your computer session.

## The paper notebook

A notebook kept at home withstands every remote attack, which is no small thing. Its weaknesses are physical: it gets lost, can be read over your shoulder, cannot be backed up and is hard to keep up to date when you change a password. The CNIL (the French data protection authority) points out that paper notes such as sticky notes are not a safe method. A notebook is better than one password reused everywhere; it does not replace a password manager, especially at work.

## The text file, the spreadsheet, the email

A `passwords.txt` file, a spreadsheet or an email to yourself are the worst options. They are not encrypted, or only weakly, they end up in backups, synced folders and your inbox, and malware looks for them first. The CNIL explicitly advises against text files, your phone and your email for this purpose. If you have one, import it into a password manager, then delete it and empty the bin.

## The browser

The password manager built into your browser is far better than reuse, and it has the advantage of already being there. Its limits:

- protection often depends on your session: anyone using your open session can display the saved passwords, sometimes without any further input;
- it only handles websites, not SSH access, Wi-Fi codes or sensitive notes;
- sharing with other people is limited;
- it is tied to a browser vendor and, often, to an online account.

The CNIL advises against keeping your passwords in the browser of a shared computer.

## The password manager

A password manager keeps your secrets in an encrypted database, unlocked by a single master password. This is what ANSSI (the French national cybersecurity agency) and Cybermalveillance.gouv.fr (the French government’s cyber-assistance platform) recommend. There are two families.

**Online.** The encrypted database is with the vendor and on your devices. Sync is simple and access is possible everywhere. You trust the vendor to encrypt correctly on the device, to protect its infrastructure and to last.

**Local.** The database is a file on your computer. No third party holds a copy and nothing goes over the network. In return, backup and sync are up to you.

In both cases, the security of a stolen copy of the database rests on your master password and on the function that derives the key from it. A function such as [Argon2id](/en/glossary/#argon2id) (RFC 9106) makes each attempt costly in memory and time, which slows down a guessing attack enormously. It does not rescue a master password that is too short: see [creating a strong master password](/en/guides/creating-a-master-password/).

To choose between the two families and between tools, see [how to choose a password manager](/en/guides/choosing-a-password-manager/).

## Backing up the vault

A local password manager without a backup turns a disk failure into the loss of all your passwords. The rule is simple: at least one copy of the vault on another medium, ideally a second one away from home.

- **Copy the vault file** with your usual backups: external drive, system backup, online storage. It is encrypted, so a copy can only be read with the master password or the means of recovery.
- **Test the restore** once: open the copy on another computer or in another folder.
- **Make the copy again** after significant changes, or automate it.

An encrypted backup in online storage does not cancel out the advantage of the local vault: the host holds an unreadable copy, but it does not hold your master password.

## Plan for forgetting: the recovery kit

The backup protects the file, not the master password. If a password manager is well designed, nobody can reset that password for you: so you need to plan a way out yourself.

The most robust is a [recovery kit](/en/glossary/#kit-de-recouvrement) split into shares: an emergency key cut into several shares entrusted to trusted people, a chosen number of whom are enough to reopen the vault. With 2 shares required out of 3, losing one share does not lock you out, and no holder can open your vault alone. This technique is based on [Shamir’s secret sharing](/en/glossary/#shamir).

Failing that, write the master password down on paper and keep it in a safe place away from your devices (a safe, a sealed envelope with someone close to you). It is less flexible than a kit split into shares, but far better than no way out at all.

## What Hirzla does

Hirzla is a local password manager: your vault is an encrypted file, `coffre.hirzla`, on your computer, and the application opens no network connection in Self mode. It works [entirely offline](/en/offline-password-manager/).

- The master password is derived with Argon2id, with at least 64 MiB of memory and parameters calibrated on your workstation. Secrets are encrypted with AES-256-GCM.
- The vault is backed up like any other file. There is no automatic backup to a publisher’s service, because there is no publisher’s service.
- The recovery kit splits an emergency key into 2 to 16 shares, with the threshold of your choice. The shares are files to be handed over on offline media.
- To get your secrets on several workstations, Server mode syncs the lockers through a server hosted by your organisation, without that server being able to read them. In Self mode, there is no automatic sync.
- The mobile apps are in development, not yet published: today, Hirzla does not keep your passwords on your phone.

The documentation describes [backing up the vault and creating a recovery kit](https://docs.hirzla.fr/en/utiliser/recouvrement/), and [importing from a browser, KeePass or a CSV file](https://docs.hirzla.fr/en/utiliser/importer/). The [Hirzla security](/en/security/) page details the encryption and its limits.

## In short

- A password manager, with a long and unique master password, is the best option for most people.
- A notebook at home is acceptable if nothing better is available; a text file, a spreadsheet or an email is not.
- Back up the vault on another medium and test the restore.
- Plan for forgetting the master password with a recovery kit or a paper copy kept separately.
- If a service where you had an account has suffered a breach, see [what to do after a password breach](/en/guides/after-a-password-breach/).
