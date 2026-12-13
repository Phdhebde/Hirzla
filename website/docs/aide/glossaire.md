---
title: Glossaire
description: "Glossaire du gestionnaire de mots de passe Hirzla : coffre, casier, secret scellé, bail, noyau, registre de transparence, avec l'équivalent anglais."
---

# Glossaire

Ce glossaire définit les termes employés par Hirzla, dans l'application comme dans cette
documentation, avec leur équivalent anglais, qui est aussi le nom utilisé dans le code. Il
reprend le glossaire de référence du projet,
[`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md).

## Coffre et secrets

| Terme | En anglais | Définition |
| --- | --- | --- |
| Coffre | `Vault` | L'ensemble des casiers d'un utilisateur ou d'une organisation. Sur un poste, un fichier `.hirzla`. |
| Casier | `Locker` | Groupe de secrets qui partagent une clé et des droits. |
| Casier personnel | `PersonalLocker` | Casier d'un seul membre ; il porte aussi la liste de ses appareils. Il n'est pas synchronisé par le serveur. |
| Dossier | `Folder` | Rangement des secrets d'un casier, en arborescence. Un dossier ne porte ni clé ni droit. |
| Arbre affiché | `FolderTree` | L'arborescence des dossiers telle que chaque poste la calcule à partir de l'état fusionné. |
| Secret | `Secret` | Une entrée du coffre : mot de passe, note, clé SSH, connexion, code TOTP, clé d'accès, fichier. |
| Scellé / descellé | `sealed` / `unsealed` | État d'un secret : chiffré au repos, ou déchiffré en mémoire. |
| Verrouillé / ouvert | `locked` / `unlocked` | État du coffre : sa clé est indisponible, ou disponible. |
| Version | `Version` | État complet d'un secret à un moment donné ; l'historique garde les versions précédentes. |
| Bail | `Lease` | Accès temporaire à un secret. |
| Phrase de passe | `Passphrase` | Mots tirés au hasard dans une liste, séparés ; un des modes du générateur. |
| Modèle | `Template` | Motif qui fixe la nature de chaque position d'une valeur générée (lettre, chiffre, symbole). |
| Profil de génération | `Profile` | Réglages nommés du générateur, par exemple « Site capricieux ». |
| Connexion SSH | `SshConnection` | Secret qui décrit un accès SSH : hôte, port, compte, mot de passe ou clé liée, rebond, empreinte de l'hôte. |
| Connexion RDP | `RdpConnection` | Secret qui décrit un accès Bureau à distance : hôte, port, domaine, compte, mot de passe, rebond. |
| Rebond | `Jump` | Connexion SSH par laquelle passe une autre connexion (bastion). |
| Empreinte de l'hôte | `HostKey` | Empreinte SHA-256 de la clé d'un hôte SSH ou du certificat d'un serveur RDP. |
| Lien de secret | `SecretLink` | Référence d'un secret vers un autre ; elle ne donne aucun droit et peut être rompue. |

## Poste, noyau et déverrouillage

| Terme | En anglais | Définition |
| --- | --- | --- |
| Noyau | `Core` | Le processus `hirzla-core`, seul à détenir les clés. L'application, l'extension et la ligne de commande lui parlent sans voir ses clés. |
| Appareil | `Device` | Un poste ou un téléphone enrôlé par un membre. |
| Clé du poste | `DeviceKey` | Clé qui ouvre le coffre local. Chaque méthode de déverrouillage (mot de passe, Windows Hello, Touch ID, clé FIDO2, kit) l'enveloppe à sa façon. |
| Kit de recouvrement | `RecoveryKit` | Parts de secours d'un coffre en mode Self ; un nombre minimal de parts rouvre le coffre et impose un nouveau mot de passe maître. |
| Dépositaire | `Trustee` | Personne qui détient une part de récupération. |
| Registre des coffres | `VaultRegistry` | Liste locale des coffres d'un appareil, sans clé ni secret. |
| Alias de coffre | `VaultAlias` | Nom local d'un coffre, choisi par l'utilisateur, lisible sans déverrouiller. |
| Coffre actif | `ActiveVault` | Dans une application, le coffre que visent les commandes de l'écran en cours. |
| Aiguillage | `VaultRouter` | Partie du client qui trouve, lance et vérifie le noyau d'un coffre. |
| Emplacement de noyau | `CoreSlot` | Sur Android, l'un des seize processus déclarés d'avance, qui sert au plus un coffre. |
| Clé d'éditeur | `PublisherKey` | Clé hybride de l'éditeur ; elle signe le manifeste des clients et les paquets de mise à jour. |
| Manifeste des clients | `ClientManifest` | Liste signée des empreintes des exécutables installés ; le noyau refuse un client qui n'y figure pas. |
| Paquet de mise à jour | `UpdatePackage` | Fichier signé qui porte une nouvelle version, appliqué sans réseau. |

## Mode Serveur, partage et rôles

| Terme | En anglais | Définition |
| --- | --- | --- |
| Membre | `Member` | Personne ou machine titulaire d'un rôle. |
| Membre machine | `MachineMember` | Agent (bastion Hornn, rotation) membre d'un casier. |
| Clé du membre | `MemberKey` | Clé de signature qui identifie un membre et certifie ses appareils. |
| Certificat d'appareil | `DeviceCert` | Clés publiques d'un appareil, signées par la clé du membre. |
| Appareil de certification | `CertificationDevice` | Appareil qui détient la clé privée du membre ; lui seul ajoute ou révoque des appareils. |
| Enrôlement | `Enrolment` | Ajout d'un appareil à un membre. |
| Révocation d'appareil | `DeviceRevocation` | Retrait définitif d'un appareil, signé par la clé du membre. |
| Avis de révocation | `DeviceRevokedNotice` | Message du serveur qui remet à un appareil révoqué sa propre révocation. |
| Effacement à la révocation | `RevocationErase` | Retrait, par l'appareil lui-même, de ses casiers partagés une fois sa révocation vérifiée ; le casier personnel est gardé. |
| Nom affiché | `DisplayName` | Nom qu'un membre se donne, signé et inscrit au registre ; il ne prouve rien. |
| Profil de membre | `MemberProfile` | Objet signé par la clé du membre, qui porte son nom affiché. |
| Attribution | `Grant` | Opération signée qui donne un rôle. |
| Ancienneté | `Seniority` | Rang d'un propriétaire ; seul un plus ancien peut le retirer. |
| Accord | `Approval` | Signature d'un propriétaire jointe à une action qui en demande plusieurs. |
| Quorum | `Quorum` | Nombre de propriétaires requis pour retirer un propriétaire plus ancien. |
| Courrier des accords | `ApprovalMail` | Paquet scellé, transporté par le serveur, qui porte une demande, un accord ou un refus. |
| Demande à examiner | `ReceivedRequest` | Demande d'accord reçue, gardée jusqu'à la réponse. |
| Paquet leurre | `Cover` | Paquet de même taille envoyé à la cible d'une demande et jeté par son noyau, pour que le serveur ne puisse pas la désigner. À ne pas confondre avec un leurre. |
| Quarantaine | `Quarantine` | Opération suspecte, ni appliquée ni diffusée, en attente de la décision d'un propriétaire. |
| Empreinte | `Fingerprint` | Résumé court d'une clé publique, à comparer par un autre canal (téléphone, en personne). |
| Empreinte comparée | `verified` | L'utilisateur a comparé par un autre canal l'empreinte de la clé actuelle d'un membre. |
| Registre de transparence | `KeyLog` | Journal public et vérifiable des clés publiques, en ajout seul ; chaque poste le contrôle avant de partager. |
| Sceau | `Seal` | Ce qui protège la clé racine du serveur : un quorum de parts remises à des dépositaires. |
| Leurre | `Decoy` | Identifiant factice destiné à signaler un vol. Prévu, pas encore codé. |
| Autorisation de session | `SessionGrant` | Autorisation signée par le bastion Hornn, à usage unique, avant qu'un agent descelle un secret. |
| Type de compte | `AccountKind` | Interne, prestataire ou machine ; signé par un propriétaire de l'organisation. |
| Casier de politique | `PolicyLocker` | Casier sans secret qui porte les types de compte et la politique d'organisation. |
| Politique d'organisation | `OrgPolicy` | Règles imposées aux coffres rattachés, par type de compte. |
| Échéance | `NotAfter` | Date après laquelle un compte prestataire ou machine n'ouvre plus de session ni son coffre. |
| Imposé par l'organisation | `PolicyEnforced` | Réglage ramené à la règle de la politique, ou action refusée par elle. |
| Appareil d'approbation | `ApproverDevice` | Appareil d'un membre qui donne son accord avant un descellement. Spécifié, pas encore codé. |
| Liste d'approbation | `ApproverSet` | Appareils d'approbation d'un membre, ordonnés et signés. Spécifié, pas encore codé. |

## Termes techniques

| Terme | En anglais | Définition |
| --- | --- | --- |
| Opération | `Operation` | Une modification chiffrée et signée ; l'unité de synchronisation. |
| Tête | `Head` | Opération ou version qui n'est dans le passé d'aucune autre. |
| Époque | `Epoch` | Une clé de casier, identifiée par l'opération qui l'a créée ; elle change quand un membre ou un appareil est retiré. |
| Bifurcation | `Fork` | Deux opérations d'un même appareil avec le même rang : un signe d'anomalie. |
| Rescellement | `Reseal` | Nouvelle version identique d'un secret, scellée sous l'époque courante. |
| Compaction | `Compaction` | Élagage des versions inutiles d'un journal. |
| Souche | `Stub` | Ce qui reste d'une opération élaguée. |
| Fichier d'échange | `ExchangeFile` | Fichier scellé qui transporte des opérations en mode Self. |
| Clé de casier | `LockerKey` | Clé symétrique d'un casier. |
| Clé de donnée | `DataKey` | Clé d'une version de secret. |
| Enveloppe | `KeyEnvelope` | Clé de casier chiffrée pour un appareil d'un membre. |
| Boîte scellée | `SealedBox` | Donnée chiffrée sous une clé de donnée neuve, elle-même enveloppée. |
| Identifiant de bloc | `BlockId` | Identifiant opaque d'un contenu scellé, lié aux données associées du chiffrement. |
| Suite | `SuiteId` | Identifiant d'un jeu d'algorithmes (la suite V1 est hybride). |

## Autres termes employés sur ce site

| Terme | Définition |
| --- | --- |
| Mode Self | Hirzla seul sur un poste, sans serveur ni compte. |
| Mode Serveur | Hirzla relié à un serveur `hirzlad` qui synchronise les casiers partagés et gère les droits, sans pouvoir lire aucun secret. |
| `hirzlad` | Le serveur de Hirzla, à installer sur votre infrastructure. |
| Hôte natif | Le programme `hirzla-native-host`, qui relie l'extension de navigateur au noyau du poste. |
| Coffre lié au poste | Coffre que le mot de passe maître seul n'ouvre plus : il faut aussi la puce du poste (macOS, en ligne de commande). |
| Hybride | Combinaison d'un algorithme classique et d'un algorithme post-quantique ; il faut casser les deux. Voir [Pourquoi le post-quantique](../guides/post-quantique.md). |
| ML-KEM-1024, ML-DSA-87 | Algorithmes post-quantiques normalisés par le NIST (FIPS 203 et 204), pour l'échange de clé et la signature. |
| Argon2id | Fonction de dérivation lente et gourmande en mémoire, appliquée au mot de passe maître. |
