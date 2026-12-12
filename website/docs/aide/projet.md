---
title: Le projet Hirzla
description: "Le projet Hirzla, gestionnaire de mots de passe open source post-quantique : éditeur, contact, liens, évaluation et feuille de route honnête."
---

# Le projet Hirzla

Hirzla est un coffre-fort de mots de passe post-quantique, libre (AGPL-3.0-or-later) et gratuit,
pour Windows, macOS et Linux. Il est développé par un éditeur indépendant en France et fait
partie de la gamme Hornn, un bastion d'administration (PAM). Cette page dit qui porte le projet,
comment le joindre, où en est son évaluation et ce qui est en cours.

Présentation du produit : [hirzla.fr](https://hirzla.fr).

## Qui développe Hirzla

- **Éditeur et titulaire des droits** : Max, éditeur en nom propre (voir
  [`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE)).
- **Mainteneur du dépôt** : le compte GitHub `Phdhebde`, qui tranche les décisions
  d'architecture et fusionne les contributions.

## Contact

| Sujet | Où |
| --- | --- |
| Question générale, presse, partenariat, licence | contact@hirzla.fr |
| Bogue, idée d'amélioration | [Tickets GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) |
| Faille de sécurité | [Signalement privé GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new), ou contact@hirzla.fr avec « Sécurité » dans l'objet. Voir [Signaler une vulnérabilité](../securite/signaler.md). |
| Comportement contraire au code de conduite | contact@hirzla.fr, en privé |

## Liens

| Lien | Contenu |
| --- | --- |
| [hirzla.fr](https://hirzla.fr) | Présentation du produit |
| [docs.hirzla.fr](https://docs.hirzla.fr/) | Cette documentation |
| [Dépôt GitHub](https://github.com/Phdhebde/Hirzla) | Code source, spécifications, décisions d'architecture |
| [Dernière version](https://github.com/Phdhebde/Hirzla/releases/latest) | Installeurs et fichiers de vérification |
| [Notes de version](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Évolutions et limites connues de chaque version |
| [Spécifications](../contribuer/specifications.md) | Format, protocole, cryptographie, cible de sécurité |

## Versions publiées

| Version | Date | Points marquants |
| --- | --- | --- |
| 1.0.0 | 2026-11-17 | Première version : modes Self et Serveur, extension, CLI, `hirzlad`, connexions SSH et RDP |
| 1.1.0 à 1.1.2 | 2026-11-18 et 19 | Windows Hello, Touch ID, clés FIDO2, codes TOTP, dossiers, export chiffré d'un casier |
| 1.2.0 | 2026-11-24 | Clés d'accès (passkeys), adresses et étiquettes modifiables |
| 2.1.0 | 2026-12-01 | Plusieurs coffres par appareil, prise en main en quatre étapes, vos appareils et effacement à la révocation, coffre lié au poste (macOS) |
| 2.2.0 | 2026-12-03 | Suppression d'un coffre, limites de ressources de `hirzlad` |

La version 2.0.0 n'a jamais été publiée : ses nouveautés sont arrivées avec la 2.1.0. Le détail
version par version est dans [État des fonctions](../decouvrir/fonctions.md).

## Évaluation et certification

Hirzla est conçu selon les recommandations de l'ANSSI. Il n'est **ni certifié ni qualifié** à ce
jour, et **aucun audit par un tiers indépendant** n'a eu lieu. Le projet vise une Certification de
sécurité de premier niveau (CSPN), puis une qualification : le dossier est en préparation
(cible de sécurité en brouillon, guide d'installation sécurisée, inventaire des interfaces, revue
interne), mais l'évaluation est reportée et son périmètre
([ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md))
n'est pas encore tranché. Voir [Tests, revue et évaluation](../securite/evaluation.md).

## Feuille de route

Cette liste dit honnêtement ce qui avance et ce qui n'est pas disponible. Elle ne comporte pas
de date : rien n'est promis.

### Prochaine version

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).

- **Licence AGPL-3.0-or-later seule**, accord de contribution en version 1.1 (déjà en vigueur
  pour le dépôt).
- **Extension** : choix du casier et du dossier à l'enregistrement d'un identifiant ou d'une clé
  d'accès ; mot de passe généré enregistré puis rempli dans la page (**Enregistrer et
  remplir**) ; activation plus fiable des clés d'accès.
- **Politique d'organisation** (ADR 0086) : types de compte et règles imposées aux postes, en
  ligne de commande (`hirzla organisation`) et côté serveur (casier de politique) ; l'application
  n'affiche encore que les messages de refus.

### En développement

!!! note "En développement"
    Hors des fichiers publiés : les applications Android et iOS existent dans le dépôt, mais
    aucune version ne les contient. Elles s'installent seulement par une procédure de
    développeur, et l'application Android n'a pas encore de clé de signature de livraison
    (ADR 0083, proposé).

### Pas encore disponible

!!! warning "Pas encore disponible"
    Spécifié (ADR 0084, 0086, 0091, 0094…) mais pas encore codé, ou pas encore fusionné.

- Mise à jour depuis une source configurée (ADR 0094, en relecture, hors de la branche de
  développement).
- Écrans « Organisation » dans l'application (ADR 0086).
- Accord d'un second appareil avant chaque descellement (ADR 0084, proposé).
- Départ du serveur à la suppression d'un coffre (ADR 0091, partie B).
- Affichage et ajout de fichiers joints dans l'application.
- Saisie automatique sous macOS et sous Wayland ; saisie d'un code TOTP (ADR 0072).
- Déverrouillage par la puce TPM (prototype hors des versions publiées, ADR 0052).
- Identifiants leurres qui signalent un vol.
- Côté serveur : réplication sur trois nœuds (ADR 0029), sceau par HSM ou TPM, envoi du journal
  vers un SIEM par syslog TLS (ADR 0022), arrêt propre sur `SIGTERM` (ADR 0093).
- Installeurs signés : Authenticode pour Windows (SignPath, non actif), signature Apple pour
  macOS (aucune), extension sur les boutiques des navigateurs.

Les limites connues de chaque version sont listées dans les
[notes de version](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) et dans
[Modèle de menace et limites](../securite/modele-de-menace.md).

## Contribuer

Le code est ouvert aux contributions : voir [Contribuer](../contribuer/index.md) et
[Licence](licence.md).
