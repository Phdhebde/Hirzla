---
title: Kit de recouvrement et mot de passe maître
description: Prévoir l'oubli du mot de passe maître avec un kit de recouvrement en plusieurs parts, rouvrir le coffre-fort avec le kit et changer le mot de passe.
---

# Kit de recouvrement et mot de passe maître

Sans mot de passe maître ni kit de recouvrement, un coffre Hirzla ne peut pas être rouvert :
personne, pas même l'éditeur, ne détient de clé de secours. Le kit de recouvrement partage une
clé de secours en plusieurs parts ; un nombre choisi de ces parts, réunies, rouvre le coffre
et impose un nouveau mot de passe maître. Disponible depuis la version 1.0.0 (ADR 0034).

## Comment fonctionne le kit

- Vous choisissez **n** parts à créer et **t** parts nécessaires, de 2 à 16 (par défaut 3 parts,
  dont 2 nécessaires). Toute combinaison de t parts rouvre le coffre ; t − 1 parts ne révèlent
  rien.
- Chaque part est un fichier `.hirzla-part`, propre à ce coffre et à ce kit. Le coffre ne garde
  pas la clé de secours elle-même.
- Un coffre a **un kit au plus**. En créer un nouveau remplace l'ancien : les anciennes parts
  n'ouvrent plus le coffre.
- Le kit reste valable après usage, et un changement de mot de passe maître ne le change pas.
- L'existence d'un kit et ses nombres t et n sont lisibles dans l'en-tête du coffre, sans le
  déverrouiller : c'est ce qui permet d'afficher « Ouvrir avec le kit » sur un coffre
  verrouillé.

!!! warning "t parts valent le mot de passe maître"
    Réunies, t parts ouvrent le coffre comme le mot de passe. Remettez chaque part à une
    personne de confiance différente, ou rangez-les dans des lieux distincts (clé USB dans un
    coffre, enveloppe scellée). Ne gardez pas t parts au même endroit, ni sur le poste.

## Créer le kit

Le parcours de création du coffre le propose à l'étape « Prévoyez l'oubli du mot de passe
maître », avec **Créer le kit de recouvrement…** : 3 parts, dont 2 nécessaires.

![Étape Prévoyez l'oubli du mot de passe maître du premier lancement](../assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Étape Prévoyez l'oubli du mot de passe maître du premier lancement](../assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Pour choisir les nombres, ou si vous avez cliqué sur « Plus tard, depuis les réglages » :

1. Ouvrez **Réglages › Sécurité › Kit de recouvrement**.
2. Réglez **Parts à créer** (n) et **Parts nécessaires** (t).
3. Cliquez sur **Créer le kit…** (ou **Remplacer le kit…** si un kit existe, après
   confirmation) et choisissez un dossier.
4. L'application affiche « Kit N créé : t parts sur n rouvrent le coffre. » et la liste des
   fichiers écrits, lisibles par votre seul compte.
5. Remettez chaque part à une personne différente, puis effacez les fichiers de ce dossier.

![Carte Kit de recouvrement des réglages, avec un kit en place](../assets/captures/kit-de-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Kit de recouvrement des réglages, avec un kit en place](../assets/captures/kit-de-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La carte indique « Kit N en place : t parts sur n rouvrent le coffre. » ou, sans kit, « Aucun
kit de recouvrement : sans le mot de passe maître, le coffre ne peut pas être rouvert. ».
**Retirer le kit** le supprime : ses parts n'ouvrent plus le coffre.

## Ouvrir le coffre avec le kit

1. Réunissez au moins t parts et copiez-les sur le poste.
2. Sur l'écran « Ouvrir le coffre », cliquez sur **Mot de passe perdu ? Ouvrir avec le kit de
   recouvrement** (le lien n'apparaît que si un kit existe).
3. Cliquez sur **Choisir les parts…** et sélectionnez les fichiers `.hirzla-part`.
4. Saisissez un **Nouveau mot de passe maître** (12 caractères au moins) et sa **Confirmation**.
5. Cliquez sur **Ouvrir le coffre**. L'application annonce « Coffre ouvert avec le kit de
   recouvrement. Votre nouveau mot de passe maître est en place. ».

![Dialogue Ouvrir avec le kit de recouvrement : parts choisies et nouveau mot de passe](../assets/captures/ouvrir-avec-le-kit-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue Ouvrir avec le kit de recouvrement : parts choisies et nouveau mot de passe](../assets/captures/ouvrir-avec-le-kit-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Le noyau vérifie chaque part avant de l'utiliser : une part d'un autre coffre, d'un ancien kit
ou modifiée est refusée. Un échec compte comme un échec de déverrouillage, avec la même attente
imposée après plusieurs essais. Effacez ensuite les parts du poste.

## Changer le mot de passe maître

1. Ouvrez **Réglages › Sécurité › Mot de passe maître**.
2. Saisissez le **Mot de passe actuel**, le **Nouveau mot de passe** (12 caractères au moins)
   et sa **Confirmation**.
3. Cliquez sur **Changer le mot de passe**. L'application annonce « Mot de passe maître
   changé. ».

Le noyau rescelle la clé du coffre sous le nouveau mot de passe ; vos secrets ne sont pas
rechiffrés. L'ancien mot de passe n'ouvre plus le coffre. Le kit de recouvrement reste
valable : si vous changez de mot de passe parce qu'une part a pu être compromise, créez aussi
un nouveau kit. Pour choisir un bon mot de passe, voyez le guide
[Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md).

## En ligne de commande

```sh
hirzla recovery status                         # kit en place, t et n
hirzla recovery create 2 3 ~/parts-hirzla      # t = 2, n = 3, dossier de sortie
hirzla recovery unlock part1.hirzla-part part2.hirzla-part
hirzla recovery remove
hirzla passwd                                  # changer le mot de passe maître
```

Voir [Coffres, déverrouillage, recouvrement](../cli/coffre.md).

## Mode Serveur et coffre lié au poste

- Le kit rouvre le **coffre local** de ce poste. Les casiers partagés d'un serveur suivent leurs
  propres règles (rôles, quorum) : le kit ne donne aucun droit de plus sur eux.
- Un coffre lié à un poste (`hirzla methods bind`, macOS) ne s'ouvre sur un autre appareil
  qu'avec le kit. Voir [Verrouiller et déverrouiller](deverrouillage.md).
