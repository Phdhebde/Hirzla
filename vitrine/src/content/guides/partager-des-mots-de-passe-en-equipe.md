---
title: "Partager des mots de passe en équipe"
h1: "Comment partager des mots de passe en équipe sans les exposer ?"
description: "Partager des mots de passe en équipe sans courriel ni tableur : chiffrement de bout en bout, moindre privilège, rôles, révocation, rotation, journal."
answer: "Pour partager des mots de passe en équipe sans les exposer, utilisez un outil qui les chiffre de bout en bout pour chaque personne autorisée, avec des rôles, une révocation et un journal d’audit, jamais un courriel, une messagerie ou un tableur. Après le départ d’une personne, changez sur les services concernés les mots de passe qu’elle a pu lire."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 5
productLinks:
  - href: "/serveur/"
    label: "Le mode Serveur : un serveur aveugle auto-hébergé"
  - href: "/entreprise/"
    label: "Hirzla pour les équipes et les entreprises"
  - href: "/securite/"
    label: "Modèle de sécurité de Hirzla"
related:
  - choisir-un-gestionnaire-de-mots-de-passe
  - recommandations-anssi-cnil
  - apres-une-fuite-de-mots-de-passe
sources:
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Pourquoi et comment bien gérer ses mots de passe ?"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9162, Certificate Transparency Version 2.0 (arbre de Merkle)"
    href: "https://www.rfc-editor.org/rfc/rfc9162"
  - label: "Hirzla, Rôles et droits (docs/roles.md)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md"
  - label: "Hirzla, Registre de transparence des clés (docs/transparence.md)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md"
---

## Pourquoi le partage est un point faible

Le partage de mots de passe est souvent le maillon le plus faible d’une équipe, parce qu’il se fait dans l’urgence avec l’outil le plus proche. Un accès au routeur, au compte d’un fournisseur ou à une console d’administration finit dans un courriel, un message instantané ou un tableur, et y reste des années.

Beaucoup d’accès ne peuvent pourtant pas être individuels : compte unique d’un service, équipement réseau, compte de secours. Les guides grand public répètent « ne partagez jamais vos mots de passe » ; c’est juste pour vos comptes personnels. Pour les comptes communs, la question est de partager **sans exposer**.

## Ce qu’il ne faut pas faire

Les canaux ordinaires laissent des copies en clair, en dehors de tout contrôle. Le tableau résume les plus courants.

| Canal | Pourquoi c’est risqué |
| --- | --- |
| Courriel | Copies chez l’expéditeur, le destinataire, les serveurs de messagerie et les sauvegardes ; transferts possibles ; aucune révocation |
| Messagerie instantanée | Historique conservé et synchronisé sur plusieurs appareils, parfois chez l’éditeur ; recherche facile |
| Tableur ou document partagé | Un seul fichier qui contient tout, souvent largement partagé, sans trace de qui a lu quoi |
| Post-it, tableau blanc | Lisible par tous les visiteurs, photographié par accident |
| Mot de passe dicté au téléphone, puis noté | Copie non maîtrisée chez le destinataire |

Même chiffré, un fichier envoyé par courriel avec son mot de passe dans le même message ne protège rien. Et dans tous ces cas, retirer l’accès d’une personne est impossible : elle garde sa copie.

## Les principes d’un partage sûr

Un partage sûr repose sur cinq principes, valables quel que soit l’outil.

### Chiffrement de bout en bout

Le mot de passe doit être chiffré sur le poste de celui qui le partage et déchiffré seulement sur le poste de ceux qui y ont droit. Le serveur ou le service qui transporte les données ne doit jamais pouvoir le lire. C’est ce qu’on appelle le [chiffrement de bout en bout](/glossaire/#chiffrement-de-bout-en-bout) : un hébergeur compromis ne livre alors que des données illisibles.

### Moindre privilège

Chaque personne ne doit accéder qu’aux mots de passe dont elle a besoin. En pratique, on regroupe les secrets par périmètre (réseau, comptabilité, production) et on donne accès au groupe, plutôt que de tout mettre dans un seul coffre commun.

### Des rôles distincts

Lire un mot de passe, le modifier, le partager avec d’autres et gérer les accès sont quatre droits différents. Une personne qui doit utiliser un accès n’a pas besoin de pouvoir le donner à quelqu’un d’autre. Un contrôleur peut avoir besoin de savoir qui a accédé à quoi sans voir aucun secret.

### Révocation et rotation

Retirer l’accès d’une personne doit être possible à tout moment, et doit empêcher la lecture des secrets **futurs**. Mais rien ne peut effacer ce qu’elle a déjà lu : qui a pu lire un mot de passe a pu le copier. La seule protection réelle après un départ est la **rotation** : changer sur chaque service le mot de passe que la personne connaissait.

### Un journal d’audit

Un [journal d’audit](/glossaire/#journal-d-audit) indique qui a ajouté, modifié, partagé ou retiré quoi, et quand. Il doit être protégé contre la modification après coup et ne doit contenir aucune valeur de secret, sinon il devient lui-même une fuite.

## Comment Hirzla le fait : le mode Serveur

Hirzla partage des mots de passe par **casiers** en mode Serveur, avec un serveur `hirzlad` que votre organisation héberge elle-même. Un casier est un groupe de secrets qui ont les mêmes membres. Le partage ne passe par aucun service de l’éditeur.

### Un serveur aveugle

Le serveur `hirzlad` ne reçoit, ne stocke et ne journalise aucun secret en clair ni aucune clé capable d’en déchiffrer un. Il range et redistribue des blocs chiffrés et signés. Chaque poste garde une copie complète de ses casiers et fonctionne hors ligne ; les modifications se fusionnent à la reconnexion, sans conflit à résoudre à la main. Le serveur n’ouvre aucune connexion sortante. Il voit en revanche des métadonnées : identifiants, tailles, heures de connexion, enchaînement des opérations, mais aucun contenu ni nom de casier. Voir [le serveur aveugle](/glossaire/#serveur-aveugle).

### Les droits sont des clés

Dans Hirzla, donner accès à un casier, c’est chiffrer la clé de ce casier pour les appareils de la personne. Le droit de lire n’est pas une ligne dans une base de données que le serveur pourrait modifier : sans la clé, on ne lit pas. Le serveur ne peut donc pas s’accorder un droit ni en accorder un. L’administrateur du serveur gère les comptes et n’a accès à aucun casier.

À l’ajout d’un membre, Hirzla vous fait comparer de vive voix l’**empreinte** de sa clé, pour vous assurer que vous chiffrez bien pour la bonne personne et non pour une clé substituée.

### Les rôles d’un casier

Cinq rôles couvrent les besoins courants :

| Rôle | Lire | Écrire | Partager | Gérer les rôles |
| --- | --- | --- | --- | --- |
| Propriétaire | Oui | Oui | Oui | Oui |
| Gestionnaire | Oui | Oui | Oui | Non |
| Éditeur | Oui | Oui | Non | Non |
| Lecteur | Oui | Non | Non | Non |
| Auditeur | Non | Non | Non | Non (voit le journal du casier, sans valeur) |

Partager, c’est attribuer les rôles éditeur, lecteur ou auditeur ; seul un propriétaire nomme un propriétaire ou un gestionnaire. Pour partager un seul secret, on le place dans un casier dédié : qui a la clé d’un casier lit tous ses secrets.

### Décisions à plusieurs : le quorum

Certaines décisions ne peuvent pas être prises par une seule personne. Un propriétaire retire seul un propriétaire nommé après lui ; retirer ou rétrograder un propriétaire **plus ancien**, ou changer la règle elle-même, exige l’accord signé de plusieurs propriétaires : un [quorum](/glossaire/#quorum) de 2 par défaut, réglable par casier de 2 à 16. Avec deux propriétaires et le quorum par défaut, le plus récent ne peut pas retirer le plus ancien : il faut en nommer un troisième.

### La quarantaine

Une modification écrite par un membre ou un appareil déjà retiré peut être légitime (écrite hors ligne avant le retrait) ou non. Hirzla ne tranche pas seul : elle part en [quarantaine](/glossaire/#quarantaine), n’est ni appliquée ni diffusée, et un propriétaire l’accepte ou la rejette. Sans décision dans le délai du casier, 7 jours par défaut, elle est rejetée.

### Le registre de transparence des clés

Dans un système de bout en bout, le serveur distribue les clés publiques ; s’il en substituait une, il pourrait intercepter le prochain partage. Hirzla s’en protège avec un [registre de transparence](/glossaire/#registre-de-transparence) tenu en ajout seul, construit en arbre de Merkle selon la RFC 9162. Chaque poste le réplique et le vérifie lui-même, n’enveloppe une clé de casier que pour une clé inscrite au registre, et alerte si un appareil inconnu est inscrit au nom de son membre. Une substitution de clé ou des vues divergentes présentées à deux postes deviennent détectables.

### Révocation et journal

Retirer un membre fait tourner la clé du casier : les secrets sont rescellés sous une nouvelle clé que la personne retirée ne reçoit pas. Un appareil perdu peut être révoqué seul, sans toucher aux autres appareils de son propriétaire. Le serveur tient un journal d’audit chaîné et signé, exportable vers votre outil de supervision, qui ne contient aucune valeur de secret.

## Les limites à connaître

Aucun outil de partage ne peut reprendre ce qui a déjà été lu. Voici ce que Hirzla ne fait pas, ou pas encore :

- **Une personne retirée garde ce qu’elle a déjà lu.** La rotation de la clé du casier protège les valeurs futures, pas celles qu’elle a vues ou copiées. Après un retrait, changez sur les services concernés les mots de passe qu’elle a pu lire.
- **Le partage demande un serveur.** Sans `hirzlad`, vous pouvez seulement remettre à un collègue une copie chiffrée d’un casier, ponctuelle et non synchronisée, dont le mot de passe se transmet par un autre canal. Une copie remise ne se reprend pas.
- **Le serveur est à exploiter par vous.** `hirzlad` fonctionne sous Linux x86-64 ; son installation, ses certificats et la garde des parts de son sceau sont à votre charge.
- **Pas d’application mobile publiée ni d’interface web.** Les membres de l’équipe utilisent l’application de poste (Windows, macOS sur puce Apple, Linux), l’extension ou la ligne de commande.
- **Pas d’audit externe indépendant publié à ce jour.** Hirzla est conçu selon les recommandations de l’ANSSI. Ni certifié ni qualifié à ce jour.

## Par où commencer

Commencez par recenser les accès partagés de votre équipe et les endroits où ils traînent (courriels, tableurs, messageries), puis regroupez-les par périmètre et décidez qui doit lire, modifier et administrer chacun. Une fois les secrets déplacés dans un outil adapté, changez ceux qui ont circulé en clair : ils doivent être considérés comme exposés.

Pour Hirzla, la page [mode Serveur](/serveur/) présente l’architecture, la page [Hirzla pour les entreprises](/entreprise/) les usages en équipe, et la documentation décrit [le partage d’un casier](https://phdhebde.github.io/Hirzla/utiliser/partager/) et [l’installation du serveur](https://phdhebde.github.io/Hirzla/administrer/). Les guides [recommandations de l’ANSSI et de la CNIL](/guides/recommandations-anssi-cnil/) et [que faire après une fuite de mots de passe](/guides/apres-une-fuite-de-mots-de-passe/) complètent celui-ci.
