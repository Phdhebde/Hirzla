---
title: Self mode and Server mode
description: Hirzla runs on its own on a workstation (Self mode, offline) or connected to a self-hosted hirzlad server (Server mode) to share lockers.
---

# Self mode and Server mode

Hirzla has two modes. In **Self mode**, your vault lives on your workstation, with no server
and no account, and Hirzla opens no network connection. In **Server mode**, the same vault is
connected to a `hirzlad` server hosted by your organisation, which synchronises and shares
lockers without being able to read their contents.

The application, the vault format and the encryption are the same in both modes.

| | Self mode | Server mode |
| --- | --- | --- |
| For whom | One person, an isolated workstation | A team, an organisation, a sensitive site |
| Where the secrets are | In the workstation's local vault | In each device's local vault; **shared lockers** also have an encrypted copy on the server |
| Personal locker | On the workstation | On each device, never sent to the server |
| Server | None | `hirzlad`, hosted by your organisation (Linux x86-64) |
| Network | None | Only to the connected server, during a synchronisation or a sharing action |
| Sharing | No | Shared lockers, six roles, multi-person approvals |
| Administration | None | Accounts, invitations, server seal, audit log |

## Self mode: a vault for you { #mode-self-un-coffre-pour-vous }

You install the application, choose a master password, and your vault becomes an encrypted
file on your workstation. There is no account and no server. You back it up like any other
file, and you prepare a recovery kit for the day you might forget the master password.

This is the mode to choose for personal use, or on a workstation that must not communicate.

[Getting started](../utiliser/index.md){ .md-button }

## Server mode: share without handing over your secrets { #mode-serveur-partager-sans-confier-ses-secrets }

Your organisation hosts a `hirzlad` server. Each device keeps its complete vault and
synchronises **shared lockers** through this server.

![Hirzla Server view: the list of shared lockers, with your role and the state of each locker](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Hirzla Server view: the list of shared lockers, with your role and the state of each locker](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

- **The server is blind.** It receives encrypted, signed operations, stores them and
  redistributes them. It holds no key capable of unsealing a secret. It does, however, see
  metadata: sizes, dates, member and locker identifiers (see
  [Blind server](../securite/serveur-aveugle.md)).
- **Rights are keys.** Giving someone access to a locker means encrypting the locker key for
  that person. The server cannot do it on their behalf.
- **Offline first.** You read and edit your lockers without a network. Changes are sent at
  the next synchronisation (every 5 minutes by default) and are merged without a conflict
  screen. A write that happens at the same time as a removal of rights goes into
  **quarantine**, pending a decision by an owner.
- **Everything is logged.** The server keeps a chained, signed audit log, with no secret
  values, which can be exported to a file (CEF, JSON) and verified offline with
  `hirzla-audit-verify`.

### Locker roles { #les-roles-dun-casier }

| Role | Read | Write | Share | Manage roles |
| --- | --- | --- | --- | --- |
| Owner | Yes | Yes | All roles | Yes: changes, removes, sets the quorum |
| Manager | Yes | Yes | Editor, Reader, Blind User, Auditor | No, and removes no one |
| Editor | Yes | Yes | No | No |
| Reader | Yes | No | No | No |
| Blind User | No | No | No | No |
| Auditor | No | No | No | No |

!!! warning "Limitation"
    The **Blind User** role is only useful with the gateway of the Hornn bastion, which is not
    yet integrated. The **Auditor** role is intended to view the locker's log without any
    values, but no screen displays it yet.

The server administrator manages accounts and invitations. They have no access to any locker
and cannot grant themselves access. See [Shared lockers and roles](../equipe/casiers-partages.md).

### Several devices for the same person { #plusieurs-appareils-pour-une-meme-personne }

Since 2.1.0, an additional device (a second workstation, for example) can join your account:
it receives your shared lockers, not your personal locker, and keeps its own master password.
On a workstation, the joining device goes through the command line
(`hirzla coffres enroler`); approval is given in the application, under **Serveur › Ajouter
un appareil** (*Server › Add a device*). See [Your devices](../equipe/appareils.md).

## Switching from one to the other { #passer-de-lun-a-lautre }

A vault in Self mode is connected to a server from the application (**Serveur › Rejoindre un
serveur** (*Server › Join a server*)), using the invitation link provided by the
administrator. Your secrets stay in your personal locker, which is not sent to the server;
the shared lockers are added alongside it. See [Join a server](../equipe/index.md).

!!! warning "Limitation"
    There is no operation to leave a server and return to Self mode. To keep the two uses
    separate, register a second vault on the same device
    ([Several vaults](../utiliser/plusieurs-coffres.md)).

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0). Account
    types (internal, contractor, machine) and an organisation policy signed by the owners,
    from the command line only. See
    [Account types and organisation policy](../equipe/organisation.md).

## Which one should you choose? { #lequel-choisir }

- You work alone, or your workstation is isolated: **Self mode**.
- You need to share credentials among several people, know who has access to what and keep
  a record of it: **Server mode**.
- You have both needs: one vault of each kind on the same device, each with its own master
  password.
