---
title: Supprimer un coffre
description: Effacer un coffre-fort de mots de passe Hirzla d'un poste, depuis l'application ou la ligne de commande, et savoir ce qui reste sur le disque et le serveur.
---

# Supprimer un coffre

Depuis la version 2.2.0 (ADR 0091), Hirzla efface lui-même un coffre de votre poste : son
fichier, tous ses secrets et les clés de ses méthodes de déverrouillage. Sans sauvegarde ni
autre appareil, ce qui est supprimé ne peut pas être récupéré.

!!! warning "Avant de supprimer"
    Faites un [export chiffré](exporter-un-casier.md) des casiers à garder, ou une copie du
    fichier du coffre, si vous pourriez en avoir besoin. La suppression est irréversible.

## Depuis l'application

1. Affichez le coffre à supprimer (son onglet, si vous en avez plusieurs) et ouvrez-le.
2. Ouvrez **Réglages › Données › Supprimer ce coffre** et cliquez sur **Supprimer ce coffre…**.
3. Le dialogue **Supprimer « alias »** rappelle ce qui sera perdu. Le bouton affiche
   **Supprimer (5)** et reste grisé pendant 5 secondes, puis devient **Supprimer**. Cliquez
   dessus.
4. Seconde confirmation : saisissez le **Mot de passe maître** et cliquez sur **Supprimer avec
   le mot de passe**, ou utilisez une méthode inscrite (**Supprimer avec Windows Hello**,
   **Supprimer avec Touch ID**, **Supprimer avec Clé de sécurité FIDO2**).
5. L'application annonce « Coffre supprimé de ce poste. », puis affiche le coffre par défaut,
   ou l'écran de création s'il n'en reste aucun.

En cas d'échec (mauvais mot de passe, geste annulé), le message se termine par « Rien n'a été
supprimé. » et vous pouvez réessayer.

### La preuve de 60 secondes

La seconde confirmation est un vrai déverrouillage : l'application verrouille le coffre, puis
le fait rouvrir par votre mot de passe ou votre méthode. Le noyau n'efface que si le coffre a
été ouvert **moins de 60 secondes** avant la demande ; sinon il le verrouille et refuse. Un
client resté ouvert ne peut donc pas supprimer le coffre par erreur, et le frein habituel des
échecs de déverrouillage s'applique.

## En ligne de commande

```sh
hirzla coffres supprimer ALIAS
```

La commande affiche l'avertissement, attend 5 secondes, vous fait **retaper l'alias**, puis
demande le mot de passe maître. Elle exige un terminal : aucune option ne permet de la lancer
dans un script. Elle répond « Coffre « ALIAS » supprimé de cet appareil. ».

Ne confondez pas avec `hirzla coffres retirer ALIAS`, qui retire seulement le coffre de la
liste et **garde** son fichier. Voir [Plusieurs coffres](plusieurs-coffres.md).

## Ce qui est effacé, et ce qui ne l'est pas

| Effacé par Hirzla | Non effacé |
| --- | --- |
| Le fichier du coffre | Les copies faites ailleurs : sauvegardes, exports, synchronisation de fichiers (OneDrive, Dropbox, Nextcloud…) |
| Les clés matérielles de ses méthodes (Windows Hello, Touch ID, clé FIDO2, liaison au poste) | Les parts du kit de recouvrement remises à des tiers (elles n'ouvrent plus rien sans le fichier) |
| L'annexe du mode Serveur et la copie locale des casiers partagés | L'inscription de l'appareil sur le serveur (voir plus bas) |
| L'entrée du coffre dans la liste des coffres | |

!!! warning "Limite"
    Hirzla supprime le fichier sans le réécrire. Sur un disque SSD ou un système de fichiers
    journalisé, réécrire des zéros ne garantit rien : des blocs de l'ancien fichier peuvent
    rester lisibles sur le support. Ils restent chiffrés et ne s'ouvrent qu'avec le mot de
    passe maître ou t parts du kit. Pour un support à détruire, chiffrez tout le disque
    (BitLocker, FileVault, LUKS) et effacez-le selon les outils du système.

## Coffre relié à un serveur

En mode Serveur, la suppression efface aussi la copie locale des casiers partagés et le
rattachement au serveur. Mais l'appareil **reste inscrit** au serveur et dans les casiers
partagés. Le dialogue le dit : « Ce poste reste inscrit au serveur. Révoquez-le depuis un autre
appareil de certification (Serveur › Vos appareils) pour que les casiers partagés changent de
clé. »

1. Sur un autre de vos appareils de certification, ouvrez **Serveur › Vos appareils**.
2. Cliquez sur **Révoquer** à la ligne de l'appareil supprimé. Les casiers partagés changent
   de clé.

Voir [Vos appareils](../equipe/appareils.md). Si le poste supprimé était votre seul appareil de
certification, vous ne pouvez plus révoquer vous-même : demandez aux propriétaires de vos
casiers partagés de vous en retirer, et prévenez l'administrateur du serveur.

!!! warning "Pas encore disponible"
    Proposé (ADR 0091, partie B) mais pas encore codé : le départ de l'appareil du serveur
    au moment de la suppression, sans passer par un autre appareil.
