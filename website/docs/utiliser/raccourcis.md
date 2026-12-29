---
title: Raccourcis clavier
description: "Tous les raccourcis clavier de Hirzla : recherche, copie, dossiers, coffres, réglages, extension de navigateur, et comment les changer."
---

# Raccourcis clavier

Hirzla se pilote entièrement au clavier. Cette page donne les raccourcis d'origine de l'application
de poste 2.6.1 et celui de l'extension de navigateur. Sous macOS, ++cmd++ remplace ++ctrl++ et
++option++ remplace ++alt++.

La liste à jour, avec vos propres touches, est dans **Réglages › Raccourcis clavier**
(++ctrl+shift+k++). Tous ces raccourcis se changent : voir [Changer un
raccourci](#changer-un-raccourci).

![Page Raccourcis clavier des réglages : recherche, raccourcis personnels et raccourcis par groupe](../assets/captures/raccourcis-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Page Raccourcis clavier des réglages : recherche, raccourcis personnels et raccourcis par groupe](../assets/captures/raccourcis-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Les essentiels

| Raccourci | Effet |
| --- | --- |
| Taper du texte | Cherche dans tous les secrets |
| ++enter++ | Copie le mot de passe du secret choisi ; une seconde fois, son code TOTP s'il en a un |
| ++ctrl+k++ | Montre tout ce que l'on peut faire du secret ou du dossier choisi |
| ++escape++ | Vide la recherche, ferme la fenêtre affichée ou remonte d'un niveau |
| ++ctrl+l++ | Verrouille le coffre |

## Se déplacer dans la liste

| Raccourci | Effet |
| --- | --- |
| ++arrow-down++ | Ligne suivante |
| ++arrow-up++ | Ligne précédente |
| ++arrow-right++ | Entrer dans le dossier |
| ++arrow-left++ | Remonter d'un niveau |
| ++ctrl+arrow-up++ | Première ligne |
| ++ctrl+arrow-down++ | Dernière ligne |
| ++alt+arrow-left++ | Emplacement précédent |
| ++alt+arrow-right++ | Emplacement suivant |

Ces touches marchent aussi depuis le champ de recherche. ++arrow-right++ entre dans un dossier,
++arrow-left++ en sort.

## Aller à une page

| Raccourci | Effet |
| --- | --- |
| ++ctrl+f++ | Chercher |
| ++alt+c++ | Casiers |
| ++alt+f++ | Favoris |
| ++alt+t++ | Tous les secrets |
| ++alt+b++ | Corbeille |
| ++ctrl+g++ | Générateur |
| ++alt+s++ | Serveur |
| ++alt+o++ | Organisation |
| ++alt+i++ | Importer des secrets |
| ++ctrl+comma++ | Réglages |
| ++ctrl+shift+k++ | Raccourcis clavier |

## Coffres

| Raccourci | Effet |
| --- | --- |
| ++alt+1++ à ++alt+9++ | Affiche le premier coffre, le deuxième, et ainsi de suite, quand le poste en a plusieurs |
| ++ctrl+l++ | Verrouiller le coffre |

## Agir sur le secret choisi

| Raccourci | Effet |
| --- | --- |
| ++ctrl+c++ | Copier le mot de passe |
| ++ctrl+i++ | Copier l'identifiant |
| ++ctrl+shift+o++ | Copier le code TOTP |
| ++ctrl+shift+v++ | Révéler ou masquer |
| ++ctrl+o++ | Ouvrir le site |
| ++ctrl+shift+h++ | Historique des versions |

## Ranger

| Raccourci | Effet |
| --- | --- |
| ++ctrl+e++ | Modifier ou renommer |
| ++ctrl+shift+m++ | Déplacer… |
| ++ctrl+d++ | Ajouter ou retirer des favoris |
| ++ctrl+shift+a++ | Choisir plusieurs secrets |
| ++ctrl+z++ | Annuler la mise à la corbeille |
| Aucun par défaut | Restaurer |
| ++ctrl+backspace++, ++ctrl+delete++ | Mettre à la corbeille, supprimer |

## Créer

| Raccourci | Effet |
| --- | --- |
| ++ctrl+n++ | Nouveau secret |
| ++ctrl+shift+n++, ++alt+d++ | Nouveau dossier |
| Aucun par défaut | Nouveau casier partagé… |

## Interface

| Raccourci | Effet |
| --- | --- |
| ++ctrl+k++ | Actions sur le secret ou le dossier |
| ++alt+v++ | Afficher ou masquer l'aperçu |
| ++ctrl+shift+s++ | Synchroniser |
| Aucun par défaut | Thème clair ou sombre |

Dans les réglages, l'historique et les autres pages à sections, ++arrow-up++ et ++arrow-down++
changent de section et ++escape++ quitte la page.

## Changer un raccourci

1. Ouvrez **Réglages › Raccourcis clavier**.
2. Cliquez sur les touches affichées à droite d'une commande, ou sur **Ajouter** si elle n'en a pas.
3. Appuyez sur les touches voulues. Si elles servent déjà, Hirzla dit à quoi et propose
   **Remplacer**.

**Rétablir** remet les raccourcis d'origine.

Un secret, un casier ou un dossier peut aussi avoir son raccourci : choisissez-le dans la liste,
appuyez sur ++ctrl+k++, puis choisissez **Attribuer un raccourci…**. Il apparaît alors sous « Vos
raccourcis ». Ces choix sont gardés sur ce poste.

## Extension de navigateur

| Raccourci | Effet |
| --- | --- |
| ++alt+shift+h++ | « Ouvrir Hirzla sur cette page » : ouvre la fenêtre de l'extension |
| ++alt+shift+f++ | « Remplir l'identifiant de cette page » : remplit si un seul identifiant est enregistré pour ce site, sinon ouvre la fenêtre pour choisir |
| ++alt+shift+g++ | « Générer un mot de passe » : ouvre la fenêtre sur le générateur |

Les deux derniers sont disponibles depuis la version 2.6.1.

Le navigateur permet de changer ces raccourcis : sous Firefox, dans `about:addons`, menu de la roue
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

En dehors de la recherche rapide, aucun raccourci global du système n'ouvre Hirzla ou ne saisit un
secret depuis une autre application : utilisez l'icône de la zone de notification, ou **Saisir dans
une application…** dans le menu **Plus** de la fiche (voir [Saisie
automatique](saisie-automatique.md)).
