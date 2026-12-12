---
title: Settings reference
description: Every setting in the Hirzla password manager application, tab by tab (General, Security, Data) and in the Server view, with their default values.
---

# Settings reference

This page lists each setting of the Hirzla 2.2.0 desktop application, with its default value and
where it is kept. Open **Réglages** (*Settings*) in the left-hand pane: three tabs, **Général**
(*General*), **Sécurité** (*Security*) and **Données** (*Data*), can be browsed with the mouse or
with ++arrow-left++ and ++arrow-right++. Server mode settings are in the **Serveur** (*Server*)
view.

Settings are kept in three places:

| Where | What is kept there | Scope |
| --- | --- | --- |
| In the vault | Locking, clipboard, sleep, session | The vault, whichever workstation unlocks it |
| On this workstation (`preferences.json`) | Notification area, typing warnings, permission for Windows Hello / Touch ID | This workstation |
| In the application window | Theme, display duration, automatic synchronisation, hidden “Bien démarrer” (*Get started*) block | This workstation |

![Settings, General tab: Display and On this workstation cards](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Settings, General tab: Display and On this workstation cards](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## General tab { #onglet-general }

### Display { #affichage }

| Setting | Options | Default |
| --- | --- | --- |
| Thème (*Theme*) | Celui du système (*System*), Clair (*Light*), Sombre (*Dark*) | System |
| Durée d'affichage d'un secret révélé (*Display duration of a revealed secret*) | 5, 10, 15 or 30 seconds | 15 seconds |

These two choices take effect immediately.

### On this workstation { #sur-ce-poste }

| Setting | Options | Default |
| --- | --- | --- |
| Garder Hirzla dans la zone de notification (*Keep Hirzla in the notification area*) | Ticked or not | Ticked |
| Applications sans avertissement de saisie (*Applications without typing warning*) | List of applications for which you ticked “Ne plus m'avertir pour cette application” (*Do not warn me again for this application*) | Empty |

When ticked, closing the window hides it without locking the vault; when unticked, closing the
window locks the vault and stops Hirzla. On a desktop without a notification area, the help text
says “Ce bureau n'a pas de zone de notification : fermer la fenêtre verrouille le coffre et arrête
Hirzla.” (*This desktop has no notification area: closing the window locks the vault and stops
Hirzla.*). See [Locking and unlocking](deverrouillage.md).

In the list of applications, **Avertir de nouveau** (*Warn again*) restores the warning for one
application, **Avertir de nouveau pour toutes** (*Warn again for all*) for all of them. See
[Autofill](saisie-automatique.md).

![On this workstation card: notification area and applications without typing warning](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![On this workstation card: notification area and applications without typing warning](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Security tab { #onglet-securite }

### Vault { #coffre }

| Setting | Options | Default |
| --- | --- | --- |
| Verrouillage automatique après inactivité (*Auto-lock after inactivity*) | 1, 2, 5, 10, 15 or 30 minutes, 1, 4 or 8 hours | 5 minutes |
| Effacement du presse-papiers après une copie (*Clear clipboard after copying*) | 10, 20 or 30 seconds, 1, 2 or 5 minutes | 30 seconds |
| Verrouiller aussi le coffre : à la mise en veille du poste (*Also lock the vault: when the workstation goes to sleep*) | Ticked or not | Ticked |
| Verrouiller aussi le coffre : au verrouillage de votre session (*Also lock the vault: when your session is locked*) | Ticked or not | Ticked |

Click **Enregistrer les réglages** (*Save settings*) (“Réglages du coffre enregistrés.”, *Vault
settings saved.*). These settings are stored in the vault. The vault is also locked when you quit
Hirzla.

The card also shows the “Version du noyau” (*Core version*) and the “Version de l'application”
(*Application version*).

From the command line, `hirzla settings` accepts values outside these lists: locking from 30
seconds to 24 hours, clipboard from 5 to 600 seconds. Such a value appears as is in the
application's list.

![Vault card: locking after 5 minutes, clipboard 30 seconds, sleep and session ticked](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Vault card: locking after 5 minutes, clipboard 30 seconds, sleep and session ticked](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! info "Next version"
    Available on the development branch, not yet in a published version (2.2.0). In Server mode,
    an organisation policy will be able to cap the lock timeout and the clipboard clearing delay:
    the stricter value will apply. See
    [Account types and organisation policy](../equipe/organisation.md).

### Master password { #mot-de-passe-maitre }

“Mot de passe actuel” (*Current password*), “Nouveau mot de passe” (*New password*) (at least 12
characters) and “Confirmation” (*Confirmation*) fields, **Changer le mot de passe** (*Change
password*) button. The core reseals the vault key; your secrets are not re-encrypted, and the old
password no longer unlocks the vault.

### Unlocking { #deverrouillage }

| Item | Default |
| --- | --- |
| List of methods and their status | Master password only, “Toujours valable” (*Always valid*) |
| Autoriser Windows Hello / Touch ID (*Allow Windows Hello / Touch ID*) | Unticked (kept on this workstation) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*Add FIDO2 security key… / Windows Hello… / Touch ID…*) | Depending on what the workstation supports |
| Retirer (*Remove*) | On the last method only |

See [Locking and unlocking](deverrouillage.md).

### Recovery kit { #kit-de-recouvrement }

| Setting | Range | Default |
| --- | --- | --- |
| Parts à créer (*Shares to create*) | 2 to 16 | 3 |
| Parts nécessaires (*Shares required*) | 2 to 16 | 2 |

**Créer le kit…** (*Create the kit…*) writes the shares to a chosen folder; it becomes **Remplacer
le kit…** (*Replace the kit…*) when a kit exists. **Retirer le kit** (*Remove the kit*) deletes it.
See [Recovery kit and master password](recouvrement.md).

### Process protection { #protection-des-processus }

A read-only table shows, for the **Noyau** (*Core*) and the **Application** (*Application*), the
status of three system measures:

| Measure | Meaning |
| --- | --- |
| Mémoire hors fichier d'échange (*Memory kept out of the swap file*) | The process memory is not written to disk |
| Vidages mémoire interdits (*Memory dumps forbidden*) | A crash does not write memory to a file |
| Traçage interdit (*Tracing forbidden*) | Another program cannot read the process memory |

Each measure is “Appliquée” (*Applied*), “Partielle” (*Partial*), “Impossible sur ce système”
(*Not possible on this system*), “Échec” (*Failed*) or “Non tentée (moteur web)” (*Not attempted
(web engine)*). Memory locking is only possible on Linux, and only if the system allows it
(`LimitMEMLOCK=infinity` for the service, for example): see
[Threat model and limitations](../securite/modele-de-menace.md).

## Data tab { #onglet-donnees }

| Card | What it does | Page |
| --- | --- | --- |
| Importer (*Import*) | **Importer un fichier CSV…** (*Import a CSV file…*), **Importer depuis KeePass (KDBX)…** (*Import from KeePass (KDBX)…*), **Importer un export de casier…** (*Import a locker export…*); everything goes into the personal locker, except the locker export, which creates a new locker | [Importing](importer.md) |
| Export chiffré d'un casier (*Encrypted locker export*) | “Casier” (*Locker*), then “Phrase de passe tirée par Hirzla (huit mots, recommandé)” (*Passphrase drawn by Hirzla (eight words, recommended)*) (default) or “Mot de passe choisi” (*Chosen password*) (at least 16 characters), and **Exporter…** (*Export…*) | [Exporting a locker](exporter-un-casier.md) |
| Supprimer ce coffre (*Delete this vault*) | **Supprimer ce coffre…** (*Delete this vault…*) deletes the displayed vault from this workstation, after two confirmations | [Deleting a vault](supprimer-un-coffre.md) |

## Server view { #vue-serveur }

In Server mode, the connection settings are in **Serveur**, not in **Réglages**:

| Setting | Options | Default | Kept |
| --- | --- | --- | --- |
| Synchronisation automatique (*Automatic synchronisation*) | Désactivée (*Disabled*), Toutes les minutes (*Every minute*), Toutes les 5 minutes (*Every 5 minutes*), Toutes les 15 minutes (*Every 15 minutes*), Toutes les heures (*Every hour*) | Every 5 minutes | In the window, on this workstation |
| Nom affiché (*Display name*) (Votre identité (*Your identity*) card) | Free text, **Enregistrer le nom** (*Save name*) | None | Signed and recorded in the server's log |

The core only connects to the server during a synchronisation or a sharing action, and only to
the attached server. The **Synchroniser** (*Synchronise*) button, at the top of the window, starts
a synchronisation at any time. See [Joining a server](../equipe/index.md).

## Extension settings { #reglages-de-lextension }

The extension window has its own settings: **Clés d'accès** (*Passkeys*) (disabled by default) and
the generator (length 20, symbols ticked). See [Passkeys](cles-d-acces.md) and
[Filling in and saving in the browser](navigateur.md).
