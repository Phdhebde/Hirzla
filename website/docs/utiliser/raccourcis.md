---
title: Raccourcis clavier
description: "Tous les raccourcis clavier de Hirzla : palette Ctrl+K, recherche, nouveau secret, verrouillage, générateur, liste et extension de navigateur."
---

# Raccourcis clavier

!!! info "Depuis la version 2.6.0"

    L'application de poste a une nouvelle présentation : une barre latérale montre les casiers,
    leurs dossiers, la corbeille et les réglages, et la fiche a un seul bouton principal. Les
    captures, une partie des libellés et des raccourcis de cette page montrent encore l'ancienne.

Hirzla se pilote au clavier. Cette page liste les raccourcis de l'application de poste 2.3.0 et
celui de l'extension de navigateur. Sous macOS, ++cmd++ remplace ++ctrl++.

## Coffre ouvert

Ces raccourcis valent quand le coffre est ouvert et qu'aucun dialogue n'est affiché.

| Raccourci | Effet |
| --- | --- |
| ++ctrl+k++ | Ouvre la palette « Rechercher un secret ou une action » |
| ++ctrl+f++ | Affiche la liste et place le curseur dans « Filtrer la liste » |
| ++ctrl+n++ | Ouvre « Nouveau secret » |
| ++ctrl+l++ | Verrouille le coffre |
| ++ctrl+g++ | Ouvre le générateur |

## Recherche

| Raccourci | Effet |
| --- | --- |
| ++escape++ | Vide la recherche |
| ++arrow-down++ | Passe de la recherche à la liste |

Taper dans la recherche depuis une autre vue affiche la liste filtrée.

## Liste des secrets

| Raccourci | Effet |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Secret précédent, secret suivant |
| ++home++ | Premier secret |
| ++end++ | Dernier secret |
| ++enter++ | Passe à la fiche du secret sélectionné |

## Palette

| Raccourci | Effet |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Choisit un résultat |
| ++enter++ | Ouvre le secret, ou lance l'action |
| ++ctrl+enter++ | Copie le mot de passe du secret choisi |
| ++escape++ | Ferme la palette |

## Fiche, dialogues et réglages

| Raccourci | Effet |
| --- | --- |
| ++escape++ (menu **⋯** ouvert) | Ferme le menu « Autres actions » |
| ++escape++ (dialogue ouvert) | Ferme le dialogue sans enregistrer |
| ++arrow-left++, ++arrow-right++ (onglets des Réglages) | Passe d'un onglet à l'autre : Général, Sécurité, Données |
| ++tab++ | Passe au champ ou au bouton suivant |

## Extension de navigateur

| Raccourci | Effet |
| --- | --- |
| ++alt+shift+h++ | « Ouvrir Hirzla sur cette page » : ouvre la fenêtre de l'extension |

Le navigateur permet de changer ce raccourci : sous Firefox, dans `about:addons`, menu de la roue
dentée ; sous Chrome, Edge et Brave, dans `chrome://extensions/shortcuts`.

## Depuis une autre application

!!! info "Depuis la version 2.6.0"

    La **recherche rapide** ouvre une petite fenêtre de recherche depuis n'importe quelle
    application, avec ++alt+shift+space++ (++option+shift+space++ sous macOS). ++enter++ copie le
    mot de passe, la fenêtre disparaît et vous revenez à votre travail ; ++escape++ la masque.

    Sous les résultats, des boutons ouvrent le site ou copient l'identifiant ou le code TOTP.

    **Remplir** (++ctrl+enter++, ++cmd+enter++ sous macOS) tape l'identifiant, Tab et le mot de
    passe dans la fenêtre où vous étiez, sans jamais appuyer sur Entrée. Placez d'abord le curseur
    dans le champ de l'identifiant. Voir [Saisie automatique](saisie-automatique.md).

    Si la grande fenêtre de Hirzla est ouverte ailleurs, elle se ferme ; si vous y avez une saisie
    en cours, le raccourci vous y ramène.

    Elle est désactivée par défaut. Activez-la ou changez ses touches dans **Réglages › Général ›
    Recherche rapide par un raccourci du système**, puis appuyez dessus : « Fonctionne »
    s'affiche quand Hirzla les reçoit. Hirzla doit tourner, fenêtre fermée ou non. Wayland ne
    laisse pas une application écouter un tel raccourci.

## Ce qui n'a pas de raccourci

En dehors de la recherche rapide, aucun raccourci global du système n'ouvre Hirzla ou ne saisit un secret depuis une autre
application : utilisez l'icône de la zone de notification, ou **Saisir dans une application…** sur
la fiche (voir [Saisie automatique](saisie-automatique.md)). Hirzla n'ajoute pas de menu
contextuel, sauf dans les champs de saisie.
