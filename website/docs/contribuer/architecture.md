---
title: Architecture du code
description: "Architecture du gestionnaire de mots de passe Hirzla : crates Rust, applications, dépendances, noyau isolé, serveur aveugle et frontières de confiance."
---

# Architecture du code

Cette page présente l'organisation du dépôt Hirzla : les bibliothèques Rust (crates), les
applications qui les assemblent, le sens des dépendances entre elles, les processus qui
tournent sur un poste et sur le serveur, et les frontières de confiance qui les séparent.

En une phrase : les clés et les secrets en clair n'existent que dans un processus, le noyau
`hirzla-core`, sur le poste ; l'interface, l'extension et la ligne de commande lui parlent sans
voir ses clés, et le serveur `hirzlad` ne reçoit que des blocs chiffrés.

## Bibliothèques (`crates/`)

| Crate | Rôle |
| --- | --- |
| `hirzla-crypto` | Suites hybrides, enveloppes, dérivation, partage de secret de Shamir, TOTP. Pure, sans entrée ni sortie, et sans dépendance vers un autre module du dépôt. |
| `hirzla-vault` | Format du coffre `.hirzla` (SQLite), casiers, secrets, dossiers, historique, lecture des bases KeePass. |
| `hirzla-access` | Rôles, attributions signées, registre de transparence des clés. Réutilise le CBOR canonique et les structures de `hirzla-vault` (ADR 0020). |
| `hirzla-sync` | Opérations chiffrées, fusion déterministe, protocole de synchronisation ; client réseau TLS 1.3 hybride derrière la fonctionnalité `net`. |
| `hirzla-keystore` | Accès au matériel : Windows Hello, Secure Enclave et Touch ID, FIDO2, durcissement des processus, prototypes TPM. Seul crate où `unsafe` est permis. |
| `hirzla-audit` | Journal d'audit chaîné et signé, points de contrôle, export, outil `hirzla-audit-verify`. |
| `hirzla-core` | Le noyau : assemble le tout, tourne en processus isolé, seul détenteur des clés, sert l'API locale. |

## Applications (`apps/`) et autres dossiers

| Dossier | Produit | Rôle |
| --- | --- | --- |
| `apps/cli` | `hirzla` | Ligne de commande, client du noyau. |
| `apps/server` | `hirzlad` | Serveur aveugle : relais des opérations, annuaire, registre, politiques, journal d'audit, administration (`hirzlad admin`). |
| `apps/desktop` | application de poste | Tauri 2. Un processus Rust client du noyau, et une vue web isolée en HTML, CSS et JavaScript sans framework. |
| `apps/extension` | extension | Firefox et navigateurs Chromium, Manifest V3, sans script de contenu par défaut. |
| `apps/native-host` | `hirzla-native-host` | Hôte de messagerie native : traduit les messages de l'extension pour le noyau, sous un profil restreint « navigateur ». |
| `apps/release-signer` | `hirzla-signer` | Outil de l'éditeur : clé d'éditeur, manifestes des clients, paquets de mise à jour. Jamais livré aux postes (ADR 0043). |
| `apps/mobile` | application Android | En développement (ADR 0080) : `core` (noyau pour le service `:core`), `src-tauri` (interface), `vaults` (coffres du téléphone, partagé avec iOS). |
| `apps/ios` | application iOS | En développement (ADR 0090) : `core` (noyau sur un fil de l'application et ABI C `hirzla.h`), interface SwiftUI. |
| `sdk/go` | client Go | Client pour l'agent gateway du bastion Hornn (membre machine), sans cryptographie ni dépendance. |
| `fuzz/` | cibles `cargo-fuzz` | Hors de l'espace de travail. |
| `docs/` | spécifications et ADR | Voir [Spécifications](specifications.md) et [Décisions d'architecture](adr.md). |
| `website/`, `brand/` | ce site, la charte | Voir [Charte et vocabulaire](charte.md). |

!!! note "En développement"
    Hors des fichiers publiés : les applications Android (`apps/mobile`) et iOS (`apps/ios`)
    ne font partie d'aucune version publiée.

## Sens des dépendances

Une flèche `A ← B` se lit « B dépend de A ».

```text
crypto ← vault ← access ← sync ← core ← apps/*
crypto ← audit ← apps/server
crypto ← keystore ← core
```

Règles :

- `hirzla-crypto` ne dépend d'aucun autre module du dépôt ;
- `hirzla-access` réutilise le CBOR canonique de `hirzla-vault` (ADR 0020) ;
- `hirzlad` (`apps/server`) dépend de `access`, `audit`, `crypto`, `sync` et `vault`, mais
  **pas** du noyau : il n'a aucun moyen de desceller un secret ;
- les clients (`apps/cli`, `apps/desktop`, `apps/native-host`) passent par `hirzla-core` et
  son API locale.

## Processus d'un poste

| Processus | Voit du clair | Parle à |
| --- | --- | --- |
| `hirzla-core`, un par coffre ouvert (16 au plus, ADR 0085) | Oui, en mémoire | Ses clients locaux ; le serveur rattaché, pendant une synchronisation |
| Application de poste : processus Rust | Le secret demandé, le temps de le copier ou de l'afficher | Le noyau |
| Application de poste : vue web | Le secret affiché seulement | Son processus Rust, par des commandes déclarées |
| `hirzla` (CLI) | Le secret demandé | Le noyau |
| `hirzla-native-host` | Le secret rempli, pour l'origine vérifiée | Le noyau (profil navigateur) et l'extension |
| Extension | Le secret rempli dans la page | L'hôte natif |

Le noyau tourne dans son propre processus (ADR 0007). Il se protège selon le système : sous
Linux, pas de vidage mémoire ni de traçage par le même utilisateur et mémoire verrouillée si la
limite le permet ; sous macOS, refus du débogueur ; sous Windows, une liste de contrôle d'accès
restrictive sur le processus. Le détail et les limites sont dans
[Modèle de menace](../securite/modele-de-menace.md).

!!! note "En développement"
    Sur iOS, le noyau tourne sur un fil de l'application et non dans un processus séparé
    (ADR 0090). Sur Android, il tourne dans un service `:core` séparé (ADR 0080).

## Frontières de confiance

| Frontière | Protection |
| --- | --- |
| Client ↔ noyau | Canal local : socket Unix dans un répertoire `0700` sous Linux et macOS, tube nommé sous Windows, jamais de TCP. Le noyau vérifie l'utilisateur du pair puis son exécutable contre le manifeste des clients signé par la clé d'éditeur (ADR 0015, 0042). Chaque client vérifie aussi le noyau avant d'envoyer quoi que ce soit (ADR 0055). |
| Extension ↔ noyau | En plus : l'hôte natif reçoit un profil restreint. Pas de liste du coffre, aucune lecture hors de l'origine exacte de la page, pas de mot de passe maître (ADR 0026). |
| Poste ↔ serveur | TLS 1.3 avec échange de clé hybride, puis authentification par les clés hybrides du serveur et de l'appareil, liée à la session. Tout contenu est déjà chiffré de bout en bout avant d'entrer dans le canal (ADR 0003, 0032). |
| Administration du serveur | Port distinct, certificat client exigé, outil `hirzlad admin` (ADR 0028, 0053). |
| Serveur ↔ sceau | La clé racine du serveur est partagée entre dépositaires par Shamir ; le serveur démarre scellé et attend un quorum de parts. |
| Éditeur ↔ poste | Manifeste des clients, paquets de mise à jour et avis de version signés par la clé d'éditeur hybride ; aucune vérification de révocation en ligne. La recherche des nouvelles versions de l'application est désactivée par défaut (ADR 0042, 0043, 0063, 0094). |

## Pour aller plus loin

- [`docs/architecture.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md),
  le document d'architecture de référence ;
- [`docs/api-locale.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md), le
  protocole entre les clients et le noyau ;
- [Serveur aveugle et transparence des clés](../securite/serveur-aveugle.md).

!!! warning "Limite"
    `docs/architecture.md` décrit aussi la cible complète du produit. Certains éléments n'y sont
    pas encore codés : identifiants leurres, réplication de `hirzlad` sur trois nœuds, sceau du
    serveur par HSM ou TPM, transport syslog TLS vers un SIEM. Consultez
    [État des fonctions](../decouvrir/fonctions.md) avant de vous y fier.
