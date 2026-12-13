---
title: SSH and RDP connections, SSH keys
description: "Store SSH and RDP access in the Hirzla password manager: host, port, username, password, SSH key, jump host and host key fingerprint, sealed in the vault."
---

# SSH and RDP connections, SSH keys

A **connection** stores everything needed to reach a machine: host, port, username, password, SSH
key, jump host (bastion) and host key fingerprint. An **SSH key** stores a sealed OpenSSH private key.
Hirzla keeps them, displays them and copies their values; it **does not open a session** itself.
Present in the published files since version 1.0.0 (the release notes announce it with 1.1.0).

## Storing an SSH key { #ranger-une-cle-ssh }

1. Click **Nouveau secret** (*New secret*), type **Clé SSH** (*SSH key*).
2. Enter a **Titre** (*Title*).
3. “Fichier de la clé privée” (*Private key file*): click **Choisir…** (*Choose…*) and select your
   key (OpenSSH format, which starts with `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. If the key is protected, enter its “Phrase de passe de la clé (si elle en a une)” (*Key
   passphrase (if it has one)*).
5. If needed, add an **Identifiant** (*Username*) and tags, then **Enregistrer** (*Save*).

If a `.pub` file sits next to the key, the public key is stored with it. The original file is not
modified.

![New secret form of the SSH key type: private key file, passphrase, username](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![New secret form of the SSH key type: private key file, passphrase, username](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

The details of an SSH key show the “Clé publique” (*Public key*) (**Copier la clé publique**
(*Copy public key*) button) and the sealed “Phrase de passe” (*Passphrase*).

!!! warning "Limitation"
    The private key stays sealed in the vault and **no command gives it back**: neither the
    application nor the command line. Hirzla does not act as an SSH agent and does not generate
    keys. Keep your key file: the vault is not a usable backup of it. An SSH key cannot be edited
    after it is created.

## Creating an SSH connection { #creer-une-connexion-ssh }

1. Click **Nouveau secret**, type **Connexion SSH** (*SSH connection*).
2. Fill in:

    | Field | Content |
    | --- | --- |
    | Titre | Required |
    | Hôte (nom ou adresse) (*Host (name or address)*) | Required: machine name or IP address |
    | Port (*Port*) | Optional, from 1 to 65535; 22 by default |
    | Identifiant | The account on the machine |
    | Mot de passe (*Password*) | Optional; **Générer** (*Generate*) draws one |
    | Clé SSH du coffre (*SSH key from the vault*) | An SSH key already stored in the vault |
    | Rebond (connexion SSH par laquelle passer) (*Jump host (SSH connection to go through)*) | Another SSH connection that acts as a bastion |
    | Empreinte de la clé de l'hôte (*Host key fingerprint*) | Optional: `SHA256:` followed by 43 characters |

3. If needed, add tags and notes, tick **Favori** (*Favorite*), then **Enregistrer**.

![SSH connection form: host, port, username, SSH key from the vault and jump host](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![SSH connection form: host, port, username, SSH key from the vault and jump host](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Creating an RDP connection { #creer-une-connexion-rdp }

Same form with the **Connexion RDP** (*RDP connection*) type: “Hôte” (*Host*), “Port” (3389 by
default), “Identifiant”, **Domaine** (*Domain*), “Mot de passe”, an SSH jump host if the machine
can only be reached through a bastion, and the server certificate fingerprint. An RDP connection
does not take an SSH key.

## Connection details { #la-fiche-dune-connexion }

The details show the host and port (“port 22 (par défaut)”, *port 22 (default)*), the username,
the domain (RDP), the sealed password, the linked SSH key, the full chain of jump hosts with the
address of each, and the host key fingerprint. The **Copier le mot de passe** (*Copy password*),
**Copier l'identifiant** (*Copy username*) and **Saisir dans une application…** (*Type into an
application…*) actions (see [Auto-type](saisie-automatique.md)) are at the top.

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
| “Lien rompu : la cible est absente de ce poste” (*Broken link: the target is not on this workstation*) | Secret deleted, or in a locker you cannot read |
| “Cible à la corbeille” (*Target in the trash*) | Restore the target, or choose another one |
| “Lien refusé : la cible n'est pas du type attendu” (*Link refused: the target is not of the expected type*) | The link does not point to an SSH key or an SSH connection |
| “Chaîne de rebonds trop longue ou qui boucle” (*Jump host chain too long or looping*) | More than 8 jump hosts, or A goes through B, which goes through A |

In a shared locker, a link to your personal locker is allowed, but the other members see it as
broken.

## Finding your connections { #retrouver-vos-connexions }

The **Connexions** (*Connections*) chip, above the list, gathers SSH and RDP connections; the
**Clés SSH** (*SSH keys*) chip gathers keys.

## Editing a connection { #modifier-une-connexion }

Click **Modifier** (*Edit*). Leave the password empty to keep it, or tick **Effacer le mot de
passe actuel** (*Clear the current password*). The other fields can be changed directly.

## The vault does not open sessions { #le-coffre-nouvre-pas-de-session }

Hirzla launches neither an SSH client nor a Remote Desktop client, runs no SSH agent and does not
hand the password to the RDP client. To connect:

1. copy the username and password from the details, or use **Saisir dans une application…** in
   the client window;
2. compare the fingerprint shown by your client with the one on the details;
3. for key-based connections, use your own key file.

From the command line, `hirzla connexion voir NOM` displays the corresponding `ssh` command
(`ssh -p PORT -J REBOND identifiant@hôte`), to be copied.

!!! warning "Limitation"
    Opening a session from the vault (system client, SSH agent run by the core, handing the
    password to the RDP client) is neither coded nor yet specified: ADR 0067 defers it to a later
    decision.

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
