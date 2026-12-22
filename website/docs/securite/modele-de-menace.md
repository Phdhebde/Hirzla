---
title: Modèle de menace et limites
description: "Modèle de menace du gestionnaire de mots de passe Hirzla : actifs, attaquants, ce qui est protégé et ce qui ne l'est pas (poste compromis, SSD, révocation)."
---

# Modèle de menace et limites

Cette page dit contre qui et contre quoi Hirzla 2.3.0 protège vos secrets, et surtout ce qu'il
ne protège pas. Le point de départ est pessimiste : le disque, le réseau, le serveur et un
administrateur isolé sont supposés hostiles, et le trafic d'aujourd'hui est supposé enregistré
pour être déchiffré plus tard par un ordinateur quantique.

Le document de référence est
[`docs/modele-de-menace.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md),
complété par la [cible de sécurité](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md).
Ces deux documents datent du 2026-11-15 et sont en retard sur le code pour quelques points
(déverrouillage matériel, gel, accords et quarantaine sont livrés depuis). Cette page reflète la
version 2.3.0.

## Ce qui est protégé (les actifs)

- Les secrets, leurs métadonnées (titres, adresses, noms de casier) et leur historique.
- Les clés : clé du poste, clé de membre, clés des appareils, clés de casier, clés du serveur,
  clé d'éditeur.
- Les parts du kit de recouvrement et du sceau du serveur.
- Le journal d'audit et le registre de transparence.
- Les attributions de rôle et la liste des appareils de chaque membre.
- L'état du mode Serveur sur le poste (clé du serveur épinglée, opérations non envoyées).
- La chaîne de livraison : binaires, manifeste des clients, paquets de mise à jour.

## Les attaquants considérés

| Attaquant | Capacité | Parade principale |
| --- | --- | --- |
| Écoute réseau, avec capacité quantique future | Enregistrer le trafic, le déchiffrer plus tard | Chiffrement hybride de bout en bout (ML-KEM-1024 + P-384), TLS 1.3 hybride |
| Serveur compromis, ou restauré d'une sauvegarde | Lire et modifier tout ce que le serveur stocke ; faire oublier une révocation | Serveur aveugle, opérations signées, registre de transparence répliqué par les postes |
| Administrateur du serveur malveillant | S'attribuer un rôle, substituer une clé publique | Attributions signées par un propriétaire, clé du serveur épinglée, alerte au membre |
| Voleur d'un poste éteint | Copier le coffre à froid | Coffre scellé, Argon2id ; révocation de cet appareil seul |
| Logiciel malveillant sans droits d'administration | Parler au noyau, remplacer un client | Canal local authentifié, manifeste des clients signé, noyau durci |
| Site d'hameçonnage | Obtenir un remplissage | Remplissage sur l'origine exacte, décidé par le noyau |
| Membre ou appareil retiré | Continuer à lire ou à écrire | Rotation de la clé du casier, quarantaine des écritures concurrentes du retrait |
| Propriétaire de casier malveillant | Retirer les autres propriétaires | Quorum pour retirer un propriétaire plus ancien |
| Attaquant de la chaîne d'approvisionnement | Livrer un binaire ou une mise à jour piégés | Dépendances figées, `cargo deny`, manifeste et paquets signés en hybride, provenance Sigstore |
| Auteur d'un fichier piégé (KeePass, CSV, export, coffre, part) | Planter ou épuiser le noyau | Décodeurs stricts et bornés, 17 cibles de fuzzing |
| Voleur de parts | Ouvrir un coffre ou desceller le serveur | Seuil `t` de Shamir, parts signées et vérifiées, essais freinés |

## Ce que Hirzla garantit

- **Confidentialité face au serveur et au réseau**, y compris face à un adversaire quantique pour
  le contenu des secrets.
- **Intégrité et authenticité** des opérations et des attributions de rôle : une opération non
  signée par un appareil admis est refusée.
- **Détection d'une clé substituée** par le serveur, une fois le registre de transparence reçu.
- **Coffre copié à froid** : il faut le mot de passe maître (Argon2id) ou une autre méthode de
  déverrouillage inscrite.
- **Client non signé refusé** par le noyau dans une version publiée.
- **Mises à jour hors ligne signées**, sans retour à une version antérieure par cette voie.
- **Entrées malformées bornées** avant tout calcul coûteux.

## Ce que Hirzla ne protège pas

### Le poste compromis pendant que le coffre est ouvert

Un attaquant administrateur du poste, ou un logiciel malveillant actif dans votre session pendant
que le coffre est ouvert, lit ce que vous lisez. Un logiciel de votre compte peut aussi lancer et
piloter un vrai client signé. L'isolation du noyau et le verrouillage automatique réduisent la
fenêtre, sans la fermer.

### Un mot de passe maître faible

Hors coffre lié au poste (macOS seulement), un coffre copié n'est protégé que par Argon2id et par
la robustesse de votre mot de passe. Une clé FIDO2 inscrite ouvre aussi une copie du coffre sur
une autre machine, avec la clé physique et son code PIN.

### Windows Hello et Touch ID

Ces deux méthodes reposent sur RSA et P-256, sans variante post-quantique. Elles sont désactivées
par défaut et demandent une acceptation explicite du risque. Voir
[Cryptographie post-quantique](cryptographie.md#ce-qui-nest-pas-post-quantique).

### L'effacement physique

Sur un SSD ou un système de fichiers journalisé, l'effacement physique d'un fichier n'est pas
garanti. Supprimer un coffre de l'appareil retire l'accès par l'application, mais ne réécrit pas
le fichier. La purge efface les clés de donnée (effacement cryptographique), sans garantie sur
les copies que le support garde.

### La mémoire

La mémoire du noyau n'est pas verrouillée sous macOS, sous Windows, et sous Linux sans
`LimitMEMLOCK=infinity`. Pendant un import KeePass, les tampons internes de deux bibliothèques
d'analyse (`flate2`, `quick-xml`) ne sont pas effacés. La vue web de l'application garde le secret
que vous affichez tant qu'il est à l'écran.

### Ce qui a déjà été lu

Un membre ou un appareil retiré garde ce qu'il a déjà lu ou copié. Une version écrite au moment
même de son retrait peut lui rester lisible. Après une révocation, changez les mots de passe
sensibles : l'application liste les secrets concernés.

### L'appareil révoqué hors ligne

L'effacement d'un appareil révoqué (2.1.0) est **coopératif** : l'appareil efface ses casiers
partagés à sa prochaine connexion, après avoir vérifié la révocation signée par la clé de membre.
Un appareil qui reste hors ligne, ou un client modifié, ne l'applique pas. Le retrait d'un membre
d'un casier n'efface pas encore ce casier de ses appareils.

### La confiance au premier contact

Avant que le poste ait reçu la première tête du registre de transparence, un serveur malveillant
peut substituer une clé : seule une comparaison d'empreinte hors bande (de vive voix, par
téléphone) le détecte. Comparez l'empreinte du serveur au rattachement, et celle d'un membre
avant de lui confier un casier sensible. Un poste neuf ne détecte pas non plus un serveur
restauré d'une sauvegarde.

### Le retour en arrière d'un coffre local

Remplacer le fichier du coffre par une copie plus ancienne n'est pas détecté hors ligne : aucun
compteur matériel n'est utilisé. En mode Serveur, la synchronisation le révèle.

### Les métadonnées vues par le serveur

Identifiants des casiers et des membres, tailles (bourrées), heures de connexion, graphe des
opérations, accusés de compaction, date de dernière authentification à la journée près. Voir
[Serveur aveugle](serveur-aveugle.md).

### Les propriétaires de casier

Un propriétaire ancien malveillant qui agit le premier l'emporte. Avec deux propriétaires et le
quorum par défaut de 2, le plus récent ne peut pas retirer le plus ancien.

### Un appareil de certification volé et déverrouillé

Il peut certifier des appareils pirates au nom du membre. C'est **détecté** (alerte « appareil
inconnu inscrit à votre nom »), pas empêché. Révoquez l'appareil pirate.

### La chaîne de livraison

- La clé d'éditeur signe les manifestes des clients dans la chaîne d'intégration de GitHub, où
  elle est gardée comme secret (risque accepté,
  [ADR 0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md)).
- Aucune vérification en ligne : un certificat ou une clé révoqués restent acceptés jusqu'à la
  mise à jour suivante.
- La recherche des nouvelles versions de l'application de bureau
  ([ADR 0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md))
  est désactivée par défaut. Activée par l'utilisateur, la politique de l'organisation ou le
  fichier d'administration du poste, elle ne fait confiance qu'à un avis de version signé par la
  clé d'éditeur et vérifie l'empreinte SHA-384 de l'installeur avant de le lancer. Une source
  coupée ou détournée peut retenir les nouveaux avis, pas en forger un : elle est signalée comme
  « muette » après 30 jours sans réponse ou à l'expiration de l'avis.
- Qui peut écrire dans le répertoire d'installation peut réinstaller une version complète plus
  ancienne. Les installeurs (MSI, deb, rpm, pkg) n'empêchent pas un retour en arrière.

### Leurres et autres fonctions annoncées non codées

!!! warning "Pas encore disponible"
    Spécifié mais pas encore codé : les **identifiants leurres** (pièges à voleur), annoncés par
    `docs/architecture.md`, n'existent pas ; seul un type d'événement d'audit est réservé et il
    n'est jamais émis. De même, l'accord d'un appareil avant descellement (ADR 0084, accepté) et
    l'allocateur verrouillé (ADR 0060, proposé) n'ont aucun code.

### Le reste

- **Déni de service** : borné par des quotas et des délais, sans garantie de résistance.
- **Canaux auxiliaires physiques** (émanations, consommation) : hors périmètre ; le code
  compare les secrets à temps constant.
- **Dépendances sans audit publié** : `argon2` et `vsss-rs`. SQLite, écrit en C, lit le fichier
  du coffre, qui peut provenir d'un tiers.
- **Applications mobiles** : hors des fichiers publiés. Sous iOS, le noyau tourne dans le
  processus de l'application (pas d'isolation par processus).

!!! note "En développement"
    Hors des fichiers publiés : applications Android et iOS. Elles ne sont pas couvertes par
    cette page.

## Hypothèses d'usage

Ces protections tiennent si :

- le système du poste n'est pas compromis au niveau administrateur pendant que le coffre est
  ouvert ;
- le répertoire des exécutables n'est inscriptible que par l'administrateur ;
- vous choisissez un mot de passe maître robuste ;
- les dépositaires du kit ou du sceau gardent leurs parts séparément et hors ligne ;
- les empreintes sont comparées hors bande avant le premier partage sensible.

Voir aussi [Quarantaine, gel, registre suspect](../equipe/alertes.md) et
[Vos appareils](../equipe/appareils.md).
