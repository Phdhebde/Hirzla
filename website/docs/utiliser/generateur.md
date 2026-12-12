---
title: Générateur de mots de passe
description: Générer un mot de passe robuste, une phrase de passe en français ou un code PIN avec Hirzla, et lire son entropie face à une recherche quantique.
---

# Générateur de mots de passe

Le générateur de Hirzla tire des mots de passe, des phrases de passe, des valeurs prononçables,
des codes PIN ou des valeurs selon un modèle. Chaque valeur est tirée uniformément par le noyau, sur
l'aléa du système, et la jauge indique son entropie, y compris face à un ordinateur quantique.
Par défaut, il produit 24 caractères, soit plus de 128 bits d'entropie.

Ouvrez-le par **Générateur**, dans le volet de gauche, ou par ++ctrl+g++ (++cmd+g++ sous macOS).

![Générateur en mode Caractères, profil Par défaut : valeur, robustesse de 147 bits et réglages](../assets/captures/generateur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Générateur en mode Caractères, profil Par défaut : valeur, robustesse de 147 bits et réglages](../assets/captures/generateur-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Générer et utiliser une valeur

1. Choisissez un mode en haut : **Caractères**, **Phrase de passe**, **Prononçable**, **Code
   PIN** ou **Modèle**.
2. Choisissez un profil, ou ajustez les réglages : une nouvelle valeur est tirée à chaque
   changement.
3. Utilisez la valeur :
    - **Générer** en tire une autre ;
    - **Copier** la copie, avec effacement du presse-papiers après le délai réglé (30 secondes par
      défaut) ;
    - **Créer un secret avec** ouvre « Nouveau secret », mot de passe déjà rempli ;
    - **Générer un lot de 10** affiche dix valeurs, chacune avec son bouton de copie.

Dans la valeur affichée, les chiffres et les symboles se distinguent des lettres par leur couleur.
Les valeurs tirées sont oubliées quand vous quittez la vue ou que le coffre se verrouille.

### Depuis le formulaire d'un secret

Dans « Nouveau secret » ou « Modifier le secret », le bouton **Générer** du champ mot de passe
ouvre un générateur rapide (depuis la version 2.1.0) : choisissez un profil, puis **Autre valeur**
ou **Utiliser**. L'entropie de la valeur s'affiche dessous.

## Les cinq modes

| Mode | Réglages | Par défaut |
| --- | --- | --- |
| Caractères | « Longueur » de 8 à 256 ; familles **Minuscules**, **Majuscules**, **Chiffres**, **Symboles**, chacune avec un nombre minimal (« Au moins ») ; « Symboles autorisés » ; « Caractères exclus » ; règles | 24 caractères, quatre familles |
| Phrase de passe | « Nombre de mots (3 à 32) » ; « Séparateur » : Tiret, Point, Tiret bas, Virgule, Espace ; « Chiffres ajoutés (0 à 4) » ; « Majuscule au début de chaque mot » | 6 mots, tiret, 1 chiffre |
| Prononçable | « Nombre de syllabes (4 à 128) » ; « Chiffres ajoutés (0 à 4) » ; « Majuscule au début » ; « Écarter les caractères qui se confondent » | 12 syllabes, 2 chiffres |
| Code PIN | « Nombre de chiffres (4 à 12) » ; « Aucun chiffre répété à la suite » ; « Aucune suite montante ou descendante » (123, 987) | 6 chiffres |
| Modèle | Un motif ; « Symboles autorisés » ; « Caractères exclus » ; règles | `Aa-9999-aaa-AA` |

Les règles du mode Caractères :

- « Écarter les caractères qui se confondent » (`0 O o`, `1 l I`) ;
- « Mêmes touches en AZERTY et en QWERTY » (lettres seulement), utile pour une saisie au clavier
  sur un poste inconnu ;
- « Commencer par une lettre » ;
- « Aucun caractère répété à la suite ».

### Phrase de passe

Les mots viennent d'une liste française de 2 048 mots embarquée dans le noyau (la liste BIP-39
française) : chaque mot apporte 11 bits d'entropie. Les six mots du réglage par défaut en
apportent 66 ; il en faut 12 pour dépasser 128 bits. La jauge tient compte des chiffres ajoutés et
des options.

![Générateur en mode Phrase de passe, avec un lot de dix phrases](../assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Générateur en mode Phrase de passe, avec un lot de dix phrases](../assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Modèle

Chaque caractère du modèle fixe la nature d'une position :

| Caractère | Tiré parmi |
| --- | --- |
| `a` | une minuscule |
| `A` | une majuscule |
| `9` | un chiffre |
| `#` | un symbole |
| `*` | l'une des quatre familles |
| `\x` | le caractère `x` lui-même |

La ponctuation et l'espace restent tels quels. Le modèle `Aa-9999-aaa-AA` donne par exemple
`Kp-4071-mzr-QD`.

## Les profils

Un profil remplit les réglages du mode Caractères ; vous pouvez ensuite les ajuster (le profil est
alors désélectionné). Le générateur s'ouvre sur « Par défaut ».

| Profil | Réglages | Objectif |
| --- | --- | --- |
| Par défaut | 24 caractères, au moins 2 de chaque famille, symboles `!#$%&*+-=?@^_`, sans caractères qui se confondent, sans répétition, commence par une lettre | 128 bits |
| Longue durée, 256 bits | 40 caractères, au moins 1 de chaque famille | 256 bits |
| Site capricieux | 16 caractères, symboles `-_!`, sans répétition, commence par une lettre | 80 bits |
| Wi-Fi, sans ambiguïté | 20 caractères, sans symboles, sans caractères qui se confondent | 80 bits |
| Compte de service | 32 caractères, symboles `-_.+=^~`, sans répétition | 128 bits |

## Lire l'entropie

La carte **Robustesse** donne l'entropie de la valeur tirée, en bits, une fois les règles
appliquées :

| Ligne | Sens |
| --- | --- |
| Tirages possibles | La taille du jeu de départ : par exemple « 70 caractères, 24 positions » |
| Face à une recherche classique | L'entropie complète |
| Face à une recherche quantique (Grover) | Environ la moitié |

La jauge va de 0 à 256 bits. Son repère marque l'objectif du profil (« Objectif du profil :
128 bits ») ou, sans profil, « Repère : 128 bits » ; la jauge change de couleur sous ce repère.

Un calculateur quantique divise par deux l'entropie utile d'un secret tiré au hasard (algorithme de
Grover). C'est pourquoi le profil « Longue durée » vise 256 bits : il en garde 128 dans ce cas.
Pour le choix d'un mot de passe maître, que vous devez retenir, voir
[Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md).

## Dans l'extension de navigateur

La fenêtre de l'extension a son propre générateur, plus simple : « Longueur » de 8 à 128 (20 par
défaut), case « Symboles », bouton **Générer**, et **Utiliser sur cette page** pour remplir le
champ du nouveau mot de passe. Il n'a ni mode ni profil. Voir
[Remplir et enregistrer dans le navigateur](navigateur.md).

## En ligne de commande

```sh
hirzla gen                                   # 24 caractères, copiés
hirzla gen 32 --sans-symboles
hirzla gen 8 --mode phrase --separateur . --majuscule
hirzla gen 8 --mode pin --sans-suite
hirzla gen --modele "Aa-9999-aaa-AA"
hirzla gen --profil longue-duree
```

L'entropie s'affiche sur la sortie d'erreur. Voir
[Secrets, TOTP, connexions, générateur](../cli/secrets.md) et
l'[ADR 0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md).
