# Inventaire de l'interface de bureau

Ce document dit où se trouve chaque fonction de l'application de bureau depuis la refonte
(HIR-88). Il sert à vérifier qu'aucune ne se perd : une fonction qui change de place se
déplace ici dans la même demande de fusion, une fonction retirée demande une décision écrite
dans [`decisions.md`](decisions.md).

Les raccourcis sont ceux d'origine ; la page des raccourcis permet de les changer. Sous macOS,
Cmd remplace Ctrl.

## Premier lancement

| Fonction | Avant la refonte | Maintenant |
| --- | --- | --- |
| Créer un coffre | Quatre étapes | Deux étapes : mot de passe maître, puis reprise de vos mots de passe |
| Ouvrir un coffre existant | Écran « coffre existant » | Même écran, lien du premier écran |
| Importer | Dernière étape, un bouton | Seconde étape, par source ; « Plus tard » mène au coffre |
| Créer le kit de recouvrement | Étape du parcours, avec un lien pour la passer | Page à part, « Kit de recouvrement » dans la barre latérale tant qu'il n'existe pas |
| Rejoindre un serveur | Lien du premier écran | Même lien |

## Se déplacer

| Fonction | Où | Raccourci |
| --- | --- | --- |
| Tous les secrets, favoris, corbeille | Barre latérale | Alt+T, Alt+F, Alt+B |
| Casiers, avec leurs dossiers | Barre latérale | |
| Tableau des casiers : personnes, secrets, accès | « Tout voir » de la rubrique Casiers | Alt+C |
| Nouveau casier partagé | « Nouveau casier » du tableau (serveur relié), Ctrl+K | voir la page des raccourcis |
| Bien démarrer | Barre latérale, tant qu'il reste une étape | |
| Ajouter : mot de passe, connexion SSH, SFTP ou RDP, clé SSH, profil, casier partagé, import | En haut à droite, sur toutes les pages | Ctrl+N : nouveau secret |
| Générateur | Barre latérale | Ctrl+G |
| Réglages | Barre latérale | Ctrl+virgule |
| Serveur | Réglages, ligne d'état du serveur | Alt+S |
| Organisation | Réglages, Ctrl+K | Alt+O |
| Import | « Ajouter », Réglages | Alt+I |
| Raccourcis clavier | Réglages | Ctrl+Maj+K |
| Autres coffres, leur état | Menu du coffre, en bas à gauche (à partir de deux coffres) | Alt+1 à Alt+9 |
| Verrouiller | Bas de la barre latérale | Ctrl+L |
| Synchroniser | Bas de la barre latérale (serveur relié) | voir la page des raccourcis |
| Lieu précédent, suivant | Clavier | Alt+gauche, Alt+droite |

## Chercher et choisir

| Fonction | Où | Raccourci |
| --- | --- | --- |
| Chercher dans tous les secrets, depuis n'importe quelle page | Champ en haut de la fenêtre, ou taper n'importe où ; dans la corbeille, il ne cherche que la corbeille | Ctrl+F |
| Recherche rapide depuis une autre application (ADR 0105) | Petite fenêtre, une fois activée dans Réglages, Général ; « Ouvrir Hirzla » garde la recherche | Alt+Maj+Espace, modifiable |
| Chercher dans les autres coffres ouverts (ADR 0085) | Groupe à part dans la liste | |
| Filtrer par type | Au-dessus de la liste | |
| Choisir plusieurs secrets | « Choisir » dans un casier | Ctrl+Maj+A |
| Aperçu d'un dossier | Volet de droite | |

## La fiche d'un secret

| Fonction | Où | Raccourci |
| --- | --- | --- |
| Copier le mot de passe | Bouton principal, double clic dans la liste, « Plus » | Entrée, Ctrl+C |
| Copier le mot de passe, sans remonter | Ligne du champ | |
| Copier le code TOTP | Bouton principal après le mot de passe, ligne du code | Entrée, Ctrl+Maj+O |
| Copier l'identifiant | Ligne du champ | Ctrl+I |
| Révéler, masquer | Ligne du champ | Ctrl+Maj+V |
| Ouvrir le site | Bouton de la fiche, ligne de l'adresse, « Plus » | Ctrl+O |
| Copier les coordonnées d'un profil | Bouton principal de la fiche : l'adresse postale, sinon le mail ; chaque coordonnée sur sa ligne | Entrée |
| Ouvrir une connexion SSH ou SFTP | Bouton « Ouvrir » sur la ligne de la commande `ssh` ou `sftp` de la fiche | Aucun |
| Autoriser une connexion SSH avec une clé du coffre (ADR 0109) | Fenêtre ouverte par la demande du client | Entrée et Échap : refuser |
| Copier ce que demande une connexion SSH ou RDP | Bouton principal de la fiche : le mot de passe, sinon la commande `ssh`, sinon l'identifiant ; hôte et commandes `ssh` et `sftp` sur leur ligne | Entrée |
| Modifier | Bouton de la fiche | Ctrl+E |
| Déplacer | Menu « Plus » | Ctrl+Maj+M |
| Favori | Menu « Plus » | Ctrl+D |
| Historique des versions, restauration | Menu « Plus » | Ctrl+Maj+H |
| Saisir dans une application (ADR 0072) | Menu « Plus » | |
| Mettre à la corbeille | Menu « Plus » | Ctrl+Retour arrière |
| Annuler la mise à la corbeille | Message affiché après l'action | Ctrl+Z |
| Restaurer, supprimer définitivement | Fiche d'un secret de la corbeille | |
| Fichiers joints | Fiche | |
| Attribuer un raccourci | « Toutes les actions » | |
| Toutes les actions | Menu « Plus » (aussi par un clic droit sur la ligne) | Ctrl+K |

## Casiers et dossiers

| Fonction | Où |
| --- | --- |
| Nouveau dossier | Au-dessus de la liste d'un casier, dans la fenêtre « Déplacer », Ctrl+Maj+N ou Alt+D |
| Renommer, déplacer, supprimer un dossier | Ctrl+K sur le dossier, Ctrl+E, Ctrl+Maj+M |
| Ranger un ou plusieurs secrets dans un dossier | Fenêtre « Déplacer » |
| Déplacer vers un autre casier (ADR 0103) | Fenêtre « Déplacer », nouveau |
| Membres et rôles d'un casier partagé | « Personnes », au-dessus de la liste du casier, Ctrl+K |

## Réglages

Une colonne de rubriques, une rubrique affichée à la fois ; un choix est enregistré aussitôt, sauf la
source de mise à jour, le mot de passe maître et le kit, qui se valident.

| Groupe | Rubriques |
| --- | --- |
| Sur ce poste | Général (langue, thème, animations, durée d'affichage, zone de notification, recherche rapide, applications sans avertissement), Raccourcis clavier, Mise à jour (et versions) |
| Le coffre affiché | Sécurité (verrouillage, mot de passe maître, déverrouillage, kit de recouvrement, protection des processus), Importer et exporter, Suppression |
| Partage | Serveur, Vos appareils et Accords (serveur relié), Organisation : pages à part, qui reviennent aux Réglages |
