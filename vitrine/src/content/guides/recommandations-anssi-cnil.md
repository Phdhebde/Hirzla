---
title: Mots de passe, recommandations ANSSI et CNIL
h1: Que recommandent l’ANSSI et la CNIL pour les mots de passe ?
description: Résumé des recommandations de l’ANSSI (guide authentification 2021, hygiène informatique) et de la CNIL (délibération 2022-100) sur les mots de passe.
answer: La CNIL fixe depuis 2022 un niveau minimal équivalent à 80 bits d’entropie pour un mot de passe seul, par exemple 12 caractères de quatre types ou une phrase de 7 mots, et ne demande plus de renouvellement périodique pour les comptes ordinaires. L’ANSSI recommande l’authentification multifacteur, un mot de passe différent par service et l’usage d’un coffre-fort de mots de passe.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 10
productLinks:
  - href: /securite/
    label: Comment Hirzla protège vos secrets
  - href: /generateur-de-mot-de-passe/
    label: Générateur de mots de passe et de phrases de passe
  - href: /entreprise/
    label: Déployer Hirzla dans une organisation
related:
  - creer-un-mot-de-passe-maitre
  - phrase-de-passe-ou-mot-de-passe
  - apres-une-fuite-de-mots-de-passe
sources:
  - label: CNIL, Délibération n° 2022-100 du 21 juillet 2022 portant adoption d’une recommandation relative aux mots de passe et autres secrets partagés (PDF)
    href: https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf
  - label: CNIL, Mots de passe, recommandations pour maîtriser sa sécurité
    href: https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite
  - label: ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (ANSSI-PG-078, version 2.0 du 8 octobre 2021)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ANSSI, Guide d’hygiène informatique, renforcer la sécurité de son système d’information en 42 mesures (version 2.0, septembre 2017)
    href: https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf
  - label: ANSSI, Avis sur la migration vers la cryptographie post-quantique (suivi 2023)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
---

En France, deux institutions publient des recommandations de référence sur les mots de passe : l’**ANSSI**, l’agence nationale de la sécurité des systèmes d’information, et la **CNIL**, autorité de protection des données personnelles. Leurs textes sont longs et s’adressent d’abord aux organisations. Ce guide en résume l’essentiel, avec des renvois précis aux textes officiels. Les références et liens ont été vérifiés le 12 décembre 2026.

Ce résumé ne remplace pas les textes : en cas de doute, c’est la version officielle qui fait foi.

## Quels sont les textes de référence ?

Trois documents couvrent l’essentiel du sujet. Ils n’ont pas de caractère obligatoire par eux-mêmes, mais décrivent l’état de l’art sur lequel s’appuient les autorités.

| Texte | Auteur | Version | Public |
| --- | --- | --- | --- |
| [Recommandations relatives à l’authentification multifacteur et aux mots de passe](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf) (ANSSI-PG-078) | ANSSI, avec la contribution de la CNIL | 2.0, 8 octobre 2021 | Développeurs, administrateurs, RSSI, DSI, utilisateurs |
| [Délibération n° 2022-100 du 21 juillet 2022](https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf), recommandation relative aux mots de passe et autres secrets partagés | CNIL | Abroge la délibération 2017-012 | Organismes qui traitent des données personnelles |
| [Guide d’hygiène informatique](https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf), 42 mesures | ANSSI | 2.0, septembre 2017 | Entités dotées d’une DSI ou d’un responsable sécurité |

La CNIL présente aussi sa recommandation sous une forme plus accessible dans son article [Mots de passe, recommandations pour maîtriser sa sécurité](https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite).

## Que dit la recommandation de la CNIL ?

La CNIL raisonne en **entropie**, c’est-à-dire en quantité de hasard, plutôt qu’en longueur fixe. Elle définit trois cas, selon les protections qui entourent le mot de passe. Les niveaux indiqués sont des minimums : selon les risques, un niveau plus élevé peut être nécessaire.

| Cas | Entropie minimale | Exemples donnés par la CNIL |
| --- | --- | --- |
| 1. Mot de passe seul | 80 bits | 12 caractères avec majuscules, minuscules, chiffres et caractères spéciaux (parmi au moins 37) ; ou 14 caractères avec majuscules, minuscules et chiffres ; ou une phrase de passe d’au moins 7 mots français |
| 2. Mot de passe et restriction d’accès au compte | 50 bits | 8 caractères de 3 catégories sur 4 ; ou 5 mots français ; ou 16 chiffres, avec temporisation, limitation des tentatives, captcha ou blocage après 10 échecs au plus |
| 3. Code de déverrouillage d’un matériel détenu par la personne | 13 bits | 4 chiffres au moins, blocage après 3 échecs au plus |

Les autres points importants de la délibération :

- **Pas de renouvellement périodique imposé** à l’ensemble des utilisateurs ; il reste nécessaire pour les comptes à privilèges (comptes d’administration), avec une périodicité définie selon les risques.
- **Ne pas interdire le copier-coller** dans les champs de mot de passe, « afin d’encourager l’utilisation des gestionnaires de mots de passe et d’améliorer l’accessibilité numérique ».
- **Jamais de stockage en clair** : un mot de passe conservé pour vérification doit être transformé par une fonction cryptographique spécialisée, non réversible et sûre.
- **Pas d’envoi en clair** par courriel ; seuls des mots de passe temporaires ou à usage unique devraient être communiqués.
- **Taille maximale raisonnable** : au moins 50 caractères pour les cas 1 et 2, par exemple quelques centaines.
- **En cas de compromission**, informer sans délai les personnes et leur permettre de changer immédiatement leur mot de passe, en leur recommandant de changer aussi celui des autres services où elles l’auraient réutilisé.
- **Sensibilisation** : les formations peuvent utilement encourager l’usage de gestionnaires de mots de passe, avec un mot de passe maître fort, d’une complexité dépassant les minima de la recommandation, et une sauvegarde régulière de la base.

La délibération précise aussi que certains traitements, dont la fourniture d’un gestionnaire de mots de passe ou d’une messagerie, appellent des mesures plus contraignantes que ces minimums, par exemple l’authentification multifacteur.

## Que dit le guide de l’ANSSI sur l’authentification ?

Le guide ANSSI-PG-078 couvre toute l’authentification, pas seulement les mots de passe. Sa première recommandation (R1) est de **privilégier l’authentification multifacteur**. Pour les mots de passe eux-mêmes, il propose des longueurs minimales selon la sensibilité, pour un jeu de 90 caractères environ :

| Sensibilité | Longueur minimale | Équivalent en bits |
| --- | --- | --- |
| Faible à moyenne | 9 à 11 caractères | 65 |
| Moyenne à forte | 12 à 14 caractères | 85 |
| Forte à très forte | 15 caractères ou plus | 100 |

Pour les mots de passe qui n’ont pas à être mémorisés, le guide recommande une longueur « très grande (supérieure à 20 caractères par exemple) ». Dans les contextes de sensibilité forte à très forte, il recommande l’authentification multifacteur.

Les recommandations les plus utiles au quotidien :

- **R8** : ne pas utiliser le SMS comme moyen de réception d’un facteur d’authentification.
- **R22** : ne pas imposer de longueur maximale, pour permettre les phrases de passe.
- **R24 et R25** : pas d’expiration par défaut pour les comptes non sensibles si les mots de passe sont robustes ; une expiration pour les comptes à privilèges, par exemple entre 1 et 3 ans.
- **R26** : en cas de compromission suspectée ou avérée, renouveler tous les mots de passe concernés immédiatement, « de l’ordre de la journée ».
- **R29** : conserver les mots de passe avec une fonction de dérivation « memory-hard » comme scrypt ou Argon2 (à défaut, PBKDF2).
- **R31** : que les responsables du système d’information mettent un coffre-fort de mots de passe à disposition des utilisateurs et les forment.
- **R32 à R37**, destinées aux utilisateurs : mots de passe robustes, un mot de passe différent pour chaque service, usage d’un coffre-fort de mots de passe, pas de mot de passe noté sous le clavier ni envoyé par courriel, protection renforcée de la messagerie, aucune information personnelle dans le mot de passe.

Le guide rappelle aussi les limites d’un coffre-fort : il n’empêche pas l’hameçonnage et reste sensible aux logiciels malveillants du poste. Et il met en garde contre les fichiers bureautiques protégés par mot de passe, « à proscrire » comme substitut.

## Que dit le guide d’hygiène informatique ?

Le guide d’hygiène informatique de l’ANSSI consacre quatre de ses 42 mesures à l’authentification :

- **Mesure 10** : définir et vérifier des règles de choix et de dimensionnement des mots de passe, en sensibilisant notamment à la réutilisation entre messageries personnelles et professionnelles.
- **Mesure 11** : protéger les mots de passe stockés, « au premier rang » desquels l’usage d’un coffre-fort numérique et le chiffrement ; le mot de passe du coffre doit être robuste et mémorisé.
- **Mesure 12** : changer les éléments d’authentification par défaut des équipements et services.
- **Mesure 13** : privilégier, lorsque c’est possible, une authentification forte à deux facteurs.

Ce guide date de 2017. Sur les longueurs et l’expiration, le guide d’authentification de 2021 et la recommandation de la CNIL de 2022 sont plus récents et plus détaillés.

## Qu’en retenir pour vous ?

Les deux institutions convergent sur cinq points, applicables par chacun :

1. **Un mot de passe différent pour chaque service.**
2. **Des mots de passe longs et aléatoires**, ou des phrases de passe de plusieurs mots tirés au hasard (voir [phrase de passe ou mot de passe](/guides/phrase-de-passe-ou-mot-de-passe/)).
3. **Un gestionnaire de mots de passe** pour les retenir, protégé par un mot de passe maître fort (voir [créer un mot de passe maître](/guides/creer-un-mot-de-passe-maitre/)).
4. **La double authentification** sur les comptes importants, à commencer par la messagerie, et de préférence sans SMS.
5. **Un changement immédiat en cas de compromission**, plutôt qu’un changement périodique systématique.

## Comment Hirzla se situe-t-il face à ces recommandations ?

Hirzla est conçu selon les recommandations de l’ANSSI. Ni certifié ni qualifié à ce jour. Un dossier d’évaluation CSPN est en préparation ; aucune évaluation n’est obtenue.

La recommandation de la CNIL s’adresse aux organismes qui **vérifient** des mots de passe pour authentifier leurs utilisateurs. Un gestionnaire de mots de passe ne la « respecte » pas en tant que tel : il aide ses utilisateurs, et les organisations qui le déploient, à suivre les bonnes pratiques qu’elle décrit. Voici comment, concrètement :

| Recommandation | Ce que fait Hirzla |
| --- | --- |
| Un mot de passe différent par service (ANSSI R33, R34) | Générateur intégré : caractères, phrases de passe en mots français, code PIN, modèles ; jauge d’entropie face à une recherche classique et face à une recherche quantique |
| Coffre-fort de mots de passe (ANSSI R31, R34 ; hygiène, mesure 11) | Coffre chiffré, secrets scellés jusqu’à leur demande, presse-papiers effacé après une copie, verrouillage automatique |
| Fonction memory-hard pour dériver le mot de passe (ANSSI R29) | Argon2id, 64 Mio minimum, calibré par poste, pour le mot de passe maître |
| Mot de passe maître fort (CNIL, sensibilisation) | 12 caractères au minimum exigés à la création ; c’est un plancher, pas une garantie de 80 bits : une phrase de passe aléatoire fait mieux |
| Sauvegarde de la base (CNIL) | Kit de recouvrement à parts et export chiffré d’un casier ; la sauvegarde du fichier du coffre reste à votre charge en mode Self |
| Ne pas noter ni envoyer ses mots de passe (ANSSI R35) | Partage chiffré de bout en bout par casier, avec un serveur auto-hébergé ; pas d’envoi en clair |
| Renouvellement en cas de compromission (ANSSI R26, CNIL) | Historique des versions ; en équipe, rotation des clés au retrait d’un membre ou d’un appareil, et journal d’audit sans valeur de secret |
| Authentification multifacteur sur les comptes (ANSSI R1) | Codes TOTP des sites calculés dans le noyau ; clés d’accès (passkeys) dans le navigateur, réglage désactivé par défaut |

Les limites, pour être complet :

- Hirzla ne peut pas empêcher l’hameçonnage par téléphone ni un logiciel malveillant installé sur le poste, comme le rappelle l’ANSSI pour tout coffre-fort. L’extension limite le risque en ne remplissant que sur l’adresse exacte enregistrée.
- L’ouverture du coffre dans l’application n’est pas multifacteur : une clé de sécurité FIDO2, Windows Hello ou Touch ID sont des méthodes d’ouverture alternatives, et le mot de passe maître reste toujours valable seul. Sa robustesse est donc décisive.
- Ranger les codes TOTP dans le même coffre que les mots de passe est un compromis discuté (voir [codes TOTP et clés d’accès](/guides/totp-et-passkeys/)).

Les détails techniques sont publiés dans le [dossier cryptographique de Hirzla](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md), et la page [Sécurité](/securite/) présente l’architecture. Sur la transition post-quantique, l’ANSSI a publié un avis distinct, résumé dans notre guide sur [l’ordinateur quantique et les mots de passe](/guides/ordinateur-quantique-et-mots-de-passe/).
