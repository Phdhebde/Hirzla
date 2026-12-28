---
title: Gérer vos secrets
description: "Créer, copier, révéler et retrouver vos mots de passe dans Hirzla : types de secrets, recherche, palette Ctrl+K, favoris, historique et corbeille."
---

# Gérer vos secrets

!!! info "Depuis la version 2.6.0"

    L'application de poste a une nouvelle présentation : une barre latérale montre les casiers,
    leurs dossiers, la corbeille et les réglages, et la fiche a un seul bouton principal. Les
    captures, une partie des libellés et des raccourcis de cette page montrent encore l'ancienne.

Un secret est une entrée du coffre : mot de passe, note, code TOTP, connexion, clé SSH, clé
d'accès. Il reste **scellé** (chiffré) tant que vous ne le révélez pas ou ne le copiez pas, et
chaque modification garde la version précédente. Cette page décrit l'application de poste en
version 2.3.0.

![Liste des secrets à gauche et fiche d'un mot de passe à droite](../assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Liste des secrets à gauche et fiche d'un mot de passe à droite](../assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Les types de secrets

| Type | Ce qu'il contient | Créer dans l'application | Modifier |
| --- | --- | --- | --- |
| Mot de passe | Identifiant, mot de passe, TOTP facultatif, adresses web, notes | Oui | Oui |
| Note | Un texte scellé | Oui | Oui |
| Code TOTP | Un code de double authentification seul. Voir [Codes TOTP](totp.md) | Oui | Oui |
| Connexion SSH, Connexion RDP | Hôte, port, identifiant, mot de passe, rebond. Voir [SSH et RDP](connexions.md) | Oui | Oui |
| Clé SSH | Une clé privée OpenSSH, sa clé publique et sa phrase de passe | Oui, depuis un fichier | Non |
| Clé d'accès | Une passkey créée par l'extension. Voir [Clés d'accès](cles-d-acces.md) | Non, par l'extension seulement | Non |

Tout secret peut être marqué **favori** depuis sa fiche. Les **étiquettes** se saisissent dans le
formulaire de création ou de modification.

## Créer un secret

1. Cliquez sur **Nouveau secret**, ou ++ctrl+n++.
2. Choisissez le **Type** : **Mot de passe**, **Note**, **Connexion SSH**, **Connexion RDP**,
   **Clé SSH** ou **Code TOTP**. Les champs s'adaptent au type.
3. Remplissez les champs, puis cliquez sur **Enregistrer**.

![Formulaire Nouveau secret : identifiant, mot de passe avec le générateur ouvert, TOTP, adresses web et étiquettes](../assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulaire Nouveau secret : identifiant, mot de passe avec le générateur ouvert, TOTP, adresses web et étiquettes](../assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Les champs d'un **mot de passe** :

| Champ | Rôle |
| --- | --- |
| Titre | Obligatoire. C'est le nom affiché dans la liste. |
| Casier | Apparaît seulement si vous pouvez écrire dans plusieurs casiers. |
| Identifiant | Le nom d'utilisateur ou l'adresse électronique du compte. |
| Mot de passe | **Afficher** montre la saisie ; **Générer** ouvre le générateur sous le champ. |
| Double authentification (TOTP) | L'adresse `otpauth://totp/…` ou la clé base32 donnée par le site. |
| Adresses web (une par ligne) | Les sites où l'extension proposera cet identifiant. |
| Étiquettes (séparées par des virgules) | Des mots pour classer et retrouver le secret. |
| Notes | Texte libre, scellé comme le mot de passe. |
| Favori | Ajoute le secret aux favoris. |

Sous le champ du mot de passe, **Générer** propose une valeur tirée selon un profil (« Par
défaut », « Longue durée, 256 bits »…) avec son entropie : **Autre valeur** en tire une
nouvelle, **Utiliser** la place dans le champ. Voir [Générateur](generateur.md).

### Plusieurs identifiants pour un même compte { #plusieurs-identifiants }

Un site accepte parfois une adresse électronique, un téléphone ou un numéro client avec le même mot
de passe. Sous **Identifiant**, cliquez sur **Ajouter un identifiant** : chacun peut porter un
libellé, et la flèche **Utiliser comme principal** l'échange avec le premier. Un secret en garde huit en plus
du principal.

La fiche les montre tous avec leur bouton **Copier**, et la recherche les trouve.

!!! warning "Mettez d'abord à jour tous vos appareils"
    Un appareil qui a une version plus ancienne de Hirzla ne voit plus les changements d'un secret
    à plusieurs identifiants, mot de passe compris, tant qu'il n'est pas à jour. Une version plus
    ancienne ne peut pas non plus ouvrir le fichier du coffre où vous l'avez créé.

Un secret créé pendant qu'un dossier est affiché est rangé dans ce dossier. Sinon, il va à la
racine du casier personnel (ou du casier choisi).

### Profils { #profils }

Un profil garde les coordonnées d'une personne : prénom, nom, mail, téléphone, adresse, et au
besoin civilité, autres prénoms, date de naissance, société et région. **Ajouter › Profil** en crée
un ; tout est facultatif sauf le titre.

Sur la fiche, chaque ligne a son bouton **Copier**, et **Copier l'adresse postale** copie la rue, le
code postal et la ville en une fois. Sur Android, un profil s'affiche et se copie ; il se crée et se
modifie depuis un poste. Hirzla ne remplit pas encore les formulaires d'inscription avec un profil.

!!! warning "Mettez d'abord à jour tous vos appareils"
    Une version plus ancienne de Hirzla ne peut pas ouvrir le fichier d'un coffre où vous avez créé
    un profil.

### Adresses web

L'extension de navigateur ne propose un identifiant que sur une page `https` dont l'hôte est
**exactement** une des adresses du secret : ni sous-domaine, ni domaine parent. Indiquez donc
chaque hôte utile, un par ligne (par exemple `https://compte.exemple.fr` et
`https://www.exemple.fr`). Les adresses s'ajoutent aux types Mot de passe et Code TOTP. Voir
[Remplir et enregistrer dans le navigateur](navigateur.md).

### Étiquettes

Séparez les étiquettes par des virgules : `banque, famille`. Elles s'affichent sur la fiche et la
recherche les prend en compte. Adresses et étiquettes se modifient depuis la version 1.2.0.

## La fiche d'un secret

Cliquez sur un secret de la liste pour ouvrir sa fiche. En tête, le type, le casier et le dossier,
puis le titre. À droite :

- l'étoile **Ajouter aux favoris** / **Retirer des favoris** ;
- **Modifier** ;
- le menu **⋯** (« Autres actions ») : **Déplacer…** (si le casier a des dossiers),
  **Historique**, **Mettre à la corbeille**.

Sous le titre, les actions les plus fréquentes du type : **Copier le mot de passe**, **Copier
l'identifiant**, **Copier le code TOTP**, **Copier le contenu** (note) ou **Copier la clé
publique** (clé SSH), et **Saisir dans une application…** quand le système le permet (voir
[Saisie automatique](saisie-automatique.md)).

### Révéler un champ

Un champ secret affiche des points et l'état « Scellé ». Le bouton en forme d'œil (« Révéler : mot
de passe ») le descelle : l'état passe à « Descellé » et un décompte « Masqué dans 15 s »
s'affiche. Le champ se masque seul à la fin du délai, réglable dans **Réglages › Général ›
Affichage** (5, 10, 15 ou 30 secondes). Le même bouton (« Masquer : mot de passe ») le referme
aussitôt.

![Fiche d'un mot de passe descellé, avec le décompte « Masqué dans 15 s »](../assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Fiche d'un mot de passe descellé, avec le décompte « Masqué dans 15 s »](../assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Copier, et le presse-papiers

Chaque champ a son bouton de copie (« Copier : mot de passe »). L'application annonce, par exemple : « Mot de passe copié.
Le presse-papiers sera effacé dans 30 s. ».

- La valeur passe du noyau au presse-papiers sans traverser la page de l'application.
- Elle est marquée pour rester hors de l'historique du presse-papiers et de sa synchronisation
  dans le nuage (Windows), ou comme contenu masqué (macOS).
- Elle est effacée après le délai, **seulement si** le presse-papiers la contient encore : ce que
  vous avez copié entre-temps n'est pas touché. Elle est aussi effacée au verrouillage et quand
  vous quittez Hirzla.

Le délai se règle dans **Réglages › Sécurité › Coffre** : 10, 20, 30, 60, 120 ou 300 secondes,
30 par défaut.

## Modifier un secret

Cliquez sur **Modifier**. Le formulaire « Modifier le secret » reprend le titre, l'identifiant,
les adresses et les étiquettes. Les valeurs scellées (mot de passe, TOTP, notes) ne sont pas
réaffichées :

- laissez le champ vide pour garder la valeur actuelle ;
- saisissez une nouvelle valeur pour la remplacer ;
- cochez **Effacer le mot de passe actuel**, **Retirer le TOTP actuel** ou **Effacer les notes
  actuelles** pour la supprimer.

La clé SSH et la clé d'accès ne se modifient pas : le bouton **Modifier** n'apparaît pas.

## Retrouver un secret

### Liste et filtres

**Tous les secrets** liste les secrets actifs du coffre. Au-dessus de la liste, les pastilles
filtrent par type : **Tout**, **Mots de passe** (codes TOTP compris), **Clés SSH**,
**Connexions**, **Notes**. Les clés d'accès n'apparaissent que sous **Tout**.

Au clavier : ++arrow-up++ et ++arrow-down++ parcourent la liste, ++home++ et ++end++ vont au
premier et au dernier, ++enter++ passe à la fiche.

Un double-clic sur un secret de la liste ouvre son site dans le navigateur du système : la
première adresse `http` ou `https` du secret. Sans adresse, l'application l'indique (« Ce secret
n'a aucune adresse web à ouvrir. »).

Dans la fiche, chaque site de la rubrique **Sites** est un lien : un clic ouvre, dans le même
navigateur, la première adresse du secret sur ce site.

### Recherche

Tapez dans « Filtrer la liste », en haut de la fenêtre, ou appuyez sur ++ctrl+f++. Le noyau
cherche dans le titre, l'identifiant, les adresses et les étiquettes, sur tout le coffre, casiers
partagés lisibles compris. Le contenu des notes et des mots de passe n'est pas cherché.

++escape++ vide la recherche ; ++arrow-down++ passe à la liste. Taper depuis une autre vue affiche
la liste filtrée.

![Recherche « routeur » : un seul secret trouvé, sa fiche à droite](../assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Recherche « routeur » : un seul secret trouvé, sa fiche à droite](../assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Palette Ctrl+K

La palette « Rechercher un secret ou une action » va droit à un secret ou à une commande :

1. Appuyez sur ++ctrl+k++ (++cmd+k++ sous macOS), ou cliquez sur la touche **Ctrl K** de la
   barre de recherche.
2. Tapez quelques lettres. Les résultats sont groupés : « Favoris » (avant toute saisie),
   « Secrets », les secrets des **autres coffres ouverts** (« Coffre « alias » »), puis
   « Actions ».
3. ++enter++ ouvre le secret ; ++ctrl+enter++ copie son mot de passe ; ++arrow-up++ et
   ++arrow-down++ choisissent ; ++escape++ ferme.

Choisir un secret d'un autre coffre bascule sur l'onglet de ce coffre. Les actions proposées :
« Nouveau secret », « Accueil », « Importer des secrets », « Générateur de mots de passe »,
« Serveur », « Réglages », « Verrouiller le coffre ».

![Palette Ctrl+K ouverte sur la saisie « ma », avec la liste des secrets](../assets/captures/palette-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Palette Ctrl+K ouverte sur la saisie « ma », avec la liste des secrets](../assets/captures/palette-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Favoris

Cliquez sur l'étoile de la fiche, ou cochez **Favori** dans le formulaire. Les favoris sont
réunis sous **Favoris**, à gauche, sur l'accueil et en tête de la palette.

## Historique et restauration

Chaque modification garde la version précédente.

1. Sur la fiche, ouvrez le menu **⋯**, puis **Historique**.
2. Le dialogue « Historique de « … » » liste les versions, la plus récente en premier, avec leur
   date et les champs modifiés (« Modifié : mot de passe »).
3. Pour chaque version, **Révéler** et **Copier** donnent accès à ses anciennes valeurs.
4. **Rétablir cette version** en fait l'état actuel du secret, après confirmation.

Rétablir une version crée une nouvelle version : rien n'est effacé, et la version d'avant reste
dans l'historique.

![Dialogue Historique d'un secret, avec ses versions et le bouton Rétablir cette version](../assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialogue Historique d'un secret, avec ses versions et le bouton Rétablir cette version](../assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Corbeille

- **Mettre à la corbeille** : menu **⋯** de la fiche. Le secret quitte la liste et va dans
  **Corbeille**, à gauche.
- **Restaurer** : dans la corbeille, ouvrez le secret et cliquez sur **Restaurer**. Il revient
  dans la liste.
- **Supprimer définitivement** : dans la corbeille, menu **⋯**. Cette action ne peut pas être
  annulée.

Supprimer un dossier envoie aussi à la corbeille les secrets qu'il contient. La corbeille ne se
vide pas seule.

![Corbeille avec un secret et son bouton Restaurer](../assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Corbeille avec un secret et son bouton Restaurer](../assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Fichiers joints

Un import KeePass (KDBX) ou l'import d'un export de casier reprend les pièces jointes : elles sont
gardées scellées dans le coffre, avec le secret auquel elles appartiennent, et le compte rendu
d'import les compte. Un export de casier les emporte aussi.

!!! warning "Limite"
    L'application et la ligne de commande n'ont aucune interface pour les fichiers joints :
    impossible d'en ajouter, de les voir ou de les enregistrer sur le disque en version 2.6.0.
    Un secret du type « Fichier » affiche « Ce type de secret s'affichera dans une prochaine
    version de l'application. ».

## En ligne de commande

```sh
hirzla ls banque                     # liste, avec une recherche
hirzla get "Messagerie Proton"       # copie le mot de passe (effacement après le délai)
hirzla set "Wi-Fi maison" --generer  # crée ou modifie, avec une valeur tirée
hirzla history "Messagerie Proton"   # versions
hirzla restore "Messagerie Proton" --version 2
hirzla rm "Ancien forum"             # corbeille ; --purger pour supprimer définitivement
```

Voir [Secrets, TOTP, connexions, générateur](../cli/secrets.md).
