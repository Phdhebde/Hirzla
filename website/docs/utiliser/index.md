---
title: Premiers pas avec Hirzla
description: "Créer votre coffre-fort de mots de passe Hirzla en quatre étapes : mot de passe maître, kit de recouvrement, accueil et première entrée."
---

# Premiers pas

!!! info "Depuis la version 2.6.0"

    L'application de poste a une nouvelle présentation : une barre latérale montre les casiers,
    leurs dossiers, la corbeille et les réglages, et la fiche a un seul bouton principal. Les
    captures, une partie des libellés et des raccourcis de cette page montrent encore l'ancienne.

Au premier lancement, Hirzla vous guide en quatre étapes : bienvenue, mot de passe maître, kit
de recouvrement, premiers secrets. Vous obtenez un coffre local en mode Self, chiffré sur votre
poste, qui fonctionne sans serveur et hors ligne. Ce parcours est celui de la version 2.3.0.

Hirzla doit d'abord être [installé](../installer/index.md). Au démarrage, l'application affiche
« Connexion au noyau… » le temps de lancer le noyau, le processus qui seul détient les clés. Si
le noyau ne répond pas, l'écran « Le noyau ne répond pas » propose **Réessayer**.

## Étape 1 : Bienvenue

L'écran « Bienvenue dans Hirzla » rappelle les trois principes du coffre : chiffré sur ce poste,
une seule clé (votre mot de passe maître), rien ne quitte ce poste tant qu'aucun serveur n'est
configuré.

Cliquez sur **Créer mon coffre**.

![Écran « Bienvenue dans Hirzla » avec le bouton Créer mon coffre](../assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Écran « Bienvenue dans Hirzla » avec le bouton Créer mon coffre](../assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Étape 2 : Choisir le mot de passe maître

1. Tapez votre mot de passe maître dans « Mot de passe maître », puis de nouveau dans
   « Confirmation ».
2. Les deux critères se cochent au fil de la saisie : « Au moins 12 caractères » et « Les deux
   saisies sont identiques ».
3. Cliquez sur **Créer le coffre**. Le bouton affiche « Création du coffre… » : la création
   calibre le chiffrement sur ce poste, comptez quelques secondes.

Le lien **Retour** ramène à l'écran précédent.

![Écran « Choisissez votre mot de passe maître » avec ses deux critères](../assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Écran « Choisissez votre mot de passe maître » avec ses deux critères](../assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "Le mot de passe maître ne peut pas être récupéré"
    Il n'est stocké nulle part et personne ne peut le réinitialiser, pas même l'éditeur. Sans
    lui, seul un kit de recouvrement rouvre le coffre. Une phrase de plusieurs mots est plus
    facile à retenir et plus difficile à deviner : voir
    [Choisir un mot de passe maître](../guides/mot-de-passe-maitre.md).

## Étape 3 : Créer le kit de recouvrement

Le coffre est créé et ouvert (« Coffre créé. Il est ouvert. »). L'écran « Prévoyez l'oubli du
mot de passe maître » vous propose aussitôt un kit de recouvrement.

1. Cliquez sur **Créer le kit de recouvrement…**.
2. Choisissez le dossier où écrire les parts.
3. Hirzla écrit trois fichiers `.hirzla-part` et affiche « Kit … créé : 2 parts sur 3 rouvrent le
   coffre. », avec la liste des fichiers.
4. Cliquez sur **Continuer**.

À cette étape, le kit compte toujours 3 parts, dont 2 suffisent. Remettez chaque part à une
personne de confiance différente (clé USB, coffre papier…), puis effacez-les du dossier : une
part seule ne révèle rien.

Le lien **Plus tard, depuis les réglages** passe l'étape. Vous pourrez créer le kit, ou en choisir
le nombre de parts, dans **Réglages › Sécurité › Kit de recouvrement** : voir
[Kit de recouvrement et mot de passe maître](recouvrement.md).

![Écran « Prévoyez l'oubli du mot de passe maître » avant la création du kit](../assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Écran « Prévoyez l'oubli du mot de passe maître » avant la création du kit](../assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit créé : 2 parts sur 3 rouvrent le coffre, avec la liste des trois fichiers](../assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit créé : 2 parts sur 3 rouvrent le coffre, avec la liste des trois fichiers](../assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Étape 4 : Ajouter vos premiers secrets

L'écran « Votre coffre est prêt » propose trois choix :

| Choix | Effet |
| --- | --- |
| **Importer** | Ouvre **Réglages › Données › Importer** : Bitwarden, Chrome, Firefox, KeePass… Voir [Importer](importer.md). |
| **Créer un premier secret** | Ouvre le formulaire « Nouveau secret ». Voir [Gérer vos secrets](secrets.md). |
| **Ouvrir mon coffre** | Affiche l'accueil du coffre. |

![Écran « Votre coffre est prêt » avec Importer, Créer un premier secret et Ouvrir mon coffre](../assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Écran « Votre coffre est prêt » avec Importer, Créer un premier secret et Ouvrir mon coffre](../assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## L'accueil du coffre

Le coffre s'ouvre sur l'**Accueil** : « Bonjour » (ou « Bonsoir » après 18 h), puis le nombre de
secrets, de casiers et de favoris.

Le bloc **Bien démarrer** compte vos progrès (« 2 sur 4 ») sur quatre cartes au plus :

| Carte | Action | Quand elle apparaît |
| --- | --- | --- |
| Kit de recouvrement | **Créer le kit** | Toujours |
| Ouverture rapide | **Configurer** | Si Windows Hello, Touch ID ou une clé FIDO2 est possible sur ce poste |
| Vos premiers secrets | **Importer** | Toujours |
| Votre organisation | **Rejoindre** | Toujours |

Une carte remplie affiche « Fait ». Le lien **Masquer** retire le bloc ; ce choix est gardé sur ce
poste. Viennent ensuite les blocs **Favoris** (lien **Tout voir**) et **Casiers**. Si le coffre
est vide, l'accueil affiche « Votre coffre est vide », avec **Nouveau secret** et **Importer…**.

![Accueil du coffre ouvert : Bonjour, bloc Bien démarrer et favoris](../assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Accueil du coffre ouvert : Bonjour, bloc Bien démarrer et favoris](../assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La fenêtre se compose de trois parties :

- **en haut** : la recherche « Filtrer la liste » (touche **Ctrl K** pour la palette), le bouton
  **Nouveau secret**, l'état du coffre et **Verrouiller** ;
- **à gauche** : « Coffre » (**Accueil**, **Tous les secrets**, **Favoris**, **Corbeille**),
  « Casiers » avec leurs dossiers, et « Outils » (**Générateur**, **Serveur**, **Réglages**) ;
- **au centre** : la vue choisie, par exemple la liste des secrets et la fiche du secret
  sélectionné.

## Votre première entrée

1. Cliquez sur **Nouveau secret** (ou ++ctrl+n++).
2. Gardez le type **Mot de passe**, donnez un **Titre**, l'**Identifiant** et le **Mot de passe**
   (ou cliquez sur **Générer**).
3. Dans « Adresses web (une par ligne) », indiquez l'adresse du site : l'extension de navigateur
   ne proposera cet identifiant que sur ce site exact.
4. Cliquez sur **Enregistrer**.

Le secret apparaît dans **Tous les secrets**. Sa fiche propose **Copier le mot de passe** et
**Copier l'identifiant** ; le presse-papiers est effacé après 30 secondes par défaut. Détails dans
[Gérer vos secrets](secrets.md).

## Régler le verrouillage

Le coffre se verrouille seul après 5 minutes d'inactivité, à la mise en veille du poste et au
verrouillage de votre session. Le bouton **Verrouiller** (ou ++ctrl+l++) le verrouille à tout
moment. Pour changer ces valeurs, ou ouvrir le coffre avec Windows Hello, Touch ID ou une clé
FIDO2 : voir [Verrouiller et déverrouiller](deverrouillage.md).

## Où est le coffre ?

Le coffre est un fichier chiffré :

| Système | Emplacement du premier coffre |
| --- | --- |
| Windows | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.local/share/hirzla/coffre.hirzla` (ou `$XDG_DATA_HOME/hirzla/`) |

Sauvegardez-le comme tout fichier : sans le mot de passe maître ou le kit de recouvrement, il est
inutilisable. Pour tenir plusieurs coffres sur un même poste, voir
[Plusieurs coffres](plusieurs-coffres.md).

## Ensuite

- [Installer l'extension de navigateur](../installer/extension.md), puis
  [remplir et enregistrer dans le navigateur](navigateur.md)
- [Importer depuis un autre gestionnaire](importer.md)
- [Rejoindre le serveur de votre organisation](../equipe/index.md)
- [Utiliser la ligne de commande](../cli/index.md)
