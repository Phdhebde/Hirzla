---
title: Tests, revue et évaluation
description: "Sécurité du gestionnaire de mots de passe Hirzla : vecteurs NIST, tests croisés, fuzzing, revue interne, et état réel de l'évaluation CSPN (reportée)."
---

# Tests, revue et évaluation

Cette page dit ce qui a été fait pour vérifier la sécurité de Hirzla, et ce qui ne l'a pas été.
En bref : les primitives sont testées contre des vecteurs officiels et contre une seconde
implémentation, les décodeurs sont soumis au fuzzing, et le code a fait l'objet d'une revue de
sécurité **interne**. Aucun audit par un tiers n'a eu lieu, et l'évaluation CSPN est reportée.

Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour.

## Vecteurs de test officiels

Le dossier `crates/hirzla-crypto/tests/vectors/` contient 19 fichiers de vecteurs :

| Primitive | Source des vecteurs |
| --- | --- |
| ML-KEM-1024 : génération, encapsulation, décapsulation, contrôle des clés `ek` et `dk` | NIST ACVP |
| ML-DSA-87 : génération, vérification, signature | NIST ACVP |
| AES-256-GCM (chiffrement, déchiffrement) | NIST CAVP |
| AES-256-KWP (enveloppe, désenveloppe) | NIST CAVP |
| ECDH P-384 ; ECDSA P-384 (vérification, paires de clés) | NIST CAVP |
| HKDF-SHA-512 | Wycheproof (le NIST ne publie pas de vecteurs pour HKDF seul) |
| Argon2id | RFC 9106 |
| Combinateur hybride, dérivations propres à Hirzla | Vecteurs figés du projet (`hybrid-kem-v1.txt`, `hirzla-kdf-v1.txt`, ce dernier recalculé par une implémentation indépendante) |

D'autres tests utilisent les vecteurs des RFC 6238 et 4226 (TOTP), de la RFC 8032 (Ed25519, clés
d'accès) et, pour l'import KeePass, des RFC 8439 et 4231, de SP 800-38A, de FIPS 197 et
d'eSTREAM.

!!! note "Shamir"
    Il n'existe pas de vecteur officiel pour le partage de Shamir. Il est couvert par des tests de
    propriétés, un test statistique du χ² et un test de temps constant de type dudect.

## Tests croisés

En dépendances de test seulement, les résultats d'AWS-LC sont comparés à ceux d'une seconde
implémentation, dans les deux sens :

- RustCrypto `ml-kem`, `ml-dsa`, `p384`, `aes-gcm`, `aes-kw` et `hkdf` ;
- Argon2id contre l'implémentation C de référence (`argon2-kdf`), sous Linux et macOS.

## Fuzzing

17 cibles de fuzzing couvrent les décodeurs qui lisent une donnée externe :

| Domaine | Cibles |
| --- | --- |
| Coffre et casiers | `decode_header`, `decode_locker_body`, `decode_secret_body`, `decode_locker_export`, `decode_recovery_share` |
| Synchronisation et serveur | `decode_operation`, `decode_sync_message`, `decode_server_annex`, `decode_keylog`, `decode_hornn_grant` |
| Canal local | `decode_local_request`, `parse_native_json` |
| Livraison et audit | `decode_release`, `decode_audit_log` |
| Import | `parse_csv`, `read_kdbx`, `read_kdbx_payload` |

!!! warning "Limite"
    Chaque cible tourne 60 secondes, dans une tâche d'intégration **informative** (un échec ne
    bloque pas), lancée à chaque envoi sur `main` et une fois par semaine. Il n'y a pas de cible
    pour le conteneur SQLite d'un coffre fourni par un tiers.

## Politiques vérifiées par des tests

- `unsafe` interdit hors du module d'accès au matériel (`hirzla-keystore`) et de quelques points
  d'entrée mobiles listés : test `unsafe_policy.rs`.
- Aucun type portant un secret ne peut s'afficher en `Debug` : test `debug_policy.rs`.
- `unwrap` et `expect` interdits hors des tests (règle de l'analyseur `clippy`).
- Dépendances figées dans `Cargo.lock`, licences, sources et avis de sécurité contrôlés par
  `cargo deny` (un avis ignoré, RUSTSEC-2024-0370, qui concerne `proc-macro-error`, une
  dépendance de compilation non maintenue).

## Revue de sécurité interne

La [revue interne](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md)
est faite par le projet lui-même. **Ce n'est pas un audit externe.**

### Passe du 2026-11-15 (ensemble du code)

| Constat | Gravité | État |
| --- | --- | --- |
| C1 à C4 (métadonnées dans un `Debug`, fichier et dépendance orphelins) | Faible, information | Corrigés |
| R1 : pas de plafond de connexions avant authentification sur `hirzlad` | Moyenne | Levé |
| R2 : boucle d'acceptation sans pause sur erreur | Faible | Levé |
| R3 : mémoire du noyau non verrouillée sur un poste Linux ordinaire | Moyenne | Levé, **avec risque résiduel** (avertissement, réglage à faire par l'administrateur) |
| R4 : prototype TPM lié au noyau sans être utilisé | Faible | Levé |
| R5 : bibliothèque de temps constant différente de celle des consignes | Information | Inchangé (même garantie) |
| R6 : risque de fuite par `Debug` des champs secrets | Faible | Levé |
| R7 : empreintes publiques comparées sans temps constant | Information | Inchangé (aucun secret) |
| R8 : résolution DNS du nom du serveur visible du réseau | Information | Inchangé (utilisez une adresse IP en réseau sensible) |
| R9 : clients qui ne vérifiaient pas la signature du noyau | Information | Levé (versions publiées) |
| R10 : schéma de dépendances inexact dans les consignes | Information | Inchangé |
| R11 : pas de cible de fuzzing pour SQLite | Faible | Inchangé |

### Passe du 2026-12-02 (serveur `hirzlad`)

| Constat | Gravité | État |
| --- | --- | --- |
| R12 : morceaux de fichiers joints sans quota | Élevée | Levé en 2.2.0 (4 Gio par casier) |
| R13 : morceaux jamais retirés du serveur | Moyenne | **Ouvert** (croissance bornée par le quota de R12) |
| R14 : trames de 16 Mio lues avant authentification | Moyenne | Levé en 2.2.0 |
| R15 : deux serveurs possibles sur le même répertoire de données | Moyenne | Levé en 2.2.0 |
| R16 : arrêt immédiat sur `SIGTERM`, sans événement d'audit | Faible | **Ouvert** (aucune écriture acquittée n'est perdue) |
| R17 : décodage CBOR sans budget d'éléments | Élevée | Levé en 2.2.0 |
| R18 : file d'événements sans borne pendant le scellement | Moyenne | Levé en 2.2.0 |
| R19 : opération décodée sans budget avant le contrôle d'accès | Moyenne | Levé en 2.2.0 |
| R20 : contenu descellé décodé sans budget par les appareils | Faible à moyenne | **Ouvert** : un membre qui peut écrire dans un casier peut faire consommer de la mémoire aux appareils de ce casier |

## Évaluation CSPN

!!! warning "Limite"
    Hirzla n'est **ni certifié ni qualifié**. L'évaluation CSPN visée est **reportée** (décision
    du 2026-11-15). La catégorie, la plateforme de
    référence et la version à évaluer ne sont pas fixées.

- Le périmètre recommandé est décrit par
  l'[ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md),
  au statut **proposé** (pas encore tranché) : poste et serveur sous Linux x86-64 (Debian 12 ou
  Ubuntu 24.04), déverrouillage par mot de passe et kit de recouvrement seulement (sans Windows
  Hello, Touch ID ni FIDO2), sans clés d'accès, TLS `X25519MLKEM768` déclaré comme écart, serveur
  à nœud unique avec sceau par quorum, sans HSM ni syslog TLS ; l'application et l'extension hors
  périmètre, sauf le canal local, le profil navigateur et la vérification de l'origine.
- Une [cible de sécurité](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
  et un dossier d'évaluation (`docs/evaluation/` : guide d'administration, interfaces,
  dépendances, revue) sont préparés. La cible date du 2026-11-15 et est en retard sur le code.
- Le [plan de tests manuels v1](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md)
  compte 93 cas. **Aucun n'a été exécuté formellement** (aucune case cochée), bien que des
  versions soient publiées depuis la 1.0.0.

## Audits tiers

**Aucun audit de Hirzla par un tiers n'a eu lieu.** Certaines dépendances ont leur propre
historique : AWS-LC dispose d'un module validé FIPS 140-3, que Hirzla n'utilise pas (compilation
sans le mode FIPS) ; `chacha20`, utilisé seulement pour l'import KeePass, est couvert par un audit
de NCC Group (2020). `argon2` et `vsss-rs` n'ont pas d'audit publié.

Vous voulez contribuer à l'évaluation ou signaler un problème :
[Signaler une vulnérabilité](signaler.md).
