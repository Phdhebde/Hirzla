---
title: Shared lockers and roles
description: "Share passwords as a team with Hirzla: create an encrypted shared locker, add members, choose their role and compare their fingerprint."
---

# Shared lockers and roles

A shared locker is a set of secrets that several members of the same server read or modify,
each according to their role. It is sealed on the members' workstations; the `hirzlad` server
carries it without being able to read it. Shared lockers exist only in Server mode (see
[Join a server](index.md)). Available since version 1.0.0.

## Creating a shared locker { #creer-un-casier-partage }

1. Click **Nouveau casier partagé…** (*New shared locker…*), in the sidebar (**Casiers**
   (*Lockers*) section) or in **Serveur › Casiers partagés** (*Server › Shared lockers*).
2. Enter the **Nom du casier** (*Locker name*) and click **Créer le casier** (*Create the
   locker*).
3. The application announces “Casier partagé « … » créé. Vous en êtes le propriétaire.”
   (*Shared locker “…” created. You are its owner.*).

The locker is created on this workstation, sealed for your devices only, then sent to the
server. To file a secret in it, choose it in the **Casier** (*Locker*) field of the
**Nouveau secret** (*New secret*) form.

**Serveur › Casiers partagés** lists your lockers, your role in each and their state, with the
**Membres** (*Members*) button and, where needed, **Quarantaine** (*Quarantine*).

![Server view: table of shared lockers with role and state](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Server view: table of shared lockers with role and state](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

## Your display name { #votre-nom-affiche }

Other members find you by your **display name**. Until you have one, you do not appear in their
searches.

1. Open **Serveur › Votre identité** (*Server › Your identity*).
2. Enter your **Nom affiché** (*Display name*) (“First name Last name”, 64 bytes at most) and
   click **Enregistrer le nom** (*Save the name*). Leave the field empty to remove it.

The name is signed by your key and recorded in the key log; the server can read it. A name
proves nothing on its own: the key fingerprint is what counts.

![Your identity card: member, key fingerprint and display name](/assets/captures/nom-affiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Your identity card: member, key fingerprint and display name](/assets/captures/nom-affiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Adding a member { #ajouter-un-membre }

Owners and managers add members.

1. Open the locker and click **Membres et rôles** (*Members and roles*) (or **Membres** on its
   line in the Server view). The **Membres de « … »** (*Members of “…”*) panel lists each
   member, their role and the **Empreinte de sa clé** (*Fingerprint of their key*).
2. Under **Ajouter un membre** (*Add a member*), type at least two characters of their name in
   **Nom d'un membre du serveur** (*Name of a server member*) and click **Rechercher**
   (*Search*). Choose the person from the results.
3. Choose the **Rôle** (*Role*), then click **Ajouter** (*Add*). The application announces the
   role given and the fingerprint of the member's key.

Without a display name, a member does not show up in searches: expand **Ajouter par
identifiant de membre** (*Add by member identifier*), enter their **Identifiant du membre**
(*Member identifier*) (32 hexadecimal characters, read from their Votre identité card) and the
**Empreinte de sa clé (recommandée)** (*Fingerprint of their key (recommended)*).

![Members panel of a locker as seen by an owner](/assets/captures/membres-proprietaire-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Members panel of a locker as seen by an owner](/assets/captures/membres-proprietaire-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Comparing a member's fingerprint { #comparer-lempreinte-dun-membre }

Before sharing, check that the key really belongs to the person. A key that has not been
compared is marked “Clé à vérifier” (*Key to verify*).

1. Click **Comparer l'empreinte…** (*Compare the fingerprint…*) next to the member.
2. Call or meet the person, and ask them to read out their key fingerprint, displayed on their
   side in **Serveur › Votre identité**.
3. If they are identical character by character, click **Elles sont identiques** (*They are
   identical*). Otherwise, **Elles diffèrent, ou je n'ai pas pu comparer** (*They differ, or I
   could not compare*), and share nothing with this key.

The key is then marked “Clé vérifiée” (*Key verified*) on this workstation. The mention “Sans
preuve d'inscription au registre” (*No proof of registration in the log*) indicates a key that
the transparency log does not yet prove; the core refuses to share a locker with a key that is
not recorded in it.

## Roles { #les-roles }

| Role | Read | Write | Add members | Change or remove roles | Quorum |
| --- | --- | --- | --- | --- | --- |
| **Propriétaire** (*Owner*) | Yes | Yes | All roles | Yes | Sets the quorum |
| **Gestionnaire** (*Manager*) | Yes | Yes | Editor, Reader, No-disclosure user, Auditor | No | No |
| **Éditeur** (*Editor*) | Yes | Yes | No | No | No |
| **Lecteur** (*Reader*) | Yes | No | No | No | No |
| **Utilisateur sans divulgation** (*No-disclosure user*) | No | No | No | No | No |
| **Auditeur** (*Auditor*) | No | No | No | No | No |

- Only an owner appoints an owner or a manager, changes a role or removes another member. A
  manager removes no one.
- Any member can leave a locker, except the last owner. Nor can the last owner be demoted:
  appoint another owner first.
- Removing an owner more senior than you, changing their role or changing the quorum requires
  the approval of other owners. See [Approvals and quorum](accords.md).

!!! warning "Limitation"
    - **Utilisateur sans divulgation**: intended for using secrets through the Hornn bastion
      without ever seeing their value. The role can be granted, but the Hornn integration has
      not been shipped: today it gives access to nothing.
    - **Auditeur**: intended for viewing the locker's log, without any values. The role can be
      granted, but no screen displays this log yet.

!!! warning "Not yet available"
    Specified (ADR 0020) but not yet coded in the application or the command line: member
    groups and per-secret permissions. The authorisation engine knows about them, but no client
    lets you create them.

## Changing a role { #changer-un-role }

In the members panel, choose the new role from the list on the member's line, then confirm
**Donner le rôle … ?** (*Give the role …?*) with **Changer le rôle** (*Change the role*). The
grant is signed by this workstation and sent to the server immediately.

Changing a role does not withdraw read access: to remove someone's read access, remove them,
then add them again with another role.

## Removing a member or leaving a locker { #retirer-un-membre-ou-quitter-un-casier }

- For another member (owner only): **Retirer** (*Remove*) on their line, then confirm. The
  application announces “Membre retiré. La clé du casier a tourné.” (*Member removed. The
  locker key has been rotated.*).
- For yourself: **Quitter le casier** (*Leave the locker*). An owner will have to add you again.

After a removal, the locker key is rotated: the removed member can no longer read new versions.

!!! warning "Limitation"
    A removed member **keeps their copy** of the locker as they last read it: their devices do
    not erase it (ADR 0089, open point). Whatever they read, they may have copied: change
    sensitive passwords on their sites and machines. When someone leaves the organisation,
    remove them from each locker; `hirzlad` has no command for deleting an account.

## Offline and synchronisation { #hors-ligne-et-synchronisation }

- Offline, a shared locker remains readable and editable on your workstation; changes are sent
  at the next synchronisation.
- Two concurrent changes to the same secret are merged without intervention: the discarded
  value stays in the secret's history.
- Your **personal locker** is never sent to the server; only shared lockers are.

## Other limitations { #autres-limites }

!!! warning "Limitation"
    - A shared locker cannot yet be exported as an [encrypted export](../utiliser/exporter-un-casier.md).
    - When the key log is suspicious, no new shared locker and no new grant is possible. See
      [Server mode alerts](alertes.md).

Since version 2.2.0, the browser extension also offers the logins from shared lockers you can
read. See [Fill in and save in the browser](../utiliser/navigateur.md).

## On the command line { #en-ligne-de-commande }

```sh
hirzla casier creer Atelier
hirzla serveur chercher "Durand"
hirzla serveur verifier MEMBRE EMPREINTE
hirzla casier ajouter Atelier MEMBRE editeur --empreinte EMPREINTE
hirzla casier membres Atelier
hirzla casier retirer Atelier MEMBRE
hirzla serveur nom "Camille Durand"
hirzla set "Routeur de l'atelier" --casier Atelier
```

Roles on the command line: `proprietaire`, `gestionnaire`, `editeur`, `lecteur`,
`sans-divulgation`, `auditeur`. See [Server, devices, approvals](../cli/serveur.md).
