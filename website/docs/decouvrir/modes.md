---
title: Mode Self et mode Serveur
description: Hirzla fonctionne seul sur un poste (mode Self, hors ligne) ou relié à un serveur hirzlad auto-hébergé (mode Serveur) pour partager des casiers.
---

# Mode Self et mode Serveur

Hirzla a deux modes. En **mode Self**, votre coffre vit sur votre poste, sans serveur ni
compte, et Hirzla n'ouvre aucune connexion réseau. En **mode Serveur**, le même coffre est
relié à un serveur `hirzlad` hébergé par votre organisation, qui synchronise et partage des
casiers sans pouvoir lire leur contenu.

L'application, le format du coffre et le chiffrement sont les mêmes dans les deux modes.

| | Mode Self | Mode Serveur |
| --- | --- | --- |
| Pour qui | Une personne, un poste isolé | Une équipe, une organisation, un site sensible |
| Où sont les secrets | Dans le coffre local du poste | Dans le coffre local de chaque appareil ; les **casiers partagés** ont aussi une copie chiffrée sur le serveur |
| Casier personnel | Sur le poste | Sur chaque appareil, jamais envoyé au serveur |
| Serveur | Aucun | `hirzlad`, hébergé par votre organisation (Linux x86-64) |
| Réseau | Aucun | Seulement vers le serveur rattaché, pendant une synchronisation ou une action de partage |
| Partage | Non | Casiers partagés, six rôles, accords à plusieurs |
| Administration | Aucune | Comptes, invitations, sceau du serveur, journal d'audit |

## Mode Self : un coffre pour vous

Vous installez l'application, vous choisissez un mot de passe maître, et votre coffre devient
un fichier chiffré sur votre poste. Il n'y a ni compte ni serveur. Vous le sauvegardez comme
n'importe quel fichier, et vous préparez un kit de recouvrement pour le jour où le mot de
passe maître serait oublié.

C'est le mode à choisir pour un usage personnel, ou sur un poste qui ne doit pas
communiquer.

[Premiers pas](../utiliser/index.md){ .md-button }

## Mode Serveur : partager sans confier ses secrets

Votre organisation héberge un serveur `hirzlad`. Chaque appareil garde son coffre complet et
synchronise des **casiers partagés** par ce serveur.

![Vue Serveur de Hirzla : la liste des casiers partagés, avec votre rôle et l'état de chaque casier](../assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Vue Serveur de Hirzla : la liste des casiers partagés, avec votre rôle et l'état de chaque casier](../assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

- **Le serveur est aveugle.** Il reçoit des opérations chiffrées et signées, les range et les
  redistribue. Il ne détient aucune clé capable de desceller un secret. Il voit en revanche
  des métadonnées : tailles, dates, identifiants des membres et des casiers (voir
  [Serveur aveugle](../securite/serveur-aveugle.md)).
- **Les droits sont des clés.** Donner accès à un casier, c'est chiffrer la clé du casier pour
  la personne. Le serveur ne peut pas le faire à sa place.
- **Hors ligne d'abord.** Vous lisez et modifiez vos casiers sans réseau. Les modifications
  partent à la synchronisation suivante (toutes les 5 minutes par défaut) et se fusionnent
  sans écran de conflit. Une écriture concurrente d'un retrait de droit part en
  **quarantaine**, en attente de la décision d'un propriétaire.
- **Tout est tracé.** Le serveur tient un journal d'audit chaîné et signé, sans aucune valeur
  de secret, exportable par fichier (CEF, JSON) et vérifiable hors ligne par
  `hirzla-audit-verify`.

### Les rôles d'un casier

| Rôle | Lire | Écrire | Partager | Gérer les rôles |
| --- | --- | --- | --- | --- |
| Propriétaire | Oui | Oui | Tous les rôles | Oui : change, retire, fixe le quorum |
| Gestionnaire | Oui | Oui | Éditeur, Lecteur, Utilisateur sans divulgation, Auditeur | Non, et ne retire personne |
| Éditeur | Oui | Oui | Non | Non |
| Lecteur | Oui | Non | Non | Non |
| Utilisateur sans divulgation | Non | Non | Non | Non |
| Auditeur | Non | Non | Non | Non |

!!! warning "Limite"
    Le rôle **Utilisateur sans divulgation** n'a d'usage qu'avec la passerelle du bastion
    Hornn, qui n'est pas encore intégrée. Le rôle **Auditeur** est prévu pour voir le journal
    du casier sans aucune valeur, mais aucun écran ne l'affiche encore.

L'administrateur du serveur gère les comptes et les invitations. Il n'a accès à aucun casier
et ne peut pas s'en donner l'accès. Voir [Casiers partagés et rôles](../equipe/casiers-partages.md).

### Plusieurs appareils pour une même personne

Depuis la 2.1.0, un appareil de plus (un second poste, par exemple) peut rejoindre votre
compte : il reçoit vos casiers partagés, pas votre casier personnel, et garde son propre mot
de passe maître. Sur un poste, l'appareil qui rejoint passe par la ligne de commande
(`hirzla coffres enroler`) ; l'approbation se fait dans l'application, **Serveur › Ajouter un
appareil**. Voir [Vos appareils](../equipe/appareils.md).

## Passer de l'un à l'autre

Un coffre en mode Self se rattache à un serveur depuis l'application (**Serveur › Rejoindre un
serveur**), avec le lien d'invitation remis par l'administrateur. Vos secrets restent dans
votre casier personnel, qui n'est pas envoyé au serveur ; les casiers partagés s'ajoutent.
Voir [Rejoindre un serveur](../equipe/index.md).

!!! warning "Limite"
    Il n'existe pas d'opération pour quitter un serveur et revenir au mode Self. Pour garder
    les deux usages séparés, inscrivez un second coffre sur le même appareil
    ([Plusieurs coffres](../utiliser/plusieurs-coffres.md)).

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).
    Types de compte (interne, prestataire, machine) et politique d'organisation signée par les
    propriétaires, en ligne de commande seulement. Voir
    [Types de compte et politique d'organisation](../equipe/organisation.md).

## Lequel choisir ?

- Vous êtes seul, ou votre poste est isolé : **mode Self**.
- Vous devez partager des identifiants à plusieurs, savoir qui a accès à quoi et en garder une
  trace : **mode Serveur**.
- Vous avez les deux besoins : un coffre de chaque sorte sur le même appareil, chacun avec
  son mot de passe maître.
