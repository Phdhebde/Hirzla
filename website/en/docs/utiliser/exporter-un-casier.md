---
title: Exporting an encrypted locker
description: Give a colleague an encrypted copy of a Hirzla locker without a server, protected by a passphrase, and import a locker export you have received.
---

# Exporting an encrypted locker

Encrypted export produces a copy of one of your vault's lockers in a single file, sealed by the
core under an export password. A colleague imports it into their own vault, without a server.
Available since version 1.1.0 (ADR 0077), in the application and on the command line. Hirzla has
no plaintext export.

## Exporting { #exporter }

1. Open **Réglages › Données › Export chiffré d'un casier** (*Settings › Data › Encrypted locker
   export*).
2. Choose the **Casier** (*Locker*).
3. Under **Mot de passe de l'export** (*Export password*), keep **Phrase de passe tirée par
   Hirzla (huit mots, recommandé)** (*Passphrase drawn by Hirzla (eight words, recommended)*), or
   choose **Mot de passe choisi** (*Chosen password*) and enter it twice (at least 16 characters,
   8 of them different).
4. Click **Exporter…** (*Export…*) and choose where to save the `.hirzla-export` file.
5. The result shows the file path, the number of secrets and attachments, then, for a drawn
   passphrase, “Phrase de passe de l'export, affichée une seule fois :” (*Export passphrase,
   shown only once:*). Write it down or click **Copier** (*Copy*).

The drawn passphrase has eight words from the generator's French word list, separated by hyphens.
It is shown only once: Hirzla does not keep it.

!!! warning "Send the password through a different channel"
    Anyone who holds the file and its password can read the whole locker. Send the file one way
    (USB stick, messaging) and the password another (in person, by phone).

### What the export contains { #ce-que-contient-lexport }

| Exported | Not exported |
| --- | --- |
| The current value of each active secret, with all its fields: passwords, notes, TOTP, SSH keys, passkeys, custom fields | Secrets in the trash |
| Attached files | Version history |
| Each secret's tags, addresses and folder | A locker's members, roles and rules |
| Links between secrets in the same locker (a connection's SSH key, jump host) | Links to a secret in another locker, removed and counted |
| The locker's name, description, colour and icon | Any key, any identifier, the operation log |

## Importing an export you have received { #importer-un-export-recu }

1. Open **Réglages › Données › Importer** (*Settings › Data › Import*) and click **Importer un
   export de casier…** (*Import a locker export…*).
2. Click **Choisir le fichier…** (*Choose the file…*).
3. Enter the **Mot de passe de l'export**. If needed, give a **Nom du nouveau casier
   (facultatif)** (*Name of the new locker (optional)*); otherwise, the export's name is used.
4. Click **Importer** (*Import*). The application announces “Nouveau casier créé : N secret(s), N
   pièce(s) jointe(s).” (*New locker created: N secret(s), N attachment(s).*).

The core checks the entire file before writing anything: a tampered file or a wrong password
writes nothing. Importing always creates a **new locker**, with new keys, and recreates its
folders. Nothing is merged with your existing lockers: importing the same file twice gives two
lockers.

## From the command line { #en-ligne-de-commande }

```sh
hirzla casier exporter Famille famille.hirzla-export                  # drawn passphrase
hirzla casier exporter Famille famille.hirzla-export --mot-de-passe   # chosen password
hirzla casier importer famille.hirzla-export --nom "Famille (copie)"
```

With the drawn passphrase, the CLI shows it only once on standard error. See
[Secrets on the command line](../cli/secrets.md).

## Limitations { #limites }

!!! warning "Limitation"
    - A file that has been handed over cannot be revoked: later removing a colleague's access
      does not take back their copy. Nor is it synchronised: changes made afterwards are not in
      it.
    - A server's **shared lockers** cannot be exported yet. The **Casier** list offers them, but
      the core refuses the export. Only the vault's lockers (personal locker and imported
      lockers) can be exported.
    - An imported locker is a vault locker, never a shared locker on the server.
