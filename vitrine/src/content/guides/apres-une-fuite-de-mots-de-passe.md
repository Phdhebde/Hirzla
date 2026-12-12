---
title: Que faire après une fuite de mots de passe ?
h1: Que faire après une fuite de mots de passe ?
description: La marche à suivre après une fuite de mots de passe, pour vous et pour une équipe, avec les ressources de la CNIL et de cybermalveillance.gouv.fr.
answer: Après une fuite, changez d’abord le mot de passe concerné et tous ceux qui lui sont identiques, en commençant par votre messagerie, puis activez la double authentification et vérifiez les sessions ouvertes. Restez ensuite attentif aux messages frauduleux qui exploitent les données volées.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 9
productLinks:
  - href: /generateur-de-mot-de-passe/
    label: Générer un nouveau mot de passe robuste
  - href: /entreprise/
    label: Hirzla pour les équipes et les entreprises
  - href: /serveur/
    label: Révocation, rotation des clés et journal d’audit avec le serveur
related:
  - totp-et-passkeys
  - partager-des-mots-de-passe-en-equipe
  - recommandations-anssi-cnil
sources:
  - label: Cybermalveillance.gouv.fr, Violation ou fuite de données personnelles, que faire ?
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles
  - label: Cybermalveillance.gouv.fr, Piratage de compte, que faire ?
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte
  - label: CNIL, Fuite ou vol de données, comment savoir si cela vous concerne et que pouvez-vous faire ?
    href: https://www.cnil.fr/fr/conseils-fuite-vol-donnees
  - label: CNIL, Exposition de 16 milliards d’identifiants et de mots de passe, que faire ?
    href: https://www.cnil.fr/fr/exposition-de-16-milliards-didentifiants-et-des-mots-de-passe-que-faire
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, 2021)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: Have I Been Pwned (service tiers)
    href: https://haveibeenpwned.com/
---

Recevoir un courriel annonçant qu’un service a « subi un incident de sécurité » n’a rien d’exceptionnel : les fuites de bases de données sont fréquentes. La bonne nouvelle, c’est que la réponse est connue et tient en quelques gestes. Ce guide les classe par ordre de priorité, pour une personne puis pour une équipe, et indique les ressources publiques à consulter.

## Par quoi commencer ?

Commencez par changer le mot de passe qui a fuité, puis tous les mots de passe identiques ou presque identiques utilisés ailleurs. C’est la réutilisation qui transforme la fuite d’un petit site en accès à votre messagerie ou à votre banque : les attaquants essaient automatiquement les couples identifiant et mot de passe volés sur d’autres services.

La liste, dans l’ordre :

1. **Changez le mot de passe du service concerné**, en passant par le site ou l’application officiels, jamais par un lien reçu dans un message.
2. **Changez tous les mots de passe identiques**, et ceux qui n’en diffèrent que par un chiffre ou un symbole. Commencez par la **messagerie principale** : elle permet de réinitialiser presque tous les autres comptes.
3. **Activez la double authentification** là où elle est proposée, de préférence par une application ou une clé de sécurité plutôt que par SMS (voir notre guide sur les [codes TOTP et les clés d’accès](/guides/totp-et-passkeys/)).
4. **Vérifiez les sessions et appareils connectés** dans les réglages du compte, et déconnectez ce que vous ne reconnaissez pas. Sans cela, un attaquant déjà connecté peut le rester après le changement de mot de passe.
5. **Contrôlez les moyens de récupération** : adresse de secours, numéro de téléphone, règles de transfert de la messagerie. Retirez ce qui n’est pas à vous.
6. **Mettez à jour votre gestionnaire de mots de passe** avec les nouvelles valeurs, pour ne pas revenir par erreur à l’ancienne.

Le nouveau mot de passe doit être **unique et aléatoire**. Un [générateur de mots de passe](/generateur-de-mot-de-passe/) le fait mieux que vous, et un gestionnaire s’en souvient à votre place.

## Comment savoir si vous êtes concerné ?

La source la plus fiable est l’organisme qui a subi la fuite. Lorsqu’une violation de données vous expose à un risque élevé, il doit vous en informer. Vous pouvez aussi lui poser directement la question.

Des services en ligne indépendants recensent les fuites publiées. Le plus connu, [Have I Been Pwned](https://haveibeenpwned.com/), permet de chercher si une adresse électronique figure dans les fuites qu’il a chargées, et de s’inscrire pour être prévenu des suivantes. Son volet « Pwned Passwords » permet de vérifier si un mot de passe a déjà circulé sans l’envoyer en entier : seuls les premiers caractères de son empreinte SHA-1 quittent votre navigateur (modèle dit de k-anonymat).

Deux précautions :

- La CNIL indique que certains sites affirment détenir les données volées et pouvoir vous dire si vous êtes concerné, et **déconseille de les utiliser** ([conseils de la CNIL après une fuite](https://www.cnil.fr/fr/conseils-fuite-vol-donnees)). Si vous recourez à un service tiers, choisissez-le en connaissance de cause et ne lui confiez jamais un mot de passe en clair.
- Ne pas figurer dans une base de recherche ne prouve rien : toutes les fuites ne sont pas publiées. Si un service que vous utilisez annonce une fuite, agissez sans attendre de confirmation.

## Pourquoi se méfier des messages dans les semaines qui suivent ?

Parce que les données volées servent à rendre l’hameçonnage crédible. Un escroc qui connaît votre nom, votre adresse ou vos derniers achats peut se faire passer pour votre banque, un transporteur ou le service lui-même, et vous pousser à « confirmer » un code ou un mot de passe.

Les réflexes recommandés par [cybermalveillance.gouv.fr](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) :

- vérifiez l’identité de votre interlocuteur en le recontactant par ses coordonnées officielles, pas par celles du message ;
- prenez votre temps, surtout si l’on vous presse d’agir ;
- ne communiquez jamais un code reçu par SMS ou un code de double authentification à quelqu’un qui vous appelle.

Un gestionnaire de mots de passe aide ici aussi : s’il ne remplit l’identifiant que sur l’adresse exacte enregistrée, une fausse page sur un domaine ressemblant ne recevra rien.

## Que faire si des données bancaires ou d’identité ont fuité ?

Si vos coordonnées bancaires font partie de la fuite, prévenez votre banque, surveillez vos comptes et contestez toute opération que vous ne reconnaissez pas. En cas d’usage frauduleux de vos données, conservez les preuves (messages, adresses de sites, captures d’écran) et portez plainte auprès de la police, de la gendarmerie ou par écrit au procureur de la République.

Si vous estimez que l’organisme n’a pas suffisamment protégé vos données, vous pouvez adresser une plainte à la CNIL. Les fiches réflexes de [cybermalveillance.gouv.fr sur la fuite de données](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) et sur le [piratage de compte](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte) détaillent chaque démarche et les numéros d’assistance.

## Que faire dans une équipe ou une entreprise ?

Dans une équipe, une fuite déclenche trois chantiers : renouveler les secrets exposés, couper les accès qui ne devraient plus exister, et comprendre ce qui s’est passé. L’ANSSI est explicite sur le premier point : en cas de compromission suspectée ou avérée d’un système d’authentification, tous les mots de passe concernés doivent être renouvelés immédiatement, « de l’ordre de la journée » (recommandation R26 de son [guide sur l’authentification](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf)).

| Chantier | Ce qu’il faut faire |
| --- | --- |
| Rotation | Changer, sur les services eux-mêmes, chaque mot de passe partagé qui a pu être exposé, en commençant par les comptes à privilèges |
| Révocation | Retirer les personnes et les appareils qui n’ont plus à accéder aux secrets ; renouveler les clés qui protègent les secrets partagés |
| Audit | Retrouver qui avait accès à quoi, et depuis quand, à partir d’un journal fiable |
| Information | Prévenir les personnes concernées ; pour un responsable de traitement, évaluer l’obligation de notifier la CNIL |

Un point souvent oublié : **retirer quelqu’un d’un outil ne lui retire pas ce qu’il a déjà lu.** Si une personne ou un appareil compromis a pu voir un mot de passe, la seule protection réelle est de changer ce mot de passe sur le service. Le guide [partager des mots de passe en équipe](/guides/partager-des-mots-de-passe-en-equipe/) revient sur l’organisation des accès.

## Comment Hirzla vous aide-t-il, et où s’arrête-t-il ?

Hirzla facilite la remise en ordre, mais ne détecte pas les fuites à votre place. Il ne fait aucun appel réseau sortant non configuré : il n’interroge donc aucun service de vérification en ligne, ce qui est un choix de conception, pas un oubli.

Ce qu’il apporte au quotidien :

- **Des mots de passe uniques** grâce au générateur, ce qui limite une fuite au seul service touché.
- **Un historique des versions** de chaque secret, pour retrouver l’ancienne valeur le temps de la changer partout.
- **Un remplissage limité à l’adresse exacte**, en `https`, et seulement à votre demande, par l’extension de navigateur.

En équipe, avec un serveur `hirzlad` auto-hébergé :

- **Retirer un membre** renouvelle la clé du casier et rescelle les secrets sous la nouvelle clé. La documentation le rappelle : qui a pu lire a pu copier, il faut ensuite changer les mots de passe concernés sur les services (voir la [documentation du partage](https://phdhebde.github.io/Hirzla/utiliser/partager/)).
- **Révoquer un appareil** perdu ou compromis entraîne aussi la rotation des clés des casiers ; depuis la version 2.1.0, l’appareil révoqué efface ses casiers partagés à sa prochaine connexion. C’est une mesure coopérative : un appareil resté hors ligne ne l’applique pas.
- **Le registre de transparence des clés** signale un appareil inconnu inscrit à votre nom.
- **Le journal d’audit**, chaîné et signé, permet de reconstituer qui a fait quoi, sans contenir aucune valeur de secret ; le rôle Auditeur le consulte sans voir les mots de passe.

Si c’est votre mot de passe maître qui a pu être exposé, changez-le dans les réglages de l’application (voir la [documentation des secrets](https://phdhebde.github.io/Hirzla/utiliser/secrets/)). Si c’est votre poste qui a été compromis par un logiciel malveillant, changer le mot de passe maître ne suffit pas : considérez comme exposés les secrets ouverts sur ce poste, et changez-les sur les services.

Hirzla n’empêche pas non plus qu’un site mal sécurisé laisse fuiter votre mot de passe : aucun gestionnaire ne le peut. Il garantit seulement que ce mot de passe ne vaut que pour ce site-là.
