---
title: Rejoindre un serveur
description: Relier votre coffre-fort Hirzla au serveur auto-hébergé hirzlad de votre organisation par un lien d'invitation, et vérifier l'empreinte du serveur.
---

# Rejoindre un serveur

En mode Serveur, votre coffre synchronise des **casiers partagés** avec le serveur `hirzlad`
de votre organisation. Le serveur est aveugle : il transporte des opérations scellées sur votre
poste et ne reçoit jamais un secret en clair ni une clé capable d'en desceller un. Votre
**casier personnel** ne quitte jamais le poste, et le coffre reste utilisable hors ligne.

Il vous faut un coffre déjà créé et ouvert ([Premiers pas](../utiliser/index.md)), et un
administrateur du serveur. Pour la différence entre les deux modes, voyez
[Mode Self et mode Serveur](../decouvrir/modes.md).

!!! warning "Pas de retour au mode Self"
    Un coffre relié à un serveur le reste : ni l'application ni la ligne de commande ne
    proposent de « quitter le serveur ». Seule une révocation de l'appareil le détache (voir
    [Vos appareils](appareils.md)). Pour garder un coffre seul à côté, tenez
    [plusieurs coffres](../utiliser/plusieurs-coffres.md).

## 1. Transmettre votre identité

L'administrateur crée votre compte à partir de votre clé publique de membre. Elle ne permet de
desceller aucun secret.

1. Ouvrez **Serveur › Votre identité** et cliquez sur **Enregistrer votre clé publique…**.
   Remettez le fichier à l'administrateur.
2. Lisez-lui l'**Empreinte de votre clé**, affichée sur la même carte, par un autre canal : de
   vive voix, par téléphone. Il la compare avant de créer votre compte.

L'empreinte prouve que le fichier reçu est bien le vôtre. Si elle voyageait avec lui, qui
remplacerait le fichier remplacerait aussi l'empreinte.

## 2. Recevoir l'invitation

L'administrateur vous remet un **lien d'invitation** : un texte qui commence par
`hirzla-invitation:`. Il contient l'adresse du serveur, le certificat de l'autorité du site et
l'empreinte du serveur. Il est le même pour tous les membres et ne contient aucun secret.

L'administrateur vous transmet aussi, de préférence par un autre canal, l'**empreinte du
serveur** : 20 caractères en majuscules et chiffres, affichés par groupes de cinq, par exemple
`M7QKX R4PZD 2VNBT L6WEA`. C'est la ligne `fingerprint` que `hirzlad init` a affichée. La
longue suite hexadécimale de 96 caractères (`server_key_fingerprint`, aussi affichée par
`hirzlad admin etat`) n'est **pas** celle que l'application attend. Voir
[Installer et initialiser hirzlad](../administrer/installer.md).

## 3. Rejoindre avec le lien

1. Ouvrez **Serveur › Rejoindre un serveur** (ou, sur l'accueil, la carte **Votre
   organisation › Rejoindre**).
2. Collez le lien dans **Lien d'invitation** et cliquez sur **Rejoindre avec le lien**.

![Carte Rejoindre un serveur, avec le champ Lien d'invitation](../assets/captures/rejoindre-un-serveur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carte Rejoindre un serveur, avec le champ Lien d'invitation](../assets/captures/rejoindre-un-serveur-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

Le noyau compare l'empreinte contenue dans le lien à la clé que présente le serveur **avant
de lui envoyer quoi que ce soit**. Si elles concordent, l'application annonce :

- « Serveur rattaché par le lien d'invitation, empreinte vérifiée. Le serveur reconnaît votre
  compte. » : c'est terminé ;
- ou « … Le serveur ne connaît pas encore votre compte : transmettez votre identité à
  l'administrateur. » : faites l'étape 1, puis cliquez sur **Synchroniser** une fois le
  compte créé.

![Serveur rattaché par le lien d'invitation, empreinte vérifiée](../assets/captures/rejoindre-par-lien-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Serveur rattaché par le lien d'invitation, empreinte vérifiée](../assets/captures/rejoindre-par-lien-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Un lien tronqué, modifié ou d'une version inconnue est refusé : « Lien d'invitation non
valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse,
l'autorité et l'empreinte séparément. ».

![Lien d'invitation altéré refusé](../assets/captures/lien-d-invitation-altere-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Lien d'invitation altéré refusé](../assets/captures/lien-d-invitation-altere-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Sans lien : les trois éléments

Sous « ou, sans lien, saisissez les trois éléments » :

1. **Adresse du serveur**, telle que l'indique l'invitation, par exemple
   `hirzla://coffre.exemple.fr` (port 7443 par défaut).
2. **Certificat de l'autorité du site** : **Choisir le fichier…**, puis le fichier PEM remis
   avec l'invitation. Il sert à ouvrir la connexion chiffrée, pas à faire confiance au serveur.
3. **Empreinte du serveur (facultative)** : si vous l'avez, saisissez-la. Le noyau la compare
   avant tout envoi, comme avec un lien.
4. Cliquez sur **Rejoindre le serveur**.

Sans empreinte saisie, la carte **Confirmer l'empreinte du serveur** s'affiche, avec l'état
« Empreinte non vérifiée » et l'empreinte que le serveur a présentée. Rien n'est envoyé au
serveur avant votre confirmation.

1. Comparez-la, caractère par caractère, avec celle que l'administrateur vous a transmise par
   un autre canal.
2. Recopiez l'empreinte de l'administrateur dans **Recopiez l'empreinte transmise par
   l'administrateur** (espaces et tirets ignorés).
3. Cliquez sur **Confirmer l'empreinte**.

![Carte Confirmer l'empreinte du serveur, empreinte non vérifiée](../assets/captures/confirmer-l-empreinte-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

## Si l'empreinte diffère

Avec un lien ou une empreinte saisie, le noyau refuse : « Empreinte inattendue : elle ne
correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte
auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose
peut-être entre vous et le serveur. »

![Refus Empreinte inattendue : rien n'a été enregistré ni envoyé](../assets/captures/empreinte-inattendue-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

Que faire :

1. Ne confirmez rien et ne réessayez pas avec une autre empreinte.
2. Appelez l'administrateur et relisez ensemble l'empreinte, par un canal que vous connaissez
   (téléphone, de vive voix), pas par le message qui vous a apporté le lien.
3. Si l'empreinte de l'administrateur est bien celle que vous avez saisie, ne vous connectez
   pas depuis ce réseau : un intermédiaire présente peut-être une autre clé. L'administrateur
   vérifie le serveur et le réseau.

Une simple erreur de recopie se corrige en relisant l'empreinte : elle ne contient que les
lettres A à Z et les chiffres 2 à 7 (jamais de 0 ni de 1).

## Après le rattachement

La carte **Connexion** montre l'**Adresse**, l'**Empreinte** (« vérifiée ») et la **Dernière
synchronisation**. La barre du haut affiche l'état (« Synchronisé à 10:05 ») et un bouton
**Synchroniser**.

![Vue Serveur après rattachement : connexion synchronisée et registre cohérent](../assets/captures/serveur-synchronise-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

- **Synchronisation automatique** : Désactivée, Toutes les minutes, **Toutes les 5 minutes**
  (par défaut), Toutes les 15 minutes, Toutes les heures. Réglage de ce poste.
- Le noyau ne se connecte que pendant une synchronisation ou une action de partage, et
  seulement vers le serveur rattaché.
- Hors ligne, vos casiers restent lisibles et modifiables ; les modifications partent à la
  synchronisation suivante. Deux modifications concurrentes sont fusionnées sans intervention ;
  la valeur écartée reste dans l'historique du secret.
- Inscrivez ensuite votre **Nom affiché** (Serveur › Votre identité) : les autres membres ne
  vous trouvent qu'à partir de ce nom. Voir [Casiers partagés et rôles](casiers-partages.md).

## En ligne de commande

```sh
hirzla serveur identite --sortie ma-cle-de-membre       # fichier pour l'administrateur
hirzla serveur rejoindre 'hirzla-invitation:…'          # ou @fichier-du-lien
hirzla serveur rejoindre hirzla://coffre.exemple.fr --ac autorite.pem --empreinte M7QKXR4PZD2VNBTL6WEA
hirzla serveur confirmer M7QKXR4PZD2VNBTL6WEA           # si rejoint sans --empreinte
hirzla serveur etat
hirzla serveur sync
```

Pour créer d'emblée un nouveau coffre relié au serveur, à côté d'un coffre existant :
`hirzla coffres rejoindre ALIAS LIEN`. Voir [Serveur, appareils, accords](../cli/serveur.md).

!!! info "Prochaine version"
    Disponible sur la branche de développement, pas encore dans une version publiée (2.2.0).

Sur la branche de développement, `hirzlad` produit un lien d'invitation **version 2** dès que
l'organisation a enregistré un casier de politique (voir
[Types de compte et politique d'organisation](organisation.md)). Hirzla 2.2.0 refuse ce lien
comme non valide ; l'administrateur peut produire un lien de l'ancienne version avec
`hirzlad invitation --v1`.
