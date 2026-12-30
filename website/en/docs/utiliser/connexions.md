---
title: SSH and RDP connections, SSH keys
description: "Store SSH and RDP access in the Hirzla password manager: host, port, username, password, SSH key, jump host and host key fingerprint, sealed in the vault."
---

# SSH and RDP connections, SSH keys

A **connection** stores everything needed to reach a machine: host, port, username, password, SSH
key, jump host (bastion) and host key fingerprint. An **SSH key** stores a sealed OpenSSH private key.
Hirzla keeps them and copies their values. For SSH and SFTP, it starts your system's client.
Present in the published files since version 1.0.0 (the release notes announce it with 1.1.0).

## Storing an SSH key { #ranger-une-cle-ssh }

1. Click **Add**, then **SSH key**.
2. Enter a **Title**.
3. “Private key file”: click **Choose…** and select your
   key (OpenSSH format, which starts with `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. If the key is protected, enter its “Key passphrase (if it has one)”.
5. If needed, add an **Username** and tags, then **Save**.

If a `.pub` file sits next to the key, the public key is stored with it. The original file is not
modified.

![New secret form of the SSH key type: private key file, passphrase, username](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![New secret form of the SSH key type: private key file, passphrase, username](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The details of an SSH key show the “Public key” (**Copy the public key** button) and the sealed “Passphrase”.

!!! warning "Limitation"
    The private key stays sealed in the vault and **no command gives it back**: neither the
    application nor the command line. Hirzla signs with it when you open a connection, and does not generate
    keys. Keep your key file: the vault is not a usable backup of it. An SSH key cannot be edited
    after it is created.

## Creating an SSH connection { #creer-une-connexion-ssh }

1. Click **Add**, then **SSH, SFTP or RDP connection**. SFTP runs over SSH: the same connection
   serves both.
2. Fill in:

    | Field | Content |
    | --- | --- |
    | Title | Required |
    | Hôte (nom ou adresse) (*Host (name or address)*) | Required: machine name or IP address |
    | Port | Optional, from 1 to 65535; 22 by default |
    | Username | The account on the machine |
    | Connect with | Password, SSH key or both: only the fields you need are shown |
    | Password | Optional; **Generate** draws one |
    | SSH key from the vault | An SSH key already stored in the vault |
    | Rebond (connexion SSH par laquelle passer) (*Jump host (SSH connection to go through)*) | Another SSH connection that acts as a bastion |
    | Host key fingerprint | Optional: `SHA256:` followed by 43 characters |

3. If needed, add tags and notes, tick **Favorite**, then **Save**.

![SSH connection form: host, port, username, SSH key from the vault and jump host](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![SSH connection form: host, port, username, SSH key from the vault and jump host](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Creating an RDP connection { #creer-une-connexion-rdp }

Same form with the **RDP connection** type: “Host”, “Port” (3389 by
default), “Username”, **Domain**, “Password”, an SSH jump host if the machine
can only be reached through a bastion, and the server certificate fingerprint. An RDP connection
does not take an SSH key.

## Connection details { #la-fiche-dune-connexion }

The details show the host and port (“port 22 (default)”), the username,
the domain (RDP), the sealed password, the linked SSH key, the full chain of jump hosts with the
address of each, and the host key fingerprint. The **Copy the password**,
**Copy the username** and **Type into an application…** actions (see [Auto-type](saisie-automatique.md)) are at the top.

Click the name of the SSH key or of a jump host to open its details.

![SSH connection details: host, username, sealed password, SSH key, jump host and fingerprint](/assets/captures/connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![SSH connection details: host, username, sealed password, SSH key, jump host and fingerprint](/assets/captures/connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![RDP connection details: host, port 3389, username, domain and jump host](/assets/captures/connexion-rdp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![RDP connection details: host, port 3389, username, domain and jump host](/assets/captures/connexion-rdp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Broken links { #liens-rompus }

The key and the jump host are **links** to other secrets: they grant no rights. If the target is
missing, the details say so:

| Message | Cause |
| --- | --- |
| “Broken link: the target is not on this computer” | Secret deleted, or in a locker you cannot read |
| “Target in the trash” | Restore the target, or choose another one |
| “Link refused: the target is not of the expected type” | The link does not point to an SSH key or an SSH connection |
| “Chain of jump hosts too long or looping” | More than 8 jump hosts, or A goes through B, which goes through A |

In a shared locker, a link to your personal locker is allowed, but the other members see it as
broken.

## Finding your connections { #retrouver-vos-connexions }

The **Connections** chip, above the list, gathers SSH and RDP connections; the
**SSH keys** chip gathers keys.

## Editing a connection { #modifier-une-connexion }

Click **Edit**. Leave the password empty to keep it, or tick **Clear the current password**. The other fields can be changed directly.

## Opening an SSH or SFTP connection { #le-coffre-nouvre-pas-de-session }

In the details of an SSH connection, **Open** beside “Terminal (SSH)” or “Files (SFTP)” starts your
system's OpenSSH client in a terminal. **Copy** gives the same command, for you to paste. It contains
neither the password nor the key.

1. For a password connection, copy the password from the details and paste it when the client asks.
2. For a key connection, on macOS and Linux, Hirzla signs with the **key stored in the vault**. The
   client only receives the signature, never the key.
3. On the first connection, compare the fingerprint shown by the client with the one on the details.

### Connecting with a key of the vault { #cle-du-coffre }

- **The host key fingerprint is saved**: clicking **Open** counts as consent for one connection, within
  the minute. You are asked about any other request.
- **It is not**: Hirzla shows the fingerprint received. Compare it with the server's, then choose
  **Allow**; a checkbox saves it in the connection.
- **The machine presents another fingerprint**: Hirzla refuses and tells you. Nothing is signed.

“Don't ask again for this machine until the vault is locked” applies to this key and this machine.
Without an answer, the request is refused after one minute. Locking the vault withdraws every consent
and closes access to the keys; an SSH session already open continues.

The key must be of type Ed25519, ECDSA P-256 or P-384, with its passphrase in its record if it has one.
OpenSSH 8.9 or later is required. Hirzla refuses requests from an agent forwarded to another machine
(`ssh -A`) and host certificates.

**Open** is not shown if a jump host is broken, or if the host or username contains a space or a
special character. The OpenSSH client must be installed on the computer.

From the command line, `hirzla connexion voir NOM` displays the corresponding `ssh` command
(`ssh -p PORT -J REBOND identifiant@hôte`), to be copied.

!!! warning "Limitation"
    The key only serves connections started with **Open**, not an `ssh` typed elsewhere. On Windows, if the
    name of your user folder contains a space or an accent, the client uses your own key file. Hirzla does
    not start a Remote Desktop client or hand it the password.

## From the command line { #en-ligne-de-commande }

```sh
hirzla cle-ssh ajouter "Clé d'administration" ~/.ssh/id_ed25519 --phrase
hirzla connexion ssh "Serveur de sauvegarde" --hote 10.20.0.14 --identifiant sauvegarde \
  --cle "Clé d'administration" --rebond "Bastion de l'atelier" --mot-de-passe
hirzla connexion rdp "Poste de comptabilité" --hote compta-01.atelier.lan --domaine ATELIER
hirzla connexion voir "Serveur de sauvegarde"
hirzla connexion modifier "Serveur de sauvegarde" --port 2222
```

See [Secrets, TOTP, connections, generator](../cli/secrets.md) and
[ADR 0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md)
(in French).
