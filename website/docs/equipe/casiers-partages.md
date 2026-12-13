---
title: Casiers partagés et rôles
description: "Partager des mots de passe en équipe avec Hirzla : créer un casier partagé chiffré, ajouter des membres, choisir leur rôle et comparer leur empreinte."
---

# Casiers partagés et rôles

Un casier partagé est un ensemble de secrets que plusieurs membres d'un même serveur lisent ou
modifient, chacun selon son rôle. Il est scellé sur les postes des membres ; le serveur
`hirzlad` le transporte sans pouvoir le lire. Les casiers partagés n'existent qu'en mode
Serveur (voir [Rejoindre un serveur](index.md)). Disponible depuis la version 1.0.0.

## Créer un casier partagé

1. Cliquez sur **Nouveau casier partagé…**, dans la barre latérale (section **Casiers**) ou dans
   **Serveur › Casiers partagés**.
2. Saisissez le **Nom du casier** et cliquez sur **Créer le casier**.
3. L'application annonce « Casier partagé « … » créé. Vous en êtes le propriétaire. ».

Le casier est créé sur ce poste, scellé pour vos seuls appareils, puis envoyé au serveur. Pour
y ranger un secret, choisissez-le dans le champ **Casier** du formulaire **Nouveau secret**.

**Serveur › Casiers partagés** liste vos casiers, votre rôle dans chacun et leur état, avec les
boutons **Membres** et, au besoin, **Quarantaine**.

![Vue Serveur : tableau des casiers partagés avec rôle et état](../assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Vue Serveur : tableau des casiers partagés avec rôle et état](../assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

## Votre nom affiché

Les autres membres vous trouvent par votre **nom affiché**. Tant que vous n'en avez pas, vous
n'apparaissez pas dans leurs recherches.

1. Ouvrez **Serveur › Votre identité**.
2. Saisissez votre **Nom affiché** (« Prénom Nom », 64 octets au plus) et cliquez sur
   **Enregistrer le nom**. Laissez le champ vide pour le retirer.

Le nom est signé par votre clé et inscrit au registre des clés ; le serveur peut le lire. Un
nom ne prouve rien à lui seul : c'est l'empreinte de la clé qui fait foi.

![Carte Votre identité : membre, empreinte de la clé et nom affiché](../assets/captures/nom-affiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Votre identité : membre, empreinte de la clé et nom affiché](../assets/captures/nom-affiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Ajouter un membre

Propriétaires et gestionnaires ajoutent des membres.

1. Ouvrez le casier et cliquez sur **Membres et rôles** (ou **Membres** sur sa ligne dans la vue
   Serveur). Le panneau **Membres de « … »** liste chaque membre, son rôle et l'**Empreinte de
   sa clé**.
2. Sous **Ajouter un membre**, tapez au moins deux caractères de son nom dans **Nom d'un membre
   du serveur** et cliquez sur **Rechercher**. Choisissez la personne dans les résultats.
3. Choisissez le **Rôle**, puis cliquez sur **Ajouter**. L'application annonce le rôle donné et
   l'empreinte de la clé du membre.

Sans nom affiché, un membre ne sort pas de la recherche : dépliez **Ajouter par identifiant de
membre**, saisissez son **Identifiant du membre** (32 caractères hexadécimaux, lu dans sa carte
Votre identité) et l'**Empreinte de sa clé (recommandée)**.

![Panneau Membres d'un casier vu par un propriétaire](../assets/captures/membres-proprietaire-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Panneau Membres d'un casier vu par un propriétaire](../assets/captures/membres-proprietaire-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Comparer l'empreinte d'un membre

Avant de partager, vérifiez que la clé est bien celle de la personne. Une clé non comparée est
marquée « Clé à vérifier ».

1. Cliquez sur **Comparer l'empreinte…** à côté du membre.
2. Appelez la personne ou voyez-la, et demandez-lui de lire l'empreinte de sa clé, affichée
   chez elle dans **Serveur › Votre identité**.
3. Si elles sont identiques caractère par caractère, cliquez sur **Elles sont identiques**.
   Sinon, **Elles diffèrent, ou je n'ai pas pu comparer**, et ne partagez rien avec cette clé.

La clé est alors marquée « Clé vérifiée » sur ce poste. La mention « Sans preuve d'inscription
au registre » signale une clé que le registre de transparence ne prouve pas encore ; le noyau
refuse de partager un casier avec une clé qui n'y est pas inscrite.

## Les rôles

| Rôle | Lire | Écrire | Ajouter des membres | Changer ou retirer des rôles | Quorum |
| --- | --- | --- | --- | --- | --- |
| **Propriétaire** | Oui | Oui | Tous les rôles | Oui | Règle le quorum |
| **Gestionnaire** | Oui | Oui | Éditeur, Lecteur, Utilisateur sans divulgation, Auditeur | Non | Non |
| **Éditeur** | Oui | Oui | Non | Non | Non |
| **Lecteur** | Oui | Non | Non | Non | Non |
| **Utilisateur sans divulgation** | Non | Non | Non | Non | Non |
| **Auditeur** | Non | Non | Non | Non | Non |

- Seul un propriétaire nomme un propriétaire ou un gestionnaire, change un rôle ou retire un
  autre membre. Un gestionnaire ne retire personne.
- Tout membre peut quitter un casier, sauf le dernier propriétaire. Le dernier propriétaire ne
  peut pas non plus être rétrogradé : nommez d'abord un autre propriétaire.
- Retirer un propriétaire plus ancien que vous, changer son rôle ou changer le quorum exige
  l'accord d'autres propriétaires. Voir [Accords et quorum](accords.md).

!!! warning "Limite"
    - **Utilisateur sans divulgation** : prévu pour utiliser les secrets par le bastion Hornn
      sans jamais en voir la valeur. Le rôle s'attribue, mais l'intégration Hornn n'est pas
      livrée : il ne donne aujourd'hui accès à rien.
    - **Auditeur** : prévu pour voir le journal du casier, sans aucune valeur. Le rôle
      s'attribue, mais aucun écran n'affiche encore ce journal.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0020) mais pas encore codé dans l'application ni dans la ligne de commande :
    les groupes de membres et les droits par secret. Le moteur d'autorisation les connaît, mais
    aucun client ne permet de les créer.

## Changer un rôle

Dans le panneau des membres, choisissez le nouveau rôle dans la liste de la ligne, puis
confirmez **Donner le rôle … ?** avec **Changer le rôle**. L'attribution est signée par ce poste
et envoyée au serveur tout de suite.

Un changement de rôle ne retire pas la lecture : pour ôter la lecture à quelqu'un, retirez-le,
puis ajoutez-le de nouveau avec un autre rôle.

## Retirer un membre ou quitter un casier

- Pour un autre membre (propriétaire seulement) : **Retirer** sur sa ligne, puis confirmez.
  L'application annonce « Membre retiré. La clé du casier a tourné. ».
- Pour vous : **Quitter le casier**. Un propriétaire devra vous ajouter de nouveau.

Après un retrait, la clé du casier tourne : le membre retiré ne lit plus les nouvelles versions.

!!! warning "Limite"
    Un membre retiré **garde sa copie** du casier telle qu'il l'avait lue : ses appareils
    ne l'effacent pas (ADR 0089, point ouvert). Ce qu'il a lu, il a pu le copier : changez les
    mots de passe sensibles sur leurs sites et leurs machines. Pour un départ de l'organisation,
    retirez la personne de chaque casier ; `hirzlad` n'a pas de commande de suppression de
    compte.

## Hors ligne et synchronisation

- Hors ligne, un casier partagé reste lisible et modifiable sur votre poste ; les
  modifications partent à la synchronisation suivante.
- Deux modifications concurrentes du même secret sont fusionnées sans intervention : la valeur
  écartée reste dans l'historique du secret.
- Votre **casier personnel** n'est jamais envoyé au serveur ; seuls les casiers partagés le
  sont.

## Autres limites

!!! warning "Limite"
    - Un casier partagé ne s'exporte pas encore en [export chiffré](../utiliser/exporter-un-casier.md).
    - Quand le registre des clés est suspect, aucun nouveau casier partagé ni aucune nouvelle
      attribution n'est possible. Voir [Alertes du mode Serveur](alertes.md).

Depuis la version 2.2.0, l'extension de navigateur propose aussi les identifiants des casiers
partagés que vous lisez. Voir [Remplir et enregistrer dans le navigateur](../utiliser/navigateur.md).

## En ligne de commande

```sh
hirzla casier creer Atelier
hirzla serveur chercher "Durand"
hirzla serveur verifier MEMBRE EMPREINTE
hirzla casier ajouter Atelier MEMBRE editeur --empreinte EMPREINTE
hirzla casier membres Atelier
hirzla casier retirer Atelier MEMBRE
hirzla serveur nom "Camille Durand"
hirzla set "Routeur de l'atelier" --casier Atelier
```

Rôles en ligne de commande : `proprietaire`, `gestionnaire`, `editeur`, `lecteur`,
`sans-divulgation`, `auditeur`. Voir [Serveur, appareils, accords](../cli/serveur.md).
