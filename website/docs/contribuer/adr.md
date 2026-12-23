---
title: Décisions d'architecture (ADR)
description: "Toutes les décisions d'architecture (ADR) de Hirzla, gestionnaire de mots de passe post-quantique : numéro, titre, statut réel, lien et résumé."
---

# Décisions d'architecture (ADR)

Cette page liste toutes les décisions d'architecture (ADR) du dépôt Hirzla, avec leur statut
réel au 22 décembre 2026 et un résumé d'une ligne. Chaque ADR est un fichier de
[`docs/adr/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) : contexte, décision,
conséquences et alternatives écartées.

Un ADR « accepté » n'est pas forcément codé, ni livré : l'[état des fonctions](../decouvrir/fonctions.md)
dit ce qui est disponible dans une version publiée.

## Statuts

| Statut | Sens |
| --- | --- |
| proposé | Rédigé, pas encore tranché par le mainteneur. Rien n'est garanti. |
| accepté | Décision prise. Le texte précise parfois une réserve (« sur le principe », « à confirmer »). |
| remplacé | Décision abandonnée au profit d'un ADR plus récent, gardée pour l'historique. |

## Décisions en attente

Ces ADR ne sont pas, ou pas entièrement, tranchés :

| ADR | Objet | État |
| --- | --- | --- |
| 0050 | Périmètre de l'évaluation CSPN | proposé |
| 0060 | Allocateur verrouillé et effacé pour le noyau | proposé, rien n'est codé |
| 0083 | Signature de l'application Android | proposé |
| 0091 | Supprimer un coffre, partie B (départ du serveur) | partie A acceptée et livrée, partie B proposée |
| 0093 | Quotas et arrêt de `hirzlad` | proposé ; points 1 à 3, 6 et 7 codés, points 4 et 5 à trancher |
| 0097 | Code non branché, preuve de cohérence, longueur du mot de passe maître | point 4 (12 caractères, tenus par le noyau) accepté et codé ; points 1 à 3 proposés |
| 0098 | Android : ouvrir « Rejoindre mon compte » par le lien d'invitation lu en code QR | accepté et codé ; ouverture par l'appareil photo et lecture d'un code dense **non vérifiées** sur un téléphone réel |

Accepté avec réserve : 0011 et 0088 « sur le principe » ; 0051 à 0056 et 0061 « recommandation
implémentée, à confirmer par le mainteneur ». Accepté mais non codé : 0017, 0022 (transport
TLS), 0029, 0030, 0084.

## Tous les ADR

| N° | Titre | Statut | Résumé |
| --- | --- | --- | --- |
| [0000](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md) | Modèle | gabarit | À copier pour proposer une décision. |
| [0001](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0001-rust-et-tauri.md) | Rust pour tout le produit, Tauri pour l'interface | accepté | Tout code qui touche aux secrets est en Rust ; Tauri 2 pour l'application. |
| [0002](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0002-suite-hybride.md) | Suite cryptographique hybride V1 | accepté, à revalider contre les guides ANSSI avant gel | P-384 + ML-KEM-1024, P-384 + ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id. |
| [0003](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0003-serveur-aveugle.md) | Chiffrement de bout en bout, serveur aveugle | accepté | Tout chiffrement et déchiffrement a lieu dans le noyau ; `hirzlad` n'a aucune clé utile. |
| [0004](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0004-roles-portes-par-des-cles.md) | Les rôles sont portés par des clés | accepté | Lire, c'est détenir la clé du casier ; écrire et gérer, c'est signer des opérations admises. |
| [0005](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0005-synchronisation-par-operations.md) | Synchronisation « local d'abord » par journal d'opérations chiffrées | accepté, protocole à spécifier | Opérations chiffrées et signées, fusion déterministe sur chaque poste. |
| [0006](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0006-deverrouillage-materiel.md) | Déverrouillage lié au matériel | accepté, à prototyper ; complété par 0011 | Puce du poste ou clé FIDO2, mot de passe et Argon2id en recours. |
| [0007](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0007-noyau-isole.md) | Le noyau tourne dans son propre processus | accepté | Noyau isolé, canal local authentifié, mémoire protégée. |
| [0008](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0008-transparence-des-cles.md) | Transparence des clés | accepté, amendé | Registre en ajout seul, vérifié avant tout enveloppement de clé. |
| [0009](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0009-bibliotheques-cryptographiques.md) | Bibliothèques cryptographiques | accepté | AWS-LC par `aws-lc-rs` comme socle. |
| [0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) | Mécanismes cryptographiques imposés par des tiers | accepté | TOTP, clés d'accès et autres mécanismes d'interopérabilité restent classiques, par exception déclarée. |
| [0011](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0011-cles-par-appareil.md) | Clés par appareil, certifiées par la clé du membre | accepté sur le principe, détails à relire | Chaque appareil a ses paires hybrides, certifiées par la clé du membre. |
| [0012](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0012-argon2id-et-partage-de-secret.md) | Bibliothèques pour Argon2id et le partage de secret de Shamir | accepté | RustCrypto `argon2` et une bibliothèque de Shamir. |
| [0013](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0013-dependances-du-coffre.md) | Dépendances de `hirzla-vault` : SQLite, CBOR, Unicode et URL | accepté | SQLite embarqué, CBOR canonique, normalisation Unicode, analyse d'URL. |
| [0014](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0014-cle-materielle.md) | Garde matérielle de la clé du poste et compteur monotone | accepté, amendé par 0075 | Règles de combinaison du matériel et du mot de passe. |
| [0015](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0015-canal-local-et-appels-systeme.md) | Canal local du noyau et appels système de durcissement | accepté | Socket Unix privé ou tube nommé restreint, durcissement du processus. |
| [0016](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0016-presse-papiers-de-la-cli.md) | Presse-papiers et saisie au terminal dans la CLI | accepté | Copie exclue de l'historique, effacée après délai si inchangée. |
| [0017](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0017-souches-et-passe-causal.md) | Souches et passé causal après compaction | accepté (le texte se dit non implémenté) | Ce qu'une compaction garde du passé élagué. |
| [0018](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0018-frontiere-synchronisation-autorisation.md) | Frontière entre synchronisation et autorisation, ancrage de la genèse | accepté | Répartition des contrôles entre `hirzla-sync` et `hirzla-access`. |
| [0019](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0019-construction-du-registre-de-transparence.md) | Construction du registre de transparence | accepté | Arbre de Merkle selon la RFC 9162. |
| [0020](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0020-roles-a-trois-niveaux-et-groupes.md) | Rôles à trois niveaux, groupes et actions sensibles | accepté | Organisation, casier, secret ; groupes ; actions à plusieurs. |
| [0021](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0021-journal-d-audit.md) | Journal d'audit : chaîne, gardiens, points de contrôle et usage des secrets | accepté | Journal chaîné et signé, points de contrôle vérifiables hors ligne. |
| [0022](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) | Transport syslog sur TLS vers le SIEM | accepté, transport non codé | Format syslog écrit ; l'envoi TLS reste à la charge du site. |
| [0023](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0023-choix-du-lot-d-integration-sync-access.md) | Choix du lot d'intégration de `hirzla-sync` et `hirzla-access` | accepté | Ordre d'intégration, révocation d'appareil monotone. |
| [0024](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0024-application-de-poste.md) | Application de poste : coquille Tauri, interface sans framework | accepté, amendé par 0071 | Processus Rust client du noyau et vue web isolée. |
| [0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) | Import des bases KeePass (KDBX) | accepté | Import CSV dans l'application, base KDBX lue par le noyau lui-même. |
| [0026](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0026-extension-et-verification-de-l-origine.md) | Extension navigateur : geste, cadre principal et vérification de l'origine | accepté, § 1 amendé par 0079 | Remplissage sur geste seulement, cadre principal, origine exacte en https. |
| [0027](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0027-json-de-l-hote-natif.md) | JSON de l'hôte de messagerie native, écrit à la main | accepté | Sous-ensemble strict de JSON, sans dépendance. |
| [0028](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) | Serveur `hirzlad` : TLS, dépendances, stockage, sceau, administration | accepté | Socle du serveur ; TLS hybride en X25519MLKEM768, écart déclaré. |
| [0029](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0029-replication-trois-noeuds.md) | Réplication de `hirzlad` sur trois nœuds | accepté, non codé | Réplication Raft des enregistrements. |
| [0030](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0030-transport-ssh-de-la-rotation.md) | Transport SSH de l'agent de rotation | accepté (le texte se dit non implémenté) | Interface de transport de la rotation des mots de passe. |
| [0031](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0031-membre-machine-et-autorisation-hornn.md) | Membre machine et autorisation de session Hornn | accepté | Un agent est un membre ordinaire, autorisé session par session par Hornn. |
| [0032](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0032-client-serveur-du-noyau.md) | Client du serveur dans le noyau et API locale v4 | accepté | Le noyau parle lui-même au serveur. |
| [0033](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0033-verrouillage-veille-et-session.md) | Verrouillage à la mise en veille et au verrouillage de session | accepté | Le coffre se verrouille à la veille et au verrouillage de session. |
| [0034](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0034-kit-de-recouvrement.md) | Kit de recouvrement à quorum en mode Self | accepté | Parts de Shamir signées ; un seuil rouvre le coffre. |
| [0040](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0040-persistance-du-mode-serveur.md) | Persistance du mode Serveur : registre local, passé élagué, compaction stable | accepté | Ce que le poste garde du mode Serveur. |
| [0041](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0041-ecrans-du-mode-serveur.md) | Écrans du mode Serveur : état du registre, droits affichés, API v4 étendue | accepté | Les droits affichés sont ceux que calcule le noyau. |
| [0042](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0042-signature-des-clients-du-noyau.md) | Vérification de la signature des clients du noyau | accepté | Le noyau ne sert que les clients du manifeste signé par l'éditeur. |
| [0043](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0043-mises-a-jour-hors-ligne-signees.md) | Mises à jour hors ligne signées | accepté | Paquet unique signé par la clé d'éditeur hybride, sans réseau. |
| [0044](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0044-accords-et-quorum-du-mode-serveur.md) | Accords et quorum du mode Serveur | accepté | Demandes et accords en texte pour retirer un propriétaire plus ancien. |
| [0045](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0045-quarantaine-gel-et-delais.md) | Quarantaine, gel des écritures et délais d'une heure dans le noyau | accepté | Opérations suspectes mises de côté, écritures gelées si une révocation manque. |
| [0046](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0046-lien-d-invitation.md) | Lien d'invitation au serveur et enveloppe texte | accepté | Un lien `hirzla-invitation:` porte adresse, autorité et empreinte. |
| [0047](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0047-purge-des-operations-tardives.md) | `hirzlad` : effacement des corps d'opérations tardives après 30 jours | accepté, durée rendue réglable par 0058 | Purge des opérations arrivées trop tard. |
| [0048](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0048-synchronisation-de-fond-de-l-application.md) | Synchronisation de fond dans l'application de poste | accepté | Synchronisation périodique pilotée par l'application. |
| [0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md) | Périmètre et configuration évaluée de la CSPN | **proposé** | Évaluer ce qui existe et est testé, et le dire. |
| [0051](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) | Bornes de connexion de `hirzlad` | accepté, à confirmer | Limites de connexions par port et par source. |
| [0052](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0052-prototypes-materiels-hors-des-binaires-livres.md) | Prototype TPM hors des binaires livrés | accepté, à confirmer | Le TPM reste un prototype désactivé. |
| [0053](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0053-outil-d-administration-de-hirzlad.md) | Outil d'administration de `hirzlad` en ligne de commande | accepté, à confirmer | Sous-commande `hirzlad admin`. |
| [0054](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0054-verrouillage-memoire-du-noyau-sous-linux.md) | Verrouillage de la mémoire du noyau sous Linux sans privilège | accepté, à confirmer | Mémoire verrouillée si la limite du système le permet, avertissement sinon. |
| [0055](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0055-verification-du-noyau-par-ses-clients.md) | Vérification de la signature du noyau par ses clients | accepté, à confirmer | Chaque client vérifie le noyau avant de lui parler. |
| [0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md) | Nomenclature logicielle (SBOM) et compilation reproductible | accepté, à confirmer | CycloneDX et double compilation comparée. |
| [0057](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0057-stable-pousse-aux-sessions-ouvertes.md) | `hirzlad` pousse `Stable` aux sessions déjà ouvertes | accepté | Le serveur signale l'état stable aux postes connectés. |
| [0058](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) | Durée de rétention des opérations tardives réglable | accepté | `--late-retention-days`, de 8 à 365 jours, 30 par défaut. |
| [0059](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0059-revocation-d-un-appareil-depuis-une-alerte.md) | Révoquer un appareil depuis une alerte de sécurité | accepté, parties 1 et 2 ; partie 3 reportée | Bouton de révocation depuis l'alerte du registre. |
| [0060](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0060-allocateur-verrouille.md) | Allocateur verrouillé et effacé pour le noyau | **proposé** | Choix d'un allocateur qui verrouille et efface la mémoire. |
| [0061](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0061-nomenclature-des-paquets-npm.md) | Nomenclature des paquets npm de l'interface et de l'extension | accepté, à confirmer | SBOM des paquets npm. |
| [0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md) | Licence du produit : Apache 2.0 | remplacé par 0074 | Apache 2.0 du 2026-11-15 au 2026-11-17. |
| [0063](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0063-signature-des-livraisons-sans-certificat-payant.md) | Signature des livraisons sans certificat payant | accepté | La racine de confiance est la clé d'éditeur hybride, pas un certificat commercial. |
| [0064](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0064-flux-de-livraison-en-deux-temps.md) | Flux de livraison en deux temps | accepté, partiellement remplacé par 0073 | Compilation puis publication d'un brouillon de version. |
| [0065](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0065-manifeste-des-clients-hors-du-paquet-macos.md) | Manifeste des clients hors du paquet d'application sous macOS | accepté | Manifeste dans `/Library/Application Support/Hirzla/`, paquet `.pkg` seulement. |
| [0066](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0066-revocation-d-un-appareil-sans-casier-porteur.md) | Révoquer un appareil qui ne figure dans aucun casier tenu par le poste | accepté (option B) | Message de poste qui dépose la révocation. |
| [0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md) | Connexions SSH et RDP : format du coffre v2 et API locale v6 | accepté | Secrets de type connexion, avec rebond et empreinte de l'hôte. |
| [0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md) | Générateur de mots de passe : modes, règles, entropie, profils | accepté | Tirage uniforme par rejet, cinq modes, profils, entropie affichée. |
| [0069](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0069-nom-affiche-des-membres.md) | Nom affiché d'un membre | accepté | Profil signé inscrit au registre ; ne prouve rien. |
| [0070](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0070-demandes-d-accord-transportees-par-le-serveur.md) | Demandes d'accord transportées scellées par le serveur | accepté | Courrier des accords scellé, avec paquets leurres. |
| [0071](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0071-zone-de-notification-et-fenetre-de-deverrouillage.md) | Zone de notification et fenêtre de déverrouillage | accepté | Fermer la fenêtre ne verrouille plus ; la fenêtre réduite n'est pas codée. |
| [0072](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0072-saisie-automatique-dans-les-applications.md) | Saisie automatique dans les applications du poste | accepté | Frappe simulée dans la fenêtre au premier plan (Windows, X11). |
| [0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md) | Signature des manifestes des clients dans la CI | accepté, risque accepté | La clé d'éditeur signe dans le flux GitHub, sur l'étiquette de version. |
| [0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md) | Double licence : AGPL 3.0 ou ultérieure, et licence commerciale | remplacé par 0095 | En vigueur du 2026-11-17 au 2026-12-12. |
| [0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md) | Déverrouillage par Windows Hello, Touch ID et clé FIDO2 | accepté, amende 0014 et 0071 | Méthodes matérielles ; Windows Hello et Touch ID désactivés par défaut. |
| [0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md) | Dossiers dans les casiers : format du coffre v3 et API locale v11 | accepté | Arborescence de rangement sans clé ni droit. |
| [0077](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0077-export-chiffre-d-un-casier.md) | Export chiffré d'un casier, sans mode Serveur | accepté | Fichier chiffré par mot de passe, importé comme nouveau casier. |
| [0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) | Codes TOTP : calcul dans le noyau et API locale v13 | accepté | Le noyau calcule les codes ; la graine ne sort pas. |
| [0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md) | Clés d'accès (passkeys) : calcul dans le noyau, API locale v14 et extension | accepté | Le noyau signe les défis ; mode désactivé par défaut dans l'extension. |
| [0080](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0080-application-android.md) | Application Android | accepté | Tauri 2 et service `:core` séparé ; en développement. |
| [0081](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0081-enrolement-d-un-appareil.md) | Enrôlement d'un appareil par le serveur | accepté | Rendez-vous adressé par le code de contrôle ; chaque appareil garde son casier personnel. |
| [0082](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0082-modifier-les-adresses-et-les-etiquettes.md) | Modifier les adresses et les étiquettes d'un secret : API locale v15 | accepté (fonction livrée en 1.2.0) | Adresses web et étiquettes modifiables. |
| [0083](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0083-signature-de-l-application-android.md) | Signature et livraison de l'application Android | **proposé** | Clé de signature Android dédiée. |
| [0084](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0084-accord-d-un-appareil-avant-descellement.md) | Accord d'un appareil avant le descellement, réveil par le serveur | accepté, rien n'est codé | Un second appareil approuve chaque descellement. |
| [0085](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0085-plusieurs-coffres-par-appareil.md) | Plusieurs coffres par appareil, un noyau par coffre | accepté | Jusqu'à 16 coffres, chacun avec son noyau. |
| [0086](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0086-types-de-compte-et-politique-d-organisation.md) | Types de compte, politique d'organisation, appareils d'approbation | accepté (2026-12-03) | Types de compte et politique signés par les propriétaires de l'organisation ; lot A livré en 2.3.0. |
| [0087](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0087-coffre-lie-au-poste.md) | Coffre lié au poste : mot de passe combiné au matériel | accepté (option C) | Le mot de passe seul n'ouvre plus le coffre ; macOS et Android d'abord. |
| [0088](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0088-une-version-d-api-locale-par-livraison.md) | Une seule version de l'API locale par livraison | accepté sur le principe, non appliqué | Un numéro d'API unique par version publiée. |
| [0089](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0089-effacement-d-un-appareil-revoque.md) | Effacement d'un appareil révoqué | accepté | L'appareil révoqué efface ses casiers partagés après vérification. |
| [0090](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0090-application-ios.md) | Application iOS | accepté | SwiftUI natif, noyau sur un fil, ABI C ; en développement. |
| [0091](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0091-suppression-d-un-coffre.md) | Supprimer un coffre de l'appareil | partie A acceptée ; **partie B proposée** | Suppression locale livrée en 2.2.0 ; départ du serveur non codé. |
| [0092](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0092-memoriser-la-cible-d-un-remplissage.md) | Mémoriser la cible d'un remplissage confirmé | accepté | Casiers partagés proposés au remplissage. |
| [0093](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) | Quotas des morceaux, trames avant authentification, verrou et arrêt de `hirzlad` | **proposé** (points 1 à 3, 6 et 7 codés) | Limites de ressources du serveur ; arrêt propre et purge à trancher. |
| [0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md) | Mise à jour depuis une source configurée | accepté (2026-12-08) | Désactivée par défaut ; avis de version signé par la clé d'éditeur ; livrée en 2.3.0. |
| [0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md) | Licence : AGPL 3.0 ou ultérieure seule, fin de la licence commerciale | accepté (2026-12-12), remplace 0074 | Une seule licence ; CLA conservé. |
| [0096](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0096-langues-de-l-interface.md) | Langues de l'interface | accepté (2026-12-12) | Français, anglais, espagnol, italien, allemand ; livré en 2.3.0, applications mobiles en français. |
| [0097](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0097-code-non-branche-et-longueur-du-mot-de-passe-maitre.md) | Code spécifié mais non branché, preuve de cohérence et longueur du mot de passe maître | **accepté en partie** | Sortir des builds le code sans appelant, fixer 12 caractères minimum dans le noyau. |
| [0098](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0098-ouvrir-rejoindre-par-le-lien-d-invitation.md) | Android : ouvrir « Rejoindre mon compte » par le lien d'invitation lu en code QR | accepté | L'appareil photo lit le code QR du poste et ouvre Hirzla, lien prérempli. |
| [0099](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0099-lecture-de-la-boite-aux-lettres-avant-auth.md) | Lire la boîte aux lettres avant `Auth` sans la vider | accepté (2026-12-23) | Un pair non authentifié ne peut plus retirer le message d'un appareil. |
| [0102](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0102-journal-d-audit-du-serveur-rotation-et-echecs-regroupes.md) | Journal d'audit du serveur : rotation et échecs regroupés | accepté (2026-12-23) | Le journal change de fichier au-delà d'une taille ; un inconnu ne peut plus le remplir. |

## Trous de numérotation

Les numéros **0035 à 0039** et **0049** n'ont jamais été utilisés : aucune trace dans
l'historique ni dans les documents. Ils ont simplement été sautés.

## Proposer un ADR

La marche à suivre est dans [Contribuer](index.md#quand-proposer-un-adr).
