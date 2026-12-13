---
title: "Phrase de passe ou mot de passe ?"
h1: "Phrase de passe ou mot de passe : que choisir ?"
description: "Phrase de passe ou mot de passe aléatoire : l’entropie expliquée simplement, la saisie sur un autre clavier, et quel format choisir selon l’usage."
answer: "À entropie égale, une phrase de passe et un mot de passe aléatoire résistent aussi bien ; la différence est l’usage. Choisissez une phrase de passe pour ce que vous devez retenir ou taper vous-même, et un mot de passe aléatoire en caractères pour ce que votre gestionnaire retient et remplit à votre place."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 4
productLinks:
  - href: "/generateur-de-mot-de-passe/"
    label: "Générateur de mots de passe et de phrases de passe"
  - href: "/gestionnaire-de-mots-de-passe-open-source/"
    label: "Hirzla, gestionnaire de mots de passe open source"
  - href: "/post-quantique/"
    label: "Hirzla et la menace quantique"
related:
  - creer-un-mot-de-passe-maitre
  - choisir-un-gestionnaire-de-mots-de-passe
  - ordinateur-quantique-et-mots-de-passe
sources:
  - label: "CNIL, Mots de passe : recommandations pour maîtriser sa sécurité (2022)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "Liste française de BIP-39 (2 048 mots)"
    href: "https://github.com/bitcoin/bips/blob/master/bip-0039/french.txt"
  - label: "EFF, Dice-Generated Passphrases (liste de 7 776 mots)"
    href: "https://www.eff.org/dice"
  - label: "Hirzla, ADR 0068 : générateur de mots de passe, modes, règles, entropie, profils"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md"
---

## La différence en une phrase

Un mot de passe est une suite de caractères ; une phrase de passe est une suite de mots. Les deux peuvent être tirés au hasard, et c’est le hasard du tirage, mesuré en bits d’entropie, qui fait leur solidité, pas leur forme.

| | Mot de passe aléatoire | Phrase de passe aléatoire |
| --- | --- | --- |
| Exemple | `q7#Vt2!mRz9kLp4w` | `marbre ruche tunnel girafe ozone cumuler` |
| Unité tirée | Un caractère | Un mot |
| Bits par unité | 6,55 (94 caractères ASCII imprimables) | 11 (liste de 2 048 mots) |
| Longueur pour environ 80 bits | 13 caractères | 8 mots (88 bits) ; 7 mots donnent 77 bits |
| Se retient | Difficilement | Facilement |
| Se tape, se dicte | Lentement, avec des erreurs | Vite, sans ambiguïté |
| Accepté par tous les sites | Le plus souvent | Pas toujours (longueur maximale, espaces) |

Les exemples ci-dessus ont été publiés : ne les utilisez pas.

## L’entropie, simplement

L’entropie mesure le nombre de possibilités parmi lesquelles un secret a été tiré. Un secret de *n* bits est un tirage parmi 2*ⁿ* possibilités ; chaque bit ajouté double le nombre d’essais nécessaires pour le trouver.

Le calcul est une multiplication : pour un tirage uniforme, l’entropie est la longueur multipliée par le logarithme en base 2 de la taille de l’ensemble où chaque unité est tirée.

- Un caractère parmi 94 : log₂(94) ≈ 6,55 bits. 16 caractères : 104,9 bits.
- Un caractère parmi 62 (lettres et chiffres) : 5,95 bits. 14 caractères : 83,4 bits.
- Un mot parmi 2 048 : log₂(2 048) = 11 bits exactement. 6 mots : 66 bits.
- Un mot parmi 7 776 : log₂(7 776) ≈ 12,9 bits. 6 mots : 77,5 bits.
- Un chiffre : log₂(10) ≈ 3,32 bits. Un code PIN de 6 chiffres : 19,9 bits.

Ce calcul suppose que **chaque unité est tirée au hasard**. Il ne s’applique pas à un mot de passe ou à une phrase que vous inventez : un attaquant ne teste pas toutes les combinaisons, il teste d’abord les mots du dictionnaire, les dates, les substitutions classiques et les mots de passe déjà fuités. La CNIL, qui raisonne elle aussi en entropie, retient environ 80 bits comme niveau minimal pour un mot de passe utilisé seul.

## Quand préférer une phrase de passe

La phrase de passe est le bon choix pour tout secret qu’un humain doit retenir, taper ou dicter.

- **Le mot de passe maître** de votre gestionnaire, que vous tapez chaque jour de mémoire. Voir [créer un mot de passe maître solide](/guides/creer-un-mot-de-passe-maitre/).
- **La session de votre poste**, qui ne peut pas être remplie par le gestionnaire.
- **Un secret qu’on se transmet de vive voix**, comme le mot de passe d’un fichier chiffré remis à un collègue : des mots se dictent sans « c’est un zéro ou un O ? ».
- **Une console sans copier-coller** : BIOS, console de machine virtuelle, accès à distance de secours.

## Quand préférer un mot de passe en caractères

Le mot de passe aléatoire en caractères est le bon choix pour tout ce que votre gestionnaire retient et remplit à votre place. Vous ne le lisez jamais ; sa difficulté à retenir n’a pas d’importance, et il entre dans les limites de longueur de la plupart des sites. Pour un compte en ligne ordinaire, 20 à 24 caractères aléatoires suffisent largement.

Certains services imposent encore des règles (longueur maximale, symboles interdits ou obligatoires). Le NIST demande aux sites de ne plus imposer de règles de composition et d’accepter au moins 64 caractères, mais tous ne l’appliquent pas : un bon générateur doit pouvoir s’y adapter sans affaiblir le résultat en silence.

## Taper un secret sur un autre clavier

La disposition du clavier est un piège réel : un secret qui se tape bien en AZERTY peut devenir impossible à saisir en QWERTY, ou l’inverse. Le problème apparaît quand la disposition active ne correspond pas aux touches imprimées : console de démarrage ou de BIOS, machine virtuelle, prise en main à distance, poste à l’étranger.

- **Les accents** (é, è, ç) n’existent pas sur tous les claviers et sont refusés par certains sites. Une phrase de passe sans accents évite le problème, sans perte d’entropie si la liste est construite ainsi.
- **Les lettres a, q, z, w et m** changent de place entre AZERTY et QWERTY. Les 21 autres lettres de chaque casse sont au même endroit.
- **Les chiffres** demandent la touche majuscule en AZERTY, pas en QWERTY.
- **Les symboles** ne sont pas au même endroit d’un système à l’autre.

Une phrase de passe sans accents règle le premier point, pas les suivants : elle contient presque toujours un *a* ou un *m*. Pour un secret qui doit se taper correctement quelle que soit la disposition, il faut un mot de passe limité aux lettres qui ne bougent pas, et plus long pour compenser.

## Le générateur de Hirzla : cinq modes

Le générateur de Hirzla propose cinq modes, pour choisir la forme adaptée à chaque usage. Les valeurs sont tirées par le noyau, à partir de l’aléa du système, de façon uniforme : un candidat qui enfreint une règle est jeté et retiré en entier, jamais « corrigé ».

| Mode | Unités tirées | Bornes | Bits par unité |
| --- | --- | --- | --- |
| Caractères | Caractères des familles choisies (minuscules, majuscules, chiffres, symboles) | 8 à 256 caractères | Selon les familles |
| Phrase de passe | Mots de la liste française de BIP-39, sans accents | 3 à 32 mots | 11 |
| Prononçable | Syllabes consonne-voyelle, par blocs de trois séparés par `-` | 4 à 128 syllabes | 6,4 (85 syllabes) |
| Code PIN | Chiffres | 4 à 12 chiffres | 3,32 |
| Modèle | Une position par caractère du modèle (`a`, `A`, `9`, `#`, `*`) | 256 octets au plus | Selon la position |

Quelques précisions utiles :

- **Phrase de passe.** La liste compte 2 048 mots de 5 à 8 lettres, distincts dès leurs quatre premières lettres une fois les accents retirés. Le séparateur, la majuscule initiale et un nombre de 1 à 4 chiffres placé au hasard sont réglables.
- **Règles.** « Écarter les caractères qui se confondent » retire `0 O o 1 l I`. « Mêmes touches en AZERTY et en QWERTY » ne garde que les 21 lettres de chaque casse qui ne bougent pas et écarte tous les chiffres et symboles. « Aucun caractère répété à la suite », « Commencer par une lettre » et, pour le PIN, « Aucune suite montante ou descendante » complètent la liste.
- **Entropie exacte.** L’entropie affichée est calculée sur ce que les règles laissent réellement passer, pas estimée. Elle est donnée face à une recherche classique, et divisée par deux face à une recherche quantique (algorithme de Grover).
- **Pas d’ajustement silencieux.** Un réglage contradictoire est refusé plutôt que corrigé, pour que le résultat ne soit jamais plus faible que ce que l’écran affiche.

## Les profils intégrés

Cinq profils remplissent les réglages d’un clic. Leur entropie est celle du tirage réel, règles comprises :

| Profil | Réglages | Entropie | Cible |
| --- | --- | --- | --- |
| Par défaut | 24 caractères, quatre familles (2 au moins de chacune), symboles `!#$%&*+-=?@^_`, sans ambigus, sans répétition, lettre en tête | 145,1 bits | 128 bits |
| Longue durée | 40 caractères, quatre familles, symboles par défaut, aucune règle | 259,6 bits | 256 bits |
| Site capricieux | 16 caractères, quatre familles, symboles `-_!`, sans répétition, lettre en tête | 94,6 bits | 80 bits |
| Wi-Fi | 20 lettres et chiffres, sans ambigus | 116,0 bits | 80 bits |
| Compte de service | 32 caractères, quatre familles, symboles `-_.+=^~`, sans répétition | 194,7 bits | 128 bits |

Le profil « longue durée » vise 256 bits pour qu’il en reste 128 face à une recherche quantique. En phrase de passe, la même cible demande 24 mots (264 bits) : c’est là que le mot de passe en caractères garde l’avantage de la compacité. Pour la question quantique en général, voir [ordinateur quantique et mots de passe](/guides/ordinateur-quantique-et-mots-de-passe/).

Le [générateur de mots de passe du site](/generateur-de-mot-de-passe/) permet d’essayer ces formats. Dans l’application, le générateur est décrit dans [la documentation sur les secrets](https://docs.hirzla.fr/utiliser/secrets/), et le détail des règles et du calcul d’entropie dans l’ADR 0068, cité en sources.

## Pourquoi pas une liste de mots plus longue ?

Une liste plus longue donne plus de bits par mot : 12,9 bits pour la liste de 7 776 mots de l’EFF, contre 11 pour celle de 2 048 mots. Il faut alors un mot de moins pour une même entropie. Hirzla utilise la liste française de BIP-39 parce qu’aucune liste française de 7 776 mots n’a, à ce jour, une licence et des règles de construction aussi claires. Avec 2 048 mots, ajoutez simplement un mot : 7 mots donnent 77 bits, 8 mots 88 bits.

## En résumé

- La forme ne compte pas ; l’entropie d’un tirage au hasard compte.
- Phrase de passe pour ce que vous retenez, tapez ou dictez ; caractères aléatoires pour ce que le gestionnaire remplit.
- Visez environ 80 bits pour un secret qui doit résister seul : 7 à 8 mots dans une liste de 2 048 mots, 13 caractères ASCII ou plus.
- Pour un clavier inconnu, évitez les accents, et pour une sûreté complète limitez-vous aux lettres qui ne bougent pas entre AZERTY et QWERTY.
