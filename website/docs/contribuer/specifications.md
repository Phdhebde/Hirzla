---
title: Spécifications
description: "Spécifications de Hirzla sur GitHub : format du coffre, protocole de synchronisation, API locale, cryptographie post-quantique, cible de sécurité."
---

# Spécifications

Cette page renvoie vers les spécifications de Hirzla, rangées dans le dossier
[`docs/`](https://github.com/Phdhebde/Hirzla/tree/main/docs) du dépôt, et dit à quoi sert
chacune. Elles sont en français. Le format du coffre et le protocole sont écrits avant d'être
codés ; un changement de format passe par un ADR et un numéro de version.

!!! warning "Limite"
    Certains documents datent du 15 novembre 2026 et sont en retard sur le code sur quelques
    points (déverrouillage matériel, gel, quarantaine, accords, livrés depuis), ou décrivent la
    cible complète du produit plutôt que l'existant. En cas de désaccord, le code fait foi.
    L'[état des fonctions](../decouvrir/fonctions.md) dit ce qui est livré.

## Formats et protocoles

| Document | Contenu |
| --- | --- |
| [Format du coffre](https://github.com/Phdhebde/Hirzla/blob/main/docs/format.md) | Le fichier `.hirzla` : en-tête, méthodes de déverrouillage, hiérarchie de clés, casiers, secrets, dossiers, opérations, encodage CBOR canonique, bornes. `FORMAT_VERSION` vaut 3 pour un coffre neuf, 4 pour un coffre lié au poste. |
| [Protocole de synchronisation](https://github.com/Phdhebde/Hirzla/blob/main/docs/sync-protocol.md) | Messages entre le poste et `hirzlad`, authentification liée à la session TLS, fusion déterministe, compaction, révocation, enrôlement d'un appareil. |
| [API locale du noyau](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md) | Le canal entre les clients (application, CLI, hôte natif) et `hirzla-core` : trames, opérations, codes d'erreur, profils. Le numéro d'en-tête du document n'est pas celui de la dernière version de l'API : chaque section indique la version qui l'a introduite. |
| [Registre de transparence](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) | Le registre des clés publiques en ajout seul : arbre de Merkle, têtes signées, preuves, ce que chaque poste vérifie et les alertes qu'il lève. |
| [Événements d'audit](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) | Catalogue des événements du journal, encodage, chaîne de hachage, points de contrôle signés, vérification hors ligne, formats d'export (JSON, CEF, syslog). |
| [Intégration Hornn](https://github.com/Phdhebde/Hirzla/blob/main/docs/integration-hornn.md) | Comment l'agent du bastion Hornn utilise un secret sans que l'utilisateur le voie : membre machine, autorisation de session signée. |

## Sécurité

| Document | Contenu |
| --- | --- |
| [Cryptographie](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) | Suite hybride V1 (P-384 avec ML-KEM-1024, P-384 avec ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id), combinateur hybride, séparation des domaines, hiérarchie de clés. |
| [Modèle de menace](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md) | Actifs, attaquants, ce qui est protégé et ce qui ne l'est pas. Résumé public : [Modèle de menace et limites](../securite/modele-de-menace.md). |
| [Cible de sécurité](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) | Brouillon v2 du document d'entrée d'une évaluation CSPN : périmètre, hypothèses, menaces, fonctions de sécurité. Hirzla n'est ni certifié ni qualifié. |
| [Rôles et droits](https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md) | Les six rôles, les trois niveaux (organisation, casier, secret), les groupes, et leur traduction en clés et en signatures. |
| [Architecture](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md) | Composants, flux et frontières de confiance. Résumé : [Architecture du code](architecture.md). |

## Évaluation

Le dossier [`docs/evaluation/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/evaluation)
prépare une éventuelle évaluation CSPN. Il ne vaut ni certification ni audit.

| Document | Contenu |
| --- | --- |
| [Guide d'installation et d'utilisation sécurisée](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/guide-agd.md) | Configuration visée pour l'évaluation sous Linux x86-64 : installation, serveur, exploitation. |
| [Interfaces à tester](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/interfaces.md) | Toutes les surfaces par lesquelles une donnée extérieure entre, avec leurs bornes, le code qui les décode et la cible de fuzzing associée. |
| [Dépendances tierces](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/dependances.md) | Inventaire des dépendances figées et de leur statut. |
| [Revue interne](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md) | Revues de sécurité menées par le projet lui-même (novembre et décembre 2026). Ce n'est pas un audit externe. |
| [Plan de tests manuels](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md) | Cas à dérouler sur de vraies machines avant une version. |

Voir aussi [Tests, revue et évaluation](../securite/evaluation.md).

## Livraison et matériel

| Document | Contenu |
| --- | --- |
| [Livraison](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) | Production, signature et publication des installeurs ; compilation reproductible ; manifeste des clients. Certaines sections décrivent des plans non réalisés (AppImage, dépôts de paquets signés). |
| [Guide de l'éditeur](https://github.com/Phdhebde/Hirzla/blob/main/docs/guide-signature.md) | Ce que l'éditeur fait lui-même pour signer et publier une version. |
| [Prototypes de garde matérielle](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md) | Résultats et tests manuels pour TPM, Secure Enclave, Windows Hello, FIDO2. |
| [Installer sur un téléphone](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md) | Procédure de développeur pour Android et iOS. |
| [Clé d'éditeur](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) | Clé publique hybride de l'éditeur, en hexadécimal. Son empreinte est dans `SECURITY.md`. |

## Référence

| Document | Contenu |
| --- | --- |
| [Glossaire](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) | Les termes fixés en français et leur nom dans le code. Version publique : [Glossaire](../aide/glossaire.md). |
| [Décisions d'architecture](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) | Un fichier par décision. Tableau : [Décisions d'architecture](adr.md). |
| [Notes de version](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Évolutions et limites connues de chaque version. |

Les documents `docs/installation.md`, `docs/feuille-de-route.md` et `docs/PROMPTS.md` sont
historiques ou périmés sur plusieurs points ; ce site les remplace pour l'installation et
l'usage.
