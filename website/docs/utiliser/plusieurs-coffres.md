---
title: Plusieurs coffres sur un poste
description: "Tenir jusqu'à 16 coffres-forts de mots de passe Hirzla sur un poste : un onglet par coffre dans l'application, création et gestion en ligne de commande."
---

# Plusieurs coffres sur un poste

Un poste peut tenir jusqu'à **16 coffres** Hirzla, chacun avec son fichier, son mot de passe
maître, ses méthodes de déverrouillage et son propre noyau. Un coffre fonctionne seul (mode
Self) ou relié à **un** serveur : plusieurs coffres permettent donc de séparer un coffre
personnel d'un coffre par organisation ou par client. Disponible depuis la version 2.1.0
(ADR 0085 ; annoncé dans les notes de la 2.0.0, qui n'a pas été publiée).

L'application affiche et ouvre les coffres inscrits. Les inscrire, les renommer ou les retirer
de la liste se fait en ligne de commande.

## Ce que fait l'application

Dès que deux coffres sont inscrits, une barre d'onglets **Coffres** apparaît en haut de la
fenêtre, un onglet par coffre, nommé par son alias. Une forme indique l'état de chaque coffre :
ouvert, verrouillé, à créer, indisponible.

![Barre d'onglets de trois coffres au-dessus de l'application](../assets/captures/plusieurs-coffres-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Barre d'onglets de trois coffres au-dessus de l'application](../assets/captures/plusieurs-coffres-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Action | Dans l'application |
| --- | --- |
| Passer d'un coffre à l'autre | Cliquez sur son onglet. Changer d'onglet n'ouvre ni ne verrouille rien : l'affichage est effacé, puis l'état du coffre choisi s'affiche. |
| Ouvrir ou verrouiller un coffre | Sur son onglet, comme un coffre seul : chaque coffre a son mot de passe et son délai de verrouillage. |
| Créer le fichier d'un coffre inscrit « à créer » | Son onglet affiche le parcours de création. |
| Chercher dans tous les coffres ouverts | ++ctrl+k++ : la palette groupe les résultats des autres coffres ouverts sous « Coffre « alias » ». Choisir un résultat bascule sur l'onglet de ce coffre. |
| Tout verrouiller | Menu de la zone de notification › **Tout verrouiller**. Le menu liste aussi chaque coffre et son état. |
| Supprimer le coffre affiché | **Réglages › Données › Supprimer ce coffre…** (depuis 2.2.0). Voir [Supprimer un coffre](supprimer-un-coffre.md). |

![Palette Ctrl+K : résultats du coffre affiché et d'un autre coffre ouvert](../assets/captures/recherche-commune-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Palette Ctrl+K : résultats du coffre affiché et d'un autre coffre ouvert](../assets/captures/recherche-commune-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

L'extension de navigateur interroge chaque coffre ouvert et marque chaque identifiant
« Coffre : alias ». Un coffre verrouillé n'est jamais interrogé. Voir
[Remplir et enregistrer dans le navigateur](navigateur.md).

## Ce qui passe par la ligne de commande

Inscrire un coffre de plus, le renommer, changer le coffre par défaut ou le retirer de la liste
ne se fait pas dans l'application 2.2.0 :

| Commande | Effet |
| --- | --- |
| `hirzla coffres` | Liste les coffres inscrits, leur état, leur mode (Self ou Serveur) et leur chemin. |
| `hirzla coffres creer ALIAS [FICHIER]` | Crée un nouveau coffre et l'inscrit. Sans fichier, il est placé à côté du coffre par défaut. Il reste verrouillé. |
| `hirzla coffres ajouter ALIAS FICHIER` | Inscrit un fichier de coffre existant (copié d'un autre poste, restauré d'une sauvegarde). |
| `hirzla coffres rejoindre ALIAS LIEN` | Crée un coffre directement relié au serveur du lien d'invitation, pour un nouveau compte. |
| `hirzla coffres enroler ALIAS LIEN` | Crée un coffre comme nouvel appareil de votre compte sur un serveur. Voir [Vos appareils](../equipe/appareils.md). |
| `hirzla coffres renommer ALIAS NOUVEL_ALIAS` | Change l'alias. |
| `hirzla coffres defaut ALIAS` | Choisit le coffre des commandes lancées sans `--coffre`. |
| `hirzla coffres retirer ALIAS` | Arrête son noyau et le retire de la liste. Le fichier est gardé. |
| `hirzla coffres supprimer ALIAS` | Efface le coffre de ce poste (depuis 2.2.0). |

Les options `--defaut` de `creer`, `ajouter`, `rejoindre` et `enroler` en font le coffre par
défaut. Toute autre commande vise un coffre avec `--coffre ALIAS` ou la variable
`HIRZLA_COFFRE` :

```sh
hirzla coffres creer client-mairie
hirzla --coffre client-mairie unlock
hirzla --coffre client-mairie ls
```

L'application voit le nouveau coffre dès qu'il est inscrit. Voir
[Coffres, déverrouillage, recouvrement](../cli/coffre.md) pour le détail des commandes.

## Où sont les coffres

L'alias de chaque coffre est lisible sans le déverrouiller : choisissez un nom qui ne révèle
rien de sensible.

| Système | Liste des coffres | Coffre par défaut |
| --- | --- | --- |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.config/hirzla/coffres` | `~/.local/share/hirzla/coffre.hirzla` |

## Limites

!!! warning "Limite"
    - Aucune copie ni aucun déplacement de secret d'un coffre à l'autre. Passez par un
      [export de casier](exporter-un-casier.md), qui crée un nouveau casier dans le coffre
      d'arrivée.
    - Un coffre est relié à un seul serveur. Pour deux organisations, tenez deux coffres.
    - Inscrire, renommer, choisir le coffre par défaut et retirer de la liste : en ligne de
      commande seulement.
