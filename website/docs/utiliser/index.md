---
title: Premiers pas avec Hirzla
description: "Créer votre coffre-fort de mots de passe Hirzla en deux étapes, reprendre vos mots de passe, créer le kit de recouvrement et découvrir la fenêtre."
---

# Premiers pas

Au premier lancement, Hirzla crée votre coffre en deux étapes : choisir le mot de passe maître,
puis reprendre vos mots de passe. Vous obtenez un coffre local en mode Self, chiffré sur votre
poste, qui fonctionne sans serveur et hors ligne. Cette page décrit l'application de poste en
version 2.6.1.

Hirzla doit d'abord être [installé](../installer/index.md). Au démarrage, l'application affiche «
Connexion au noyau… » le temps de lancer le noyau, le processus qui seul détient les clés. Si le
noyau ne répond pas, un écran propose **Réessayer**.

## Commencer

L'écran « Un seul mot de passe à retenir » propose deux boutons :

- **Créer mon coffre** pour un nouveau coffre ;
- **J'ai déjà un coffre** si vos secrets sont déjà dans Hirzla sur un autre appareil. Choisissez
  d'où ils viennent : « Il est relié à un serveur Hirzla » (voir [Rejoindre un
  serveur](../equipe/index.md)) ou « J'ai le fichier d'export d'un casier » (voir [Exporter un
  casier](exporter-un-casier.md)). Vous créez ensuite le coffre de ce poste, puis vous y reprenez
  vos secrets.

![Écran « Un seul mot de passe à retenir » avec les boutons Créer mon coffre et J'ai déjà un coffre](../assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Écran « Un seul mot de passe à retenir » avec les boutons Créer mon coffre et J'ai déjà un coffre](../assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Étape 1 : Choisir le mot de passe maître

1. Tapez votre mot de passe maître dans « Mot de passe maître ». Hirzla indique combien de
   caractères manquent, puis « Assez long » à partir de 12.
2. Tapez-le de nouveau dans « Confirmation » : « Les deux saisies sont identiques » s'affiche.
3. Cliquez sur **Créer le coffre**. La création calibre le chiffrement sur ce poste, comptez
   quelques secondes.

![Étape 1 sur 2 : écran « Choisissez votre mot de passe maître »](../assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Étape 1 sur 2 : écran « Choisissez votre mot de passe maître »](../assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

!!! warning "Le mot de passe maître ne peut pas être récupéré"
    Il n'est stocké nulle part et personne ne peut le réinitialiser, pas même l'éditeur. Sans lui,
    seul un kit de recouvrement rouvre le coffre. Une phrase de plusieurs mots est plus facile à
    retenir et plus difficile à deviner : voir [Choisir un mot de passe
    maître](../guides/mot-de-passe-maitre.md).

## Étape 2 : Reprendre vos mots de passe

Le coffre est créé et ouvert. L'écran « Reprenez vos mots de passe » vous demande d'où viennent vos
mots de passe : Chrome, Firefox, Bitwarden, KeePass ou KeePassXC, ou un autre fichier CSV. Le
fichier est lu sur ce poste, rien n'est envoyé. Voir [Importer](importer.md).

Pour le faire plus tard, cliquez sur **Commencer avec un coffre vide**.

![Étape 2 sur 2 : écran « Reprenez vos mots de passe » avec la liste des provenances](../assets/captures/parcours-reprendre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Étape 2 sur 2 : écran « Reprenez vos mots de passe » avec la liste des provenances](../assets/captures/parcours-reprendre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Créer le kit de recouvrement

Tant qu'il n'est pas créé, **Kit de recouvrement** reste affiché dans la barre latérale. Si vous
oubliez votre mot de passe maître, seul ce kit rouvre votre coffre.

1. Ouvrez **Kit de recouvrement** et cliquez sur **Créer le kit**.
2. Choisissez le dossier où écrire les parts. Hirzla y écrit trois fichiers `.hirzla-part` ; deux
   suffisent pour rouvrir le coffre.
3. Remettez chaque part à une personne de confiance différente, puis effacez les fichiers du
   dossier. Une part seule ne révèle rien.
4. Cliquez sur **Terminé**.

Le lien **Choisir un autre nombre de parts** permet d'en créer plus ou moins. Voir [Kit de
recouvrement et mot de passe maître](recouvrement.md).

![Page Kit de recouvrement avant sa création](../assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Page Kit de recouvrement avant sa création](../assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }
![Kit créé : 2 parts sur 3 rouvrent le coffre, avec la liste des trois fichiers](../assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Kit créé : 2 parts sur 3 rouvrent le coffre, avec la liste des trois fichiers](../assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## La fenêtre de Hirzla

Le coffre s'ouvre sur **Tous les secrets**, le curseur dans la recherche : tapez quelques lettres,
puis ++enter++ pour copier le mot de passe.

![Coffre ouvert : barre latérale, liste de tous les secrets et fiche du secret choisi](../assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Coffre ouvert : barre latérale, liste de tous les secrets et fiche du secret choisi](../assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

La fenêtre se compose de quatre parties :

- **à gauche**, la barre latérale : **Tous les secrets**, **Favoris**, vos casiers et leurs
  dossiers, puis **Générateur**, **Corbeille** et **Réglages**. En bas, le nom et l'état du coffre,
  et **Verrouiller** ;
- **en haut** : la recherche « Chercher dans tous les secrets » et le bouton **Ajouter** ;
- **au centre** : la liste du lieu choisi ;
- **à droite** : la fiche du secret choisi, avec un seul bouton principal.

### Bien démarrer

**Bien démarrer**, dans la barre latérale, liste ce qu'il reste à faire :

| Étape | Action | Quand elle apparaît |
| --- | --- | --- |
| Ouverture rapide | **Configurer** | Si Windows Hello, Touch ID ou une clé FIDO2 est possible sur ce poste |
| Vos premiers secrets | **Importer** | Si le coffre est vide |
| Votre organisation | **Rejoindre** | Si le coffre n'est relié à aucun serveur |

Une étape faite disparaît de la liste. **Masquer « Bien démarrer »** retire la rubrique ; ce choix
est gardé sur ce poste.

## Votre première entrée

1. Cliquez sur **Ajouter › Mot de passe** (ou ++ctrl+n++).
2. Donnez un **Titre** et l'**Identifiant**. Hirzla a déjà tiré un mot de passe ; tapez le vôtre si
   le compte existe.
3. Dans « Adresses web (une par ligne) », indiquez l'adresse du site : l'extension de navigateur ne
   proposera cet identifiant que sur ce site exact.
4. Cliquez sur **Enregistrer**.

Le bouton **Copier le mot de passe** de la fiche le copie ; le presse-papiers est effacé après 30
secondes par défaut. Détails dans [Gérer vos secrets](secrets.md).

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
