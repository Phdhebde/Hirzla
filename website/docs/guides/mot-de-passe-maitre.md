---
title: Choisir un mot de passe maître
description: "Choisir un mot de passe maître solide pour votre gestionnaire de mots de passe : phrase de passe aléatoire, générateur, Argon2id, kit de recouvrement."
---

# Choisir un mot de passe maître

Le mot de passe maître est la clé de votre coffre Hirzla. Le meilleur choix est une **phrase de
passe d'au moins six mots tirés au hasard** par un générateur, apprise par cœur, utilisée
nulle part ailleurs, et doublée d'un **kit de recouvrement** au cas où vous l'oublieriez. Cette
page explique pourquoi, et comment faire avec Hirzla.

## Pourquoi il compte autant

Votre coffre est un fichier chiffré sur votre poste. Quelqu'un qui en obtient une copie (vol de
l'ordinateur, sauvegarde mal rangée, logiciel malveillant) peut essayer des mots de passe sur
cette copie autant qu'il le veut, sans passer par Hirzla.

Hirzla ralentit chaque essai, mais ne peut pas compenser un mot de passe facile à deviner :

- **Argon2id.** Le mot de passe maître passe par Argon2id, une fonction volontairement lente et
  gourmande en mémoire. À la création du coffre, Hirzla la calibre sur votre poste pour qu'une
  dérivation prenne environ une seconde, avec jusqu'à 1 Gio de mémoire (64 Mio au minimum). Un
  attaquant paie ce coût à chaque essai.
- **Attente après des échecs.** Après trois échecs, le noyau impose une attente
  croissante, jusqu'à 300 secondes. Cette protection ne vaut que pour les essais faits
  par Hirzla, pas pour une copie volée du fichier.

!!! warning "Limite"
    Sans [coffre lié au poste](../utiliser/deverrouillage.md), une copie du fichier du coffre
    n'est protégée que par Argon2id et par la force de votre mot de passe maître. Le coffre lié
    au poste, qui combine le mot de passe à la puce de l'ordinateur, n'existe aujourd'hui que
    sous macOS et en ligne de commande (`hirzla methods bind`).

## Les bons réflexes

1. **Tirez-le au hasard.** Un mot de passe que vous inventez suit des habitudes (prénom, date,
   citation, substitution de lettres par des chiffres) que les outils d'attaque connaissent. Le
   hasard d'un générateur n'en a pas.
2. **Préférez une phrase de passe.** Plusieurs mots courants, séparés, se retiennent et se
   tapent mieux qu'une suite de symboles de même force.
3. **Visez la longueur.** Chaque mot de plus multiplie le travail de l'attaquant. Hirzla exige
   au moins 12 caractères ; une phrase de six mots les dépasse largement.
4. **Ne le réutilisez jamais.** Le mot de passe maître ne sert qu'à Hirzla : ni votre session,
   ni votre messagerie, ni un ancien gestionnaire.
5. **Ne le stockez pas sur un ordinateur.** Pas dans un fichier, pas dans un autre
   gestionnaire, pas dans une note du téléphone.
6. **Prévoyez l'oubli** avec un kit de recouvrement (voir plus bas), plutôt qu'avec un papier
   collé sous le clavier.

## Générer une phrase de passe avec Hirzla

Le générateur de Hirzla a un mode **Phrase de passe** qui tire des mots dans une liste
française de 2 048 mots embarquée dans le logiciel. Chaque mot tiré uniformément dans 2 048
apporte 11 bits d'entropie ; la jauge du générateur affiche le total, face à une recherche
classique et face à une recherche quantique.

### Avant de créer le coffre : la ligne de commande

Le générateur fonctionne sans coffre. Dans un terminal :

```sh
hirzla gen --mode phrase 7 --stdout
```

- `7` est le nombre de mots (6 par défaut, de 3 à 32) ;
- `--separateur C` change le séparateur (tiret par défaut) ;
- `--chiffres N` ajoute un nombre de N chiffres (0 à 4) ;
- `--majuscule` met une majuscule au début de chaque mot.

L'entropie est écrite sur la sortie d'erreur. Sans `--stdout`, la phrase va dans le
presse-papiers, effacé après le délai réglé.

### Pour changer de mot de passe maître : l'application

1. Ouvrez votre coffre, puis **Générateur** dans la barre de gauche (++ctrl+g++).
2. Choisissez le mode **Phrase de passe**.
3. Réglez le **Nombre de mots (3 à 32)**, le **Séparateur**, les **Chiffres ajoutés (0 à 4)**
   et, si vous voulez, **Majuscule au début de chaque mot**.
4. Cliquez sur **Générer** jusqu'à obtenir une phrase que vous pensez pouvoir retenir. Ne la
   modifiez pas à la main : vous lui retireriez du hasard.
5. Allez dans Réglages › Sécurité › Mot de passe maître, saisissez le **Mot de passe actuel**,
   la nouvelle phrase et sa **Confirmation**, puis cliquez sur **Changer le mot de passe**.

![Générateur de Hirzla en mode phrase de passe, avec la jauge d'entropie](../assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Générateur de Hirzla en mode phrase de passe, avec la jauge d'entropie](../assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Changer le mot de passe maître ne rechiffre pas vos secrets : le noyau rescelle la clé du coffre
sous le nouveau mot de passe, et l'ancien n'ouvre plus le coffre.

## Le retenir

- Tapez-le plusieurs fois par jour pendant la première semaine : verrouillez le coffre
  (++ctrl+l++) et rouvrez-le.
- Imaginez une scène qui relie les mots dans leur ordre.
- Gardez-en une copie papier provisoire en lieu sûr, puis détruisez-la quand vous le
  connaissez, une fois le kit de recouvrement créé.

## Prévoir l'oubli : le kit de recouvrement

Personne ne peut réinitialiser votre mot de passe maître : il n'est stocké nulle part, et le
mode Self n'a pas de serveur. Le **kit de recouvrement** est le seul recours.

Le kit découpe une clé de secours en plusieurs parts (fichiers `.hirzla-part`) ; un nombre
minimal d'entre elles rouvre le coffre et impose un nouveau mot de passe maître. À la création
du coffre, Hirzla propose 3 parts dont 2 suffisent ; dans Réglages › Sécurité › Kit de
recouvrement, vous choisissez de 2 à 16 parts.

Remettez chaque part à une personne ou un lieu différent (clé USB, coffre papier), puis effacez
les fichiers du dossier où Hirzla les a écrits. Détails :
[Kit de recouvrement et mot de passe maître](../utiliser/recouvrement.md).

## Et Windows Hello, Touch ID, une clé FIDO2 ?

Ces méthodes ouvrent le coffre plus vite au quotidien, mais elles **ne remplacent pas** le mot
de passe maître : il reste toujours valable, et il est la protection d'une copie du fichier.
Windows Hello et Touch ID reposent sur des algorithmes classiques et sont désactivés par
défaut. Voir [Verrouiller et déverrouiller](../utiliser/deverrouillage.md).

## Voir aussi

- [Cryptographie post-quantique](../securite/cryptographie.md), pour le détail d'Argon2id
- [Modèle de menace et limites](../securite/modele-de-menace.md)
