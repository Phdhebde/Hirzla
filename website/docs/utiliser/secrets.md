---
title: Gérer vos secrets
description: "Créer, copier, révéler, ranger et retrouver vos mots de passe dans Hirzla : types de secrets, recherche, actions Ctrl+K, historique et corbeille."
---

# Gérer vos secrets

Un secret est une entrée du coffre : mot de passe, note, code TOTP, connexion, clé SSH, clé
d'accès, profil. Il reste **scellé** (chiffré) tant que vous ne le révélez pas ou ne le copiez pas,
et chaque modification garde la version précédente. Cette page décrit l'application de poste en
version 2.6.0.

![Casier Personnel : barre latérale, dossiers et secrets au centre, fiche d'un mot de passe à droite](../assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Casier Personnel : barre latérale, dossiers et secrets au centre, fiche d'un mot de passe à droite](../assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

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

Cliquez sur **Ajouter**, en haut à droite, puis choisissez :

| Choix | Ce qu'il crée |
| --- | --- |
| Mot de passe (++ctrl+n++) | Un mot de passe. C'est aussi le chemin vers une note ou un code TOTP seul. |
| Connexion SSH, SFTP ou RDP | Une connexion. Voir [SSH et RDP](connexions.md). |
| Clé SSH | Une clé SSH, depuis son fichier. |
| Profil | Les coordonnées d'une personne. Voir [Profils](#profils). |
| Casier partagé | Un casier partagé, si le coffre est relié à un serveur. Voir [Casiers et dossiers](casiers-et-dossiers.md). |
| Importer (++alt+i++) | Les secrets d'un fichier. Voir [Importer](importer.md). |

![Menu Ajouter ouvert : mot de passe, connexion, clé SSH, profil, importer](../assets/captures/ajouter-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menu Ajouter ouvert : mot de passe, connexion, clé SSH, profil, importer](../assets/captures/ajouter-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Pour un mot de passe, l'essentiel suffit : titre, identifiant, mot de passe et adresses web. Hirzla
propose un mot de passe déjà tiré (« Généré pour vous. Tapez le vôtre pour le remplacer. »). Le
lien **Ajouter une note, une clé SSH, une connexion…** montre le choix du type et les autres
champs. Terminez par **Enregistrer**.

![Formulaire Nouveau secret : titre, identifiant, mot de passe généré et adresses web](../assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Formulaire Nouveau secret : titre, identifiant, mot de passe généré et adresses web](../assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Les champs d'un **mot de passe** :

| Champ | Rôle |
| --- | --- |
| Titre | Obligatoire. C'est le nom affiché dans la liste. Une adresse web collée ici remplit aussi les adresses. |
| Casier | Apparaît seulement si vous pouvez écrire dans plusieurs casiers. |
| Identifiant | Le nom d'utilisateur ou l'adresse électronique du compte. |
| Mot de passe | **Afficher** montre la saisie ; **Générer** ouvre le générateur sous le champ. |
| Adresses web (une par ligne) | Les sites où l'extension proposera cet identifiant. |
| Double authentification (TOTP) | L'adresse `otpauth://totp/…` ou la clé base32 donnée par le site. |
| Étiquettes (séparées par des virgules) | Des mots pour classer et retrouver le secret. |
| Notes | Texte libre, scellé comme le mot de passe. |
| Favori | Ajoute le secret aux favoris. |

**Générer** propose une valeur tirée selon un profil (« Par défaut », « Longue durée, 256 bits »…)
avec son entropie : **Autre valeur** en tire une nouvelle, **Utiliser** la place dans le champ.
Voir [Générateur](generateur.md).

### Plusieurs identifiants pour un même compte { #plusieurs-identifiants }

Un site accepte parfois une adresse électronique, un téléphone ou un numéro client avec le même mot
de passe. Sous **Identifiant**, cliquez sur **Ajouter un identifiant** : chacun peut porter un
libellé, et la flèche **Utiliser comme principal** l'échange avec le premier. Un secret en garde
huit en plus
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

Choisissez un secret dans la liste : sa fiche s'affiche à droite. Sous le titre, l'emplacement du
secret est cliquable, puis viennent les boutons :

- le bouton principal copie ce que l'on vient chercher : **Copier le mot de passe** pour un mot de
  passe, **Copier le code TOTP**, **Copier le contenu** pour une note, **Copier la clé publique**
  pour une clé SSH. Quand un mot de passe a aussi un code TOTP, le bouton propose ce code juste
  après la copie du mot de passe ;
- **Ouvrir le site** ouvre la première adresse du secret dans le navigateur du système ;
- **Modifier** ;
- **Plus** ouvre le menu des autres actions : copier un autre champ, **Ajouter aux favoris**,
  **Déplacer…**, **Historique des versions**, **Saisir dans une application…** quand le système le
  permet (voir [Saisie automatique](saisie-automatique.md)), **Mettre à la corbeille**. Un clic
  droit sur le secret dans la liste ouvre le même menu.

![Menu Plus d'une fiche, avec chaque action et son raccourci](../assets/captures/menu-de-la-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menu Plus d'une fiche, avec chaque action et son raccourci](../assets/captures/menu-de-la-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Révéler un champ

Un champ secret affiche des points et l'état « Scellé ». Cliquez sur **Révéler** : l'état passe à «
Descellé » et un décompte « Masqué dans 15 s » s'affiche. Le champ se masque seul à la fin du
délai, réglable dans **Réglages › Général** (5, 10, 15 ou 30 secondes). **Masquer** le referme
aussitôt.

![Fiche d'un mot de passe descellé, avec le décompte « Masqué dans 15 s »](../assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Fiche d'un mot de passe descellé, avec le décompte « Masqué dans 15 s »](../assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Copier, et le presse-papiers

Chaque ligne de la fiche a son bouton **Copier**. Double-cliquer sur un secret de la liste, ou
appuyer sur ++enter++, fait la même chose que le bouton principal.

- La valeur passe du noyau au presse-papiers sans traverser la page de l'application.
- Elle est marquée pour rester hors de l'historique du presse-papiers et de sa synchronisation dans
  le nuage (Windows), ou comme contenu masqué (macOS).
- Elle est effacée après le délai, **seulement si** le presse-papiers la contient encore : ce que
  vous avez copié entre-temps n'est pas touché. Elle est aussi effacée au verrouillage et quand
  vous quittez Hirzla.

Le délai se règle dans **Réglages › Sécurité** : 10, 15, 20 ou 30 secondes, 1, 2 ou 5 minutes, 30
secondes par défaut.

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

### Recherche

Tapez : où que vous soyez dans la liste, le texte va dans la recherche, en haut de la fenêtre.
++ctrl+f++ y place aussi le curseur. Le noyau cherche dans le titre, l'identifiant, les adresses et
les étiquettes, sur tout le coffre, casiers partagés lisibles compris. Le contenu des notes et des
mots de passe n'est pas cherché.

Les casiers et les dossiers dont le nom correspond apparaissent aussi, comme les secrets des autres
coffres ouverts. Dans la corbeille, la recherche ne porte que sur la corbeille. ++escape++ la vide.

![Recherche « routeur » : un seul secret trouvé, sa fiche à droite](../assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Recherche « routeur » : un seul secret trouvé, sa fiche à droite](../assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Liste et filtres

**Tous les secrets** liste les secrets actifs du coffre. Un casier montre d'abord ses dossiers,
puis les secrets rangés directement à cet endroit. Le menu « Tous les types », au-dessus de la
liste, ne garde qu'un type.

++arrow-up++ et ++arrow-down++ parcourent la liste, ++arrow-right++ entre dans un dossier,
++arrow-left++ en sort.

### Favoris

**Ajouter aux favoris**, dans le menu **Plus** (++ctrl+d++), marque le secret d'une étoile. Les
favoris sont réunis sous **Favoris**, dans la barre latérale.

### Toutes les actions : Ctrl+K

++ctrl+k++ montre tout ce que l'on peut faire du secret ou du dossier choisi, avec les raccourcis,
puis les actions générales. Tapez pour filtrer, ++enter++ pour lancer. **Attribuer un raccourci…**
y donne un raccourci à ce secret ou à ce dossier. Voir [Raccourcis clavier](raccourcis.md).

## Déplacer un secret

1. Dans le menu **Plus**, choisissez **Déplacer…** (++ctrl+shift+m++).
2. Cherchez un casier ou un dossier par son nom, ou choisissez-le dans la liste. **Nouveau
   dossier** en crée un sans quitter la fenêtre.
3. Vérifiez la destination affichée, puis cliquez sur **Déplacer**.

Si la destination change qui peut lire le secret, la fenêtre nomme les personnes qui y gagnent ou y
perdent l'accès, et le bouton devient **Partager et déplacer** quand d'autres personnes gagnent
l'accès. Un secret avec un fichier joint ne change pas de casier. Voir [Casiers et
dossiers](casiers-et-dossiers.md).

![Fenêtre Déplacer : recherche « infra », dossier trouvé et destination affichée](../assets/captures/deplacer-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Fenêtre Déplacer : recherche « infra », dossier trouvé et destination affichée](../assets/captures/deplacer-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Pour agir sur plusieurs secrets, ouvrez un casier et cliquez sur **Choisir**, cochez-les, puis
**Déplacer…** ou **Mettre à la corbeille**. **Terminer** quitte ce mode.

## Historique et restauration

Chaque modification garde la version précédente.

1. Dans le menu **Plus**, choisissez **Historique des versions** (++ctrl+shift+h++).
2. La page liste les versions à gauche, la plus récente en premier, avec leur date. Choisissez-en
   une : ses champs modifiés sont signalés.
3. Révélez ou copiez ses anciennes valeurs avec les boutons de chaque champ.
4. **Rétablir cette version** en fait l'état actuel du secret, après confirmation.

Rétablir une version crée une nouvelle version : rien n'est effacé, et la version d'avant reste
dans l'historique.

![Page Historique d'un secret : versions à gauche, version choisie à droite et bouton Rétablir cette version](../assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Page Historique d'un secret : versions à gauche, version choisie à droite et bouton Rétablir cette version](../assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Corbeille

- **Mettre à la corbeille** : dernier choix du menu **Plus**, ou ++ctrl+backspace++. Le secret
  quitte la liste. **Annuler**, dans le message affiché, ou ++ctrl+z++ le remet à sa place.
- **Remettre dans le coffre** : ouvrez **Corbeille** dans la barre latérale, choisissez le secret
  et cliquez sur ce bouton.
- **Supprimer définitivement** : dans la corbeille, menu **Plus**. Cette action ne peut pas être
  annulée.

Supprimer un dossier envoie aussi à la corbeille les secrets qu'il contient. La corbeille ne se
vide pas seule.

![Corbeille avec un secret et son bouton Remettre dans le coffre](../assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Corbeille avec un secret et son bouton Remettre dans le coffre](../assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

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
