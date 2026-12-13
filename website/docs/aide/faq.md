---
title: Questions fréquentes
description: "Questions fréquentes sur Hirzla, gestionnaire de mots de passe open source : prix, licence, hors ligne, KeePass, passkeys, TOTP, serveur, certification."
---

# Questions fréquentes

Réponses courtes aux questions les plus posées sur Hirzla, version 2.3.0. Chaque réponse renvoie
à la page qui détaille le sujet.

## Généralités

### Qu'est-ce que Hirzla ?

Hirzla est un coffre-fort de mots de passe libre et gratuit pour Windows, macOS et Linux. Il
chiffre vos mots de passe, notes, clés SSH, codes TOTP et clés d'accès sur votre poste, avec une
cryptographie hybride classique et post-quantique. Il fonctionne seul sur un poste (mode Self), ou
relié à un serveur `hirzlad` que vous hébergez et qui ne peut lire aucun secret (mode Serveur).
Voir [Présentation](../decouvrir/index.md).

### Hirzla est-il gratuit ?

Oui. Hirzla est gratuit, sans abonnement, sans compte et sans version payante, pour les
particuliers comme pour les entreprises et les administrations. Il n'existe plus d'offre de
licence commerciale depuis décembre 2026.

### Hirzla est-il open source ?

Oui. Tout le code (application, noyau, ligne de commande, extension, serveur) est publié sur
[GitHub](https://github.com/Phdhebde/Hirzla) sous licence AGPL-3.0-or-later, avec les
spécifications du format du coffre et du protocole de synchronisation. Voir
[Licence](licence.md).

### Sur quels systèmes Hirzla fonctionne-t-il ?

Windows 10 et 11 en x64, macOS 11 et suivants sur puce Apple (pas sur les Mac Intel), et Linux
x86-64 avec les paquets deb et rpm, ou une archive pour la ligne de commande. L'extension
fonctionne avec Firefox 128 et plus et les navigateurs Chromium 121 et plus (Chrome, Edge,
Brave). Le serveur `hirzlad` fonctionne sous Linux x86-64. Voir
[Systèmes pris en charge](../decouvrir/plateformes.md).

### Existe-t-il une application pour téléphone ?

Pas dans les versions publiées. Des applications Android et iOS existent dans le dépôt, en
développement : elles ne sont ni sur l'App Store ni sur Google Play, et ne s'installent que par
une procédure de développeur. Voir [Hirzla sur un téléphone](../installer/telephones.md).

### Hirzla a-t-il besoin d'Internet ?

Non. Hirzla s'installe et s'utilise sans réseau ; il n'envoie aucune télémétrie. En mode
Serveur, le noyau se connecte uniquement au serveur que vous avez rattaché. L'application de
bureau peut rechercher les nouvelles versions, mais cette fonction est désactivée par défaut :
rien ne part tant que vous, ou votre organisation, ne l'activez pas
([Mettre à jour Hirzla](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree)). Voir [Déployer en réseau isolé](../guides/reseau-isole.md).

### Faut-il créer un compte ?

Non. En mode Self, il n'y a ni compte ni serveur : votre coffre est un fichier sur votre poste.
En mode Serveur, l'administrateur de votre organisation crée votre compte sur son propre serveur,
à partir de votre clé publique.

## Utilisation

### Comment importer mes mots de passe depuis KeePass ?

Dans l'application, ouvrez Réglages › Données › **Importer depuis KeePass (KDBX)…** et choisissez
votre base. Les bases KDBX 3.1 et 4 sont acceptées, avec mot de passe, fichier clé ou les deux ;
les groupes deviennent des dossiers et les pièces jointes sont gardées. Voir
[Passer de KeePass à Hirzla](../guides/quitter-keepass.md).

### Comment importer depuis Chrome, Firefox, Bitwarden ou 1Password ?

Exportez vos identifiants au format CSV, puis utilisez Réglages › Données ›
**Importer un fichier CSV…**. Hirzla reconnaît les colonnes par leur en-tête (titre, identifiant,
mot de passe, adresse, notes, groupe). Les codes TOTP d'un CSV ne sont pas importés. Supprimez le
fichier CSV ensuite : il contient vos mots de passe en clair. Voir
[Importer par CSV](../guides/migrer-csv.md).

### Hirzla remplit-il les mots de passe dans le navigateur ?

Oui, avec l'extension, sur un clic de votre part et uniquement sur un site en https dont
l'adresse correspond exactement à celle enregistrée avec le secret. Il ne remplit jamais
automatiquement, ni dans un cadre intégré à la page. L'extension s'installe à la main, car elle
n'est publiée sur aucune boutique. Voir [Remplir et enregistrer dans le navigateur](../utiliser/navigateur.md).

### Hirzla gère-t-il les codes de double authentification (TOTP) ?

Oui, depuis la version 1.1.0. Le noyau calcule les codes TOTP, seuls ou rattachés à un mot de
passe, à partir d'un lien `otpauth://` ou d'une clé. L'extension ne remplit pas encore les codes
dans les pages. Voir [Codes TOTP](../utiliser/totp.md).

### Hirzla gère-t-il les clés d'accès (passkeys) ?

Oui, depuis la version 1.2.0, par l'extension de navigateur. La fonction est désactivée par
défaut : vous l'activez dans l'extension. Une clé d'accès gardée dans le coffre est moins
protégée qu'une clé de sécurité matérielle, ce que Hirzla rappelle à sa création. Voir
[Clés d'accès](../utiliser/cles-d-acces.md).

### Puis-je ouvrir mon coffre avec Windows Hello, Touch ID ou une clé FIDO2 ?

Oui, depuis la version 1.1.0, dans Réglages › Sécurité › Déverrouillage. Une clé FIDO2 doit gérer
l'extension `hmac-secret`. Windows Hello et Touch ID sont désactivés par défaut, car ils reposent
sur des algorithmes classiques : vous les autorisez après un avertissement. Le mot de passe maître
reste toujours valable. Voir [Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

### Que se passe-t-il si j'oublie mon mot de passe maître ?

Personne ne peut le réinitialiser : il n'est stocké nulle part. Votre seul recours est le kit de
recouvrement, des parts de secours dont un nombre minimal rouvre le coffre et impose un nouveau
mot de passe. Sans kit, le coffre est perdu. Créez-le dès la création du coffre. Voir
[Kit de recouvrement](../utiliser/recouvrement.md).

### Comment choisir un bon mot de passe maître ?

Utilisez une phrase de passe d'au moins six mots tirés au hasard, par exemple avec le mode
**Phrase de passe** du générateur de Hirzla, et ne la réutilisez nulle part. L'application exige
au moins 12 caractères. Voir [Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md).

### Mes mots de passe sont-ils synchronisés entre mes appareils ?

Seulement les casiers partagés, en mode Serveur. Le casier personnel de chaque appareil n'est
jamais synchronisé : pour retrouver des secrets sur un autre poste, rangez-les dans un casier
partagé, ou transférez un export chiffré du casier. En mode Self, il n'y a pas de
synchronisation. Voir [Mode Self et mode Serveur](../decouvrir/modes.md).

### Puis-je avoir plusieurs coffres ?

Oui, depuis la version 2.1.0 : jusqu'à 16 coffres par appareil, chacun avec son mot de passe, son
serveur et ses règles. L'application les affiche en onglets ; créer, renommer ou retirer un coffre
se fait encore en ligne de commande. Voir [Plusieurs coffres](../utiliser/plusieurs-coffres.md).

### Comment sauvegarder mon coffre ?

Le coffre est un fichier chiffré (`coffre.hirzla`) : copiez-le régulièrement sur un support sûr,
de préférence après avoir quitté Hirzla. Une copie ne s'ouvre qu'avec votre mot de passe maître,
une clé FIDO2 inscrite ou le kit de recouvrement ; celle d'un coffre lié au poste ne s'ouvre que
sur ce poste, ou avec le kit. Pour remettre des secrets à quelqu'un, utilisez l'export chiffré d'un casier. Voir
[Kit de recouvrement et mot de passe maître](../utiliser/recouvrement.md).

## Sécurité

### Que signifie « post-quantique » pour un gestionnaire de mots de passe ?

Cela signifie que le chiffrement doit aussi résister à un futur ordinateur quantique, qui
casserait RSA et les courbes elliptiques. Un attaquant peut enregistrer aujourd'hui des données
chiffrées pour les déchiffrer plus tard. Hirzla combine un algorithme classique et un algorithme
normalisé par le NIST : ML-KEM-1024 et ML-DSA-87, avec P-384. Voir
[Pourquoi le post-quantique](../guides/post-quantique.md).

### Tout est-il post-quantique dans Hirzla ?

Non. Windows Hello, Touch ID, les clés d'accès et les codes TOTP utilisent des algorithmes
classiques imposés par des tiers, et le canal TLS vers le serveur utilise X25519 avec ML-KEM-768.
Vos secrets, eux, sont chiffrés de bout en bout en hybride avec ML-KEM-1024 pour le partage, et en
AES-256 au repos. Voir [Cryptographie post-quantique](../securite/cryptographie.md).

### Le serveur peut-il lire mes mots de passe ?

Non. `hirzlad` ne reçoit que des opérations chiffrées et signées sur les postes ; il ne détient
aucune clé de casier. Il voit en revanche des métadonnées : identifiants des casiers et des
membres, tailles, heures de connexion. Voir
[Serveur aveugle et transparence des clés](../securite/serveur-aveugle.md).

### Que protège Hirzla, et que ne protège-t-il pas ?

Il protège vos secrets contre le vol du fichier du coffre, un serveur compromis, le réseau et un
site d'hameçonnage. Il ne protège pas un poste déjà compromis : un logiciel malveillant actif
pendant que le coffre est ouvert lit ce que vous lisez. Sur un SSD, la suppression ne garantit pas
l'effacement physique. Voir [Modèle de menace et limites](../securite/modele-de-menace.md).

### Hirzla a-t-il été audité ?

Pas par un tiers indépendant. Le projet a mené des revues de sécurité internes, publiées dans le
dépôt, teste ses primitives contre les vecteurs officiels du NIST et fait du fuzzing. Ce n'est pas
un audit externe. Voir [Tests, revue et évaluation](../securite/evaluation.md).

### Comment vérifier qu'un fichier téléchargé est authentique ?

Comparez son empreinte avec le fichier `SHA256SUMS` de la version (`sha256sum -c`), et vérifiez sa
provenance avec `gh attestation verify`. Le manifeste des clients, signé par la clé d'éditeur
hybride, se vérifie avec l'outil `hirzla-signer`. Voir
[Vérifier un téléchargement](../securite/verifier.md).

### Pourquoi Windows ou macOS affichent-ils un avertissement à l'installation ?

Les installeurs ne sont pas signés par un certificat Authenticode ni par Apple : Windows SmartScreen
et macOS Gatekeeper avertissent donc. L'authenticité repose sur la clé d'éditeur de Hirzla, que le
noyau vérifie à chaque démarrage. Voir [Dépannage](depannage.md).

### Comment signaler une faille de sécurité ?

N'ouvrez pas de ticket public. Utilisez le
[signalement privé de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new), ou
écrivez à contact@hirzla.fr avec « Sécurité » dans l'objet. L'accusé de réception arrive sous
3 jours ouvrés. Voir [Signaler une vulnérabilité](../securite/signaler.md).

## Équipes et administrateurs

### Comment partager des mots de passe en équipe ?

Avec le mode Serveur : vous installez `hirzlad` sur votre infrastructure, chaque membre y rattache
son coffre, puis un propriétaire crée des casiers partagés et attribue des rôles (propriétaire,
gestionnaire, éditeur, lecteur, utilisateur sans divulgation, auditeur). Voir
[Casiers partagés et rôles](../equipe/casiers-partages.md).

### Hirzla peut-il être auto-hébergé ?

Oui, c'est le seul mode de serveur : il n'existe pas de service en ligne Hirzla. `hirzlad` est une
archive Linux x86-64, sans dépendance réseau, qui démarre scellé et attend un quorum de parts
remises à des dépositaires. Voir [Vue d'ensemble de l'administration](../administrer/index.md).

### Que se passe-t-il si un collaborateur part ou perd son ordinateur ?

Retirez le membre de ses casiers : la clé du casier tourne et les nouvelles versions lui sont
illisibles. Un appareil perdu se révoque depuis un autre appareil du même membre ; l'appareil
révoqué efface ses casiers partagés quand il se reconnecte. Ce qu'une personne a déjà lu reste
lisible pour elle : changez les secrets concernés. Voir [Vos appareils](../equipe/appareils.md).

### Le journal d'audit peut-il aller dans notre SIEM ?

Le journal de `hirzlad` est chaîné, signé et vérifiable hors ligne avec `hirzla-audit-verify`, qui
l'exporte en JSON, CEF ou syslog sur sa sortie standard. `hirzlad` n'envoie pas lui-même le
journal vers un SIEM : l'acheminement est à faire par vos outils. Voir
[Journal d'audit et SIEM](../administrer/audit.md).

### Le serveur est-il redondant ?

Non, pas encore : `hirzlad` fonctionne sur un seul nœud. La réplication sur trois nœuds est
décidée mais pas codée. Une panne du serveur n'arrête personne : chaque poste garde ses casiers et
reste utilisable, puis se synchronise au retour du serveur. Voir
[Sauvegarde et restauration](../administrer/sauvegarde.md).

## Licence et projet

### Puis-je utiliser Hirzla dans mon entreprise ?

Oui, gratuitement et sans formalité tant que vous ne modifiez pas le logiciel. Si vous modifiez
`hirzlad` et que des utilisateurs s'en servent par le réseau, l'AGPL vous demande de leur proposer
le code source de votre version. Voir [Licence](licence.md).

### Hirzla est-il certifié par l'ANSSI ?

Non. Hirzla est conçu selon les recommandations de l'ANSSI, mais il n'est ni certifié ni qualifié
à ce jour. Un dossier d'évaluation CSPN est en préparation ; l'évaluation est reportée. Voir
[Le projet](projet.md#evaluation-et-certification).

### Quelle différence avec KeePass ou Bitwarden ?

Comme KeePass, Hirzla garde un coffre chiffré local, sans compte. Comme Bitwarden, il permet le
partage chiffré de bout en bout en équipe ; Hirzla n'existe qu'en auto-hébergement, sans service
en ligne. Il s'en
distingue par le chiffrement hybride post-quantique, le noyau isolé qui seul détient les clés et
le registre de transparence des clés. En revanche, il n'a pas encore d'application mobile publiée.

### Comment contribuer ou contacter le projet ?

Le code est ouvert aux contributions sur GitHub, sous conditions (DCO et accord de contribution).
Pour toute autre question : contact@hirzla.fr. Voir [Contribuer](../contribuer/index.md) et
[Le projet](projet.md).
