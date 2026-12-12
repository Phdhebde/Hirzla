# ADR 0094 — Mise à jour depuis une source configurée

- Statut : accepté (2026-12-08, décisions du mainteneur)
- Date : 2026-12-08
- Ticket : HIR-47
- Complète : ADR 0043 (mises à jour hors ligne signées), dont il lève en partie l'alternative
  écartée « mise à jour automatique en ligne », sous les conditions ci-dessous ; ADR 0086
  (politique d'organisation), auquel il ajoute la règle 11 ; ADR 0073 (clé d'éditeur en CI),
  dont il étend le risque accepté.

## Contexte

Aujourd'hui, pour mettre à jour Hirzla Desktop, l'utilisateur va sur la page des versions,
télécharge l'installeur (`.msi`, `.pkg`, `.deb`, `.rpm`), vérifie lui-même `SHA256SUMS`
s'il y pense, puis lance l'installation. L'application ne signale même pas qu'une nouvelle
version existe. Le mainteneur demande qu'on puisse mettre à jour depuis l'application.

Contraintes :

- règle 7 : aucun appel réseau sortant **non configuré**, et le produit doit fonctionner en
  réseau isolé. L'ADR 0043 a écarté la mise à jour en ligne pour cette raison et parce que
  le greffon `updater` de Tauri signe en Ed25519 seul (règle 2) ;
- règle 4 : le noyau garde les clés. Le code qui parle au réseau public ne doit pas tourner
  dans son processus ;
- règle 2 : la seule signature post-quantique d'une livraison est celle de la **clé
  d'éditeur** hybride ECDSA P-384 + ML-DSA-87 (ADR 0042, 0043, 0063). Authenticode est
  facultatif (ADR 0073, point 4), l'empreinte SHA-256 de `SHA256SUMS` n'est garantie que par
  GPG, et la connexion TLS au serveur de téléchargement ne prouve rien sur l'installeur ;
- protection contre le retour à une version antérieure (ADR 0043, point 4) et contre le
  **gel** : un attaquant qui contrôle le réseau rejoue un ancien avis signé pour que le poste
  ne voie jamais le correctif ;
- règle 8 : le format de l'avis est spécifié avant d'être codé.

## Décision

Une **source de mise à jour** réglable, **désactivée par défaut**, publie un **avis de
version** signé par la clé d'éditeur. L'application de bureau le vérifie, télécharge
l'installeur qu'il désigne, contrôle son empreinte, puis lance l'installeur du système. Le
noyau ne participe pas au téléchargement ; il ne fait que transmettre la règle de la
politique d'organisation.

1. **Activation.** Rien ne part sur le réseau tant que la recherche de mise à jour n'est pas
   activée. Une source est une adresse `https://` de base, qui finit par `/`. Le réglage est
   **prérempli** avec `https://github.com/Phdhebde/Hirzla/releases/latest/download/`
   (décision du mainteneur), mais l'interrupteur reste éteint : il faut un geste de
   l'utilisateur pour l'activer. L'adresse peut être remplacée par un miroir interne.
2. **Qui décide de la source**, du plus fort au plus faible :
   1. **la politique d'organisation** (ADR 0086), en mode Serveur, par la **règle 11
      `update_source`** (décision du mainteneur) : l'organisation **impose** la source de
      ses postes, ou **interdit** la recherche de mise à jour. Une source imposée est active
      sans geste de l'utilisateur, qui ne peut ni la changer ni l'éteindre ; une
      interdiction éteint la recherche et grise le réglage. Détail au point 11 ;
   2. **le fichier d'administration du poste** `mise-a-jour.conf`, que seul un
      administrateur peut écrire (point 12) : même effet, pour un parc sans mode Serveur ;
   3. **l'utilisateur**, dans les réglages, quand rien au-dessus ne fixe la source.

   Le serveur reste aveugle (règle 3) : il transporte la politique, il ne télécharge ni ne
   sert lui-même l'installeur, sauf s'il est désigné comme miroir.
3. **Quand.** Au démarrage de l'application (après 30 s), puis au plus une fois par 24 h, et
   sur le bouton « Rechercher une mise à jour ». La requête est un `GET` de
   `<source>hirzla-avis-<plateforme>.avis`, sans cookie, sans identifiant de poste ni de
   coffre, avec un `User-Agent` fixe (`Hirzla`) qui ne donne pas la version. Au plus cinq
   redirections, toutes en `https`. Le proxy est celui du système s'il est déclaré par
   `HTTPS_PROXY`, sinon aucun.
4. **Avis de version** (`docs/livraison.md` § 8.1) : même enveloppe que le paquet de
   l'ADR 0043, type `V`, domaine de signature `hirzla/v1/release-notice`. Manifeste en CBOR
   déterministe : version du produit, plateforme, date d'émission, date d'expiration, et la
   liste des installeurs de cette plateforme (nom de fichier, taille, SHA-384, type `msi`,
   `pkg`, `deb` ou `rpm`).
5. **Vérification de l'avis**, dans l'application, avec les clés publiques compilées
   (`HIRZLA_PUBLISHER_KEYS`, ADR 0043 point 6) : les deux composantes de la signature,
   plateforme égale à celle du poste, date d'expiration non dépassée. Une version qui n'est
   pas strictement supérieure à la version installée donne « à jour ». Contre le gel :
   l'application retient la plus grande date d'émission déjà vue et refuse un avis plus
   ancien ; un avis expiré, ou aucune réponse valable pendant 30 jours, s'affiche comme
   « source de mise à jour muette depuis le … », jamais comme « à jour ».
6. **Téléchargement.** L'installeur désigné est lu à la même source, écrit dans un
   répertoire de l'application réservé à l'utilisateur, haché en flux (SHA-384) et comparé à
   temps constant à l'avis, taille exacte comprise. Un écart efface le fichier et s'affiche
   comme un refus. Rien n'est exécuté avant cette vérification.
7. **Installation.** Toujours par l'installeur du système, sur un geste de l'utilisateur
   (« Installer et redémarrer ») :
   - Windows : l'application verrouille les coffres, arrête leurs noyaux, lance
     `msiexec /i <fichier> /passive` et se ferme. L'invite UAC reste celle du système ;
   - macOS : même arrêt, puis ouverture du `.pkg` vérifié dans Installer (l'installation
     sans fenêtre demanderait des droits d'administrateur hors de l'invite du système) ;
   - Linux : pas d'installation par l'application. Elle signale la version et renvoie au
     gestionnaire de paquets (§ 8 de `livraison.md` : on n'écrase pas des fichiers suivis par
     `dpkg` ou `rpm`).
8. **Qui fait le réseau.** Le processus de l'application de bureau, jamais le noyau. Il ne
   détient aucune clé de coffre. Client HTTPS : `ureq` 3 sur `rustls` et `aws-lc-rs` (déjà
   présents pour la synchronisation), sans ses fonctions par défaut, et
   `rustls-platform-verifier` pour les certificats racines du système, si bien qu'un miroir
   d'entreprise signé par l'autorité interne fonctionne sans réglage (décision du
   mainteneur). `rustls-platform-verifier` contient du `unsafe` (appels aux API de
   certificats du système) : il n'est lié qu'à `hirzla-desktop`. Les groupes d'échange de
   clés offerts sont ceux par défaut d'`aws-lc-rs`, hybride en tête : un serveur public de
   téléchargement n'offre pas toujours d'échange post-quantique, et TLS ne porte ici aucune
   garantie d'authenticité (c'est la signature de l'avis qui la porte).
9. **Signature de l'avis : clé d'éditeur en CI** (décision du mainteneur). L'avis est
   produit par `hirzla-signer avis` dans un job `avis` de `livraison.yml`, dans
   l'environnement protégé `editeur`, avec la même clé et les mêmes précautions que le
   manifeste des clients (ADR 0073, points 1 à 3). Il porte les empreintes des installeurs
   **après** leur signature Authenticode : le job passe après `authenticode-msi`. Les avis
   sont joints au brouillon et à `SHA256SUMS`.
10. **Réseau isolé.** Sans source, rien ne change. Le paquet hors ligne de l'ADR 0043 reste
    la voie des postes isolés et le MSI celle des installations initiales et des retours en
    arrière.
11. **Règle 11 `update_source`** de `Rules` (ADR 0086 § 3) : `tstr`. La chaîne vide interdit
    la recherche de mise à jour ; sinon, une adresse de source (8 à 512 octets ASCII,
    commence par `https://`, finit par `/`, sans espace, caractère de contrôle, `"`, `?` ni
    `#`). Une autre valeur rend l'opération `OrgPolicy` mal formée, comme toute valeur hors
    bornes. Ce n'est pas un réglage « plus strict » : la règle remplace le réglage local.
    Le noyau la transmet telle quelle dans les règles appliquées d'`OrgPolicyRead`
    (`api-locale.md` § 27). L'application de bureau lit la politique de chaque coffre qu'elle
    ouvre et garde la dernière règle lue par coffre, pour l'appliquer aussi coffres
    verrouillés. Entre plusieurs coffres : une interdiction l'emporte ; deux sources imposées
    différentes valent interdiction (« sources imposées en désaccord »).
    **Compatibilité** : un noyau antérieur qui lit la clé 11 la tient pour inconnue et
    refuse d'ouvrir le coffre (`PolicyUnreadable`, ADR 0086 § 3). L'organisation doit donc
    avoir mis à jour tous ses postes avant de poser la règle ; l'interface d'administration
    le rappelle.
12. **Fichier d'administration** `mise-a-jour.conf` : une ligne `source = <adresse>` ou
    `source = aucune`, lignes vides et commentaires `#` permis, rien d'autre. Emplacement :
    répertoire d'installation de Hirzla sous Windows (Program Files, écrit par un
    administrateur ou un outil de parc), `/Library/Application Support/Hirzla/` sous macOS
    (fichier de root, comme le manifeste des clients, ADR 0065), `/etc/hirzla/` sous Linux
    (fichier de root). Un fichier présent mais illisible ou mal formé vaut `aucune` : un
    fichier abîmé n'active jamais une source. Sous macOS et Linux, un fichier qui
    n'appartient pas à root ou que d'autres peuvent écrire est ignoré.

## Conséquences

- L'utilisateur voit qu'une version existe et l'installe en deux clics, sans aller sur la
  page des versions ni vérifier `SHA256SUMS` à la main. L'installeur est vérifié par la clé
  d'éditeur hybride, que les fichiers Windows soient signés Authenticode ou non.
- Une source compromise, ou un attaquant sur le réseau, peut au pire priver le poste de
  mises à jour. L'application le signale (point 5). Pour installer un fichier piégé, il lui
  faut la clé d'éditeur.
- **La clé d'éditeur en CI signe désormais aussi ce qui sera exécuté avec les droits
  d'administrateur.** Le risque accepté par l'ADR 0073 s'étend : une fuite du secret
  `HIRZLA_PUBLISHER_KEY` permettrait de pousser un installeur piégé à tous les postes qui ont
  une source active, y compris ceux à qui l'organisation l'impose. Décision du mainteneur,
  risque accepté ; la cible de sécurité (F7, M13) le dit.
- Le job `avis` voit la clé : l'environnement `editeur` demande donc une approbation de plus
  par version (deux jobs au lieu d'un).
- Un appel sortant existe dans le produit, même désactivé par défaut. La cible de sécurité
  et le guide d'administration doivent le décrire, ainsi que la manière de l'interdire.
- Le numéro de version de l'espace de travail doit être relevé à chaque version (déjà exigé
  par l'ADR 0043).
- Deux dépendances nouvelles dans `hirzla-desktop` : `ureq` et `rustls-platform-verifier`.

## Alternatives écartées

- **Greffon `updater` de Tauri** : signature Ed25519 seule (règle 2), format et cycle
  imposés par le greffon.
- **Se fier au TLS de GitHub et à `SHA256SUMS`** : rien de post-quantique. `SHA256SUMS`
  n'est authentique que par sa signature GPG, que l'application ne vérifierait pas sans une
  pile OpenPGP de plus.
- **Se fier à la signature Authenticode du MSI** : facultative (ADR 0073), classique, et
  absente sous macOS et Linux.
- **Faire télécharger par le noyau** : met du code réseau exposé à Internet dans le
  processus qui détient les clés (règle 4).
- **Appliquer un paquet de l'ADR 0043 téléchargé** : sous macOS le paquet `.app` est refusé
  (ADR 0043, point 5), et sous Windows il faudrait quand même des droits d'administrateur sur
  `Program Files`. L'installeur du système fait déjà ce travail et gère la désinstallation.
- **Vérification activée par défaut** : contraire à la règle 7.
- **Seconde clé, hors ligne, réservée aux avis** : plus sûre, mais un geste manuel de plus à
  chaque version. Écartée par le mainteneur.
- **Racines Mozilla compilées (`webpki-roots`)** ou **client HTTP fait main** : le premier
  oblige à configurer l'autorité d'un miroir interne et vieillit avec la version installée ;
  le second demande un analyseur HTTP maison. Écartés par le mainteneur.
- **Propriété MSI `HIRZLA_SOURCE_MAJ`** : demanderait un fragment WiX personnalisé ; le
  fichier d'administration couvre le besoin et se déploie par les outils de parc.
