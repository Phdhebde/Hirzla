/**
 * Frequently asked questions of the showcase (/faq/), in French (source language).
 *
 * `a` is the direct answer: one or two self-contained sentences, plain text.
 * `detail` is optional, plain text with simple inline HTML only (<code>, <strong>, <a href>).
 * `link` points to a showcase page or to the documentation site (full URL starting with
 * https://docs.hirzla.fr/, rewritten by the page with `docs()`).
 *
 * Source of truth: the repository (docs/, docs/adr/, website/docs/, CHANGELOG.md).
 * Checked against release v2.2.0 on 2026-12-12.
 */
import type { FaqTheme } from './types';

const DOCS = 'https://docs.hirzla.fr';
const GH = 'https://github.com/Phdhebde/Hirzla';

export const FAQ: FaqTheme[] = [
  {
    id: 'choisir',
    theme: 'Choisir',
    items: [
      {
        id: 'qu-est-ce-que-hirzla',
        q: 'Qu’est-ce que Hirzla ?',
        a: 'Hirzla est un gestionnaire de mots de passe libre et gratuit pour Windows, macOS et Linux, qui chiffre vos secrets sur votre poste avec une cryptographie hybride classique et post-quantique. Il fonctionne seul, sans compte ni serveur, ou relié à un serveur auto-hébergé qui ne peut lire aucun secret.',
        detail: 'Il range des mots de passe, des notes, des codes TOTP, des clés d’accès (passkeys), des connexions SSH et RDP et des fichiers joints, dans des casiers. Le seul processus qui détient les clés est le <strong>noyau</strong> <code>hirzla-core</code> ; l’application, l’extension de navigateur et la ligne de commande ne reçoivent que le secret demandé.',
        link: { href: `${DOCS}/decouvrir/`, label: 'Découvrir Hirzla dans la documentation' },
      },
      {
        id: 'hirzla-est-il-gratuit',
        q: 'Hirzla est-il gratuit ?',
        a: 'Oui. Hirzla est gratuit pour tout le monde, particuliers, entreprises et administrations, sans abonnement, sans compte et sans version payante.',
        detail: 'Le serveur <code>hirzlad</code>, l’extension et la ligne de commande sont gratuits eux aussi. Il n’existe pas d’édition « entreprise » avec des fonctions réservées.',
        link: { href: '/licence/', label: 'Licence et conditions d’utilisation' },
      },
      {
        id: 'hirzla-est-il-open-source',
        q: 'Hirzla est-il open source ?',
        a: 'Oui. Tout le code de Hirzla, application, noyau, serveur, extension et ligne de commande, est publié sur GitHub sous licence libre AGPL-3.0-or-later.',
        detail: `Les spécifications du format du coffre, du protocole de synchronisation et de la cryptographie sont publiées dans le même dépôt, avec le <a href="${GH}/blob/main/docs/modele-de-menace.md">modèle de menace</a> et les décisions d’architecture.`,
        link: { href: '/gestionnaire-de-mots-de-passe-open-source/', label: 'Un gestionnaire de mots de passe open source' },
      },
      {
        id: 'systemes-pris-en-charge',
        q: 'Sur quels systèmes Hirzla fonctionne-t-il ?',
        a: 'L’application fonctionne sous Windows 10 et 11 (x64), macOS 11 et suivants sur Mac à puce Apple, et Linux x86-64 avec des paquets deb et rpm. Le serveur hirzlad fonctionne sous Linux x86-64.',
        detail: 'L’extension fonctionne avec Firefox 128 et suivants et avec les navigateurs Chromium : Chrome, Edge, Brave. La ligne de commande <code>hirzla</code> est fournie pour les trois systèmes. La page de chaque version liste les fichiers réellement publiés.',
        link: { href: '/telecharger/', label: 'Télécharger Hirzla' },
      },
      {
        id: 'mac-intel',
        q: 'Hirzla fonctionne-t-il sur un Mac à processeur Intel ?',
        a: 'Non. Le seul installeur macOS publié, Hirzla_<version>_aarch64.pkg, vise les Mac à puce Apple (M1 et suivants).',
        detail: 'L’installation passe par ce paquet ou par Homebrew : <code>brew tap hirzla/hirzla</code>, <code>brew trust hirzla/hirzla</code>, puis <code>brew install --cask hirzla</code>.',
        link: { href: `${DOCS}/installer/macos/`, label: 'Installer Hirzla sur macOS' },
      },
      {
        id: 'applications-mobiles',
        q: 'Existe-t-il une application Android ou iPhone ?',
        a: 'Pas encore. Les applications Android et iOS sont en développement et ne sont pas encore publiées : aucun fichier ni aucune fiche de boutique n’est disponible.',
        detail: 'Hirzla ne propose pas non plus d’interface web. Aujourd’hui, il s’utilise sur ordinateur, avec l’application, l’extension de navigateur ou la ligne de commande.',
        link: { href: '/comparatif/', label: 'Comparatif avec les autres gestionnaires' },
      },
      {
        id: 'faut-il-internet',
        q: 'Hirzla a-t-il besoin d’Internet ?',
        a: 'Non. Hirzla s’installe, s’utilise et se met à jour sur un poste sans réseau, et n’ouvre aucune connexion que vous n’avez pas configurée.',
        detail: 'Le mode Serveur ne se connecte qu’au serveur de votre organisation. L’application de bureau peut rechercher les nouvelles versions, mais cette fonction est désactivée par défaut : rien ne part tant que vous, ou votre organisation, ne l’activez pas.',
        link: { href: '/hors-ligne/', label: 'Un gestionnaire de mots de passe hors ligne' },
      },
      {
        id: 'faut-il-un-compte',
        q: 'Faut-il créer un compte ?',
        a: 'Non. En mode Self, il n’existe ni compte ni serveur : votre coffre est un fichier chiffré sur votre poste.',
        detail: 'En mode Serveur, c’est l’administrateur de votre organisation qui inscrit votre compte sur le serveur de l’organisation. Aucun compte n’est jamais créé chez l’éditeur de Hirzla.',
        link: { href: `${DOCS}/decouvrir/modes/`, label: 'Les modes Self et Serveur' },
      },
      {
        id: 'difference-keepass',
        q: 'Quelle différence avec KeePass ou KeePassXC ?',
        a: 'Comme KeePass, Hirzla est libre, gratuit et garde un coffre local utilisable hors ligne. Il y ajoute une cryptographie hybride post-quantique, un noyau isolé qui garde seul les clés, et un mode Serveur pour partager des casiers avec des rôles et un journal d’audit.',
        detail: 'Hirzla importe directement les bases KeePass et KeePassXC au format KDBX 3.1 et 4. KeePass a pour lui son ancienneté, ses nombreux greffons et ses portages mobiles.',
        link: { href: '/alternative-keepass/', label: 'Hirzla, alternative à KeePass' },
      },
      {
        id: 'difference-bitwarden',
        q: 'Quelle différence avec Bitwarden ou Vaultwarden ?',
        a: 'Comme Bitwarden, Hirzla propose un serveur auto-hébergeable et le partage en équipe. Hirzla fonctionne aussi sans aucun serveur, chiffre de bout en bout en hybride post-quantique, et porte les droits par des clés : le serveur ne peut pas accorder un accès.',
        detail: 'Bitwarden a pour lui des applications mobiles publiées, une interface web, des extensions sur les boutiques et des audits externes publiés, que Hirzla n’a pas à ce jour.',
        link: { href: '/comparatif/', label: 'Comparatif détaillé' },
      },
      {
        id: 'importer-depuis-un-autre-gestionnaire',
        q: 'Puis-je importer mes mots de passe depuis un autre gestionnaire ?',
        a: 'Oui. Hirzla importe directement une base KeePass ou KeePassXC au format KDBX 3.1 ou 4, et les exports CSV de KeePass, KeePassXC, Bitwarden, Firefox et Chrome.',
        detail: 'La base KDBX est déchiffrée dans le noyau, sans fichier intermédiaire. Un export CSV, lui, laisse un fichier en clair sur le disque : supprimez-le après l’import.',
        link: { href: '/guides/migrer-vers-hirzla/', label: 'Guide : migrer vers Hirzla' },
      },
      {
        id: 'totp-et-cles-d-acces',
        q: 'Hirzla gère-t-il les codes TOTP et les clés d’accès (passkeys) ?',
        a: 'Oui. Hirzla génère les codes de double authentification TOTP, et son extension crée et utilise des clés d’accès WebAuthn dont la clé privée ne quitte jamais le noyau.',
        detail: 'Le mode « Clés d’accès » de l’extension est désactivé par défaut ; une fois activé, chaque création ou connexion se confirme dans une fenêtre de Hirzla. Les TOTP importés de KeePass sont repris.',
        link: { href: '/guides/totp-et-passkeys/', label: 'Guide : TOTP et passkeys' },
      },
    ],
  },
  {
    id: 'securite',
    theme: 'Sécurité',
    items: [
      {
        id: 'mot-de-passe-maitre-oublie',
        q: 'Que se passe-t-il si j’oublie mon mot de passe maître ?',
        a: 'Personne ne peut le réinitialiser, car il n’est stocké nulle part. Vous rouvrez votre coffre avec votre kit de recouvrement si vous en avez créé un ; sans mot de passe maître ni kit, le coffre est définitivement illisible.',
        detail: 'Le kit de recouvrement découpe une clé de secours en parts (partage de secret de Shamir) : vous choisissez combien de parts suffisent, par exemple trois sur cinq, et vous les confiez à des personnes de confiance. Une clé FIDO2 ou Windows Hello ajoutée ouvre aussi le coffre, mais ne remplace pas le kit.',
        link: { href: `${DOCS}/utiliser/recouvrement/`, label: 'Sauvegarde et recouvrement' },
      },
      {
        id: 'certifie-anssi',
        q: 'Hirzla est-il certifié par l’ANSSI ?',
        a: 'Non. Hirzla est conçu selon les recommandations de l’ANSSI. Ni certifié ni qualifié à ce jour.',
        detail: 'Un dossier d’évaluation CSPN est en préparation : c’est un objectif, pas un résultat. Hirzla ne revendique la conformité à aucun référentiel.',
        link: { href: '/securite/', label: 'La sécurité de Hirzla' },
      },
      {
        id: 'audite',
        q: 'Hirzla a-t-il été audité ?',
        a: 'Pas encore par un tiers indépendant. Le code, les spécifications et le modèle de menace sont publics pour permettre la relecture.',
        detail: 'Les primitives sont vérifiées avec les vecteurs de test officiels (NIST ACVP et CAVP, Wycheproof, RFC 9106), par des tests croisés avec RustCrypto et par dix-sept cibles de fuzzing.',
        link: { href: '/securite/', label: 'Ce qui est vérifié, et comment' },
      },
      {
        id: 'cryptographie-maison',
        q: 'Hirzla utilise-t-il sa propre cryptographie ?',
        a: 'Non. Hirzla n’implémente aucun algorithme cryptographique lui-même : il assemble les primitives de bibliothèques reconnues, AWS-LC (par aws-lc-rs) et RustCrypto.',
        detail: 'Argon2id vient de la bibliothèque RustCrypto <code>argon2</code> et le partage de Shamir de <code>vsss-rs</code>. Le détail est dans <a href="https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md">docs/crypto.md</a>.',
        link: { href: '/post-quantique/', label: 'La cryptographie de Hirzla' },
      },
      {
        id: 'windows-hello-touch-id-fido2',
        q: 'Puis-je ouvrir Hirzla avec Windows Hello, Touch ID ou une clé FIDO2 ?',
        a: 'Oui, depuis la version 1.1.0. Une clé de sécurité FIDO2 compatible hmac-secret s’ajoute directement ; Windows Hello et Touch ID sont désactivés par défaut et s’autorisent après un avertissement.',
        detail: 'Windows Hello et Touch ID reposent sur une cryptographie classique : un attaquant qui disposerait plus tard d’un ordinateur quantique pourrait ouvrir une copie du coffre prise aujourd’hui. Les clés FIDO2 n’ont pas ce risque. Le mot de passe maître reste toujours valable.',
        link: { href: `${DOCS}/utiliser/deverrouillage/`, label: 'Ouvrir avec Windows Hello, Touch ID ou une clé de sécurité' },
      },
      {
        id: 'extension-navigateur-sure',
        q: 'L’extension de navigateur peut-elle remplir mes mots de passe sur un faux site ?',
        a: 'Non. L’extension ne remplit un identifiant que sur l’origine exacte enregistrée avec lui, en https, et seulement quand vous le demandez.',
        detail: 'C’est le noyau, pas l’extension, qui compare l’origine : un domaine voisin ou une adresse en <code>http</code> ne reçoit rien. Le remplissage se déclenche par un clic sur l’icône ou par <code>Alt+Maj+H</code>. L’extension ne stocke aucun secret et n’ouvre jamais le coffre.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Installer l’extension de navigateur' },
      },
      {
        id: 'ou-sont-les-cles',
        q: 'Où sont gardées les clés de chiffrement ?',
        a: 'Seulement dans le noyau hirzla-core, un processus séparé de l’interface. L’application, l’extension et la ligne de commande ne reçoivent que le secret demandé, par un canal local authentifié.',
        detail: 'Le noyau vérifie la signature de chaque client avant de lui répondre, et chaque client vérifie le noyau. Le coffre se verrouille après inactivité, à la mise en veille et au verrouillage de session ; le presse-papiers est effacé après une copie.',
        link: { href: `${DOCS}/decouvrir/fonctionnement/`, label: 'Comment fonctionne Hirzla' },
      },
      {
        id: 'signaler-une-vulnerabilite',
        q: 'Comment signaler une vulnérabilité ?',
        a: 'Par le signalement privé de GitHub, jamais par un ticket public. Indiquez la version, le système, les étapes de reproduction et l’impact estimé.',
        detail: 'L’accusé de réception est envoyé sous 3 jours ouvrés. Seule la dernière version publiée reçoit des correctifs de sécurité : vérifiez le problème sur celle-ci avant de le signaler.',
        link: { href: '/securite/signaler/', label: 'Signaler une vulnérabilité' },
      },
    ],
  },
  {
    id: 'post-quantique',
    theme: 'Post-quantique',
    items: [
      {
        id: 'qu-est-ce-que-le-post-quantique',
        q: 'Que signifie « post-quantique » pour un gestionnaire de mots de passe ?',
        a: 'Cela signifie que le chiffrement est conçu pour résister aussi à un futur ordinateur quantique, qui casserait les algorithmes à clé publique utilisés aujourd’hui (RSA, courbes elliptiques).',
        detail: 'Hirzla combine des algorithmes classiques et des algorithmes post-quantiques normalisés par le NIST en 2024 : ML-KEM (FIPS 203) pour établir les clés et ML-DSA (FIPS 204) pour signer.',
        link: { href: '/post-quantique/', label: 'Le chiffrement post-quantique de Hirzla' },
      },
      {
        id: 'enregistrer-maintenant-dechiffrer-plus-tard',
        q: 'Qu’est-ce que « enregistrer maintenant, déchiffrer plus tard » ?',
        a: 'C’est l’attaque qui consiste à copier aujourd’hui des données chiffrées pour les déchiffrer le jour où un ordinateur quantique en sera capable. Un mot de passe ou un secret d’infrastructure peut garder sa valeur des années : il doit être protégé dès maintenant.',
        detail: 'En anglais, on parle de <em>harvest now, decrypt later</em>. C’est la menace principale que vise la cryptographie hybride de Hirzla, sur le coffre, les sauvegardes et le partage.',
        link: { href: '/guides/ordinateur-quantique-et-mots-de-passe/', label: 'Guide : ordinateur quantique et mots de passe' },
      },
      {
        id: 'pourquoi-hybride',
        q: 'Pourquoi un chiffrement « hybride » ?',
        a: 'Parce qu’il faut casser les deux algorithmes pour atteindre vos secrets. Si l’algorithme post-quantique, plus récent, révélait une faiblesse, l’algorithme classique protégerait encore ; si un ordinateur quantique cassait le classique, le post-quantique tiendrait.',
        detail: 'Les deux secrets établis sont combinés par HKDF-SHA-512, et une signature n’est valide que si les deux signatures vérifient. C’est l’approche que recommande l’ANSSI pour la transition post-quantique.',
        link: { href: `${DOCS}/decouvrir/post-quantique/`, label: 'Ce que veut dire hybride' },
      },
      {
        id: 'quels-algorithmes',
        q: 'Quels algorithmes Hirzla utilise-t-il ?',
        a: 'ECDH P-384 combiné à ML-KEM-1024 pour établir les clés, ECDSA P-384 combiné à ML-DSA-87 pour signer, AES-256-GCM pour chiffrer chaque secret et Argon2id pour le mot de passe maître.',
        detail: 'S’y ajoutent AES-256-KW avec remplissage (RFC 5649) pour envelopper les clés, HKDF-SHA-512 (RFC 5869) pour dériver, SHA-384 et SHA-512, et SHA3-256 pour le journal d’audit. Chaque objet porte l’identifiant de sa suite (<code>SuiteId</code>), ce qui permet de changer d’algorithmes plus tard.',
        link: { href: '/post-quantique/', label: 'Tableau complet des algorithmes' },
      },
      {
        id: 'aes-256-quantique',
        q: 'AES-256 résiste-t-il à un ordinateur quantique ?',
        a: 'Oui, dans l’état des connaissances. L’algorithme de Grover réduit de moitié la sécurité d’une clé symétrique face à une recherche quantique, ce qui laisse environ 128 bits pour une clé de 256 bits.',
        detail: 'C’est pourquoi Hirzla utilise des clés symétriques de 256 bits partout. Ce sont les algorithmes à clé publique, qui servent à partager et à signer, qui doivent être remplacés ou doublés par des algorithmes post-quantiques.',
        link: { href: '/glossaire/#aes-256-gcm', label: 'AES-256-GCM dans le glossaire' },
      },
      {
        id: 'tout-est-il-post-quantique',
        q: 'Tout est-il post-quantique dans Hirzla ?',
        a: 'Non, et c’est déclaré : les codes TOTP, les clés d’accès (passkeys) et l’agent SSH utilisent les algorithmes classiques imposés par les sites et les serveurs concernés. Ils ne protègent aucune donnée de Hirzla.',
        detail: 'Le déverrouillage par Windows Hello ou Touch ID est classique lui aussi, d’où sa désactivation par défaut. La connexion TLS au serveur utilise un groupe hybride (<code>SecP384r1MLKEM1024</code> ou <code>X25519MLKEM768</code>) ; le contenu, lui, est déjà chiffré de bout en bout en ML-KEM-1024 hybride.',
        link: { href: `${GH}/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md`, label: 'Décision sur les mécanismes imposés par des tiers' },
      },
    ],
  },
  {
    id: 'serveur',
    theme: 'Mode Serveur',
    items: [
      {
        id: 'partage-en-equipe',
        q: 'Comment partager des mots de passe en équipe avec Hirzla ?',
        a: 'Votre organisation installe un serveur hirzlad, chaque personne y rattache son coffre, puis le propriétaire d’un casier y ajoute des membres avec un rôle.',
        detail: 'Donner accès, c’est chiffrer la clé du casier pour la personne : un droit est une clé, pas une ligne dans une base de données. Retirer un membre fait tourner la clé du casier.',
        link: { href: '/entreprise/', label: 'Hirzla en entreprise' },
      },
      {
        id: 'roles',
        q: 'Quels rôles peut-on donner dans un casier partagé ?',
        a: 'Cinq rôles : propriétaire (lire, écrire, partager, gérer les rôles), gestionnaire (lire, écrire, partager), éditeur (lire, écrire), lecteur (lire) et auditeur (voir le journal, sans aucune valeur de secret).',
        detail: 'Seul un propriétaire plus ancien peut retirer un propriétaire ; retirer un propriétaire plus ancien exige un <strong>quorum</strong> de propriétaires, deux par défaut.',
        link: { href: `${DOCS}/utiliser/partager/`, label: 'Partager un casier' },
      },
      {
        id: 'serveur-lit-mes-mots-de-passe',
        q: 'Le serveur peut-il lire mes mots de passe ?',
        a: 'Non. Le serveur hirzlad reçoit des blocs déjà chiffrés sur les postes et ne détient aucune clé capable de les ouvrir : c’est un serveur aveugle.',
        detail: 'Un administrateur du serveur, ou un attaquant qui le compromet, ne peut ni lire un secret ni s’attribuer un accès à un casier. Le serveur connaît en revanche des métadonnées : identifiants, tailles bourrées, heures de connexion et enchaînement des opérations, mais aucun contenu ni aucun nom de casier.',
        link: { href: '/serveur/', label: 'Le serveur aveugle hirzlad' },
      },
      {
        id: 'administrateur-acces-casiers',
        q: 'L’administrateur du serveur a-t-il accès aux casiers ?',
        a: 'Non. L’administrateur gère les comptes et l’exploitation du serveur, mais n’a accès à aucun casier, et le serveur ne peut pas s’accorder un droit.',
        detail: 'Un registre de transparence des clés, en ajout seul, détecte une substitution de clé publique, des vues divergentes ou un retour à une ancienne sauvegarde. Chaque membre est alerté si un appareil inconnu est inscrit à son nom.',
        link: { href: `${DOCS}/administrer/comptes/`, label: 'Gérer les comptes' },
      },
      {
        id: 'serveur-en-panne',
        q: 'Que se passe-t-il si le serveur tombe en panne ?',
        a: 'Personne n’est bloqué. Chaque poste garde une copie complète et chiffrée de ses casiers et continue à lire et à écrire ; les modifications se fusionnent automatiquement au retour du serveur.',
        detail: 'La fusion est déterministe : il n’y a pas de conflit à résoudre à la main.',
        link: { href: `${DOCS}/administrer/exploitation/`, label: 'Exploiter le serveur' },
      },
      {
        id: 'appareil-perdu',
        q: 'Comment révoquer un appareil perdu ou volé ?',
        a: 'Depuis votre appareil de certification, dans la liste « Vos appareils » : la révocation retire l’appareil de tous ses casiers et fait tourner leurs clés.',
        detail: 'Depuis la version 2.1.0, l’appareil révoqué efface ses casiers partagés à sa prochaine connexion. C’est une mesure coopérative : un appareil resté hors ligne ne l’applique pas, et la révocation ne retire pas ce qui a déjà été lu. L’application liste les secrets à changer.',
        link: { href: `${DOCS}/utiliser/rejoindre-un-serveur/`, label: 'Rejoindre un serveur et gérer ses appareils' },
      },
      {
        id: 'journal-d-audit',
        q: 'Que contient le journal d’audit ?',
        a: 'Des événements chaînés par SHA3-256 et signés, qui ne contiennent que des identifiants, des empreintes de clés, des adresses IP, des codes et des compteurs. Aucune valeur de secret, aucun titre, aucune note, aucune adresse de site ni aucun nom d’utilisateur.',
        detail: 'Supprimer, insérer, modifier ou tronquer une entrée est détecté. Le journal s’exporte au format CEF par syslog sur TLS vers votre SIEM, et se vérifie hors ligne avec <code>hirzla-audit-verify</code>.',
        link: { href: `${GH}/blob/main/docs/evenements.md`, label: 'Spécification du journal d’audit' },
      },
      {
        id: 'reseau-isole',
        q: 'Hirzla convient-il à un réseau isolé ?',
        a: 'Oui, c’est un objectif de conception. Hirzla ne fait aucun appel réseau non configuré, le serveur hirzlad s’héberge sur site et n’ouvre aucune connexion sortante, et le produit sait appliquer une mise à jour hors ligne, par paquet signé.',
        detail: 'Le paquet de mise à jour <code>.hirzla-maj</code> est signé par la clé hybride de l’éditeur et vérifié avant d’être appliqué. Ces paquets ne sont pas publiés automatiquement avec chaque version : la mise à jour se fait aussi en installant le nouveau paquet deb, rpm, MSI ou pkg, sans réseau.',
        link: { href: '/hors-ligne/', label: 'Hirzla hors ligne et en réseau isolé' },
      },
      {
        id: 'prerequis-serveur',
        q: 'De quoi a-t-on besoin pour installer le serveur ?',
        a: 'D’une machine Linux x86-64 joignable par adresse IP (port 7443 par défaut), de certificats TLS de votre autorité, et de dépositaires pour les parts du sceau du serveur.',
        detail: 'L’administration passe par un port séparé, protégé par certificat client. Au démarrage, un quorum de dépositaires (par exemple trois) descelle le serveur. Aucun accès sortant n’est nécessaire.',
        link: { href: `${DOCS}/administrer/`, label: 'Installer et administrer le serveur' },
      },
    ],
  },
  {
    id: 'installation',
    theme: 'Installation',
    items: [
      {
        id: 'avertissement-smartscreen',
        q: 'Pourquoi Windows ou macOS affichent-ils un avertissement à l’installation ?',
        a: 'Parce que les installeurs ne portent pas encore de signature Authenticode ni Apple. Windows SmartScreen et macOS Gatekeeper avertissent donc à la première installation.',
        detail: 'Une signature Authenticode gratuite par la SignPath Foundation est prévue. En attendant, vérifiez le fichier téléchargé avant de l’ouvrir.',
        link: { href: '/code-signing-policy/', label: 'Politique de signature du code' },
      },
      {
        id: 'verifier-le-telechargement',
        q: 'Comment vérifier un fichier téléchargé ?',
        a: 'Comparez son empreinte SHA-256 avec le fichier SHA256SUMS de la version, puis vérifiez son attestation de provenance avec gh attestation verify.',
        detail: 'Commande : <code>gh attestation verify FICHIER --repo Phdhebde/Hirzla</code>. Une fois installé, le noyau vérifie lui-même le manifeste signé des exécutables et refuse de démarrer s’il ne correspond pas.',
        link: { href: `${DOCS}/installer/`, label: 'Télécharger et vérifier' },
      },
      {
        id: 'mises-a-jour',
        q: 'Comment mettre Hirzla à jour ?',
        a: 'En installant la nouvelle version par-dessus l’ancienne, hors ligne avec le paquet de mise à jour signé, ou depuis l’application si vous activez la recherche des nouvelles versions, désactivée par défaut.',
        detail: 'Vos coffres sont conservés. L’application ne lance un installeur qu’après avoir vérifié l’avis de version signé par la clé d’éditeur et l’empreinte SHA-384 du fichier téléchargé. Seule la dernière version publiée reçoit des correctifs de sécurité.',
        link: { href: `${DOCS}/installer/mise-a-jour/`, label: 'Mettre à jour Hirzla' },
      },
      {
        id: 'extension-boutiques',
        q: 'Pourquoi l’extension n’est-elle pas sur les boutiques des navigateurs ?',
        a: 'Elle n’y est pas publiée à ce jour : l’extension s’installe à la main depuis le fichier de la version, puis on déclare l’hôte natif qui la relie au noyau.',
        detail: 'Le fichier <code>hirzla-extension-&lt;version&gt;.zip</code> est publié avec chaque version. La marche à suivre couvre Firefox, Chrome, Chromium, Edge et Brave.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Installer l’extension de navigateur' },
      },
    ],
  },
  {
    id: 'vie-privee',
    theme: 'Vie privée',
    items: [
      {
        id: 'ou-sont-stockees-mes-donnees',
        q: 'Où sont stockées mes données ?',
        a: 'Sur votre poste, dans un fichier de coffre chiffré. En mode Serveur, une copie chiffrée des casiers partagés est aussi conservée sur le serveur de votre organisation.',
        detail: 'Aucune donnée n’est envoyée à l’éditeur de Hirzla ni à un tiers. Un poste peut porter jusqu’à 16 coffres, chacun ouvert par son propre noyau.',
        link: { href: `${DOCS}/utiliser/plusieurs-coffres/`, label: 'Plusieurs coffres sur un poste' },
      },
      {
        id: 'telemetrie',
        q: 'Hirzla envoie-t-il de la télémétrie ?',
        a: 'Non. Hirzla n’envoie aucune télémétrie, aucune statistique d’usage et aucun rapport de plantage, et n’ouvre aucune connexion que vous n’avez pas configurée.',
        link: { href: '/confidentialite/', label: 'Confidentialité' },
      },
      {
        id: 'editeur-acces-donnees',
        q: 'L’éditeur de Hirzla peut-il accéder à mes mots de passe ?',
        a: 'Non. L’éditeur n’exploite aucun service en ligne : il ne reçoit ni vos coffres, ni vos clés, ni aucune information sur votre usage.',
        detail: 'En mode Serveur, le serveur appartient à votre organisation et reste aveugle : il ne détient aucune clé capable d’ouvrir un secret.',
        link: { href: '/securite/', label: 'La sécurité de Hirzla' },
      },
      {
        id: 'le-site-me-suit-il',
        q: 'Le site hirzla.fr me suit-il ?',
        a: 'Non. Ce site ne dépose aucun cookie et ne charge aucune ressource tierce : ni police, ni image, ni script venant d’un autre domaine.',
        link: { href: '/confidentialite/', label: 'Politique de confidentialité du site' },
      },
    ],
  },
  {
    id: 'licence',
    theme: 'Licence et prix',
    items: [
      {
        id: 'agpl-pour-une-entreprise',
        q: 'Que signifie la licence AGPL pour une entreprise ?',
        a: 'Vous pouvez utiliser, étudier, modifier et redistribuer Hirzla gratuitement, y compris à titre professionnel. En échange, si vous distribuez Hirzla, ou si des utilisateurs se servent par le réseau d’une version que vous avez modifiée, vous leur proposez le code source correspondant.',
        detail: 'C’est l’article 13 de l’AGPL qui la distingue de la GPL. Ce résumé n’est pas un avis juridique ; le texte qui fait foi est <a href="https://github.com/Phdhebde/Hirzla/blob/main/LICENSE">LICENSE</a>.',
        link: { href: '/licence/', label: 'La licence de Hirzla expliquée' },
      },
      {
        id: 'deployer-en-interne',
        q: 'Puis-je déployer Hirzla dans mon organisation sans formalité ?',
        a: 'Oui, avec la version officielle non modifiée : l’utiliser en interne, serveur hirzlad compris, ne demande aucune formalité. Vos fichiers de configuration, rôles et politiques ne sont pas des modifications du programme.',
        detail: 'Si vous modifiez le programme et que vos salariés l’utilisent par le réseau, proposez-leur le code source de votre version : un dépôt interne suffit. Si vous proposez une version modifiée à des tiers, publiez-en le code source sous AGPL.',
        link: { href: `${GH}/blob/main/LICENSING.md`, label: 'LICENSING.md : déployer hirzlad dans votre organisation' },
      },
      {
        id: 'licence-commerciale',
        q: 'Existe-t-il une licence commerciale ou une offre payante ?',
        a: 'Non. Depuis le 2026-12-12, Hirzla est distribué sous la seule licence AGPL-3.0-or-later, la même pour tous, gratuitement ; l’ancienne option de licence particulière est retirée.',
        detail: 'Cette décision est expliquée dans l’<a href="https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md">ADR 0095</a>. Elle rend aussi le projet admissible à la signature gratuite des installeurs Windows par la SignPath Foundation.',
        link: { href: '/licence/', label: 'Licence et prix' },
      },
      {
        id: 'contribuer',
        q: 'Comment contribuer à Hirzla ?',
        a: 'Par une demande de fusion sur GitHub, après avoir signé l’accord de contribution (CLA) proposé par CLA Assistant et ajouté une ligne Signed-off-by à chaque commit.',
        detail: 'Vous restez titulaire de vos droits d’auteur : vous accordez une licence, vous ne cédez rien. Si vous contribuez pour un employeur, assurez-vous qu’il vous y autorise.',
        link: { href: `${GH}/blob/main/CONTRIBUTING.md`, label: 'Guide de contribution' },
      },
      {
        id: 'nom-et-logo',
        q: 'Puis-je redistribuer Hirzla sous son nom ?',
        a: 'Vous pouvez redistribuer Hirzla non modifié avec ses mentions de licence. Une version dérivée distribuée par un tiers porte un autre nom, sauf accord de l’éditeur.',
        detail: 'La licence ne concède aucun droit sur le nom « Hirzla », son logo ni sa charte graphique, comme l’AGPL le permet (article 7 e).',
        link: { href: '/licence/', label: 'Licence et marque' },
      },
    ],
  },
];
