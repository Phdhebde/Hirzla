---
title: "Choisir un gestionnaire de mots de passe"
h1: "Comment choisir un gestionnaire de mots de passe ?"
description: "Les critères qui comptent pour choisir un gestionnaire de mots de passe : code ouvert, local ou cloud, synchronisation, partage, audits, plateformes, prix."
answer: "Choisissez un gestionnaire de mots de passe d’après votre menace et vos usages : où sont stockés les secrets, qui détient les clés, sur quels appareils vous en avez besoin, si vous partagez avec d’autres, et si le code et les audits sont publics. Aucun outil ne gagne sur tous les critères ; le bon est celui dont les limites ne vous gênent pas."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 1
productLinks:
  - href: "/gestionnaire-de-mots-de-passe-open-source/"
    label: "Hirzla, gestionnaire de mots de passe open source"
  - href: "/comparatif/"
    label: "Comparatif des gestionnaires de mots de passe"
  - href: "/hors-ligne/"
    label: "Un coffre qui fonctionne hors ligne"
  - href: "/serveur/"
    label: "Le mode Serveur auto-hébergé"
related:
  - ou-stocker-ses-mots-de-passe
  - creer-un-mot-de-passe-maitre
  - partager-des-mots-de-passe-en-equipe
sources:
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "CNIL, Mots de passe : recommandations pour maîtriser sa sécurité (2022)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "Cybermalveillance.gouv.fr, Pourquoi et comment bien gérer ses mots de passe ?"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
---

## Pourquoi utiliser un gestionnaire de mots de passe ?

Un gestionnaire de mots de passe permet d’avoir un mot de passe long, aléatoire et différent pour chaque service sans avoir à les retenir. C’est la seule façon réaliste de ne jamais réutiliser un mot de passe, et la réutilisation est ce qui transforme la fuite d’un site en compromission de tous vos comptes.

L’ANSSI recommande explicitement d’« utiliser un coffre-fort de mots de passe » dans ses recommandations sur l’authentification. Cybermalveillance.gouv.fr le conseille aussi, plutôt que de noter ses mots de passe ou de les garder dans un fichier non protégé. Le NIST, dans sa publication SP 800-63B, demande aux sites d’accepter les gestionnaires de mots de passe et le collage.

La question n’est donc pas « faut-il un gestionnaire ? » mais « lequel, pour quel usage ? ».

## Commencer par votre modèle de menace

Le bon gestionnaire dépend de ce contre quoi vous voulez vous protéger. Avant de comparer des fonctions, répondez à quatre questions :

1. **Qui pourrait vouloir vos mots de passe ?** Un voleur opportuniste, un logiciel malveillant sur votre poste, un attaquant qui vise votre entreprise, un hébergeur qui serait compromis.
2. **Où devez-vous les utiliser ?** Un seul ordinateur, plusieurs ordinateurs, un téléphone, un poste sans accès à Internet.
3. **Avec qui les partagez-vous ?** Personne, votre famille, une équipe, des prestataires.
4. **Qu’est-ce qui serait le plus grave ?** Une fuite (quelqu’un lit vos secrets) ou une perte (vous ne pouvez plus y accéder).

Une personne seule sur un ordinateur n’a pas les mêmes besoins qu’une équipe d’exploitation qui partage des accès d’administration. Les critères qui suivent prennent un poids différent selon vos réponses.

## Local ou cloud : où sont vos secrets ?

C’est le premier critère, parce qu’il fixe qui détient une copie de vos données chiffrées. Il existe trois grandes architectures :

| Architecture | Où est la base chiffrée | Avantage | Point d’attention |
| --- | --- | --- | --- |
| Local | Un fichier sur votre poste | Aucun tiers ne détient de copie ; fonctionne sans réseau | Sauvegarde et synchronisation à votre charge |
| Service en ligne (cloud) | Chez l’éditeur, et en cache sur vos appareils | Synchronisation et accès partout, sans effort | Vous dépendez de l’éditeur et de son infrastructure |
| Auto-hébergé | Sur un serveur de votre organisation | Synchronisation et partage sans tiers extérieur | Un serveur à installer et à exploiter |

Dans les trois cas, un bon gestionnaire chiffre les secrets **sur l’appareil** avant tout envoi, avec une clé dérivée de votre mot de passe maître : c’est le [chiffrement de bout en bout](/glossaire/#chiffrement-de-bout-en-bout). Vérifiez-le dans la documentation technique, pas seulement dans la page d’accueil. Un service qui peut « réinitialiser » votre mot de passe maître et vous rendre vos données détient, d’une façon ou d’une autre, de quoi les déchiffrer.

## Synchronisation et appareils

La synchronisation est souvent le critère qui décide en pratique. Posez-vous trois questions :

- **Quelles plateformes ?** Windows, macOS, Linux, Android, iOS. Vérifiez les versions minimales et, pour macOS, les processeurs pris en charge.
- **Comment se fait la synchronisation ?** Par le service de l’éditeur, par votre propre serveur, ou par la copie d’un fichier (dossier synchronisé, clé USB).
- **Que se passe-t-il hors ligne ?** Un bon gestionnaire garde une copie locale utilisable sans réseau et fusionne les changements au retour.

## Extension de navigateur et remplissage

L’extension de navigateur évite de copier-coller les mots de passe, mais c’est aussi une surface d’attaque. Regardez comment elle décide de remplir un champ :

- **Remplissage à la demande ou automatique ?** Le remplissage automatique au chargement de la page est plus confortable mais plus exposé : une page piégée ou un champ invisible peut recevoir un mot de passe sans que vous le voyiez.
- **Correspondance de l’adresse.** Une extension qui vérifie l’origine exacte (hôte et `https`) protège mieux contre l’hameçonnage qu’une correspondance approximative sur le nom de domaine.
- **Distribution.** Une extension publiée sur les boutiques des navigateurs s’installe et se met à jour simplement ; une installation manuelle demande plus d’étapes.

## Partage

Si vous devez partager des mots de passe, le gestionnaire doit le permettre sans exposer les secrets en clair. Vérifiez que le partage reste chiffré de bout en bout, qu’il existe des rôles (lecture seule, écriture, administration), qu’on peut retirer un accès et qu’un journal indique qui a fait quoi. Le guide [partager des mots de passe en équipe sans les exposer](/guides/partager-des-mots-de-passe-en-equipe/) détaille ces principes.

## Transparence : code ouvert et audits

Un gestionnaire de mots de passe vous demande une confiance totale ; la transparence permet de la vérifier plutôt que de la supposer. Trois éléments comptent :

- **Le code est-il public ?** Un code source ouvert permet à quiconque de vérifier le chiffrement, l’absence de télémétrie et le comportement réel du logiciel. Il ne garantit pas l’absence de faille, mais il permet de la chercher.
- **Y a-t-il des audits externes publiés ?** Un audit par une société indépendante, avec un rapport public, est un signal fort. Lisez la date et le périmètre : un audit d’il y a cinq ans sur une autre version dit peu de chose aujourd’hui.
- **Les algorithmes sont-ils standard ?** Méfiez-vous de toute « cryptographie propriétaire ». Cherchez des primitives publiées et reconnues : AES-256-GCM pour le chiffrement, [Argon2id](/glossaire/#argon2id) ou un équivalent pour dériver la clé du mot de passe maître.

Regardez aussi la chaîne de livraison : empreintes publiées, installeurs signés, attestation de provenance, nomenclature logicielle (SBOM).

## Prix et pérennité

Le prix compte moins que la pérennité de vos données. Gratuit, abonnement ou licence : demandez-vous surtout ce qui se passe si l’éditeur disparaît ou change ses conditions. Pouvez-vous exporter vos secrets dans un format ouvert ? Le logiciel fonctionne-t-il encore sans le service de l’éditeur ? Un format documenté et une fonction d’import et d’export sont votre assurance.

## Récupération en cas d’oubli

Un gestionnaire bien conçu ne peut pas récupérer votre mot de passe maître à votre place. Il doit donc proposer une issue que vous contrôlez : un kit ou une clé de recouvrement, idéalement partageable entre plusieurs personnes de confiance. Vérifiez qu’elle existe avant d’y mettre vos secrets. Voir [créer un mot de passe maître solide](/guides/creer-un-mot-de-passe-maitre/).

## Liste de vérification

Ce tableau résume les questions à poser à chaque gestionnaire que vous envisagez.

| Critère | Question à poser | Pourquoi |
| --- | --- | --- |
| Chiffrement de bout en bout | Les secrets sont-ils chiffrés sur l’appareil avant tout envoi ? | Sinon l’hébergeur peut les lire |
| Dérivation du mot de passe maître | Quel algorithme (Argon2id, scrypt, PBKDF2) et avec quels paramètres ? | Il ralentit les essais sur une copie volée |
| Code source | Est-il public et sous licence libre ? | Vérifiable par d’autres que l’éditeur |
| Audits | Un audit externe récent est-il publié ? | Regard indépendant |
| Stockage | Local, cloud ou auto-hébergé ? | Qui détient une copie |
| Hors ligne | Fonctionne-t-il sans réseau ? | Disponibilité, postes isolés |
| Plateformes | Vos systèmes et vos téléphones sont-ils pris en charge ? | Usage quotidien |
| Extension | Remplissage à la demande, sur l’origine exacte ? | Hameçonnage, pages piégées |
| Partage | Rôles, révocation, journal ? | Travail en équipe |
| Recouvrement | Quelle issue si vous oubliez le mot de passe maître ? | Perte définitive sinon |
| Import et export | Formats ouverts (CSV, KDBX) ? | Changer d’outil un jour |
| Télémétrie | Le logiciel envoie-t-il des données à l’éditeur ? | Confidentialité |

## Où se situe Hirzla

Hirzla est un gestionnaire de mots de passe libre (AGPL-3.0) et gratuit pour Windows, macOS (puce Apple) et Linux. Il couvre bien certains critères de ce guide et pas encore d’autres ; voici les deux colonnes.

**Ce que Hirzla fait :**

- Coffre local chiffré, sans compte ni télémétrie, utilisable [entièrement hors ligne](/hors-ligne/) (mode Self).
- Synchronisation et partage par un serveur que vous hébergez vous-même, `hirzlad`, qui ne peut desceller aucun secret ([mode Serveur](/serveur/)).
- Mot de passe maître dérivé par Argon2id (64 Mio de mémoire au minimum, calibré par poste), chiffrement AES-256-GCM, échanges de clés hybrides classiques et [post-quantiques](/post-quantique/).
- Code entier publié, primitives issues de bibliothèques auditées, kit de recouvrement à parts, import KeePass (KDBX 3.1 et 4) et CSV.
- Extension Firefox et Chromium qui remplit à la demande, sur l’origine exacte.

**Ce que Hirzla ne fait pas aujourd’hui :**

- Les applications mobiles Android et iOS sont en développement, pas encore publiées.
- L’extension n’est pas sur les boutiques des navigateurs : elle s’installe à la main.
- Pas d’interface web, pas de service hébergé par l’éditeur.
- Pas d’audit externe indépendant publié à ce jour. Hirzla est conçu selon les recommandations de l’ANSSI. Ni certifié ni qualifié à ce jour.
- Les installeurs ne sont pas signés Authenticode ni Apple : Windows et macOS affichent un avertissement à l’installation.

Si vous avez besoin d’un téléphone dès aujourd’hui, Hirzla ne répond pas encore à votre besoin. Si vous cherchez un coffre local ou auto-hébergé, sans dépendance à un service en ligne, il mérite d’être comparé aux autres. Le [comparatif des gestionnaires de mots de passe](/comparatif/) met Hirzla face à d’autres outils, et la page [Hirzla, gestionnaire open source](/gestionnaire-de-mots-de-passe-open-source/) détaille ce qu’il contient.

## Et ensuite ?

Une fois l’outil choisi, deux décisions restent à prendre : où garder la base et ses sauvegardes, et quel mot de passe maître choisir. Les guides [où stocker ses mots de passe en sécurité](/guides/ou-stocker-ses-mots-de-passe/) et [créer un mot de passe maître solide](/guides/creer-un-mot-de-passe-maitre/) y répondent. Pour installer Hirzla, la documentation décrit [l’installation sur chaque système](https://phdhebde.github.io/Hirzla/installer/).
