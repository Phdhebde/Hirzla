---
title: Référence des réglages
description: Tous les réglages de l'application Hirzla, onglet par onglet (Général, Sécurité, Données) et dans la vue Serveur, avec leurs valeurs par défaut.
---

# Référence des réglages

!!! info "Prochaine version"

    Les onglets deviennent des rubriques, dans une colonne : Général, Raccourcis clavier et Mise à
    jour pour ce poste ; Sécurité, Importer et exporter (l'ancien onglet Données) et Suppression
    pour le coffre ; Serveur, Vos appareils, Accords et Organisation pour le partage. Un choix est
    enregistré aussitôt, sans bouton **Enregistrer les réglages**.

Cette page liste chaque réglage de l'application de poste Hirzla 2.3.0, avec sa valeur par défaut
et l'endroit où il est gardé. Ouvrez **Réglages** dans le volet de gauche : trois onglets,
**Général**, **Sécurité** et **Données**, se parcourent à la souris ou avec ++arrow-left++ et
++arrow-right++. Les réglages du mode Serveur sont dans la vue **Serveur**.

Les réglages sont gardés à trois endroits :

| Où | Ce qui y est gardé | Portée |
| --- | --- | --- |
| Dans le coffre | Verrouillage, presse-papiers, veille, session | Le coffre, quel que soit le poste qui l'ouvre |
| Sur ce poste (`preferences.json`) | Langue, zone de notification, avertissements de saisie, autorisation de Windows Hello / Touch ID | Ce poste |
| Sur ce poste (`mise-a-jour.json`) | Recherche des nouvelles versions et sa source | Ce poste |
| Dans la fenêtre de l'application | Thème, durée d'affichage, synchronisation automatique, bloc « Bien démarrer » masqué | Ce poste |

![Réglages, onglet Général : cartes Affichage et Sur ce poste](../assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Réglages, onglet Général : cartes Affichage et Sur ce poste](../assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Onglet Général

### Affichage

| Réglage | Choix | Par défaut |
| --- | --- | --- |
| Langue | Système, Français, English, Español, Italiano, Deutsch | Système |
| Thème | Celui du système, Clair, Sombre | Celui du système |
| Durée d'affichage d'un secret révélé | 5, 10, 15 ou 30 secondes | 15 secondes |

Le thème et la durée d'affichage s'appliquent aussitôt. Changer de langue recharge la fenêtre ;
le coffre reste dans son état. « Système » suit la langue du système ; quand ce n'est aucune des
cinq langues, l'interface est en anglais. La langue choisie vaut aussi pour la ligne de
commande, sauf si `HIRZLA_LANG` ou les variables de langue du système en donnent une.

### Sur ce poste

| Réglage | Choix | Par défaut |
| --- | --- | --- |
| Garder Hirzla dans la zone de notification | Coché ou non | Coché |
| Applications sans avertissement de saisie | Liste des applications pour lesquelles vous avez coché « Ne plus m'avertir pour cette application » | Vide |

Coché, fermer la fenêtre la masque sans verrouiller le coffre ; décoché, fermer la fenêtre
verrouille le coffre et arrête Hirzla. Sur un bureau sans zone de notification, l'aide indique
« Ce bureau n'a pas de zone de notification : fermer la fenêtre verrouille le coffre et arrête
Hirzla. ». Voir [Verrouiller et déverrouiller](deverrouillage.md).

Dans la liste des applications, **Avertir de nouveau** rétablit l'avertissement pour une
application, **Avertir de nouveau pour toutes** pour toutes. Voir
[Saisie automatique](saisie-automatique.md).

![Carte Sur ce poste : zone de notification et applications sans avertissement de saisie](../assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Sur ce poste : zone de notification et applications sans avertissement de saisie](../assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Mise à jour

| Réglage | Choix | Par défaut |
| --- | --- | --- |
| Rechercher les nouvelles versions | Coché ou non | Décoché : Hirzla ne contacte aucun serveur |
| Source de mise à jour | Adresse `https://` qui finit par `/` | Page des versions publiées sur GitHub |

**Rechercher maintenant** interroge la source tout de suite. Une politique d'organisation ou le
fichier `mise-a-jour.conf` du poste peut imposer ou interdire la source : la carte l'indique
(« Réglage fixé par votre organisation. »). Voir
[Mettre à jour](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Onglet Sécurité

### Coffre

| Réglage | Choix | Par défaut |
| --- | --- | --- |
| Verrouillage automatique après inactivité | 1, 2, 5, 10, 15 ou 30 minutes, 1, 4 ou 8 heures | 5 minutes |
| Effacement du presse-papiers après une copie | 10, 20 ou 30 secondes, 1, 2 ou 5 minutes | 30 secondes |
| Verrouiller aussi le coffre : à la mise en veille du poste | Coché ou non | Coché |
| Verrouiller aussi le coffre : au verrouillage de votre session | Coché ou non | Coché |

Cliquez sur **Enregistrer les réglages** (« Réglages du coffre enregistrés. »). Ces réglages sont
enregistrés dans le coffre. Le coffre est aussi verrouillé quand vous quittez Hirzla.

La carte affiche aussi la « Version du noyau » et la « Version de l'application ».

En ligne de commande, `hirzla settings` accepte des valeurs hors de ces listes : verrouillage de
30 secondes à 24 heures, presse-papiers de 5 à 600 secondes. Une telle valeur apparaît telle quelle
dans la liste de l'application.

![Carte Coffre : verrouillage après 5 minutes, presse-papiers 30 secondes, veille et session cochées](../assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Coffre : verrouillage après 5 minutes, presse-papiers 30 secondes, veille et session cochées](../assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

En mode Serveur, une politique d'organisation peut plafonner le délai de verrouillage et celui
de l'effacement du presse-papiers : la valeur la plus stricte s'applique, et le réglage du coffre
n'est pas réécrit. Voir [Types de compte et politique d'organisation](../equipe/organisation.md).

### Mot de passe maître

Champs « Mot de passe actuel », « Nouveau mot de passe » (12 caractères au moins) et
« Confirmation », bouton **Changer le mot de passe**. Le noyau rescelle la clé du coffre ; vos
secrets ne sont pas rechiffrés, et l'ancien mot de passe n'ouvre plus le coffre.

### Déverrouillage

| Élément | Par défaut |
| --- | --- |
| Liste des méthodes et leur état | Mot de passe maître seul, « Toujours valable » |
| Autoriser Windows Hello / Touch ID | Décoché (gardé sur ce poste) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… | Selon ce que le poste permet |
| Retirer | Sur la dernière méthode seulement |

Voir [Verrouiller et déverrouiller](deverrouillage.md).

### Kit de recouvrement

| Réglage | Bornes | Par défaut |
| --- | --- | --- |
| Parts à créer | 2 à 16 | 3 |
| Parts nécessaires | 2 à 16 | 2 |

**Créer le kit…** écrit les parts dans un dossier choisi ; il devient **Remplacer le kit…** quand un
kit existe. **Retirer le kit** le supprime. Voir
[Kit de recouvrement et mot de passe maître](recouvrement.md).

### Protection des processus

Un tableau, en lecture seule, indique pour le **Noyau** et l'**Application** l'état de trois
mesures du système :

| Mesure | Sens |
| --- | --- |
| Mémoire hors fichier d'échange | La mémoire du processus ne part pas sur le disque |
| Vidages mémoire interdits | Un plantage n'écrit pas la mémoire dans un fichier |
| Traçage interdit | Un autre programme ne peut pas lire la mémoire du processus |

Chaque mesure est « Appliquée », « Partielle », « Impossible sur ce système », « Échec » ou « Non
tentée (moteur web) ». Le verrouillage de la mémoire n'est possible que sous Linux, et seulement si
le système l'autorise (`LimitMEMLOCK=infinity` pour le service, par exemple) : voir
[Modèle de menace et limites](../securite/modele-de-menace.md).

## Onglet Données

| Carte | Ce qu'elle fait | Page |
| --- | --- | --- |
| Importer | **Importer un fichier CSV…**, **Importer depuis KeePass (KDBX)…**, **Importer un export de casier…** ; tout va dans le casier personnel, sauf l'export de casier qui crée un nouveau casier | [Importer](importer.md) |
| Export chiffré d'un casier | « Casier », puis « Phrase de passe tirée par Hirzla (huit mots, recommandé) » (par défaut) ou « Mot de passe choisi » (16 caractères au moins), et **Exporter…** | [Exporter un casier](exporter-un-casier.md) |
| Supprimer ce coffre | **Supprimer ce coffre…** efface de ce poste le coffre affiché, après deux confirmations | [Supprimer un coffre](supprimer-un-coffre.md) |

## Vue Serveur

En mode Serveur, les réglages de la connexion sont dans **Serveur**, pas dans **Réglages** :

| Réglage | Choix | Par défaut | Gardé |
| --- | --- | --- | --- |
| Synchronisation automatique | Désactivée, Toutes les minutes, Toutes les 5 minutes, Toutes les 15 minutes, Toutes les heures | Toutes les 5 minutes | Dans la fenêtre, sur ce poste |
| Nom affiché (carte Votre identité) | Texte libre, **Enregistrer le nom** | Aucun | Signé et inscrit au registre du serveur |

Le noyau ne se connecte au serveur que pendant une synchronisation ou une action de partage, et
seulement vers le serveur rattaché. Le bouton **Synchroniser**, en haut de la fenêtre, lance une
synchronisation à tout moment. Voir [Rejoindre un serveur](../equipe/index.md).

## Réglages de l'extension

La fenêtre de l'extension a ses propres réglages : **Clés d'accès** (désactivées par défaut) et le
générateur (longueur 20, symboles cochés). Voir [Clés d'accès](cles-d-acces.md) et
[Remplir et enregistrer dans le navigateur](navigateur.md).
