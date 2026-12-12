---
title: "Créer un mot de passe maître solide"
h1: "Comment créer un mot de passe maître solide ?"
description: "Longueur, phrase de passe tirée au hasard, entropie, Argon2id, kit de recouvrement : comment choisir le mot de passe maître de votre gestionnaire."
answer: "Un bon mot de passe maître est long, tiré au hasard, utilisé nulle part ailleurs et mémorisable : une phrase de passe de 6 à 7 mots tirés dans une liste de 2 048 mots donne 66 à 77 bits d’entropie. Complétez-le par un kit de recouvrement, car personne ne pourra le réinitialiser."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 3
productLinks:
  - href: "/generateur-de-mot-de-passe/"
    label: "Générateur de mots de passe et de phrases de passe"
  - href: "/securite/"
    label: "Argon2id et le chiffrement du coffre Hirzla"
  - href: "/gestionnaire-de-mots-de-passe-open-source/"
    label: "Hirzla, gestionnaire de mots de passe open source"
related:
  - phrase-de-passe-ou-mot-de-passe
  - ou-stocker-ses-mots-de-passe
  - choisir-un-gestionnaire-de-mots-de-passe
sources:
  - label: "CNIL, Mots de passe : recommandations pour maîtriser sa sécurité (2022)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "ANSSI, Recommandations relatives à l’authentification multifacteur et aux mots de passe (2021)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
  - label: "EFF, Dice-Generated Passphrases (liste de 7 776 mots)"
    href: "https://www.eff.org/dice"
---

## Pourquoi le mot de passe maître est à part

Le mot de passe maître est le seul secret que votre gestionnaire ne peut pas garder pour vous : il protège tous les autres. Il a trois particularités qui changent la façon de le choisir.

- **Il protège une copie qui peut être volée.** Si quelqu’un copie le fichier de votre coffre, il peut tenter des mots de passe sur sa propre machine, sans limite d’essais ni blocage du compte. Le mot de passe maître doit donc résister à une attaque hors ligne, pas seulement à quelques essais sur une page de connexion.
- **Vous devez le retenir.** Il ne peut pas être stocké dans le gestionnaire qu’il ouvre.
- **Il ne peut pas être réinitialisé.** Dans un gestionnaire chiffré de bout en bout, personne ne détient de quoi le retrouver. Un oubli sans moyen de recouvrement, c’est la perte de tous les secrets.

La CNIL fixe à environ 80 bits d’entropie le niveau minimal d’un mot de passe utilisé seul, sans limitation des essais. C’est un bon repère pour un mot de passe maître.

## La longueur et le hasard comptent, pas la complexité apparente

Ce qui rend un mot de passe difficile à deviner, c’est le nombre de possibilités parmi lesquelles il a été tiré, pas son apparence. `P@ssw0rd!` a l’air compliqué, mais les substitutions de ce genre sont les premières que testent les outils d’attaque.

On mesure ce nombre de possibilités en bits d’[entropie](/glossaire/#entropie) : un mot de passe de *n* bits a été tiré parmi 2*ⁿ* possibilités, et chaque bit de plus double le travail de l’attaquant. Ce calcul ne vaut que pour un tirage **au hasard** (dés, générateur). Un mot de passe que vous inventez vous-même suit des habitudes humaines prévisibles et vaut beaucoup moins que sa longueur ne le laisse penser.

Le NIST, dans SP 800-63B, a tiré la même conclusion pour les sites : il demande d’accepter les mots de passe longs (au moins 64 caractères) et de ne plus imposer de règles de composition (« au moins une majuscule, un chiffre… »).

## La phrase de passe : le meilleur compromis

Pour un secret à retenir, une [phrase de passe](/glossaire/#phrase-de-passe) de mots tirés au hasard est la solution la plus pratique. Chaque mot apporte un nombre fixe de bits, qui dépend de la taille de la liste :

| Liste | Bits par mot | 5 mots | 6 mots | 7 mots | 8 mots |
| --- | --- | --- | --- | --- | --- |
| 2 048 mots (liste française de BIP-39) | 11 | 55 bits | 66 bits | 77 bits | 88 bits |
| 7 776 mots (liste de l’EFF, en anglais) | 12,9 | 64,6 bits | 77,5 bits | 90,5 bits | 103,4 bits |

Une phrase comme `marbre ruche tunnel girafe ozone cumuler` (exemple à ne pas réutiliser) se retient en quelques jours et se tape sans hésiter. Avec une liste de 2 048 mots, 7 mots donnent 77 bits, proche du repère de 80 bits de la CNIL, qui cite d’ailleurs la phrase de passe d’au moins 7 mots comme option. 8 mots le dépassent.

Deux conditions sont indispensables :

1. **Les mots doivent être tirés au hasard**, par un générateur ou des dés. Une phrase que vous composez (« le chat de ma grand-mère dort ») est une citation, pas un tirage, et son entropie est très inférieure.
2. **Ne retouchez pas le tirage** pour le rendre plus joli. Écarter les mots qui ne vous plaisent pas réduit la liste, donc l’entropie.

Le [générateur de mots de passe](/generateur-de-mot-de-passe/) tire des phrases de passe dans la liste française de 2 048 mots, sans accents. Pour comparer en détail phrases et mots de passe aléatoires, voir [phrase de passe ou mot de passe : que choisir ?](/guides/phrase-de-passe-ou-mot-de-passe/).

## Et un mot de passe aléatoire en caractères ?

Un mot de passe de caractères tirés au hasard est aussi solide, mais plus difficile à retenir. Avec les 94 caractères imprimables de l’ASCII, chaque caractère apporte 6,55 bits : 12 caractères donnent 78,7 bits, 16 caractères 104,9 bits. C’est un bon choix pour les mots de passe que le gestionnaire retient à votre place, moins pour celui que vous devez taper de mémoire chaque jour, parfois sur un autre clavier.

## Ce qu’apporte Argon2id

Argon2id ne rend pas un mot de passe faible solide ; il rend chaque essai plus cher. C’est une fonction de dérivation de clé, décrite par la RFC 9106, qui transforme le mot de passe maître en clé de chiffrement en consommant volontairement beaucoup de mémoire et de temps. Un attaquant qui teste des milliards de mots de passe par seconde contre un simple hachage n’en teste plus qu’une petite fraction contre Argon2id bien réglé, et le besoin de mémoire limite l’intérêt des cartes graphiques et des circuits spécialisés.

L’ordre de grandeur reste dicté par l’entropie. Le tableau suivant donne le temps moyen pour trouver une phrase de passe (la moitié des possibilités) sous deux hypothèses de vitesse d’attaque, choisies pour l’illustration et non mesurées :

| Phrase (liste de 2 048 mots) | Entropie | À 10 000 essais par seconde | À 1 million d’essais par seconde |
| --- | --- | --- | --- |
| 4 mots | 44 bits | environ 28 ans | environ 3 mois |
| 5 mots | 55 bits | environ 57 000 ans | environ 570 ans |
| 6 mots | 66 bits | environ 117 millions d’années | environ 1,2 million d’années |
| 7 mots | 77 bits | environ 240 milliards d’années | environ 2,4 milliards d’années |

Chaque mot ajouté multiplie le temps par 2 048. Argon2id agit sur la vitesse d’essai ; la longueur agit sur le nombre d’essais. Les deux se combinent, mais seule la longueur dépend de vous.

## Ne jamais le réutiliser

Votre mot de passe maître ne doit servir nulle part ailleurs, ni sous une variante. S’il a déjà servi sur un site, il figure peut-être dans une fuite, et les listes de mots de passe fuités sont les premières testées par un attaquant. Ne l’envoyez à personne, ne le tapez pas sur un poste qui ne vous appartient pas, et ne le notez pas dans un fichier.

Il n’est pas nécessaire de le changer régulièrement : la CNIL et le NIST ont abandonné le renouvellement périodique pour les comptes ordinaires. Changez-le si vous pensez qu’il a été vu ou tapé sur un poste douteux.

## Prévoir l’oubli : le kit de recouvrement

Un mot de passe maître solide et non réinitialisable impose une issue de secours, préparée avant d’en avoir besoin. Deux solutions :

- **Un [kit de recouvrement](/glossaire/#kit-de-recouvrement) à parts**, si votre gestionnaire le propose : une clé de secours découpée en parts confiées à des personnes de confiance, dont un nombre choisi suffit à rouvrir le coffre.
- **Une copie papier** du mot de passe maître, rangée dans un endroit sûr, loin de vos appareils.

Pendant les premières semaines, tapez votre nouvelle phrase de passe chaque jour plutôt que d’utiliser un raccourci : c’est ainsi qu’elle se fixe.

## Windows Hello, Touch ID, clé FIDO2 : un confort, pas un remplacement

Le déverrouillage par empreinte, visage ou clé de sécurité évite de retaper le mot de passe maître, mais il ne le remplace pas. Dans la plupart des gestionnaires, le mot de passe maître reste valable et c’est lui qui protège une copie du fichier volée. Il doit donc rester aussi solide, même si vous le tapez moins souvent. Le risque d’un déverrouillage fréquent par empreinte est justement d’oublier le mot de passe maître : le kit de recouvrement prend alors tout son sens.

## Ce que fait Hirzla

Hirzla applique ces principes, avec quelques choix à connaître.

- **Longueur minimale.** L’application demande un mot de passe maître d’au moins 12 caractères. C’est un plancher, pas un objectif : visez une phrase de passe de 7 mots ou plus.
- **Argon2id.** Le mot de passe maître est dérivé par Argon2id avec au moins 64 Mio de mémoire et 3 passes ; les paramètres sont calibrés sur votre poste à la création du coffre, ce qui prend quelques secondes.
- **Générateur.** Le générateur intégré, tiré par le noyau, propose un mode phrase de passe sur la liste française de 2 048 mots (11 bits par mot) et affiche l’entropie obtenue.
- **Recouvrement.** Le kit de recouvrement découpe une clé de secours en 2 à 16 parts, avec le seuil de votre choix. Sans mot de passe maître et sans kit, le coffre est définitivement illisible.
- **Déverrouillage matériel.** Une clé FIDO2 avec l’extension `hmac-secret`, Windows Hello ou Touch ID peuvent ouvrir le coffre ; le mot de passe maître reste toujours valable. Windows Hello et Touch ID sont désactivés par défaut, parce qu’ils reposent sur une cryptographie classique qu’un futur ordinateur quantique pourrait attaquer ; leur activation passe par un avertissement.

La documentation décrit [la création du kit de recouvrement](https://phdhebde.github.io/Hirzla/utiliser/recouvrement/) et [le déverrouillage par Windows Hello, Touch ID ou une clé FIDO2](https://phdhebde.github.io/Hirzla/utiliser/deverrouillage/). La page [sécurité de Hirzla](/securite/) détaille la dérivation et le chiffrement du coffre.

## En résumé

- Tirez une phrase de passe au hasard : 7 mots ou plus dans une liste de 2 048 mots, 6 ou plus dans une liste de 7 776 mots.
- Ne la composez pas vous-même, ne retouchez pas le tirage, ne la réutilisez nulle part.
- Argon2id ralentit les essais ; la longueur reste votre vraie protection.
- Préparez un kit de recouvrement ou une copie papier rangée à part.
- Le déverrouillage par empreinte ou par clé est un confort ; gardez le mot de passe maître en mémoire.
