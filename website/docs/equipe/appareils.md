---
title: Vos appareils
description: Ajouter un poste à votre compte Hirzla en mode Serveur, révoquer un appareil perdu ou volé, et savoir quels mots de passe changer après la révocation.
---

# Vos appareils

En mode Serveur, votre compte peut compter plusieurs appareils : chacun reçoit vos casiers
partagés, avec son propre coffre et son propre mot de passe maître. La carte **Serveur › Vos
appareils** les liste, et permet de révoquer un appareil perdu, volé ou supprimé. Ces fonctions
sont disponibles depuis la version 2.1.0, comme l'enrôlement d'un appareil (ADR 0081, annoncé
dans les notes de la 2.0.0, qui n'a pas été publiée).

## Appareil de certification

Le poste qui a rejoint le serveur en premier détient votre **clé de membre** : c'est un
**appareil de certification**. Lui seul peut ajouter un appareil à votre compte et révoquer un
appareil. Un appareil ajouté ensuite n'est **jamais** appareil de certification : il lit et
écrit dans vos casiers partagés, mais ne peut ni enrôler ni révoquer.

## La liste de vos appareils

**Serveur › Vos appareils** montre les appareils inscrits à votre nom, tels que ce poste les
connaît depuis la dernière synchronisation :

- « Ce poste » en premier, puis « Appareil » suivi du début de son identifiant ;
- le **code** que l'appareil affichait quand il a rejoint votre compte (20 caractères par
  groupes de cinq) : c'est lui qui vous permet de reconnaître un téléphone ou un poste ;
- la date d'inscription, puis le nombre de casiers qu'il lit, ou « révoqué » ;
- un bouton **Révoquer** pour chaque autre appareil actif.

![Carte Vos appareils : ce poste, puis un autre appareil actif](../assets/captures/vos-appareils-clair.webp){ .capture width="1296" height="732" loading="lazy" }

En ligne de commande : `hirzla appareil liste`.

## Ajouter un appareil

Dans la version 2.2.0, l'appareil à ajouter est un **poste** sur lequel vous utilisez la
**ligne de commande**. L'application de poste sait certifier un nouvel appareil, mais ne sait
pas être elle-même le nouvel appareil : son premier lancement ne propose que de créer un coffre.

Il vous faut : le lien d'invitation du serveur (le même que pour rejoindre), votre appareil de
certification à portée de main, et au moins **un casier partagé** sur votre compte.

**Sur le nouveau poste** (N) :

1. Lancez `hirzla coffres enroler ALIAS LIEN` dans un terminal (ALIAS est le nom local du
   nouveau coffre, LIEN le lien `hirzla-invitation:…`, ou `@fichier`).
2. La commande affiche un **code de contrôle** de 20 caractères, puis attend 10 minutes au plus.

**Sur l'appareil de certification** (E), dans l'application :

3. Ouvrez **Serveur › Ajouter un appareil**.
4. Saisissez le code dans **Code affiché par l'appareil** et cliquez sur **Chercher
   l'appareil**.
5. L'application affiche l'**Empreinte de votre clé de membre**. Comparez-la, caractère par
   caractère, avec celle qu'affiche le nouveau poste. Si elles sont identiques, cliquez sur
   **Les empreintes sont identiques : ajouter** ; sinon **Annuler** : quelqu'un s'interpose.
6. L'application affiche « Appareil certifié. Terminez sur l'appareil (mot de passe maître) ;
   ce poste attend… ».

**De nouveau sur le nouveau poste** :

7. Tapez `oui` si les empreintes sont identiques.
8. Choisissez le **mot de passe maître** de ce nouveau coffre (deux fois). Il est propre à cet
   appareil.
9. La commande répond « Appareil enrôlé : le coffre est rattaché à votre compte et
   synchronisé. ». L'appareil de certification annonce « Appareil ajouté à N casier(s)
   partagé(s). ».

En ligne de commande, l'appareil de certification fait l'étape 3 à 6 avec
`hirzla appareil ajouter CODE`, et `hirzla serveur invitation` affiche le lien (avec un code QR
dans un terminal). Le bouton **Afficher le lien d'invitation en code QR** de l'application fait
de même.

!!! warning "Limite"
    - Le nouvel appareil reçoit vos **casiers partagés**, pas le casier personnel de
      l'appareil de certification : chaque appareil a le sien.
    - Le rendez-vous dure **10 minutes**. Passé ce délai : « L'appareil ne s'est pas présenté en
      10 minutes : recommencez. ».
    - Sans casier partagé sur votre compte, l'ajout est refusé. Créez d'abord un casier partagé (voir
      [Casiers partagés et rôles](casiers-partages.md)).
    - Un serveur en version 1.x refuse l'enrôlement : « Ce serveur ne permet pas encore
      l'enrôlement ».

!!! note "En développement"
    Hors des fichiers publiés : les applications Android et iOS, dont l'écran « Rejoindre mon
    compte » fait le rôle du nouvel appareil. La carte **Ajouter un appareil** parle déjà d'un
    téléphone ; dans la version 2.2.0, seul un poste avec la ligne de commande peut rejoindre
    votre compte. Voir [Téléphones](../installer/telephones.md).

## Révoquer un appareil

1. Depuis un **appareil de certification**, ouvrez **Serveur › Vos appareils** et
   synchronisez.
2. Reconnaissez l'appareil à son code, puis cliquez sur **Révoquer** sur sa ligne.
3. Lisez la confirmation **Révoquer cet appareil ?** et cliquez sur **Révoquer**.
4. L'application annonce « Appareil révoqué dans N casier(s). Leur clé a tourné. » et affiche la
   liste des **secrets à changer**.

![Vos appareils après une révocation : appareils révoqués et liste des secrets à changer](../assets/captures/appareil-revoque-clair.webp){ .capture width="1296" height="1308" loading="lazy" }

Ce que fait la révocation :

- elle est signée par votre clé de membre et publiée dans chaque casier où l'appareil figure ;
- la clé de chacun de ces casiers **tourne** : l'appareil ne lit plus les nouvelles versions ;
- elle est inscrite au registre de transparence des clés, même si l'appareil ne figure dans
  aucun casier ;
- elle est **définitive** : un appareil révoqué ne revient pas. Pour le réutiliser, ajoutez-le
  comme un nouvel appareil.

Depuis un appareil qui n'est pas de certification : « Ce poste ne détient pas votre clé de
membre. Révoquez l'appareil depuis un appareil de certification. ».

En ligne de commande : `hirzla appareil revoquer APPAREIL` (confirmation par `oui`, ou `--oui`
hors terminal).

### Les secrets à changer

Après la révocation, l'encadré liste les secrets des casiers que l'appareil pouvait lire :
« L'appareil révoqué ne recevra plus rien. Ce qu'il lisait déjà, il a pu le copier : changez
ces mots de passe sur leurs sites ou leurs machines, puis mettez-les à jour ici. ». Changez-les
en commençant par les plus sensibles.

## Effacement à la révocation

À sa prochaine connexion au serveur, un appareil révoqué vérifie sa révocation signée, puis
**efface ses casiers partagés** et son rattachement au serveur. Son casier personnel et son
coffre sont gardés ; il revient en mode Self. L'application y affiche : « Ce poste a été révoqué
depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier
personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel
appareil. ».

!!! warning "Limite"
    L'effacement est **coopératif** : il demande un serveur en version 2.1.0 ou plus, et un
    appareil qui se reconnecte avec une version honnête de Hirzla. Un appareil qui reste hors
    ligne, ou dont le logiciel a été modifié, garde sa copie. Ce qu'il a lu avant, il a pu le
    copier : seuls le changement des mots de passe et la rotation des clés vous protègent.

## Appareil perdu ou volé

1. Depuis un autre appareil de certification, **révoquez-le** tout de suite (voir plus haut).
   Le coffre de l'appareil perdu reste chiffré par son mot de passe maître, mais la révocation
   l'empêche de lire ce qui sera écrit ensuite.
2. **Changez les secrets** de la liste affichée après la révocation, sur leurs sites et leurs
   machines, puis dans Hirzla.
3. Prévenez l'administrateur de sécurité de votre organisation.

Si l'appareil perdu était votre **seul** appareil de certification, vous ne pouvez plus
révoquer ni ajouter d'appareil vous-même. Demandez aux propriétaires de vos casiers partagés de
vous retirer de chacun d'eux (la clé tourne), puis voyez avec l'administrateur la suite à
donner à votre compte. Le [kit de recouvrement](../utiliser/recouvrement.md) ne rouvre le coffre
que si vous avez encore une copie de son fichier.

!!! warning "Pas encore disponible"
    Spécifié (ADR 0084) mais pas encore codé : l'accord d'un autre de vos appareils avant
    chaque ouverture d'un casier partagé, qui protégerait aussi un appareil volé avec son mot
    de passe. La récupération d'un compte par des dépositaires (`roles.md`) est codée dans une
    bibliothèque mais n'est exposée ni dans l'application ni dans la ligne de commande.

## Si un appareil inconnu apparaît

Le registre de transparence des clés signale « Appareil inconnu inscrit à votre nom » quand un
appareil que vous n'avez pas enrôlé est inscrit sous votre identité. L'alerte porte un bouton
**Révoquer cet appareil**. Révoquez-le si vous ne le reconnaissez pas, et prévenez votre
administrateur de sécurité. Voir [Alertes du mode Serveur](alertes.md).
