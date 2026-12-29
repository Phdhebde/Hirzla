---
title: État des fonctions, version par version
description: Toutes les fonctions du gestionnaire de mots de passe Hirzla, avec la version de chacune, ce qui arrive, ce qui n'est pas codé et les limites connues.
---

# État des fonctions, version par version

Cette page dit, pour chaque fonction de Hirzla, si elle est disponible et depuis quelle
version, si elle arrive dans la prochaine version, ou si elle n'existe pas encore. Elle est
établie à partir du code et des fichiers publiés de la version **2.6.1** (29 décembre 2026).

## Comment lire les statuts

| Statut | Signification |
| --- | --- |
| **Disponible (vX.Y)** | Présente dans les fichiers publiés depuis la version X.Y |
| **Prochaine version** | Codée sur la branche de développement (`dev`), absente de la 2.6.1 |
| **Pas encore disponible** | Spécifiée (ADR ou spécification), pas encore codée ou pas encore intégrée |
| **En développement** | Codée, mais hors des fichiers publiés (applications Android et iOS) |

Les versions publiées sont 1.0.0, 1.1.0, 1.1.1, 1.1.2, 1.2.0, 2.1.0, 2.2.0, 2.3.0, 2.5.0, 2.6.0 et 2.6.1. La 2.0.0 n'a
jamais été publiée : les fonctions décrites dans ses notes de version sont arrivées avec la
**2.1.0**, et le tableau l'indique par « v2.1 (notes 2.0) ».

## Coffre et secrets

| Fonction | Statut | Remarques |
| --- | --- | --- |
| Coffre local chiffré, mot de passe maître | Disponible (v1.0) | Argon2id calibré sur le poste |
| Parcours de création en quatre étapes, accueil « Bien démarrer » | Disponible (v2.1) | |
| Type Mot de passe, type Note | Disponible (v1.0) | |
| Connexions SSH et RDP (rangement) | Disponible (v1.0) | Les notes de version les rangent en 1.1.0, mais les fichiers 1.0.0 les contiennent. Hirzla n'ouvre pas la session |
| Clé SSH (depuis un fichier OpenSSH) | Disponible (v1.0) | La clé privée n'est jamais rendue ; non modifiable après création |
| Codes TOTP (double authentification) | Disponible (v1.1) | Type « Code TOTP » ou TOTP rattaché à un mot de passe |
| Adresses web et étiquettes modifiables après création | Disponible (v1.2) | |
| Fiche « Clé d'accès » | Disponible (v1.2) | Créée par l'extension seulement |
| Fichiers joints : affichage, ajout, téléchargement | Pas encore disponible | Importés depuis KeePass ou un export de casier, puis seulement comptés ; aucune interface ni commande |
| Empreinte du contenu des fichiers joints | Disponible (v2.5) | Le coffre passe en format 6 au premier fichier joint importé, sans retour |
| Favoris, corbeille, historique des versions et restauration | Disponible (v1.0) | |
| Recherche, palette ++ctrl+k++ | Disponible (v1.0) | Palette groupée en v2.1 |
| Raccourcis ++ctrl+n++, ++ctrl+l++, ++ctrl+g++, ++ctrl+f++ | Disponible (v1.0) | ++cmd++ sous macOS |
| Double-clic sur un secret : ouvre son site | Disponible (v2.3) | Première adresse `http` ou `https`, dans le navigateur du système |
| Sites cliquables dans la fiche d'un secret | Disponible (v2.5) | Ouvre la première adresse `http` ou `https` du secret sur ce site |
| Plusieurs identifiants pour un même secret | Disponible (v2.6) | Le coffre passe en format 7 au premier ajout, sans retour |
| Profils : nom, mail, téléphone et adresse d'une personne | Disponible (v2.6) | Le coffre passe en format 7 au premier profil, sans retour |
| Déplacer un secret vers un autre casier | Disponible (v2.6) | La fenêtre dit qui pourra lire le secret avant de valider |
| Recherche rapide depuis une autre application | Disponible (v2.6) | Désactivée par défaut ; pas sous Wayland |
| Dossiers dans les casiers | Disponible (v1.1) | Corrigé en v1.1.2 (« Erreur inattendue » au clic) |
| Casier personnel | Disponible (v1.0) | L'application ne crée ni ne renomme de casier non partagé |
| Générateur : cinq modes (caractères, phrase de passe, prononçable, code PIN, modèle) et cinq profils | Disponible (v1.0) | Générateur rapide sous le champ du mot de passe en v2.1 |
| Import CSV (KeePass, KeePassXC, Bitwarden, Firefox, Chrome, tableurs) | Disponible (v1.0) | Toujours dans le casier personnel |
| Import KeePass KDBX 4 | Disponible (v1.0) | KDBX 3.1 et fichier clé depuis la v1.1 |
| Export chiffré d'un casier (`.hirzla-export`) et import | Disponible (v1.1) | Casiers du coffre seulement |
| Kit de recouvrement (parts *t* parmi *n*) | Disponible (v1.0) | |
| Changement du mot de passe maître | Disponible (v1.0) | |
| Réglages en trois onglets (Général, Sécurité, Données) | Disponible (v2.1) | |
| Interface en français, anglais, espagnol, italien et allemand | Disponible (v2.3) | Réglage « Langue » (« Système » par défaut) ; extension : langue du navigateur ; lignes de commande : `HIRZLA_LANG`, puis les variables POSIX ; anglais si aucune des cinq langues n'est trouvée. Application iOS et liste de mots du générateur en français |
| Plusieurs coffres sur un appareil : onglets, palette commune | Disponible (v2.1, notes 2.0) | Jusqu'à 16 coffres, un noyau par coffre |
| Plusieurs coffres : inscrire, renommer, retirer, choisir le coffre par défaut | Disponible (v2.1, notes 2.0) | En ligne de commande seulement (`hirzla coffres`) |
| Supprimer un coffre de l'appareil | Disponible (v2.2) | Application et `hirzla coffres supprimer` |
| Copier un secret d'un coffre à l'autre | Pas encore disponible | Aucune spécification de la copie elle-même |

## Déverrouillage et protection du poste

| Fonction | Statut | Remarques |
| --- | --- | --- |
| Verrouillage automatique, à la mise en veille et au verrouillage de session | Disponible (v1.0) | 5 min par défaut ; sous Linux, la veille est suivie par l'application |
| Presse-papiers effacé après délai, exclu de l'historique et du nuage | Disponible (v1.0) | 30 s par défaut, s'il n'a pas changé |
| Windows Hello, Touch ID | Disponible (v1.1) | Désactivés par défaut (cryptographie classique) ; Touch ID corrigé en v1.1.1 |
| Clé de sécurité FIDO2 (`hmac-secret`) | Disponible (v1.1) | Windows, macOS, Linux ; corrigé sous Windows 11 en v1.1.2 |
| Coffre lié au poste (Secure Enclave) | Disponible (v2.1) | macOS, en ligne de commande seulement (`hirzla methods bind`) ; affiché « Coffre lié au poste » dans l'application depuis la 2.3.0 (« Méthode inconnue » en 2.2.0) |
| Puce TPM | Pas encore disponible | Spécifiée (ADR 0014, 0052), prototype hors des fichiers publiés |
| Zone de notification | Disponible (v1.0) | État de chaque coffre et « Tout verrouiller » en v2.1 |
| Fenêtre de déverrouillage en taille réduite | Pas encore disponible | Spécifiée (ADR 0071 § 3) |
| Saisie automatique dans une application | Disponible (v1.0) | Windows et Linux X11 seulement |
| Saisie automatique sous macOS | Disponible (v2.6) | Avec votre accord, demandé par macOS |
| Saisie automatique d'un code TOTP | Pas encore disponible | Spécifiée (ADR 0072 § 3) |
| Noyau isolé et durci (traçage et vidages mémoire interdits) | Disponible (v1.0) | Mémoire verrouillée sous Linux seulement, si la limite `memlock` le permet |

## Navigateur

| Fonction | Statut | Remarques |
| --- | --- | --- |
| Extension Firefox et Chromium : remplissage à la demande sur le site `https` exact | Disponible (v1.0) | Installation manuelle (voir [Extension](../installer/extension.md)) |
| Enregistrer l'identifiant saisi dans une page | Disponible (v1.0) | Jamais de remplacement d'un identifiant existant |
| Générateur de l'extension | Disponible (v1.0) | Longueur et symboles seulement |
| Clés d'accès (passkeys) | Disponible (v1.2) | Désactivées par défaut ; ES256 ou Ed25519 |
| Signal « Utiliser Hirzla » dans les pages de connexion | Disponible (v2.6) | Désactivé par défaut ; un clic ouvre la fenêtre de l'extension, sans rien remplir |
| Raccourcis clavier de l'extension : remplir la page, ouvrir le générateur | Disponible (v2.6.1) | Alt+Maj+F et Alt+Maj+G, modifiables dans le navigateur |
| Proposer d'enregistrer un mot de passe saisi | Disponible (v2.6.1) | Désactivé par défaut ; rien n'est enregistré sans votre clic |
| Identifiants et clés d'accès de chaque coffre ouvert | Disponible (v2.1, notes 2.0) | |
| Identifiants des casiers partagés proposés au remplissage | Disponible (v2.2) | |
| Choix du casier et du dossier à l'enregistrement (identifiant et clé d'accès) | Disponible (v2.3) | |
| « Enregistrer et remplir » un mot de passe généré | Disponible (v2.3) | |
| Activation fiable des clés d'accès quand le navigateur ferme la fenêtre | Disponible (v2.3) | |
| Extension sur les boutiques, paquet Firefox signé, hôte natif posé par l'installeur | Pas encore disponible | Aucun de ces éléments n'existe aujourd'hui |

## Mode Serveur, côté utilisateur

| Fonction | Statut | Remarques |
| --- | --- | --- |
| Rejoindre un serveur par lien d'invitation ou par adresse et empreinte | Disponible (v1.0) | |
| Synchronisation manuelle et automatique, hors ligne d'abord | Disponible (v1.0) | Toutes les 5 min par défaut |
| Casiers partagés, six rôles, membres, quorum de propriétaires | Disponible (v1.0) | |
| Accords entre propriétaires, transportés par le serveur ou par copie | Disponible (v1.0) | |
| Quarantaine, gel des écritures, registre de transparence des clés | Disponible (v1.0) | |
| Nom affiché des membres, comparaison d'empreinte | Disponible (v1.0) | |
| Révoquer son propre appareil depuis une alerte | Disponible (v1.0) | |
| Ajouter un appareil à son compte (enrôlement) | Disponible (v2.1, notes 2.0) | Sur un poste, l'appareil qui rejoint passe par `hirzla coffres enroler` |
| « Vos appareils », révocation, liste des secrets à changer | Disponible (v2.1) | |
| Effacement des casiers partagés d'un appareil révoqué | Disponible (v2.1) | Mesure coopérative : un appareil resté hors ligne ne l'applique pas |
| Types de compte et politique d'organisation | Disponible (v2.3) | Ligne de commande (`hirzla organisation`) ; écrans dans l'application depuis la v2.5 |
| Écran « Organisation » dans l'application | Disponible (v2.5) | Page Serveur ; la création du casier de politique reste en ligne de commande |
| Groupes et droits par secret | Pas encore disponible | Spécifiés (ADR 0020), sans interface ni commande |
| Journal du casier visible par l'Auditeur | Pas encore disponible | Aucun écran |
| Accord d'un appareil avant descellement | Pas encore disponible | ADR 0084 accepté, pas encore codé |
| Effacer un casier chez un membre retiré | Pas encore disponible | Point ouvert de l'ADR 0089 |
| Quitter le serveur quand on supprime le coffre | Pas encore disponible | ADR 0091, partie B |
| Export chiffré d'un casier partagé | Pas encore disponible | Refusé par le noyau |

## Serveur `hirzlad`

| Fonction | Statut | Remarques |
| --- | --- | --- |
| Serveur aveugle : relais de synchronisation, annuaire de clés | Disponible (v1.0) | Linux x86-64 |
| Sceau à quorum (Shamir), descellement, port d'administration | Disponible (v1.0) | `hirzlad admin` |
| Comptes et lien d'invitation | Disponible (v1.0) | |
| Journal d'audit chaîné et signé, export par fichier, `hirzla-audit-verify` | Disponible (v1.0) | |
| Bornes de connexion, rétention configurable des opérations tardives | Disponible (v1.0) | |
| Quotas de ressources, verrou `hirzlad.lock` | Disponible (v2.2) | |
| Lien d'invitation version 2, casier de politique | Disponible (v2.3) | Un poste 2.2.0 refuse un lien v2 ; le répertoire de données passe en version 6, sans retour |
| TLS `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) | Disponible (v2.5) | `X25519MLKEM768` encore accepté pour les versions 2.3.0 et antérieures |
| Rotation du journal d'audit, échecs d'authentification regroupés | Disponible (v2.5) | Les fichiers fermés ne sont jamais supprimés ; `hirzla-audit-verify` à mettre à jour avec le serveur |
| Transport syslog TLS vers un SIEM | Pas encore disponible | Spécifié (ADR 0022) ; seul le format existe |
| Réplication sur trois nœuds | Pas encore disponible | Spécifiée (ADR 0029) ; un seul nœud |
| Sceau par HSM ou TPM | Pas encore disponible | Interface seulement (ADR 0028) |

## Installation et mises à jour

| Fonction | Statut | Remarques |
| --- | --- | --- |
| MSI Windows x64, `.pkg` macOS Apple Silicon, deb et rpm Linux x86-64 | Disponible (v1.0) | Voir [Télécharger](../installer/index.md) |
| Archive de la ligne de commande et archive du serveur (Linux x86-64) | Disponible (v1.0) | |
| Homebrew (cask) | Disponible (v1.1.1) | |
| `SHA256SUMS`, provenance Sigstore, nomenclatures CycloneDX | Disponible (v1.0) | |
| Manifeste des exécutables signé par la clé d'éditeur | Disponible (v1.0) | Vérifié par le noyau et par chaque client |
| Commande de mise à jour hors ligne (`hirzla mise-a-jour`) | Disponible (v1.0) | Aucun paquet `.hirzla-maj` publié à ce jour |
| Mise à jour depuis l'application | Disponible (v2.3) | Désactivée par défaut ; avis signé par la clé d'éditeur, empreinte SHA-384 de l'installeur vérifiée ; sous Linux, la version est seulement signalée. Voir [Mises à jour](../installer/mise-a-jour.md) |
| Licence AGPL-3.0-or-later seule, sans option commerciale | En vigueur depuis la 2.3.0 ; les fichiers 1.0.0 à 2.2.0 annoncent encore la double licence | ADR 0095 ; voir [Licence](../aide/licence.md) |

## Applications mobiles

| Fonction | Statut | Remarques |
| --- | --- | --- |
| Application Android | En développement | Hors des fichiers publiés (ADR 0080) |
| Application iOS | En développement | Hors des fichiers publiés (ADR 0090) |

!!! note "En développement"
    Hors des fichiers publiés : les applications Android et iOS se construisent depuis les
    sources, sur un poste de développeur. Voir [Hirzla sur un téléphone](../installer/telephones.md).

## Limites connues

!!! warning "Limite"
    Ces limites valent pour la 2.6.1. Elles reprennent les notes de version et ce que montre
    le code.

- **Signature des installeurs** : ni Authenticode sous Windows, ni signature Apple sous macOS.
  SmartScreen et Gatekeeper avertissent à l'installation. La signature GPG de `SHA256SUMS`
  n'est jointe qu'à la 1.0.0.
- **Aucune AppImage** n'a jamais été publiée. Linux : deb, rpm ou archive de la ligne de
  commande.
- **Architectures** : pas de Windows ARM64, pas de Mac Intel, pas de Linux ARM.
- **Extension** : pas de remplissage dans un cadre, un shadow DOM ou une page `http` ; pas de
  mise à jour d'un mot de passe existant ; pas de saisie de code TOTP. Firefox n'est pas
  couvert par les tests automatisés.
- **Retrait d'un membre** : ses appareils gardent leur copie des casiers dont il a été retiré.
  Changez les mots de passe qu'il a pu lire.
- **Effacement à la révocation** : coopératif ; un appareil qui reste hors ligne, ou un client
  modifié, ne l'applique pas.
- **Suppression d'un coffre** : elle ne garantit pas l'effacement physique sur un SSD ; un
  coffre relié à un serveur reste inscrit au serveur.
- **Serveur** : les morceaux d'un fichier joint retiré ne sont pas encore effacés (quota de
  1 Gio par casier) ; `hirzlad` s'arrête aussitôt sur `SIGTERM`, sans événement d'arrêt au
  journal ; aucune commande ne supprime un compte.
- **Numéro unique d'API locale par livraison** (ADR 0088) : pas encore appliqué.
- **Windows Hello et Touch ID** reposent sur une cryptographie classique : c'est pourquoi ils
  sont désactivés par défaut.

Pour les limites de sécurité, voir [Modèle de menace et limites](../securite/modele-de-menace.md).
