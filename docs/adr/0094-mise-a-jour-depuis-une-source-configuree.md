# ADR 0094 — Mise à jour depuis une source configurée

- Statut : proposé
- Date : 2026-12-08
- Ticket : HIR-47
- Complète : ADR 0043 (mises à jour hors ligne signées), dont il lève en partie l'alternative
  écartée « mise à jour automatique en ligne », sous les conditions ci-dessous.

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

Recommandation : une **source de mise à jour** réglable, **désactivée par défaut**, publie
un **avis de version** signé par la clé d'éditeur. L'application le vérifie, télécharge
l'installeur qu'il désigne, contrôle son empreinte, puis lance l'installeur du système. Le
noyau ne participe à rien de tout cela.

1. **Activation.** Rien ne part sur le réseau tant que l'utilisateur, ou l'administrateur du
   poste, n'a pas renseigné une source. Une source est une adresse `https://` de base, par
   exemple `https://github.com/Phdhebde/Hirzla/releases/latest/download/` (proposée dans le
   réglage, pas active) ou un miroir interne. L'administrateur peut fixer la source, ou
   l'interdire, par une valeur de l'installeur (propriété MSI `HIRZLA_SOURCE_MAJ`, fichier de
   configuration en lecture seule sous macOS et Linux). Le réglage de l'utilisateur ne peut
   pas lever une interdiction.
2. **Quand.** Au démarrage de l'application, puis au plus une fois par 24 h, et sur le bouton
   « Rechercher une mise à jour ». La requête est un `GET` de
   `<source>/hirzla-avis-<plateforme>.avis`, sans cookie, sans identifiant de poste ni de
   coffre, avec un `User-Agent` fixe (`Hirzla`) qui ne donne pas la version. Le proxy est
   celui du réglage de la source, sinon aucun.
3. **Avis de version** (nouveau type d'enveloppe, détail à ajouter au § 8 de
   `docs/livraison.md` avant tout code) : même enveloppe que le paquet de l'ADR 0043, type
   `V`, domaine de signature `hirzla/v1/release-notice`. Manifeste en CBOR déterministe :
   version du produit, plateforme, date d'émission, date d'expiration, et la liste des
   installeurs de cette plateforme (nom de fichier, taille, SHA-384, type `msi`, `pkg`,
   `deb` ou `rpm`). Bornes : avis ≤ 64 Kio, 8 installeurs, 1 Gio par installeur.
4. **Vérification de l'avis**, dans l'application, avec les clés publiques compilées
   (`HIRZLA_PUBLISHER_KEYS`, ADR 0043 point 6) : les deux composantes de la signature,
   plateforme égale à celle du poste, version strictement supérieure à la version installée
   (sinon : « à jour »), date d'expiration non dépassée. Contre le gel : l'application retient
   la plus grande date d'émission déjà vue et refuse un avis plus ancien ; un avis expiré, ou
   l'absence de réponse pendant 30 jours, s'affiche comme « source de mise à jour muette
   depuis le … », jamais comme « à jour ».
5. **Téléchargement.** L'installeur désigné est lu à la même source, écrit dans un
   répertoire privé de l'utilisateur, haché en flux (SHA-384) et comparé à temps constant à
   l'avis, taille exacte comprise. Un écart efface le fichier et s'affiche comme un refus.
   Rien n'est exécuté avant cette vérification.
6. **Installation.** Toujours par l'installeur du système, sur un geste de l'utilisateur
   (« Installer et redémarrer ») :
   - Windows : l'application verrouille les coffres, arrête le noyau, lance
     `msiexec /i <fichier> /passive` et se ferme. L'invite UAC reste celle du système ;
   - macOS : même arrêt, puis ouverture du `.pkg` vérifié dans Installer (l'installation
     sans fenêtre demanderait des droits d'administrateur hors de l'invite du système) ;
   - Linux : pas d'installation par l'application. Elle signale la version et l'empreinte, et
     renvoie au gestionnaire de paquets (§ 8 de `livraison.md` : on n'écrase pas des fichiers
     suivis par `dpkg` ou `rpm`).
7. **Qui fait le réseau.** Le processus de l'application de bureau, jamais le noyau. Il ne
   détient aucune clé et ne reçoit du noyau rien qui concerne la mise à jour. La pile TLS est
   `rustls` avec `aws-lc-rs`, déjà présente pour la synchronisation. Il faut un client HTTP
   minimal : son choix est une **nouvelle dépendance réseau**, à justifier et à faire passer
   par `cargo deny` dans le ticket d'implémentation.
8. **Signature de l'avis.** L'avis est produit par `hirzla-signer` (nouvelle sous-commande
   `avis`) dans le job `manifests` de `livraison.yml`, avec la clé d'éditeur, comme le
   manifeste des clients (ADR 0073). Il porte les empreintes des installeurs **après** leur
   signature Authenticode : le job qui le produit passe donc après `authenticode-msi`.
9. **Réseau isolé.** Sans source, rien ne change. Le paquet hors ligne de l'ADR 0043 reste
   la voie des postes isolés et le MSI celle des installations initiales et des retours en
   arrière.

## Conséquences

- L'utilisateur voit qu'une version existe et l'installe en deux clics, sans aller sur la
  page des versions ni vérifier `SHA256SUMS` à la main. L'installeur est vérifié par la clé
  d'éditeur hybride, que les fichiers Windows soient signés Authenticode ou non.
- Une source compromise, ou un attaquant sur le réseau, peut au pire priver le poste de
  mises à jour. L'application le signale (point 4). Pour installer un fichier piégé, il lui
  faut la clé d'éditeur.
- **La clé d'éditeur en CI signe désormais aussi ce qui sera exécuté avec les droits
  d'administrateur.** Le risque accepté par l'ADR 0073 s'étend : une fuite du secret
  `HIRZLA_PUBLISHER_KEY` permettrait de pousser un installeur piégé à tous les postes qui ont
  activé une source. C'est le point principal à trancher (voir « Questions »).
- Un appel sortant existe dans le produit, même désactivé par défaut. La cible de sécurité
  (F7, M13) et le guide d'administration doivent le décrire, ainsi que la manière de
  l'interdire.
- Le numéro de version de l'espace de travail doit être relevé à chaque version (déjà exigé
  par l'ADR 0043).
- Le flux de livraison gagne un fichier par plateforme (`hirzla-avis-<plateforme>.avis`),
  ajouté à `SHA256SUMS`.

## Questions pour le mainteneur

1. **Clé de l'avis** : la clé d'éditeur en CI (simple, mais elle étend le risque de
   l'ADR 0073 à du code exécuté en administrateur) ou une **seconde clé**, gardée hors ligne,
   réservée aux avis, signée à la main à chaque version (un geste de plus par version) ?
2. **Source proposée** : préremplir l'adresse GitHub dans le réglage (un clic pour
   l'activer), ou laisser le champ vide ?
3. **Politique d'organisation** (ADR 0086) : faut-il qu'une organisation en mode Serveur
   puisse imposer ou interdire la source de ses postes, en plus de l'installeur ?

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
