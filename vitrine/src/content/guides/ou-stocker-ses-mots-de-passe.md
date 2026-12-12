---
title: "Où stocker ses mots de passe en sécurité"
h1: "Où stocker ses mots de passe en sécurité ?"
description: "Navigateur, carnet, fichier, gestionnaire en ligne ou local : les risques de chaque façon de stocker ses mots de passe, les sauvegardes et le recouvrement."
answer: "Le plus sûr est un gestionnaire de mots de passe qui chiffre vos secrets sur votre appareil avec une clé dérivée d’un mot de passe maître solide, complété par une sauvegarde du coffre et un moyen de recouvrement. Un carnet rangé chez vous vaut mieux que la réutilisation ; un fichier texte ou un courriel ne conviennent pas."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 2
productLinks:
  - href: "/hors-ligne/"
    label: "Un coffre local qui fonctionne hors ligne"
  - href: "/securite/"
    label: "Comment Hirzla protège vos secrets"
  - href: "/gestionnaire-de-mots-de-passe-open-source/"
    label: "Hirzla, gestionnaire de mots de passe open source"
related:
  - choisir-un-gestionnaire-de-mots-de-passe
  - creer-un-mot-de-passe-maitre
  - apres-une-fuite-de-mots-de-passe
sources:
  - label: "CNIL, Les conseils de la CNIL pour un bon mot de passe"
    href: "https://www.cnil.fr/fr/les-conseils-de-la-cnil-pour-un-bon-mot-de-passe"
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Pourquoi et comment bien gérer ses mots de passe ?"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
---

## Ce qu’un bon stockage doit garantir

Un bon stockage de mots de passe protège contre deux risques opposés : la **fuite** (quelqu’un d’autre lit vos mots de passe) et la **perte** (vous ne pouvez plus les lire). Une méthode qui ne craint que l’un des deux n’est pas suffisante.

Concrètement, une bonne méthode :

- chiffre les mots de passe pour qu’une copie volée soit inutilisable ;
- ne dépend pas d’un seul appareil ou d’un seul fichier sans sauvegarde ;
- vous permet d’avoir un mot de passe différent par service, ce qui suppose de ne pas avoir à les retenir ;
- reste utilisable au quotidien, sinon vous finirez par la contourner.

## Les options courantes et leurs risques

Chaque façon de stocker ses mots de passe a un profil de risque différent. Le tableau ci-dessous les compare ; les sections suivantes les détaillent.

| Méthode | Fuite si l’appareil ou le support est volé | Fuite à distance (logiciel malveillant, piratage) | Perte | Mots de passe uniques possibles |
| --- | --- | --- | --- | --- |
| Mémoire seule | Aucune | Faible | Oubli fréquent | Non, en pratique |
| Carnet papier | Élevée si le carnet est trouvé | Aucune | Perte, incendie | Oui |
| Fichier texte ou tableur | Élevée | Élevée | Selon les sauvegardes | Oui |
| Courriel ou notes du téléphone | Élevée | Élevée (compte en ligne) | Faible | Oui |
| Navigateur | Selon le chiffrement et la session | Moyenne | Faible si synchronisé | Oui |
| Gestionnaire en ligne | Faible (chiffré) | Dépend de l’éditeur et de votre mot de passe maître | Faible | Oui |
| Gestionnaire local | Faible (chiffré) | Dépend de votre poste et de votre mot de passe maître | Selon vos sauvegardes | Oui |

Aucune ligne n’est à zéro partout. La différence se fait sur ce que vous ajoutez autour : un mot de passe maître solide, des sauvegardes, un moyen de recouvrement.

## Retenir de tête

La mémoire seule ne fuit pas, mais elle ne tient pas la quantité. Personne ne retient cinquante mots de passe longs et différents ; on finit par réutiliser le même avec des variantes, et une seule fuite expose alors tous les comptes. Gardez la mémoire pour un ou deux secrets : le mot de passe maître de votre gestionnaire et, éventuellement, celui de votre session.

## Le carnet papier

Un carnet rangé chez vous résiste à toutes les attaques à distance, ce qui n’est pas rien. Ses faiblesses sont physiques : il se perd, se lit par-dessus l’épaule, ne se sauvegarde pas et suit mal quand vous changez un mot de passe. La CNIL rappelle que les notes papier du type post-it ne sont pas un moyen sûr. Un carnet vaut mieux qu’un mot de passe réutilisé partout ; il ne remplace pas un gestionnaire, surtout au bureau.

## Le fichier texte, le tableur, le courriel

Un fichier `mots-de-passe.txt`, un tableur ou un courriel à soi-même sont les pires options. Ils ne sont pas chiffrés, ou d’un chiffrement faible, ils se retrouvent dans les sauvegardes, les dossiers synchronisés et la boîte de réception, et un logiciel malveillant les cherche en priorité. La CNIL déconseille explicitement les fichiers texte, le téléphone et la messagerie pour cet usage. Si vous en avez un, importez-le dans un gestionnaire, puis supprimez-le et videz la corbeille.

## Le navigateur

Le gestionnaire intégré au navigateur est bien meilleur que la réutilisation, et il a l’avantage d’être déjà là. Ses limites :

- la protection dépend souvent de votre session : quiconque utilise votre session ouverte peut afficher les mots de passe enregistrés, parfois sans saisie supplémentaire ;
- il ne gère que les sites web, pas les accès SSH, les codes de Wi-Fi ou les notes sensibles ;
- le partage avec d’autres personnes est limité ;
- il est lié à un éditeur de navigateur et, souvent, à un compte en ligne.

La CNIL déconseille de garder ses mots de passe dans le navigateur d’un ordinateur partagé.

## Le gestionnaire de mots de passe

Un gestionnaire de mots de passe garde vos secrets dans une base chiffrée, ouverte par un seul mot de passe maître. C’est ce que recommandent l’ANSSI et Cybermalveillance.gouv.fr. Deux familles existent.

**En ligne.** La base chiffrée est chez l’éditeur et sur vos appareils. La synchronisation est simple et l’accès possible partout. Vous faites confiance à l’éditeur pour chiffrer correctement sur l’appareil, pour protéger son infrastructure et pour durer.

**Local.** La base est un fichier sur votre poste. Aucun tiers n’en détient de copie et rien ne passe par le réseau. En contrepartie, la sauvegarde et la synchronisation sont à votre charge.

Dans les deux cas, la sécurité d’une copie volée de la base repose sur votre mot de passe maître et sur la fonction qui en dérive la clé. Une fonction comme [Argon2id](/glossaire/#argon2id) (RFC 9106) rend chaque essai coûteux en mémoire et en temps, ce qui ralentit énormément une attaque par essais successifs. Elle ne sauve pas un mot de passe maître trop court : voir [créer un mot de passe maître solide](/guides/creer-un-mot-de-passe-maitre/).

Pour choisir entre les deux familles et entre les outils, voir [comment choisir un gestionnaire de mots de passe](/guides/choisir-un-gestionnaire-de-mots-de-passe/).

## Sauvegarder le coffre

Un gestionnaire local sans sauvegarde transforme une panne de disque en perte de tous vos mots de passe. La règle est simple : au moins une copie du coffre sur un autre support, idéalement une deuxième hors de chez vous.

- **Copiez le fichier du coffre** avec vos sauvegardes habituelles : disque externe, sauvegarde du système, stockage en ligne. Il est chiffré, donc une copie n’est lisible qu’avec le mot de passe maître ou le moyen de recouvrement.
- **Vérifiez la restauration** une fois : ouvrez la copie sur un autre poste ou dans un autre dossier.
- **Refaites la copie** après des changements importants, ou automatisez-la.

Une sauvegarde chiffrée dans un stockage en ligne n’annule pas l’avantage du coffre local : l’hébergeur détient une copie illisible, mais il ne détient pas votre mot de passe maître.

## Prévoir l’oubli : le kit de recouvrement

La sauvegarde protège le fichier, pas le mot de passe maître. Si un gestionnaire est bien conçu, personne ne peut réinitialiser ce mot de passe à votre place : il faut donc prévoir vous-même une issue.

La plus robuste est un [kit de recouvrement](/glossaire/#kit-de-recouvrement) à parts : une clé de secours découpée en plusieurs parts confiées à des personnes de confiance, dont un nombre choisi suffit à rouvrir le coffre. Avec 2 parts nécessaires sur 3, la perte d’une part ne vous bloque pas, et aucun détenteur ne peut ouvrir votre coffre seul. Cette technique repose sur le [partage de secret de Shamir](/glossaire/#shamir).

À défaut, notez le mot de passe maître sur papier et rangez-le dans un endroit sûr séparé de vos appareils (coffre, enveloppe scellée chez un proche). C’est moins souple qu’un kit à parts, mais bien meilleur qu’aucune issue.

## Ce que fait Hirzla

Hirzla est un gestionnaire local : votre coffre est un fichier chiffré, `coffre.hirzla`, sur votre poste, et l’application n’ouvre aucune connexion réseau en mode Self. Il fonctionne [entièrement hors ligne](/hors-ligne/).

- Le mot de passe maître est dérivé par Argon2id, avec 64 Mio de mémoire au minimum et des paramètres calibrés sur votre poste. Les secrets sont chiffrés en AES-256-GCM.
- Le coffre se sauvegarde comme n’importe quel fichier. Il n’y a pas de sauvegarde automatique vers un service de l’éditeur, parce qu’il n’y a pas de service de l’éditeur.
- Le kit de recouvrement découpe une clé de secours en 2 à 16 parts, avec le seuil de votre choix. Les parts sont des fichiers à remettre sur des supports hors ligne.
- Pour retrouver vos secrets sur plusieurs postes, le mode Serveur synchronise les casiers par un serveur que votre organisation héberge, sans qu’il puisse les lire. En mode Self, il n’y a pas de synchronisation automatique.
- Les applications mobiles sont en développement, pas encore publiées : aujourd’hui, Hirzla ne garde pas vos mots de passe sur votre téléphone.

La documentation décrit [la sauvegarde du coffre et la création d’un kit de recouvrement](https://phdhebde.github.io/Hirzla/utiliser/recouvrement/), et [l’import depuis un navigateur, KeePass ou un fichier CSV](https://phdhebde.github.io/Hirzla/utiliser/importer/). La page [sécurité de Hirzla](/securite/) détaille le chiffrement et ses limites.

## En résumé

- Un gestionnaire de mots de passe, avec un mot de passe maître long et unique, est la meilleure option pour la plupart des gens.
- Un carnet chez soi est acceptable faute de mieux ; un fichier texte, un tableur ou un courriel ne le sont pas.
- Sauvegardez le coffre sur un autre support et vérifiez la restauration.
- Prévoyez l’oubli du mot de passe maître avec un kit de recouvrement ou une copie papier rangée à part.
- Si un service où vous aviez un compte a fui, voir [que faire après une fuite de mots de passe](/guides/apres-une-fuite-de-mots-de-passe/).
